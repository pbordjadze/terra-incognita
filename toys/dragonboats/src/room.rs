//! The room round one big screen: what the phones and the screen say to each other, and the screen's side
//! of it (who paddles which bench). A phone's text goes to the screen only; the screen's to every phone.
//!
//! A phone sends (JSON, a few a second at most):
//! - `{"k":"p","c":<its clock>}`: a ping, now and then, so it can learn the screen's clock;
//! - `{"k":"s","n":<beat>,"o":<seconds off it>,"l":<length 0..1>,"i":<stroke number>}`: a stroke, judged on the
//!   phone against its boat's drum as the phone reckons the screen's clock (so the line's lag doesn't count
//!   against the paddler), its length the pull's.
//!
//! The screen sends, five times a second: `{"t":<its clock>,"ph":"l"|"r"|"d","win":<boat>,"d":[[next beat,
//! its number, interval] for each boat],"x":[each boat's distance],"w":[wins],"s":{"<seat>":[boat, bench,
//! mark, ping's clock, when the screen heard it, the last stroke's timing, its number]}}`. The mark is the
//! phone's own dye and sign (`marks.rs`), the same on its paddler on the screen and on the phone, so each
//! player finds their own from across the room.
//!
//! Everything heard is checked (numbers finite and in range, seats the room's, a stroke number new): junk,
//! repeats and old strokes are dropped, and nothing heard grows without bound.

use crate::figures::BENCHES;
use crate::race::{Phase, Race};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a phone sends.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FromPad {
    pub k: String,
    #[serde(default)]
    pub c: Option<f64>,
    #[serde(default)]
    pub n: Option<i64>,
    #[serde(default)]
    pub o: Option<f64>,
    #[serde(default)]
    pub l: Option<f64>,
    #[serde(default)]
    pub i: Option<i64>,
}

/// What the screen sends.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct World {
    pub t: f64,
    pub ph: String,
    #[serde(default)]
    pub win: Option<u8>,
    #[serde(default)]
    pub d: Vec<[f64; 3]>,
    #[serde(default)]
    pub x: Vec<f64>,
    #[serde(default)]
    pub w: Vec<u32>,
    #[serde(default)]
    pub s: BTreeMap<String, Vec<f64>>,
}

/// A number from the line, or none if it isn't one or is past its bounds.
pub fn num(v: Option<f64>, lo: f64, hi: f64) -> Option<f64> {
    v.filter(|x| x.is_finite() && *x >= lo && *x <= hi)
}

/// A phone's part, as the screen keeps it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub boat: usize,
    pub bench: usize,
    /// its last ping (its clock) and when the screen heard it
    pub ping: Option<(f64, f64)>,
    pub stroke: i64,
    pub quality: f32,
    /// its dye and sign (`marks::Mark`), the lowest free when it came
    pub mark: u8,
}

/// The screen's side: who paddles where.
#[derive(Default)]
pub struct Screen {
    pub parts: BTreeMap<u8, Part>,
    pub sent: f64,
}

impl Screen {
    /// A phone that came gets a bench at once: in the boat with fewer of the room's paddlers (the red if
    /// even), the front bench free (the pacers' first).
    pub fn seat(&mut self, race: &mut Race, seat: u8) {
        if self.parts.contains_key(&seat) || self.parts.len() >= 2 * BENCHES {
            return;
        }
        let count = |b: usize| self.parts.values().filter(|p| p.boat == b).count();
        let boat = usize::from(count(1) < count(0));
        let Some(bench) = (0..BENCHES).find(|k| race.boats[boat].benches[*k].human.is_none())
        else {
            return;
        };
        let b = &mut race.boats[boat].benches[bench];
        b.human = Some(seat);
        b.heard = f64::NEG_INFINITY;
        b.heat = crate::race::NEUTRAL;
        b.awake = false;
        let mark = (0..crate::marks::MARKS as u8)
            .find(|m| !self.parts.values().any(|p| p.mark == *m))
            .unwrap_or(0);
        self.parts.insert(
            seat,
            Part {
                boat,
                bench,
                ping: None,
                stroke: -1,
                quality: 0.0,
                mark,
            },
        );
    }

    /// A phone that went: its bench goes back to the village's paddler.
    pub fn unseat(&mut self, race: &mut Race, seat: u8) {
        if let Some(p) = self.parts.remove(&seat) {
            if let Some(b) = race
                .boats
                .get_mut(p.boat)
                .and_then(|b| b.benches.get_mut(p.bench))
            {
                b.human = None;
                b.heat = 0.0;
            }
        }
    }

    /// Keeps the parts to the phones here now (a seat left without news, a new one not yet seated).
    pub fn keep_to(&mut self, race: &mut Race, here: &[u8]) {
        let gone: Vec<u8> = self
            .parts
            .keys()
            .copied()
            .filter(|s| !here.contains(s))
            .collect();
        for s in gone {
            self.unseat(race, s);
        }
        for s in here {
            self.seat(race, *s);
        }
    }

    /// One phone's message: a ping or a stroke.
    pub fn heard(&mut self, race: &mut Race, from: u8, text: &str, now: f64) {
        let Some(part) = self.parts.get_mut(&from) else {
            return;
        };
        let Ok(m) = serde_json::from_str::<FromPad>(text) else {
            return;
        };
        match m.k.as_str() {
            "p" => {
                if let Some(c) = num(m.c, -1e9, 1e9) {
                    part.ping = Some((c, now));
                }
            }
            "s" => {
                let (Some(o), Some(l), Some(i)) = (num(m.o, -2.0, 2.0), num(m.l, 0.0, 1.0), m.i)
                else {
                    return;
                };
                // a stroke heard twice, or an old one arriving late, is dropped
                if i <= part.stroke || i > part.stroke.saturating_add(10_000) {
                    return;
                }
                let n = m.n.unwrap_or(-1);
                let drum = &race.boats[part.boat].drum;
                if (n - drum.n as i64).abs() > 3 {
                    return;
                }
                part.stroke = i;
                part.quality = race.pull(part.boat, part.bench, n, o, l, now);
            }
            _ => {}
        }
    }

    /// The world as the phones need it now.
    pub fn world(&self, race: &Race, now: f64) -> String {
        let (ph, win) = match race.phase {
            Phase::Line { .. } => ("l", None),
            Phase::Race { .. } => ("r", None),
            Phase::Done { winner, .. } => ("d", Some(winner as u8)),
        };
        let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let mut w = World {
            t: r3(now),
            ph: ph.into(),
            win,
            d: race
                .boats
                .iter()
                .map(|b| [r3(b.drum.next), b.drum.n as f64, r3(b.drum.interval)])
                .collect(),
            x: race
                .boats
                .iter()
                .map(|b| (b.x * 10.0).round() / 10.0)
                .collect(),
            w: race.boats.iter().map(|b| b.wins.min(999)).collect(),
            s: BTreeMap::new(),
        };
        for (seat, p) in &self.parts {
            let (c, at) = p.ping.unwrap_or((-1.0, -1.0));
            w.s.insert(
                seat.to_string(),
                vec![
                    p.boat as f64,
                    p.bench as f64,
                    p.mark as f64,
                    r3(c),
                    r3(at),
                    (p.quality as f64 * 100.0).round() / 100.0,
                    p.stroke as f64,
                ],
            );
        }
        let text = serde_json::to_string(&w).unwrap_or_default();
        if text.len() <= 1000 {
            return text;
        }
        // (fifteen phones' pings don't all fit: the parts alone, then)
        for v in w.s.values_mut() {
            v.truncate(3);
        }
        serde_json::to_string(&w).unwrap_or_default()
    }
}
