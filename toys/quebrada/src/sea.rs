//! The swell and the cove. Swell comes in from the open Pacific in sets: a few big waves together, then a
//! lull of small ones. Each wave that reaches the mouth surges up the narrow gulch under the cliff and fills
//! it for a moment, then drains back out. The gulch at La Quebrada is about 4.8 to 5.8 m deep as the waves
//! come and go (Wikipedia, "La Quebrada Cliff Divers"); a diver who meets a surge lands in the deep water,
//! one who misses it lands in the shallow trough. What a wave looks like on its way in, far out, is drawn
//! from where it is now (`crests`); what it does in the gulch is the level at the landing (`level`).
//!
//! Invented, for a game you can play in a minute: the periods (real Pacific swell at Acapulco runs longer,
//! twelve seconds and more), the set sizes and the surge's shape.

use std::collections::VecDeque;

/// The rules, as the sheet's switches.
pub const RULES: [&str; 3] = [
    "Swell fills the cove",
    "Sets of big waves",
    "A dive takes time",
];
pub const FILLS: usize = 0;
pub const SETS: usize = 1;
pub const TAKES_TIME: usize = 2;

/// The gulch's floor under the landing, below the mean level (m): the water there is this deep plus the
/// level.
pub const FLOOR: f64 = 2.4;
/// The level when no wave is in (m): the trough.
pub const TROUGH: f64 = -0.6;
/// How fast a crest comes in from far out (m/s), and the distance at which it reaches the mouth.
pub const SPEED: f64 = 9.0;
/// Depths (m) for a white-water entry and for a clean one; less is the shallow trough.
pub const WHITE: f64 = 5.15;
pub const CLEAN: f64 = 3.6;

/// The most waves kept, ahead and just past.
const KEEP: usize = 24;
/// How far ahead the swell is known (s): enough for a crest to cross the far sea.
const AHEAD: f64 = 14.0;

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// when its surge peaks at the landing (s)
    pub at: f64,
    /// how high its surge lifts the gulch (m)
    pub lift: f64,
}

/// A small deterministic random stream.
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

pub struct Sea {
    pub waves: VecDeque<Wave>,
    rng: Rng,
    /// when the next wave not yet made arrives, and how many are left in the set it belongs to
    next: f64,
    left_in_set: u32,
    set_size: u32,
    /// small waves still to come before the next set may
    lull: u32,
    pub on: [bool; 3],
}

/// How much of a wave's lift is in the gulch at `u` seconds from its peak: a quick rise as it pours in,
/// a short hold, then the drain and a little backwash below the trough.
fn surge(u: f64) -> f64 {
    if u < -1.0 {
        0.0
    } else if u < 0.0 {
        let k = u + 1.0;
        k * k * (3.0 - 2.0 * k)
    } else if u < 0.35 {
        1.0
    } else {
        let k = u - 0.35;
        (-k / 0.9).exp() * (1.0 + k / 0.9) - 0.12 * (k / 1.6) * (-k / 1.6).exp()
    }
}

impl Sea {
    pub fn new(seed: u64) -> Sea {
        let mut s = Sea {
            waves: VecDeque::with_capacity(KEEP + 2),
            rng: Rng::new(seed),
            next: 3.0,
            // it opens in the middle of a set coming in, so the first dive left alone can be a good one
            left_in_set: 3,
            set_size: 4,
            lull: 0,
            on: [true; 3],
        };
        s.run(0.0);
        s
    }

    /// The clock jumped by `gap` (s): the waves already planned, and the next, come that much later, so
    /// the sea takes up where it was.
    pub fn rebase(&mut self, gap: f64) {
        for w in &mut self.waves {
            w.at += gap;
        }
        self.next += gap;
    }

    /// Makes the waves to come, up to `AHEAD` seconds past `t`, and lets go of those long gone.
    pub fn run(&mut self, t: f64) {
        while self.waves.front().is_some_and(|w| w.at < t - 6.0) {
            self.waves.pop_front();
        }
        while self.next < t + AHEAD && self.waves.len() < KEEP {
            let w = self.make();
            self.waves.push_back(w);
        }
    }

    fn make(&mut self) -> Wave {
        let at = self.next;
        let r = &mut self.rng;
        if !self.on[SETS] {
            // all alike, evenly spaced: the swell's energy spread over every wave
            self.next += 6.0;
            return Wave { at, lift: 2.5 };
        }
        let lift = if self.left_in_set > 0 {
            // a set: the middle waves the biggest
            let k = self.set_size - self.left_in_set;
            let mid = (self.set_size as f64 - 1.0) * 0.5;
            let near = 1.0 - ((k as f64 - mid).abs() / (mid + 1.0));
            self.left_in_set -= 1;
            self.next += r.range(4.0, 5.0);
            if self.left_in_set == 0 {
                self.lull = 1 + (r.unit() * 1.6) as u32;
            }
            r.range(2.6, 3.1) + 1.2 * near
        } else {
            // the small waves between sets come quicker, so a lull is a breath, not a wait
            self.next += r.range(3.8, 4.8);
            self.lull = self.lull.saturating_sub(1);
            r.range(0.4, 1.7)
        };
        if self.left_in_set == 0 && self.lull == 0 && r.unit() < 0.85 {
            // a set comes after this wave
            self.set_size = 3 + (r.unit() * 2.2) as u32;
            self.left_in_set = self.set_size;
        }
        Wave { at, lift }
    }

    /// The gulch's level at the landing at `t` (m above the mean).
    pub fn level(&self, t: f64) -> f64 {
        if !self.on[FILLS] {
            return CLEAN - FLOOR;
        }
        let mut h = TROUGH;
        for w in &self.waves {
            h += w.lift * surge(t - w.at);
        }
        h.clamp(TROUGH - 0.4, 4.4)
    }

    /// How deep the water is at the landing at `t` (m).
    pub fn depth(&self, t: f64) -> f64 {
        FLOOR + self.level(t)
    }

    /// Each wave still out at sea at `t`: how far from the mouth (m) and how big.
    pub fn crests(&self, t: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
        let flat = !self.on[FILLS];
        self.waves.iter().filter_map(move |w| {
            let d = (w.at - 0.5 - t) * SPEED;
            (d > -2.0 && !flat).then_some((d, w.lift))
        })
    }

    /// How hard water is surging in at the cliff's foot at `t` (0..1), for foam, spray and the sound.
    pub fn churn(&self, t: f64) -> f64 {
        if !self.on[FILLS] {
            return 0.0;
        }
        let mut c: f64 = 0.0;
        for w in &self.waves {
            let u = t - w.at;
            if (-0.9..1.6).contains(&u) {
                let k = if u < 0.3 {
                    (u + 0.9) / 1.2
                } else {
                    1.0 - (u - 0.3) / 1.3
                };
                c = c.max(k * (w.lift / 4.0).min(1.0));
            }
        }
        c.clamp(0.0, 1.0)
    }

    /// The time of the best entry for a dive pushed off at `from` lasting `fall`, looking ahead: the
    /// first moment deep enough for white water among the next waves, or else the deepest (for the toy
    /// playing itself).
    pub fn best_after(&self, from: f64, fall: f64) -> Option<(f64, f64)> {
        let mut best: Option<(f64, f64)> = None;
        for w in &self.waves {
            let land = w.at + 0.15;
            if land - fall < from + 0.3 || land - fall > from + 7.5 {
                continue;
            }
            let d = self.depth(land);
            if d >= WHITE - 0.4 {
                // the first wave deep enough, or near it: no need to wait for a bigger one
                return Some((land - fall, d));
            }
            if best.is_none_or(|b| d > b.1 + 0.3) {
                best = Some((land - fall, d));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_make_white_water_and_the_trough_is_shallow() {
        let mut s = Sea::new(1);
        let mut deepest: f64 = 0.0;
        let mut shallowest: f64 = 9.0;
        let mut t = 0.0;
        while t < 120.0 {
            s.run(t);
            let d = s.depth(t);
            deepest = deepest.max(d);
            shallowest = shallowest.min(d);
            t += 0.05;
        }
        assert!(deepest > WHITE, "deepest {deepest}");
        assert!(shallowest < CLEAN - 1.0, "shallowest {shallowest}");
        assert!(s.waves.len() <= KEEP);
    }

    #[test]
    fn evenly_the_waves_never_make_white_water() {
        let mut s = Sea::new(2);
        s.on[SETS] = false;
        s.waves.clear();
        s.next = 1.0;
        let mut t = 0.0;
        while t < 60.0 {
            s.run(t);
            assert!(s.depth(t) < WHITE);
            t += 0.05;
        }
    }
}
