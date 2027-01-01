//! Battir's water, as the village shares it (SOURCES.md): the springs run day and night into a stone
//! retaining pool, the "Roman pool"; by day the pool is let down the channels to one family's terraces,
//! and the eight families take the days in turn, so "a week lasts eight days". The pool stores the
//! night's flow so that it goes down with force enough to reach the lowest terrace: a spring's trickle on
//! its own soaks into the first channels and is gone. The dry-stone walls hold each terrace's soil level
//! so the water stands and sinks in rather than running down the slope.
//!
//! Units: the pool holds 1; a day is `DAY` seconds; a plot's soil holds 1 of water. Everything here is
//! the toy's own simplification of a real system whose numbers the sources don't give (SOURCES.md).

/// The irrigated terraces with a plot each side of the channel, and the plots (one a family).
pub const TERRACES: usize = 4;
pub const PLOTS: usize = 2 * TERRACES;
/// A day, seconds; when in it the pool is let down (fractions of the day, from sunrise).
pub const DAY: f32 = 15.0;
pub const RELEASE: (f32, f32) = (0.05, 0.47);
/// The springs' flow (pools a second): a day's flow fills the pool once.
pub const SPRING: f32 = 1.0 / DAY;
/// How fast the open pool empties (pools a second, at full).
const DRAIN: f32 = 0.2;
/// What a channel loses into its bed on a run (the spine's down a terrace, or a branch): a thin flow
/// creeps along wetting the stones and most of it soaks in, a full one runs on with little lost.
fn seep(q: f32, scale: f32) -> f32 {
    scale * (0.003 + 0.02 * 0.1 / (q + 0.1))
}
/// A plot's soil: what a pool's worth of water gives it, what it loses a second in the sun and at night.
const GAIN: f32 = 1.6;
const DRY_DAY: f32 = 0.011;
const DRY_NIGHT: f32 = 0.002;
/// Without the walls, the share of the water that stays on a plot (the rest runs down the slope).
const UNWALLED: f32 = 0.2;

/// The day's family's plot, in turn: each family's day falls between two others', never two plots side
/// by side on following days.
pub const TURN: [usize; PLOTS] = [0, 5, 2, 7, 4, 1, 6, 3];

pub const RULES: [&str; 3] = [
    "Store the night's water",
    "One family a day",
    "Walls hold the soil",
];
pub const POOL: usize = 0;
pub const TURNS: usize = 1;
pub const WALLS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The pool's outlet opened (true) or shut, by the day or by a finger.
    Outlet(bool),
    /// Sunrise: the family whose day it is (0..8).
    Dawn(usize),
    Dusk,
    /// A sluice stone moved to send the water to this plot.
    Divert(usize),
    /// Water reached a plot that had been dry.
    Drinks(usize),
}

#[derive(Clone)]
pub struct Valley {
    /// Seconds since the first sunrise.
    pub t: f32,
    pub pool: f32,
    pub open: bool,
    /// A finger's word on the outlet, until the day's own next change.
    forced: Option<bool>,
    /// A finger's choice of plot for the rest of the day.
    pub diverted: Option<usize>,
    /// What leaves the pool now, and what has arrived at each terrace's spine and each plot (lagged, as
    /// water takes a while down the stones).
    pub out: f32,
    pub spine: [f32; TERRACES],
    pub branch: [f32; PLOTS],
    /// What runs past the last terrace into the wadi.
    pub tail: f32,
    pub moist: [f32; PLOTS],
    /// The plants' standing (quick: wilting and lifting) and their growth (slow).
    pub turgor: [f32; PLOTS],
    pub growth: [f32; PLOTS],
    /// Water running off a plot down the slope, and the soil it has carried down (0..1).
    pub runoff: [f32; PLOTS],
    pub slump: [f32; PLOTS],
    pub on: [bool; 3],
    pub events: Vec<Event>,
    was_day: bool,
    was_window: bool,
    day: i64,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Default for Valley {
    fn default() -> Self {
        Valley::new()
    }
}

impl Valley {
    pub fn new() -> Valley {
        Valley {
            t: 0.0,
            pool: 0.6,
            open: false,
            forced: None,
            diverted: None,
            out: 0.0,
            spine: [0.0; TERRACES],
            branch: [0.0; PLOTS],
            tail: 0.0,
            moist: [0.5; PLOTS],
            turgor: [0.6; PLOTS],
            growth: [0.6; PLOTS],
            runoff: [0.0; PLOTS],
            slump: [0.0; PLOTS],
            on: [true; 3],
            events: Vec::new(),
            was_day: true,
            was_window: false,
            day: 0,
        }
    }

    /// The valley as it opens: two weeks run so every plot is as dry as the days since its turn make it,
    /// then sunrise of the next day with the pool just let down, the water already on its way.
    pub fn opening() -> Valley {
        let mut v = Valley::new();
        let steps = (16.0 * DAY / 0.05) as usize;
        for _ in 0..steps {
            v.step(0.05);
        }
        // to the next sunrise and a little past the outlet's opening
        let next = (v.t / DAY).floor() + 1.0;
        while v.t < next * DAY + RELEASE.0 * DAY + 0.9 {
            v.step(0.05);
        }
        v.events.clear();
        v
    }

    /// The day's number since the first sunrise, and how far through it (0 sunrise .. 1).
    pub fn day(&self) -> (i64, f32) {
        let d = (self.t / DAY).floor();
        (d as i64, self.t / DAY - d)
    }

    /// The family whose day it is (0..8).
    pub fn family(&self) -> usize {
        self.day().0.rem_euclid(PLOTS as i64) as usize
    }

    /// The plot the day's water goes to.
    pub fn target(&self) -> usize {
        self.diverted.unwrap_or(TURN[self.family()])
    }

    /// Daylight, 0 (night) to 1, with dawn and dusk between.
    pub fn light(&self) -> f32 {
        // from the first grey before sunrise (a little before the day's turn begins)
        let (_, f) = self.day();
        let g = (f + 0.06).fract();
        smooth(g / 0.1) * (1.0 - smooth((g - 0.72) / 0.08))
    }

    /// Whether the day's own clock has the pool let down now (without a finger's word).
    fn window(&self) -> bool {
        let (_, f) = self.day();
        f >= RELEASE.0 && f < RELEASE.1
    }

    /// A finger on the pool: opens it if shut, shuts it if open, until the day's next change.
    pub fn toggle(&mut self) {
        let to = !self.open;
        self.forced = Some(to);
    }

    /// A finger on a plot: its sluice stone moved so the water goes to it for the rest of the day.
    pub fn divert(&mut self, plot: usize) {
        if plot < PLOTS && self.diverted != Some(plot) {
            self.diverted = Some(plot);
            self.events.push(Event::Divert(plot));
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        // kept within one eight-day week (all the turns need), so the clock never runs out of float
        self.t = (self.t + dt).rem_euclid(PLOTS as f32 * DAY);
        self.clock();
        self.pool_and_outlet(dt);
        self.route(dt);
        self.soil(dt);
    }

    fn clock(&mut self) {
        let (d, _) = self.day();
        if d != self.day {
            self.day = d;
            self.diverted = None;
            self.forced = None;
        }
        let day = self.light() > 0.5;
        if day != self.was_day {
            self.was_day = day;
            let (d, f) = self.day();
            let coming = (d + i64::from(f > 0.5)).rem_euclid(PLOTS as i64) as usize;
            self.events.push(if day {
                Event::Dawn(coming)
            } else {
                Event::Dusk
            });
        }
        let w = self.window();
        if w != self.was_window {
            self.was_window = w;
            self.forced = None;
        }
    }

    fn pool_and_outlet(&mut self, dt: f32) {
        let want = if self.on[POOL] {
            self.forced.unwrap_or(self.window())
        } else {
            true
        };
        if want != self.open {
            self.open = want;
            self.events.push(Event::Outlet(want));
        }
        if self.on[POOL] {
            self.pool = (self.pool + SPRING * dt).min(1.0);
            self.out = if self.open {
                (DRAIN * self.pool.max(0.0).sqrt()).min(self.pool / dt.max(1e-3))
            } else {
                0.0
            };
            self.pool = (self.pool - self.out * dt).max(0.0);
        } else {
            // no pool kept: the springs run straight on, and the pool's water drains away
            self.out = SPRING + 0.5 * self.pool;
            self.pool = (self.pool - 0.5 * self.pool * dt).max(0.0);
        }
    }

    /// The water down the spine and into the plots whose stones are open, each run losing some into
    /// its bed; what passes the last terrace spills into the wadi.
    fn route(&mut self, dt: f32) {
        let mut q = self.out;
        let target = self.target();
        let mut inflow = [0.0f32; PLOTS];
        let mut at = [0.0f32; TERRACES];
        for (j, a) in at.iter_mut().enumerate() {
            q = (q - seep(q, 1.0)).max(0.0);
            *a = q;
            for side in 0..2 {
                let p = 2 * j + side;
                let take = if self.on[TURNS] {
                    if p == target {
                        q
                    } else {
                        0.0
                    }
                } else {
                    // every stone open at once: each plot takes half of what passes it
                    0.5 * q
                };
                q -= take;
                inflow[p] = (take - seep(take, 0.6)).max(0.0);
            }
        }
        // the water front: a run fills only as fast as the one above it has
        let fill = 1.0 - (-dt * 2.2).exp();
        let mut above = self.out;
        for (j, s) in self.spine.iter_mut().enumerate() {
            let rate = if *s < at[j] && above < 0.4 * at[j] {
                0.15 * fill
            } else {
                fill
            };
            *s += (at[j] - *s) * rate;
            above = *s;
        }
        for (p, b) in self.branch.iter_mut().enumerate() {
            let feed = self.spine[p / 2];
            let rate = if *b < inflow[p] && feed < 0.4 * inflow[p] {
                0.1 * fill
            } else {
                fill
            };
            *b += (inflow[p] - *b) * rate;
        }
        self.tail += (q - self.tail) * fill;
    }

    fn soil(&mut self, dt: f32) {
        let dry = DRY_NIGHT + (DRY_DAY - DRY_NIGHT) * self.light();
        let keep = if self.on[WALLS] { 1.0 } else { UNWALLED };
        for p in 0..PLOTS {
            let w = self.branch[p];
            let before = self.moist[p];
            self.moist[p] = (self.moist[p] + w * GAIN * keep * dt - dry * dt).clamp(0.0, 1.0);
            if before < 0.3 && self.moist[p] >= 0.3 && w > 0.01 {
                self.events.push(Event::Drinks(p));
            }
            let run = w * (1.0 - keep);
            self.runoff[p] += (run - self.runoff[p]) * (1.0 - (-dt * 3.0).exp());
            self.slump[p] = if self.on[WALLS] {
                (self.slump[p] - 0.04 * dt).max(0.0)
            } else {
                (self.slump[p] + dt * (0.08 + 2.0 * run)).min(1.0)
            };
            // the leaves stand or droop within seconds of the soil; the plants grow over days
            let stand = smooth((self.moist[p] - 0.22) / 0.45);
            self.turgor[p] += (stand - self.turgor[p]) * (1.0 - (-dt * 0.9).exp());
            let thrive = smooth((self.moist[p] - 0.05) / 0.6);
            self.growth[p] += (thrive - self.growth[p]) * (1.0 - (-dt * 0.03).exp());
        }
    }

    /// The state worth keeping when the toy is left: the clock, the pool and the soil.
    pub fn save(&self) -> String {
        let mut s = format!("{:.2} {:.3}", self.t, self.pool);
        for p in 0..PLOTS {
            s.push_str(&format!(" {:.3} {:.3}", self.moist[p], self.growth[p]));
        }
        s
    }

    pub fn restore(&mut self, saved: &str) {
        let v: Option<Vec<f32>> = saved
            .split_whitespace()
            .map(|x| x.parse::<f32>().ok().filter(|x| x.is_finite()))
            .collect();
        let Some(v) = v.filter(|v| v.len() == 2 + 2 * PLOTS) else {
            return;
        };
        self.t = v[0].max(0.0).rem_euclid(PLOTS as f32 * DAY);
        self.pool = v[1].clamp(0.0, 1.0);
        for p in 0..PLOTS {
            self.moist[p] = v[2 + 2 * p].clamp(0.0, 1.0);
            self.growth[p] = v[3 + 2 * p].clamp(0.0, 1.0);
            self.turgor[p] = smooth((self.moist[p] - 0.22) / 0.45);
        }
        self.day = self.day().0;
        self.was_day = self.light() > 0.5;
        self.was_window = self.window();
        self.forced = None;
        self.diverted = None;
        // no water left in flight from before
        self.open = false;
        self.out = 0.0;
        self.spine = [0.0; TERRACES];
        self.branch = [0.0; PLOTS];
        self.tail = 0.0;
        self.runoff = [0.0; PLOTS];
        self.slump = [0.0; PLOTS];
        self.events.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(v: &mut Valley, seconds: f32) {
        for _ in 0..(seconds / 0.05) as usize {
            v.step(0.05);
        }
    }

    #[test]
    fn every_family_drinks_in_eight_days() {
        let mut v = Valley::opening();
        let mut fed = [0.0f32; PLOTS];
        for _ in 0..(8.0 * DAY / 0.05) as usize {
            v.step(0.05);
            for p in 0..PLOTS {
                fed[p] += v.branch[p] * 0.05;
            }
        }
        let least = fed.iter().cloned().fold(f32::MAX, f32::min);
        let most = fed.iter().cloned().fold(0.0, f32::max);
        assert!(least > 0.25, "{fed:?}");
        assert!(most < 1.6 * least, "{fed:?}");
    }

    #[test]
    fn without_the_pool_the_low_terraces_go_dry() {
        let mut v = Valley::opening();
        v.on[POOL] = false;
        run(&mut v, 8.0 * DAY);
        assert!(v.moist[6] < 0.15 && v.moist[7] < 0.15, "{:?}", v.moist);
    }

    #[test]
    fn without_turns_the_top_drinks_and_the_bottom_does_not() {
        let mut v = Valley::opening();
        v.on[TURNS] = false;
        run(&mut v, 6.0 * DAY);
        assert!(v.moist[0] > 0.8, "{:?}", v.moist);
        assert!(v.moist[7] < 0.2, "{:?}", v.moist);
    }

    #[test]
    fn a_finger_opens_and_diverts() {
        let mut v = Valley::opening();
        // to the night: shut
        while v.window() {
            v.step(0.05);
        }
        run(&mut v, 0.2);
        assert!(!v.open);
        v.toggle();
        run(&mut v, 0.2);
        assert!(v.open && v.out > 0.0);
        v.divert(7);
        run(&mut v, 4.0);
        assert!(v.branch[7] > 0.02, "{:?}", v.branch);
    }

    #[test]
    fn restore_takes_no_garbage() {
        let mut v = Valley::opening();
        let s = v.save();
        v.restore("nan 3 x");
        v.restore(&s);
        v.restore("1e30 -4 9 9 9 9 9 9 9 9 9 9 9 9 9 9 9 9");
        run(&mut v, 1.0);
        assert!(v.pool.is_finite() && v.moist.iter().all(|m| (0.0..=1.0).contains(m)));
        // a bad token spoils the whole save
        let before = v.save();
        v.restore(&s.replacen(' ', " nan ", 1));
        assert_eq!(v.save(), before);
        // the clock keeps going however long the valley has been kept
        let t = v.t;
        run(&mut v, 1.0);
        assert!(v.t != t && v.t < PLOTS as f32 * DAY);
    }
}
