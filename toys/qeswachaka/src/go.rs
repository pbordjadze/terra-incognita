//! A go: one carrier, one crossing. Each go is a month on from the last, so the grass the bridge was made of
//! in June weakens go by go until, a year on, the bridge is made new (shown only as a new bridge: the
//! renewal itself is the communities' and isn't shown). Each crossing made makes the next a little harder:
//! a heavier load, stronger gusts, the gustier afternoons.
//!
//! The wind comes up the gorge in gusts. A gust is seen before it arrives: it travels along the gorge at a
//! walking pace of the air's front, bending the grass on the slopes upstream of the bridge first.

use crate::set::Rng;

/// How fast a gust's front travels along the gorge's line (m/s; drawn slower than a real front, so the dust
/// it raises is seen coming for a few seconds before it reaches the bridge).
pub const FRONT: f64 = 3.0;

/// The strongest wind a go reaches at the bridge (m/s).
pub const GALE: f64 = 26.0;

/// How fast the wind builds through a go (per second).
pub const BUILDS: f64 = 0.009;

#[derive(Clone, Copy, Debug, Default)]
pub struct Gust {
    /// when its front reaches the bridge (s into the go)
    pub at: f64,
    pub peak: f64,
    pub rise: f64,
    pub hold: f64,
    pub fall: f64,
}

impl Gust {
    /// Its speed at time t where the front arrives `lag` seconds later than at the bridge.
    fn at_time(&self, t: f64) -> f64 {
        let s = t - self.at;
        if s < 0.0 || s > self.rise + self.hold + self.fall {
            return 0.0;
        }
        let k = if s < self.rise {
            s / self.rise
        } else if s < self.rise + self.hold {
            1.0
        } else {
            1.0 - (s - self.rise - self.hold) / self.fall
        };
        // a smooth swell, not a ramp
        self.peak * k * k * (3.0 - 2.0 * k)
    }
}

pub const MAX_GUSTS: usize = 24;

#[derive(Clone, Debug)]
pub struct Go {
    /// how many goes before this one, all told
    pub n: u32,
    /// crossings made, all told
    pub wins: u32,
    /// months since the bridge was made (0: June, new)
    pub month: u32,
    pub load_kg: f64,
    pub afternoon: bool,
    /// the wind that always blows, and its gusts
    pub base: f64,
    pub dir: f64,
    pub gusts: [Gust; MAX_GUSTS],
    pub t: f64,
    /// the go is over (won or lost), since when (s into the go)
    pub over: Option<f64>,
}

impl Go {
    pub fn new(n: u32, wins: u32) -> Go {
        let mut r = Rng::new(0x9e5 ^ (n as u64).wrapping_mul(7919) ^ ((wins as u64) << 20));
        let level = wins.min(9) as f64;
        let afternoon = level >= 2.0 && n % 2 == 1;
        let load_kg = 14.0 + 3.5 * level + 3.0 * r.unit();
        let base = 1.5 + if afternoon { 3.0 } else { 0.0 } + r.unit();
        // after the first crossing the gusts are strong enough to throw an unheld carrier: a go needs a finger
        let strong = 8.0
            + if level >= 1.0 { 5.0 } else { 0.0 }
            + 1.25 * level
            + if afternoon { 2.0 } else { 0.0 };
        let gap = (14.0 - level).max(6.0) - if afternoon { 2.0 } else { 0.0 };
        let mut gusts = [Gust::default(); MAX_GUSTS];
        // the first gust lets a newcomer see one coming before it matters
        let mut at = 9.0 + 3.0 * r.unit();
        for g in gusts.iter_mut() {
            *g = Gust {
                at,
                peak: strong * (0.75 + 0.4 * r.unit()),
                rise: 1.2 + 1.2 * r.unit(),
                hold: 0.8 + 2.0 * r.unit(),
                fall: 1.8 + 1.5 * r.unit(),
            };
            at += gap * (0.6 + 0.8 * r.unit()) + g.rise + g.hold;
        }
        Go {
            n,
            wins,
            month: n % 12,
            load_kg,
            afternoon,
            base,
            dir: if r.unit() < 0.5 { -1.0 } else { 1.0 },
            gusts,
            t: 0.0,
            over: None,
        }
    }

    /// The wind at the bridge at time t, plus `lead` seconds (the gust's front arrives upstream earlier),
    /// signed along the gorge.
    pub fn wind(&self, t: f64, lead: f64) -> f64 {
        let t = t + lead;
        // once a go is over the gorge goes quiet, so the bridge can swing to rest
        let calm = match self.over {
            Some(o) => (1.0 - (t - o) / 3.0).clamp(0.0, 1.0),
            None => 1.0,
        };
        let flutter = 0.6 * (t * 0.7).sin() + 0.4 * (t * 1.9 + 1.0).sin();
        let g: f64 = self.gusts.iter().map(|g| g.at_time(t)).fold(0.0, f64::max);
        // no more than a full gale funnelled up the gorge (drawn)
        self.dir * ((self.base + flutter + g) * self.building(t)).min(GALE) * calm
    }

    /// The wind up the gorge builds as the sun warms the slopes (an up-valley wind strengthens toward the
    /// afternoon), so waiting out every gust only meets stronger ones: about half as strong again a minute
    /// in, and no more than nearly twice (the day's hours drawn into a go's minutes).
    pub fn building(&self, t: f64) -> f64 {
        (1.0 + BUILDS * t.max(0.0)).min(1.8)
    }

    /// The next gust coming, 0 none to 1 a strong one about to arrive (it is heard and seen up the gorge
    /// for the five seconds before its front reaches the bridge).
    pub fn coming(&self, t: f64) -> f64 {
        if self.over.is_some() {
            return 0.0;
        }
        self.gusts
            .iter()
            .filter(|g| g.at > t && g.at - t < 5.0)
            .map(|g| (g.peak * self.building(g.at) / 14.0).min(1.0) * (1.0 - (g.at - t) / 5.0))
            .fold(0.0, f64::max)
    }

    /// The month's name, for the look: 0 June.
    pub fn dry(&self) -> f32 {
        // the dry season, May to October, gold; the rains, December to March, green
        let m = (self.month + 5) % 12; // 0 January
        match m {
            0..=2 => 0.15,
            3 => 0.45,
            4..=9 => 1.0,
            10 => 0.7,
            _ => 0.35,
        }
    }

    /// What's left of fresh grass's strength after the months (drawn: about half by the year's end;
    /// grass rope exposed to the weather lasts a couple of years at most, Slate).
    pub fn sound(&self) -> f64 {
        1.0 - 0.045 * self.month as f64
    }

    /// Whether this go's bridge is new (the first go of a year).
    pub fn renewed(&self) -> bool {
        self.month == 0
    }
}
