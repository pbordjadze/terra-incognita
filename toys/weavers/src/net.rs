//! What the phones say to each other (`ctx.together`), and the one clock they keep.
//!
//! - `t`: a tap, as it happens: what the weaver was sent to do (0 a straw, 1 a peck, 2 a visit) and where,
//!   so the friend's weaver flies the same errand on every phone.
//! - `s`: a straw pushed in: the cell and its owner. Everyone adds it by the same rule (`Nest::add`).
//! - `p`: a peck that landed on the snake (the keeper counts it).
//! - `w`: the keeper's world, a few times a second: the round, when it began on the keeper's clock, the
//!   keeper's clock now, the chambers taken, the snake, the chambers raided.
//! - `g`: the keeper's nest, a chunk of cells at a time, round and round, which the others adopt.
//! - `a` / `b`: a phone asks the keeper's clock and the keeper answers.
//!
//! Everything received is checked: numbers finite and in range, cells and owners real; junk is dropped.

use crate::nest::{CELLS, CHAMBERS, OWNERS, SLOTS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "m")]
pub enum Msg {
    #[serde(rename = "t")]
    Tap { j: u8, x: f64, y: f64 },
    #[serde(rename = "s")]
    Straw { c: u16, o: u8 },
    #[serde(rename = "p")]
    Peck,
    #[serde(rename = "w")]
    World {
        r: u32,
        t0: f64,
        kt: f64,
        open: u8,
        sn: u8,
        ss: f64,
        sh: u8,
        sc: u8,
        rd: u16,
    },
    #[serde(rename = "g")]
    Grid { i: u16, c: String },
    #[serde(rename = "a")]
    Ask { c: f64 },
    #[serde(rename = "b")]
    Answer { c: f64, k: f64, to: u8 },
}

const MOST_ROUND: u32 = 1_000_000;
const MOST_T: f64 = 1.0e7;

fn fine(x: f64, lim: f64) -> bool {
    x.is_finite() && x.abs() <= lim
}

impl Msg {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A message from its text, if it is whole and in range.
    pub fn read(text: &str) -> Option<Msg> {
        if text.len() > 900 {
            return None;
        }
        let m: Msg = serde_json::from_str(text).ok()?;
        let ok = match &m {
            Msg::Tap { j, x, y } => *j <= 2 && fine(*x, 2.0) && fine(*y, 3.0),
            Msg::Straw { c, o } => (*c as usize) < CELLS && *o < OWNERS,
            Msg::Peck => true,
            Msg::World { .. } => m.world_fine(),
            Msg::Grid { i, c } => {
                (*i as usize) < CELLS && c.len() % (SLOTS + 1) == 0 && c.len() <= 40 * (SLOTS + 1)
            }
            Msg::Ask { c } => fine(*c, MOST_T),
            Msg::Answer { c, k, .. } => fine(*c, MOST_T) && fine(*k, MOST_T),
        };
        ok.then_some(m)
    }
}

impl Msg {
    fn world_fine(&self) -> bool {
        let Msg::World {
            r,
            t0,
            kt,
            open,
            sn,
            ss,
            sh,
            sc,
            ..
        } = self
        else {
            return false;
        };
        *r < MOST_ROUND
            && fine(*t0, MOST_T)
            && fine(*kt, MOST_T)
            && (kt - t0).abs() < 1.0e5
            && (*open as usize) <= CHAMBERS
            && *sn <= 4
            && (0.0..=1.0).contains(ss)
            && *sh <= 20
            && (*sc as usize) < CHAMBERS
    }
}

/// The keeper's clock as this phone knows it: shared = local + `off`.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub off: f64,
    rtt: f64,
    pub heard: bool,
}

impl Default for Clock {
    fn default() -> Clock {
        Clock {
            off: 0.0,
            rtt: f64::INFINITY,
            heard: false,
        }
    }
}

impl Clock {
    pub fn age(&mut self, dt: f64) {
        if self.rtt.is_finite() {
            self.rtt += dt.clamp(0.0, 1.0) * 0.02;
        }
    }

    /// The keeper's answer to an ask sent at `c` (local), its clock then `k`, heard at `now` (local).
    pub fn answer(&mut self, c: f64, k: f64, now: f64) {
        let rtt = now - c;
        if !(0.0..3.0).contains(&rtt) {
            return;
        }
        let est = k + rtt * 0.5 - now;
        if !self.heard || rtt <= self.rtt {
            self.off = est;
            self.rtt = rtt;
            self.heard = true;
        } else {
            self.off += (est - self.off) * 0.05;
        }
    }

    /// The keeper's word of its clock, before any answer: the delay unknown, a usual one guessed.
    pub fn told(&mut self, kt: f64, now: f64) {
        if !self.heard {
            self.off = kt + 0.1 - now;
        }
    }

    pub fn forget(&mut self) {
        self.rtt = f64::INFINITY;
        self.heard = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_round_trip_and_junk_is_dropped() {
        for m in [
            Msg::Tap {
                j: 0,
                x: 0.1,
                y: 0.9,
            },
            Msg::Straw { c: 40, o: 2 },
            Msg::Peck,
            Msg::Grid {
                i: 7,
                c: "3120000".into(),
            },
        ] {
            assert_eq!(Msg::read(&m.text()), Some(m));
        }
        for junk in [
            "",
            "{}",
            "[1]",
            "{\"m\":\"t\",\"j\":0,\"x\":1e400,\"y\":0}",
            "{\"m\":\"t\",\"j\":9,\"x\":0,\"y\":0}",
            "{\"m\":\"s\",\"c\":9999,\"o\":1}",
            "{\"m\":\"s\",\"c\":3,\"o\":9}",
            "{\"m\":\"g\",\"i\":3,\"c\":\"12\"}",
            "{\"m\":\"w\",\"r\":1,\"t0\":0,\"kt\":5,\"open\":6,\"sn\":7,\"ss\":0,\"sh\":0,\"sc\":0,\"rd\":0}",
        ] {
            assert_eq!(Msg::read(junk), None, "{junk}");
        }
    }

    #[test]
    fn the_clock_takes_the_quickest_answer() {
        let mut c = Clock::default();
        c.answer(1.0, 11.1, 1.2);
        assert!((c.off - 10.0).abs() < 1e-9);
        c.answer(2.0, 12.3, 2.6);
        assert!((c.off - 10.0).abs() < 0.02);
    }
}
