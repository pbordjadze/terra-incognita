//! What the phones say to each other (`ctx.together`), and the one clock they keep between them.
//!
//! - `t`: a phrase sung: the song's number and when in it (song time). Each phone judges it as its own
//!   (the same rule on every phone, so they agree) and plays it a cycle later, in the same place in the
//!   next cycle: what a friend sang, heard as they sang it, after the line's delay is hidden in the cycle.
//! - `w`: the keeper's song, a few times a second: its number, level, start on the keeper's clock, the
//!   keeper's clock now, where it ended (or -1) and the best song yet.
//! - `p` / `q`: a phone asks the keeper's clock and the keeper answers, so each knows the keeper's time.
//!
//! Everything received is checked: numbers finite and in range, a seat in the room; junk is dropped.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "m")]
pub enum Msg {
    #[serde(rename = "t")]
    Tap { n: u32, a: f64 },
    #[serde(rename = "w")]
    World {
        n: u32,
        lv: u32,
        t0: f64,
        kt: f64,
        end: i32,
        best: u32,
    },
    #[serde(rename = "p")]
    Ping { c: f64 },
    #[serde(rename = "q")]
    Pong { c: f64, k: f64, to: u8 },
}

/// The largest song number, level and time anyone believes.
const MOST_N: u32 = 1_000_000;
const MOST_LEVEL: u32 = 12;
const MOST_T: f64 = 1.0e7;

impl Msg {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A message from its text, if it is whole and in range.
    pub fn read(text: &str) -> Option<Msg> {
        if text.len() > 256 {
            return None;
        }
        let m: Msg = serde_json::from_str(text).ok()?;
        let ok = match m {
            Msg::Tap { n, a } => n < MOST_N && a.is_finite() && (-60.0..600.0).contains(&a),
            Msg::World {
                n,
                lv,
                t0,
                kt,
                end,
                best,
            } => {
                n < MOST_N
                    && lv <= MOST_LEVEL
                    && t0.is_finite()
                    && kt.is_finite()
                    && t0.abs() < MOST_T
                    && kt.abs() < MOST_T
                    && (t0 - kt).abs() < 600.0
                    && (-1..=crate::song::MOST_SLOTS as i32).contains(&end)
                    && best <= crate::song::MOST_CYCLES
            }
            Msg::Ping { c } => c.is_finite() && c.abs() < MOST_T,
            Msg::Pong { c, k, .. } => {
                c.is_finite() && k.is_finite() && c.abs() < MOST_T && k.abs() < MOST_T
            }
        };
        ok.then_some(m)
    }
}

/// The keeper's clock as this phone knows it: shared = local + `off`.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub off: f64,
    /// The shortest round trip of the answers kept (s): the answer it came with is the truest.
    rtt: f64,
    /// Whether any answer has come from this keeper.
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
    /// Time passing: the best round trip kept grows a little stale, so a better path is taken up.
    pub fn age(&mut self, dt: f64) {
        if self.rtt.is_finite() {
            self.rtt += dt.clamp(0.0, 1.0) * 0.02;
        }
    }

    /// The keeper's answer to our ask sent at `c` (local), its clock then `k`, heard at `now` (local).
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
            // a slower answer still moves it a little, so drift is followed
            self.off += (est - self.off) * 0.05;
        }
    }

    /// The keeper's word of its clock `kt`, heard at `now` (local), before any answer: the delay unknown.
    pub fn told(&mut self, kt: f64, now: f64) {
        if !self.heard {
            self.off = kt - now;
        }
    }

    /// A new keeper (or this phone becoming it): forget what was known of the last one.
    pub fn reset(&mut self) {
        *self = Clock::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_round_trip_and_junk_is_dropped() {
        let m = Msg::Tap { n: 4, a: 1.25 };
        assert_eq!(Msg::read(&m.text()), Some(m));
        for junk in [
            "",
            "{}",
            "{\"m\":\"t\",\"n\":4,\"a\":1e400}",
            "{\"m\":\"t\",\"n\":4,\"a\":-1000}",
            "{\"m\":\"w\",\"n\":1,\"lv\":99,\"t0\":0,\"kt\":0,\"end\":-1,\"best\":0}",
            "{\"m\":\"w\",\"n\":1,\"lv\":1,\"t0\":0,\"kt\":0,\"end\":5000,\"best\":0}",
            "[1,2,3]",
        ] {
            assert_eq!(Msg::read(junk), None, "{junk}");
        }
    }

    #[test]
    fn the_clock_takes_the_quickest_answer() {
        let mut c = Clock::default();
        // the keeper is 10 s ahead; the line takes 0.1 s each way
        c.answer(1.0, 11.1, 1.2);
        assert!((c.off - 10.0).abs() < 1e-9);
        c.answer(2.0, 12.3, 2.6);
        assert!((c.off - 10.0).abs() < 0.02);
    }
}
