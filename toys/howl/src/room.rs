//! The words between the big screen and the phones (`toy_kit::together`, round a big screen). A phone says
//! only whether its wolf is howling and at what pitch, as the finger moves and every half second while it
//! holds (`Says`). The screen keeps the night and tells every phone, four times a second, the round, the
//! answer, each phone's wolf (its number and whether it sits on another's note) and the notes sounding
//! (`World`). Everything heard is checked: junk, a seat not in the room, a pitch past its range, too much of
//! anything are dropped.

use crate::pack::{Answer, Night, Phase, Who, PLAYERS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use toy_kit::together::{Line, Role};

/// A phone's word to the screen.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Says {
    /// 1 howling, 0 not
    pub h: u8,
    /// the pitch, 0..1000
    #[serde(default)]
    pub p: u16,
}

/// The screen's word to every phone.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct World {
    /// the round: 0 quiet, 1 the call, 2 the chorus, 3 waiting, 4 the answer
    pub k: u8,
    /// the answer heard (0 none, 1 a lone wolf, 2 a pack), and how many rounds so far
    pub a: u8,
    pub r: u32,
    /// each phone's wolf, by seat: its number and 1 if on another's note
    pub s: BTreeMap<String, [u8; 2]>,
    /// the notes sounding: [wolf number (0 the place's), pitch 0..1000]
    pub v: Vec<[u16; 2]>,
}

/// How often the screen tells the phones (s).
pub const EVERY: f64 = 0.25;

impl World {
    pub fn of(night: &Night) -> World {
        let (k, a) = match night.phase {
            Phase::Night { .. } => (0, 0),
            Phase::Call { .. } => (1, 0),
            Phase::Chorus { .. } => (2, 0),
            Phase::Wait { .. } => (3, 0),
            Phase::Heard { answer, .. } => (4, answer_code(answer)),
        };
        let mut s = BTreeMap::new();
        let mut v = Vec::new();
        for w in &night.wolves {
            if let Who::Pad(seat) = w.who {
                if !w.leaving {
                    s.insert(seat.to_string(), [w.number, w.voice.near as u8]);
                }
            }
            if w.voice.sounding() && v.len() < 24 {
                v.push([w.number as u16, (w.voice.pitch * 1000.0) as u16]);
            }
        }
        World {
            k,
            a,
            r: night.rounds,
            s,
            v,
        }
    }

    /// A world as read: None for junk; anything past its range left out.
    pub fn read(text: &str) -> Option<World> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        let mut w: World = serde_json::from_str(text).ok()?;
        if w.k > 4 || w.a > 2 {
            return None;
        }
        w.s.retain(|k, v| k.len() <= 2 && k.parse::<u8>().is_ok() && v[0] as usize <= PLAYERS);
        while w.s.len() > 16 {
            let last = w.s.keys().next_back().cloned().unwrap_or_default();
            w.s.remove(&last);
        }
        w.v.retain(|n| n[0] as usize <= PLAYERS && n[1] <= 1000);
        w.v.truncate(24);
        Some(w)
    }

    /// This phone's wolf: its number and whether it is on another's note.
    pub fn mine(&self, seat: Option<u8>) -> Option<(u8, bool)> {
        let s = seat?;
        self.s
            .get(&s.to_string())
            .filter(|v| v[0] >= 1)
            .map(|v| (v[0], v[1] == 1))
    }
}

fn answer_code(a: Answer) -> u8 {
    match a {
        Answer::None => 0,
        Answer::Lone => 1,
        Answer::Pack => 2,
    }
}

impl Says {
    pub fn read(text: &str) -> Option<Says> {
        if text.len() > 64 {
            return None;
        }
        let s: Says = serde_json::from_str(text).ok()?;
        (s.h <= 1 && s.p <= 1000).then_some(s)
    }

    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// The screen's side: who is in the room, what they say, and the world sent back.
#[derive(Default)]
pub struct Screen {
    sent: f64,
}

impl Screen {
    /// Each update on the screen: the room's phones made wolves (and those gone let go), their words heard,
    /// and the world told now and then. Everything is read from the line as it is now, so a lost word of
    /// who came or went changes nothing for long.
    pub fn update(&mut self, line: &mut Line, night: &mut Night, t: f64) {
        let _ = line.take_news();
        let open = line.role() == Role::Screen && line.me().is_some();
        let pads: Vec<u8> = if open {
            line.pads().collect()
        } else {
            Vec::new()
        };
        for &p in &pads {
            if night.wolf(Who::Pad(p)).is_none()
                || night
                    .wolves
                    .iter()
                    .any(|w| w.who == Who::Pad(p) && w.went.is_some())
            {
                night.arrive(Who::Pad(p));
            }
        }
        let gone: Vec<u8> = night
            .wolves
            .iter()
            .filter_map(|w| match w.who {
                Who::Pad(s) if !pads.contains(&s) && w.went.is_none() => Some(s),
                _ => None,
            })
            .collect();
        for s in gone {
            night.went(s);
        }
        for m in line.take() {
            if !pads.contains(&m.from) {
                continue;
            }
            if let Some(s) = Says::read(&m.text) {
                let p = (s.h == 1).then_some(s.p as f32 / 1000.0);
                night.heard(m.from, p);
            }
        }
        if open && (t - self.sent >= EVERY || t < self.sent) {
            self.sent = t;
            if let Ok(text) = serde_json::to_string(&World::of(night)) {
                line.send(text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_is_dropped_and_ranges_kept() {
        assert!(Says::read("{\"h\":1,\"p\":500}").is_some());
        assert!(Says::read("{\"h\":3,\"p\":500}").is_none());
        assert!(Says::read("{\"h\":1,\"p\":5000}").is_none());
        assert!(Says::read("nonsense").is_none());
        assert!(World::read("{\"k\":9}").is_none());
        let w = World::read(
            "{\"k\":2,\"s\":{\"3\":[2,1],\"x\":[1,0],\"4\":[99,0]},\"v\":[[2,400],[1,4000]]}",
        )
        .expect("a world");
        assert_eq!(w.mine(Some(3)), Some((2, true)));
        assert_eq!(w.s.len(), 1);
        assert_eq!(w.v.len(), 1);
    }

    #[test]
    fn a_world_fits_a_message_with_a_full_room() {
        let mut n = Night::new(9);
        for s in 1..=15 {
            n.arrive(Who::Pad(s));
        }
        for s in 1..=15 {
            n.heard(s, Some(s as f32 / 16.0));
        }
        for i in 0..60 {
            n.step(i as f64 / 30.0, 1.0 / 30.0);
        }
        let text = serde_json::to_string(&World::of(&n)).unwrap();
        assert!(text.len() < 900, "{} bytes", text.len());
        assert_eq!(World::read(&text), Some(World::of(&n)));
    }
}
