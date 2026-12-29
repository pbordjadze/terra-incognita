//! What the screen and the phones say to each other round one big screen (`toy_kit::together`), as JSON.
//!
//! - A phone says hello now and then (`{"h": id}`: its own random number, made when the toy opened, so a
//!   phone whose line dropped and came back with a new seat gets its own cricket back; no one's name or
//!   account), and each chirp as it is made (`{"h": id, "c": t, "p": pulses}`, `t` on the screen's clock as
//!   the phone reckons it).
//! - The screen says the night four times a second to every phone (`World`): its clock, when the beat next
//!   falls and its cycle, the air's temperature and the one the chorus says, the room's unison, the hour,
//!   and each phone's own part keyed by seat (its leaf, its run of chirps in time, the last one's verdict).
//!
//! Everything received is checked: a number not finite or out of its range, a seat or leaf that can't be,
//! a text that isn't ours, is dropped. Nothing here grows: a world names at most `PLAYERS` seats.

use crate::chorus::PLAYERS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a phone sends.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FromPad {
    /// the phone's own number
    pub h: u32,
    /// a chirp made at this time on the screen's clock (as the phone reckons it)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<f64>,
    /// its pulses (5 or 8)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p: Option<u8>,
}

/// A phone's own part in the world: its leaf, chirps in time running, the last chirp in time (1) or not (0).
pub type Part = (u8, u16, u8);

/// What the screen sends every phone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct World {
    /// the screen's clock now
    pub t: f64,
    /// when the beat next falls (screen's clock), and its cycle (s)
    pub b: f64,
    pub p: f32,
    /// the air's temperature, the chorus's, °F; the room's unison 0..1; the hour (0 dusk..1 late, past 1 day)
    pub a: f32,
    pub m: f32,
    pub u: f32,
    pub n: f32,
    /// each phone's part, by seat
    pub s: BTreeMap<String, Part>,
}

impl FromPad {
    pub fn hello(id: u32) -> String {
        serde_json::to_string(&FromPad {
            h: id,
            c: None,
            p: None,
        })
        .unwrap_or_default()
    }

    pub fn chirp(id: u32, t: f64, pulses: u8) -> String {
        serde_json::to_string(&FromPad {
            h: id,
            c: Some((t * 1000.0).round() / 1000.0),
            p: Some(pulses),
        })
        .unwrap_or_default()
    }

    /// A phone's text read and checked against the screen's clock `now`: a chirp from the future or the
    /// distant past is dropped (its hello kept).
    pub fn read(text: &str, now: f64) -> Option<FromPad> {
        if text.len() > 200 {
            return None;
        }
        let mut m: FromPad = serde_json::from_str(text).ok()?;
        if let Some(c) = m.c {
            if !c.is_finite() || c > now + 0.5 || c < now - 1.5 {
                m.c = None;
            }
        }
        m.p = m.p.filter(|p| *p == 5 || *p == 8);
        Some(m)
    }
}

impl World {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The screen's text read and checked.
    pub fn read(text: &str) -> Option<World> {
        if text.len() > toy_kit::together::MOST_TEXT {
            return None;
        }
        let w: World = serde_json::from_str(text).ok()?;
        let ok = w.t.is_finite()
            && w.b.is_finite()
            && (w.b - w.t).abs() < 5.0
            && w.p.is_finite()
            && (0.2..=2.0).contains(&w.p)
            && w.a.is_finite()
            && (30.0..=110.0).contains(&w.a)
            && w.m.is_finite()
            && (0.0..=130.0).contains(&w.m)
            && w.u.is_finite()
            && (0.0..=1.0).contains(&w.u)
            && w.n.is_finite()
            && (0.0..=2.0).contains(&w.n)
            && w.s.len() <= PLAYERS + 1
            && w.s.values().all(|p| (p.0 as usize) < PLAYERS && p.2 <= 1);
        ok.then_some(w)
    }

    /// This seat's part.
    pub fn part(&self, seat: u8) -> Option<Part> {
        self.s.get(&seat.to_string()).copied()
    }
}

/// A phone's reckoning of the screen's clock: the screen's time as each world left it, against this phone's
/// when it came. The least delayed world says it best (the offset is at least the lag): keep the largest,
/// let it slip a little each second so a clock that drifts is followed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    offset: Option<f64>,
    at: f64,
}

impl Clock {
    pub fn heard(&mut self, screen_t: f64, local_t: f64) {
        let o = screen_t - local_t;
        self.offset = Some(match self.offset {
            None => o,
            Some(old) => {
                let slipped = old - (local_t - self.at).max(0.0) * 0.004;
                // a jump of seconds is a new screen (or its clock started again): take it whole
                if (o - slipped).abs() > 2.0 {
                    o
                } else {
                    slipped.max(o)
                }
            }
        });
        self.at = local_t;
    }

    /// The screen's time now, as reckoned.
    pub fn screen(&self, local_t: f64) -> Option<f64> {
        self.offset.map(|o| local_t + o)
    }

    pub fn forget(&mut self) {
        self.offset = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_goes_and_comes_back() {
        let mut w = World {
            t: 12.5,
            b: 12.8,
            p: 0.45,
            a: 72.0,
            m: 71.0,
            u: 0.8,
            n: 0.1,
            ..Default::default()
        };
        w.s.insert("3".into(), (7, 4, 1));
        let t = w.text();
        assert!(t.len() < 200, "{t}");
        assert_eq!(World::read(&t), Some(w.clone()));
        assert_eq!(World::read(&t).and_then(|w| w.part(3)), Some((7, 4, 1)));
    }

    #[test]
    fn junk_is_dropped() {
        for j in [
            "",
            "{",
            "null",
            "[1,2]",
            r#"{"t":1e999,"b":1,"p":0.5,"a":70,"m":70,"u":0.5,"n":0.1,"s":{}}"#,
            r#"{"t":1,"b":1,"p":0.5,"a":70,"m":70,"u":0.5,"n":0.1,"s":{"1":[99,0,0]}}"#,
            r#"{"t":1,"b":900,"p":0.5,"a":70,"m":70,"u":0.5,"n":0.1,"s":{}}"#,
        ] {
            assert!(World::read(j).is_none(), "{j}");
        }
        assert!(FromPad::read("{\"h\":\"x\"}", 0.0).is_none());
        let m = FromPad::read(r#"{"h":5,"c":99999,"p":7}"#, 10.0).unwrap();
        assert_eq!((m.c, m.p), (None, None));
        let m = FromPad::read(&FromPad::chirp(5, 9.8, 8), 10.0).unwrap();
        assert_eq!((m.h, m.c, m.p), (5, Some(9.8), Some(8)));
    }

    #[test]
    fn the_clock_keeps_the_least_delayed() {
        let mut c = Clock::default();
        c.heard(100.0, 10.2);
        c.heard(100.25, 10.3);
        let s = c.screen(10.3).unwrap();
        assert!((s - 100.25).abs() < 0.01, "{s}");
        c.heard(500.0, 11.0);
        assert!((c.screen(11.0).unwrap() - 500.0).abs() < 0.01);
    }
}
