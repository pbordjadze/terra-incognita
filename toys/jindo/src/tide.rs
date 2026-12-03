//! The tide and the ridge it uncovers. The sea between Hoedong on Jindo and the island of Modo rises and falls
//! twice a day (a semidiurnal tide, 12.42 hours from high water to high water); the ridge of sand and shells
//! between them lies a little below the ordinary low water, so it comes out only when the Sun and the Moon pull
//! in line and the low water is lowest: the spring tides, a few days a month, best in spring. Then the road is
//! dry end to end for about an hour, its low middle last to dry and first to drown.
//!
//! What is measured: the road's length (2.8 km) and width (about 40 m, Jindo County), the hour it stays open
//! (Jindo County; Korea Tourism Organization). What is drawn: the heights in metres (the crest's saddle set so
//! the spring tide's range drawn here uncovers it for about an hour), the S of its course, and the clock, which
//! runs fast through high water and slows near the low (a toy's day, not the sea's).

use std::f64::consts::TAU;

/// The road's length, Hoedong to Modo (m).
pub const LENGTH: f64 = 2800.0;
/// The tide's period, high water to high water (hours).
pub const PERIOD: f64 = 12.42;
/// The tide's half range at springs and at neaps (m about the mean): drawn, a neap a third of the spring's.
pub const SPRING: f64 = 1.6;
pub const NEAP: f64 = 0.5;
/// The crest's lowest point (m), and where along the road it lies (a share of the length).
pub const SADDLE: f64 = -1.52;
pub const SADDLE_AT: f64 = 0.4;
/// How far the crest rises from the saddle to each end (m).
pub const RISE: f64 = 2.6;
/// The road's half width on top (m).
pub const HALF_WIDTH: f64 = 20.0;

/// The rules, as the sheet's switches name them.
pub const RULES: [&str; 2] = ["Sun and Moon in line", "Turn back with the tide"];

/// The road's centreline across the view (m) at `y` metres out from Hoedong: an S.
pub fn centre(y: f64) -> f64 {
    let u = y / LENGTH;
    0.09 * y + 95.0 * (TAU * u).sin()
}

/// The crest's height (m) at `y` metres out along the road.
pub fn crest(y: f64) -> f64 {
    let u = (y / LENGTH).clamp(-0.03, 1.03);
    let span = if u < SADDLE_AT {
        SADDLE_AT
    } else {
        1.0 - SADDLE_AT
    };
    let k = (u - SADDLE_AT) / span;
    // flat through the middle, steep at the ends: a neap drowns most of it, not only its low middle
    SADDLE + RISE * k.powi(4)
}

/// The tide: its clock (hours since a high water), how far it reaches, and the reader's hand on it.
pub struct Tide {
    /// hours since high water, 0..PERIOD
    pub tau: f64,
    /// the half range now (m): eases between spring and neap when the switch turns
    pub amp: f64,
    /// the rules (`RULES`): spring tides; walkers turning back
    pub on: [bool; 2],
    /// the level a moment ago and its rate (m a toy second), for the sound and the walkers
    pub rate: f64,
    /// a finger is on the tide: the clock waits for it
    pub held: bool,
}

impl Default for Tide {
    fn default() -> Tide {
        Tide {
            // two hours before the low: the sea over all but the shore's end of the road; within a
            // few seconds it draws off, the road comes out end to end, and then the sea comes back over it
            tau: PERIOD * 0.5 - 2.2,
            amp: SPRING,
            on: [true; 2],
            rate: 0.0,
            held: false,
        }
    }
}

impl Tide {
    /// The sea's level (m about the mean).
    pub fn level(&self) -> f64 {
        self.amp * (TAU * self.tau / PERIOD).cos()
    }

    /// Whether the sea is coming back in.
    pub fn rising(&self) -> bool {
        self.tau > PERIOD * 0.5
    }

    /// Hours of tide a toy second: slow near low water, when the road is open, quick through the rest, so
    /// the sea is seen to draw back and return within half a minute.
    pub fn pace(&self) -> f64 {
        let c = (TAU * self.tau / PERIOD).cos();
        let up = ((1.0 + c) * 0.5).powf(0.7);
        0.08 + 0.54 * up
    }

    /// Runs the clock `dt` toy seconds.
    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.25);
        let before = self.level();
        let want = if self.on[0] { SPRING } else { NEAP };
        self.amp += (want - self.amp) * (1.0 - (-dt / 1.2).exp());
        if !self.held {
            self.tau = (self.tau + self.pace() * dt).rem_euclid(PERIOD);
        }
        if dt > 0.0 {
            let r = (self.level() - before) / dt;
            self.rate += (r - self.rate) * (1.0 - (-dt / 0.3).exp());
        }
    }

    /// A finger moves the level by `dh` metres: down draws the sea out (the ebb's side of the clock), up
    /// brings it in (the flood's), stopping at the low and the high water.
    pub fn pull(&mut self, dh: f64) {
        if !dh.is_finite() || dh == 0.0 {
            return;
        }
        let a = self.amp.max(0.1);
        let to = (self.level() + dh).clamp(-a, a);
        let phase = (to / a).clamp(-1.0, 1.0).acos();
        self.tau = if dh < 0.0 {
            phase / TAU * PERIOD
        } else {
            (TAU - phase) / TAU * PERIOD
        };
        self.tau = self.tau.clamp(0.0, PERIOD - 1e-6);
    }

    /// The tide for the save: the clock.
    pub fn restore(&mut self, tau: f64) {
        if tau.is_finite() {
            self.tau = tau.rem_euclid(PERIOD);
        }
    }

    /// How much of the road is out of the water (0..1), and whether all of it is.
    pub fn open(&self) -> (f64, bool) {
        let h = self.level();
        let n = 56;
        let dry = (0..=n)
            .filter(|i| crest(LENGTH * *i as f64 / n as f64) > h)
            .count();
        (dry as f64 / (n + 1) as f64, dry == n + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_opens_about_an_hour_at_springs_and_never_at_neaps() {
        let mut t = Tide::default();
        let mut open = 0.0;
        let steps = 12_420;
        for i in 0..steps {
            t.tau = PERIOD * i as f64 / steps as f64;
            if t.level() < SADDLE {
                open += PERIOD / steps as f64;
            }
        }
        assert!((0.8..1.3).contains(&open), "open {open} h");
        t.amp = NEAP;
        t.tau = PERIOD * 0.5;
        assert!(t.level() > SADDLE + 0.5);
        // and a neap's low water covers the road from a few hundred metres out
        assert!(crest(250.0) < t.level() && crest(LENGTH - 500.0) < t.level());
    }

    #[test]
    fn it_opens_with_the_middle_still_wet_and_the_ends_dry() {
        let t = Tide::default();
        assert!(t.level() > SADDLE);
        assert!(crest(0.0) > t.level() && crest(LENGTH) > t.level());
    }

    #[test]
    fn a_pull_down_lowers_the_sea_and_a_pull_up_raises_it() {
        let mut t = Tide {
            tau: 2.0,
            ..Tide::default()
        };
        let h = t.level();
        t.pull(-0.3);
        assert!(t.level() < h - 0.25 && !t.rising());
        let h = t.level();
        t.pull(0.5);
        assert!(t.level() > h + 0.45 && t.rising());
        t.pull(f64::NAN);
        assert!(t.level().is_finite());
    }
}
