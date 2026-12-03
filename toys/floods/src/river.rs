//! The Niger at Niamey through a year, faster than life: its level at the town's gauge and the colour of
//! its water, both made by two floods (Casse et al. 2016; Descroix et al. 2013; Massazza et al. 2021, in
//! SOURCES.md).
//!
//! - The red flood: rain on the bare, crusted ground of the Sahel near Niamey runs straight off into the
//!   tributaries and the gullies (koris) and reaches the river within days, loaded with the red of the
//!   laterite soils. Here a storm on the near bank sends red runoff into the river at our feet at once,
//!   and the tributaries' red water in from upstream a moment later; the level jumps and falls back fast.
//! - The black flood: the rains on Guinea's highlands, far upstream, fill the inland delta in Mali, which
//!   holds the water back and lets it through months later, as one broad, slow wave of clear, dark water.
//!   Here rain on the far horizon is followed, seconds later, by dark water coming in from upstream (the
//!   left) and crossing slowly; the level rises with it and stays.
//!
//! The water's colour is two dyes carried by the current on a grid over the river's surface (`NX` along,
//! `NY` across, row 0 the far bank): `red` (laterite silt) and `dark` (the delta's water), moved
//! downstream by the current, spread a little, the silt settling out. The level is the gauge's reading
//! in metres: low water about one metre, the 2020 record seven.

/// The grid over the river: along (left, upstream, to right) and across (far bank to near bank).
pub const NX: usize = 48;
pub const NY: usize = 18;

/// Seconds of the toy for one year of the river (the months run eight seconds each).
pub const YEAR: f64 = 96.0;
/// Where in the year the toy opens: mid-July, the river low at the end of the hot months, a moment
/// before the rains' first storm (0 = 1 August).
pub const OPEN: f64 = 11.4 / 12.0;

/// The level at low water and the most the gauge shows (m; the 2020 record was 7.01 m).
pub const LOW: f32 = 1.0;
pub const TOP: f32 = 7.4;

/// The rules a reader can switch off (`Toy::switches`).
pub const RULES: [&str; 2] = [
    "The delta holds Guinea's flood",
    "Rain runs off bare ground",
];

/// Something the sound and the picture answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Rain began somewhere (`near`: on the near bank, else far upstream), at `x` 0..1 across the screen.
    Rain { near: bool, x: f32 },
    /// The first of the dark water reaches the screen's upstream edge.
    Dark,
    /// Thunder from a near storm (0..1).
    Thunder(f32),
}

/// A storm: where (0..1 across), near or far, when it began and how long it rains (s), how hard.
#[derive(Clone, Copy, Debug)]
pub struct Storm {
    pub x: f32,
    pub near: bool,
    pub t0: f64,
    pub dur: f64,
    pub hard: f32,
    /// a finger is holding it (it rains until let go)
    pub held: Option<u64>,
}

impl Storm {
    /// How hard it is raining now (0..1): it builds over a third of a second and stops over half a second.
    pub fn rain(&self, t: f64) -> f32 {
        let a = ((t - self.t0) / 0.3).clamp(0.0, 1.0) as f32;
        let end = if self.held.is_some() {
            1.0
        } else {
            (1.0 - (t - self.t0 - self.dur) / 0.5).clamp(0.0, 1.0) as f32
        };
        a * end * self.hard
    }
    pub fn over(&self, t: f64) -> bool {
        self.held.is_none() && t > self.t0 + self.dur + 0.6
    }
}

/// A slug of the delta's water on its way: it reaches the screen's left edge at `arrive` and comes in
/// for `last` seconds.
#[derive(Clone, Copy, Debug)]
struct Wave {
    sent: f64,
    arrive: f64,
    last: f64,
    volume: f32,
}

/// The most storms and waves at once (a pointer storm can't grow them).
pub const MAX_STORMS: usize = 8;
const MAX_WAVES: usize = 6;

pub struct River {
    /// Toy seconds since the year began (wraps at `YEAR`).
    pub t: f64,
    /// The gauge (m).
    pub level: f32,
    /// The red flood's share of the level (m), filled by runoff, drained fast.
    pub red_store: f32,
    /// The dark water's share (m), following the dark water at the gauge.
    pub dark_store: f32,
    pub red: Vec<f32>,
    pub dark: Vec<f32>,
    scratch: Vec<f32>,
    pub storms: Vec<Storm>,
    waves: Vec<Wave>,
    pub events: Vec<Event>,
    pub on: [bool; 2],
    /// The next of the season's own storms (toy seconds).
    next_storm: f64,
    seed: u32,
    /// Whether dark water was already coming in at the left edge (for `Event::Dark`).
    dark_in: bool,
}

/// Month (0 = August) and its fraction, from the year's seconds.
pub fn month(t: f64) -> f64 {
    (t / YEAR).rem_euclid(1.0) * 12.0
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl River {
    pub fn new(seed: u32) -> River {
        let n = NX * NY;
        River {
            t: OPEN * YEAR,
            level: 1.3,
            red_store: 0.3,
            dark_store: 0.0,
            red: vec![0.0; n],
            dark: vec![0.0; n],
            scratch: vec![0.0; n],
            storms: Vec::with_capacity(MAX_STORMS),
            waves: Vec::with_capacity(MAX_WAVES),
            events: Vec::with_capacity(16),
            on: [true; 2],
            next_storm: OPEN * YEAR + 4.0,
            seed,
            dark_in: false,
        }
    }

    /// The current along row `j` (grid cells a second): fastest in the channel, slow at the banks, and
    /// faster as the river rises.
    pub fn current(&self, j: usize) -> f32 {
        let v = (j as f32 + 0.5) / NY as f32;
        let profile = 0.35 + 0.65 * (std::f32::consts::PI * v).sin();
        (1.6 + 0.75 * self.level) * profile
    }

    /// The season's dark water coming in at the upstream edge (0..1): from late November to March,
    /// highest in January. With the delta switched off it comes four months sooner and sharper, on the
    /// heels of the rains that made it.
    fn season_dark(&self) -> f32 {
        let m = month(self.t);
        let (rise, peak, fall) = if self.on[0] {
            (2.3, 4.1, 6.3)
        } else {
            (-0.6, 0.2, 1.5)
        };
        let m = if m > fall + 1.0 { m - 12.0 } else { m };
        (smooth(rise, peak, m) * (1.0 - smooth(peak + 0.4, fall, m))) as f32
    }

    /// Whether the season's own storms run now (late July to late September), done in time for the red to
    /// drain before the dark water.
    fn rainy(&self) -> bool {
        let m = month(self.t);
        m < 1.6 || m > 11.8
    }

    /// Rain begins at `x` (0..1 across); held by finger `id` it rains until `release`.
    pub fn rain(&mut self, x: f32, near: bool, hard: f32, id: Option<u64>) {
        if self.storms.len() >= MAX_STORMS {
            self.storms.remove(0);
        }
        let x = if x.is_finite() {
            x.clamp(0.0, 1.0)
        } else {
            0.5
        };
        self.storms.push(Storm {
            x,
            near,
            t0: self.t,
            dur: if near { 1.6 } else { 2.2 },
            hard,
            held: id,
        });
        self.events.push(Event::Rain { near, x });
        if !near {
            self.send_wave(hard);
        } else {
            self.events.push(Event::Thunder(0.5 + 0.5 * hard));
        }
    }

    /// The finger holding a storm lets go: it rains on a moment, then stops.
    pub fn release(&mut self, id: u64) {
        let t = self.t;
        for s in self.storms.iter_mut().filter(|s| s.held == Some(id)) {
            s.held = None;
            s.dur = (t - s.t0).max(if s.near { 1.6 } else { 2.2 });
            if !s.near {
                // a long rain far away sends a bigger wave
                let extra = ((s.dur - 2.2) / 4.0).clamp(0.0, 1.5) as f32;
                if extra > 0.05 {
                    let w = Wave {
                        sent: self.t,
                        arrive: self.t + if self.on[0] { 5.5 } else { 1.0 },
                        last: if self.on[0] { 12.0 } else { 3.0 },
                        volume: extra,
                    };
                    if self.waves.len() < MAX_WAVES {
                        self.waves.push(w);
                    }
                }
            }
        }
    }

    fn send_wave(&mut self, hard: f32) {
        if self.waves.len() >= MAX_WAVES {
            self.waves.remove(0);
        }
        // the delta takes months over it (here seconds), and lets it through broad and slow; without it the
        // wave comes at once and sharp
        let (delay, last) = if self.on[0] { (5.0, 14.0) } else { (0.8, 3.5) };
        self.waves.push(Wave {
            sent: self.t,
            arrive: self.t + delay,
            last,
            volume: 1.3 * hard,
        });
    }

    /// How much dark water comes in at the left edge now (may pass 1 when waves pile on the season's).
    fn dark_inflow(&self) -> f32 {
        let mut v = self.season_dark() * 1.1;
        for w in &self.waves {
            let u = (self.t - w.arrive) / w.last;
            if (0.0..1.0).contains(&u) {
                // quick to come, slow to go: the delta's long tail
                let shape = (u * 7.0).min(1.0) * (1.0 - u).powf(0.7);
                let k = if self.on[0] { 1.0 } else { 1.8 };
                v += w.volume * shape as f32 * k;
            }
        }
        v
    }

    /// One step of `dt` toy seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        if dt <= 0.0 {
            return;
        }
        self.t += dt as f64;
        if self.t > YEAR * 1000.0 {
            self.t = self.t.rem_euclid(YEAR);
        }
        self.season_storms();
        let t = self.t;
        self.storms.retain(|s| !s.over(t));
        self.waves.retain(|w| t < w.arrive + w.last);
        self.inflow(dt);
        self.carry(dt);
        self.gauge(dt);
    }

    /// The season's own storms in August and September: one every few seconds, somewhere on the near
    /// bank or upstream on the tributaries.
    fn season_storms(&mut self) {
        if self.t < self.next_storm {
            return;
        }
        self.seed = self.seed.wrapping_add(1);
        let k = self.seed;
        if self.rainy() && self.storms.len() < MAX_STORMS / 2 {
            let x = 0.1 + 0.8 * hash(k * 3);
            self.storms.push(Storm {
                x,
                near: true,
                t0: self.t,
                dur: 1.2 + 1.4 * hash(k * 5) as f64,
                hard: 0.45 + 0.4 * hash(k * 11),
                held: None,
            });
            self.events.push(Event::Rain { near: true, x });
            self.events.push(Event::Thunder(0.35 + 0.4 * hash(k * 13)));
        }
        self.next_storm = self.t + 2.8 + 3.0 * hash(k * 17) as f64;
    }

    /// What the storms and the upstream edge put into the river this step.
    fn inflow(&mut self, dt: f32) {
        let t = self.t;
        let runs_off = self.on[1];
        let mut runoff = 0.0;
        for s in &self.storms {
            let r = s.rain(t);
            if r <= 0.0 || !s.near {
                continue;
            }
            // the near bank's runoff: red water into the near rows at the storm's place, a moment after the
            // rain starts (it has to run down the bank first)
            let since = (t - s.t0) as f32;
            if runs_off && since > 0.35 {
                let c = (s.x * NX as f32) as isize;
                for di in -3isize..=3 {
                    let i = c + di;
                    if !(0..NX as isize).contains(&i) {
                        continue;
                    }
                    let w = 1.0 - di.abs() as f32 / 4.0;
                    for j in NY - 3..NY {
                        let k = j * NX + i as usize;
                        self.red[k] = (self.red[k] + r * w * 2.2 * dt).min(1.6);
                    }
                }
                runoff += r;
            }
        }
        // the tributaries' red water comes in from upstream while it rains near (they drain the same land)
        // (and while the dark water is coming in at the edge, it is the dark that fills the channel)
        let held_back = 1.0 - self.dark_inflow().min(1.0);
        let trib = if runs_off {
            (runoff * 0.5).min(1.0) * held_back
        } else {
            0.0
        };
        let clears = (-2.0 * dt).exp();
        for j in 0..NY {
            let k = j * NX;
            let v = j as f32 / (NY - 1) as f32;
            if trib > 0.0 {
                self.red[k] = (self.red[k] + trib * (0.5 + 0.5 * v) * 3.0 * dt).min(1.2);
            } else {
                // when the tributaries stop, the water coming in from upstream runs clear again
                self.red[k] *= clears;
            }
        }
        // the dark water at the upstream edge
        let inflow = self.dark_inflow();
        if inflow > 0.02 && !self.dark_in {
            self.events.push(Event::Dark);
        }
        self.dark_in = inflow > 0.02;
        for j in 0..NY {
            let k = j * NX;
            self.dark[k] += (inflow - self.dark[k]) * (1.0 - (-3.0 * dt).exp());
        }
        self.red_store += runoff * if runs_off { 1.6 } else { 0.0 } * dt;
    }

    /// The current carries both dyes downstream (semi-Lagrangian, so any step is stable), they spread
    /// across a little, and the silt settles.
    fn carry(&mut self, dt: f32) {
        let settle = (-dt * if self.on[1] { 0.07 } else { 0.5 }).exp();
        for which in 0..2 {
            for j in 0..NY {
                let u = self.current(j) * dt;
                for i in 0..NX {
                    let x = i as f32 - u;
                    let src = {
                        let f = if which == 0 { &self.red } else { &self.dark };
                        if x <= 0.0 {
                            f[j * NX]
                        } else {
                            let i0 = x.floor() as usize;
                            let i1 = (i0 + 1).min(NX - 1);
                            let a = x - i0 as f32;
                            f[j * NX + i0.min(NX - 1)] * (1.0 - a) + f[j * NX + i1] * a
                        }
                    };
                    self.scratch[j * NX + i] = src;
                }
            }
            let f = if which == 0 {
                &mut self.red
            } else {
                &mut self.dark
            };
            // spread across the river, a little each step
            let k = (1.2 * dt).min(0.25);
            for j in 0..NY {
                for i in 0..NX {
                    let c = self.scratch[j * NX + i];
                    let up = self.scratch[j.saturating_sub(1) * NX + i];
                    let dn = self.scratch[(j + 1).min(NY - 1) * NX + i];
                    let mut v = c + k * (up + dn - 2.0 * c);
                    if which == 0 {
                        v *= settle;
                    }
                    f[j * NX + i] = if v.is_finite() {
                        v.clamp(0.0, 2.0)
                    } else {
                        0.0
                    };
                }
            }
        }
        // where the dark water has come, the red is pushed out before it: the black replaces it
        for (r, d) in self.red.iter_mut().zip(&self.dark) {
            *r *= (-dt * 1.5 * d.min(1.0)).exp();
        }
    }

    /// The gauge: low water, the red flood's store draining fast, the dark water's share following the
    /// dark water at the gauge (the middle of the screen).
    fn gauge(&mut self, dt: f32) {
        self.red_store -= self.red_store * (1.0 - (-dt / 7.5).exp());
        let mid = NX / 2;
        let at: f32 = (0..NY).map(|j| self.dark[j * NX + mid]).sum::<f32>() / NY as f32;
        let target = 4.0 * at;
        self.dark_store += (target - self.dark_store) * (1.0 - (-dt / 3.0).exp());
        self.red_store = self.red_store.clamp(0.0, 4.5);
        self.dark_store = self.dark_store.clamp(0.0, 6.0);
        let level = LOW + self.red_store + self.dark_store;
        self.level = if level.is_finite() {
            level.clamp(LOW, TOP)
        } else {
            LOW
        };
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        if i == 0 {
            // waves already on their way through the delta are let through now, or held back again
            let t = self.t;
            for w in &mut self.waves {
                if w.arrive > t {
                    w.arrive = t + if on { 5.0 } else { 0.8 };
                    w.last = if on { 14.0 } else { 3.5 };
                }
            }
        }
    }

    /// How much rain falls near (on the near bank) now, all storms together (0..).
    pub fn rain_near(&self) -> f32 {
        self.storms
            .iter()
            .filter(|s| s.near)
            .map(|s| s.rain(self.t))
            .sum()
    }
    /// How near the dark water on its way is to arriving (0 none on its way, 1 arriving now).
    pub fn coming(&self) -> f32 {
        let t = self.t;
        self.waves
            .iter()
            .filter(|w| t < w.arrive)
            .map(|w| ((t - w.sent) / (w.arrive - w.sent).max(0.1)).clamp(0.0, 1.0) as f32)
            .fold(0.0, f32::max)
    }

    pub fn rain_far(&self) -> f32 {
        self.storms
            .iter()
            .filter(|s| !s.near)
            .map(|s| s.rain(self.t))
            .sum()
    }

    /// The water's colour at a grid cell as two shares: red silt, dark water (each 0..1).
    pub fn dye(&self, i: usize, j: usize) -> (f32, f32) {
        let k = j.min(NY - 1) * NX + i.min(NX - 1);
        (self.red[k].min(1.0), self.dark[k].min(1.0))
    }

    /// How red and how dark the water is around the gauge (for the sound).
    pub fn at_gauge(&self) -> (f32, f32) {
        let mid = NX / 2;
        let n = NY as f32;
        let r: f32 = (0..NY)
            .map(|j| self.red[j * NX + mid].min(1.0))
            .sum::<f32>()
            / n;
        let d: f32 = (0..NY)
            .map(|j| self.dark[j * NX + mid].min(1.0))
            .sum::<f32>()
            / n;
        (r, d)
    }

    /// The season as the sky's paper: 0 the rains' off-white (mid-July–Sep), 1 blue (Oct–Nov), 2 purple
    /// (Dec–Feb), 3 red (Mar–Jun), with a dissolve of a second between them.
    pub fn season(&self) -> f32 {
        let m = month(self.t) as f32;
        // (month, paper) at each change; a dissolve over 0.15 of a month
        let keys = [
            (2.0, 0.0, 1.0),
            (4.0, 1.0, 2.0),
            (7.0, 2.0, 3.0),
            (11.95, 3.0, 4.0),
        ];
        let mut s = 0.0;
        for (at, from, to) in keys {
            if m >= at - 0.15 {
                let u = ((m - (at - 0.15)) / 0.15).clamp(0.0, 1.0);
                s = from + (to - from) * u;
            }
        }
        s % 4.0
    }

    /// A state for `save`: the year's place, the stores, the switches.
    pub fn save(&self) -> String {
        format!(
            "{:.3} {:.4} {:.4} {} {}",
            self.t.rem_euclid(YEAR),
            self.red_store,
            self.dark_store,
            u8::from(self.on[0]),
            u8::from(self.on[1])
        )
    }

    /// Restores what `save` wrote; anything unreadable leaves the river as it is.
    pub fn restore(&mut self, s: &str) {
        let v: Vec<f64> = s
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() < 3 {
            return;
        }
        self.t = v[0].rem_euclid(YEAR);
        self.red_store = (v[1] as f32).clamp(0.0, 4.5);
        self.dark_store = (v[2] as f32).clamp(0.0, 6.0);
        // the dark water in the river to match its share of the gauge
        let d = (self.dark_store / 4.0).clamp(0.0, 1.5);
        self.dark.iter_mut().for_each(|x| *x = d);
        self.next_storm = self.t + 1.0;
        self.storms.clear();
        self.waves.clear();
        self.gauge(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(r: &mut River, s: f32) {
        for _ in 0..(s * 60.0) as usize {
            r.step(1.0 / 60.0);
            r.events.clear();
        }
    }

    #[test]
    fn a_near_storm_raises_the_river_fast_and_reddens_it() {
        let mut r = River::new(1);
        r.on = [true, true];
        run(&mut r, 1.0);
        let before = r.level;
        r.rain(0.5, true, 1.0, None);
        run(&mut r, 2.5);
        assert!(r.level > before + 0.3, "{before} -> {}", r.level);
        let (red, _) = r.dye(NX / 2 + 2, NY - 1);
        assert!(red > 0.5, "{red}");
    }

    #[test]
    fn far_rain_comes_late_and_dark() {
        let mut r = River::new(1);
        run(&mut r, 1.0);
        r.rain(0.3, false, 1.0, None);
        run(&mut r, 3.0);
        assert!(r.dye(2, NY / 2).1 < 0.05, "too soon");
        run(&mut r, 10.0);
        assert!(r.dye(NX / 2, NY / 2).1 > 0.3, "{:?}", r.dye(NX / 2, NY / 2));
    }

    #[test]
    fn without_the_delta_it_comes_at_once() {
        let mut r = River::new(1);
        r.set(0, false);
        run(&mut r, 0.5);
        r.rain(0.3, false, 1.0, None);
        run(&mut r, 2.5);
        assert!(r.dye(4, NY / 2).1 > 0.2, "{:?}", r.dye(4, NY / 2));
    }

    #[test]
    fn a_year_has_two_floods() {
        let mut r = River::new(1);
        let mut levels = Vec::new();
        for _ in 0..96 {
            run(&mut r, 1.0);
            levels.push((month(r.t), r.level));
        }
        let red = levels
            .iter()
            .filter(|(m, _)| *m < 2.0)
            .map(|l| l.1)
            .fold(0.0, f32::max);
        let dark = levels
            .iter()
            .filter(|(m, _)| (4.5..6.5).contains(m))
            .map(|l| l.1)
            .fold(0.0, f32::max);
        let low = levels
            .iter()
            .filter(|(m, _)| (8.5..11.0).contains(m))
            .map(|l| l.1)
            .fold(9.0, f32::min);
        assert!(
            red > 2.5 && dark > 3.5 && low < 1.6,
            "red {red} dark {dark} low {low}"
        );
    }

    #[test]
    fn garbage_restores_harmlessly() {
        let mut r = River::new(1);
        r.restore("NaN inf -3 x");
        r.restore("1e300 1e300 1e300");
        r.step(0.016);
        assert!(r.level.is_finite());
    }
}

#[cfg(test)]
mod trace {
    #[test]
    #[ignore]
    fn print_year() {
        let mut r = super::River::new(1);
        for s in 0..96 {
            for _ in 0..60 {
                r.step(1.0 / 60.0);
                r.events.clear();
            }
            println!(
                "{s:3} m{:4.1} level {:4.2} red {:4.2} dark {:4.2}",
                super::month(r.t),
                r.level,
                r.red_store,
                r.dark_store
            );
        }
    }
}
