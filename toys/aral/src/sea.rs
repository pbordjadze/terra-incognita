//! The Aral's water: three basins (the Small Aral in the north; the Large Aral's deep western basin and its
//! shallow eastern one), each filled by what its river brings after the canals have taken their share, and
//! emptied by the sun. Where two basins' water stands above the pass between them it runs from the higher to
//! the lower until they stand level; once it falls below, they are two seas. The Kokaral dike raises the
//! Small Aral's pass to 42 m (its gates let out only what is over). What the water leaves behind is salt: the
//! salt stays, so a shrinking sea grows saltier, and fish live only where it is fresh enough.
//!
//! The numbers (SOURCES.md): 68,000 km2 and 53 m in 1960; the two rivers brought about 55 km3 a year,
//! which the sun took off that area (so 0.8 m a year net); since the 1960s the canals take nearly all of it.

use serde::{Deserialize, Serialize};

/// The basins, in the order of the data's labels (1, 2, 3).
pub const NORTH: usize = 0;
pub const WEST: usize = 1;
pub const EAST: usize = 2;

/// Years of the sea's life a second of the toy's.
pub const YEARS_A_SECOND: f64 = 2.0;
/// The level the toy opens at, in 1960.
pub const LEVEL_1960: f64 = 53.4;
pub const YEAR_0: f64 = 1960.0;
/// Net evaporation (evaporation less rain on the sea), metres a year: 55 km3 a year off 68,000 km2.
pub const EVAPORATION: f64 = 0.8;
/// What each river brought the sea before the canals, km3 a year (together about 55).
pub const AMU: f64 = 40.0;
pub const SYR: f64 = 15.0;
/// The canals on each river (Amu, Syr) and what each takes when open, km3 a year: all open, the Amu reaches
/// the sea with about 3 and the Syr with 1.5, so the Small Aral falls to about 35 m (between the reports of
/// "below 30" and 40 m before the dike); with one of the Syr's shut it brings 6, and the north fills to the pass,
/// or behind the dike to 42 m.
pub const CANALS: [usize; 2] = [4, 3];
pub const TAKES: [f64; 2] = [9.25, 4.5];
/// Springs and groundwater into each basin, km3 a year: set so that, the rivers spent, the western basin
/// settles near 2,100 km2 and the eastern near 4,300 km2 (Micklin and Aladin's estimates; the western's
/// "freshwater springs on the western cliffs").
pub const GROUND: [f64; 3] = [0.0, 1.7, 0.45];
/// The pass between the Small Aral and the Large: the channel it spilled south down until the dike (it stood
/// at 40 m before it), and the dike's design level.
pub const NATURAL_PASS: f64 = 40.0;
pub const DIKE: f64 = 42.0;
/// Salinity in 1960, g/L, and the most at which the sea's fish live (the native fish were gone as it passed
/// the twenties).
pub const SALT_1960: f64 = 10.0;
pub const FISH_LIVE: f64 = 23.0;
/// The year the dike was finished (it goes up by itself then unless a finger has been at it).
pub const DIKE_YEAR: f64 = 2005.0;

/// A basin's area under water at each level (km2), from the data.
#[derive(Clone, Debug, Default)]
pub struct Hyps {
    pub level0: f64,
    pub step: f64,
    pub area: [Vec<f64>; 3],
    /// Volume under each level (km3), integrated from `area`.
    pub volume: [Vec<f64>; 3],
    /// The pass between the western and eastern basins (m).
    pub west_east: f64,
}

impl Hyps {
    pub fn new(level0: f64, step: f64, area: [Vec<f64>; 3], west_east: f64) -> Hyps {
        let volume = std::array::from_fn(|b| {
            let a: &Vec<f64> = &area[b];
            let mut v = Vec::with_capacity(a.len());
            let mut acc = 0.0;
            for i in 0..a.len() {
                if i > 0 {
                    acc += 0.5 * (a[i] + a[i - 1]) * step / 1000.0;
                }
                v.push(acc);
            }
            v
        });
        Hyps {
            level0,
            step,
            area,
            volume,
            west_east: if west_east.is_finite() {
                west_east.clamp(0.0, 53.0)
            } else {
                28.0
            },
        }
    }

    fn at(&self, table: &[f64], h: f64) -> f64 {
        if table.is_empty() {
            return 0.0;
        }
        let x = ((h - self.level0) / self.step).clamp(0.0, (table.len() - 1) as f64);
        let i = (x.floor() as usize).min(table.len().saturating_sub(2));
        let f = x - i as f64;
        let j = (i + 1).min(table.len() - 1);
        table[i] * (1.0 - f) + table[j] * f
    }

    pub fn area(&self, b: usize, h: f64) -> f64 {
        self.at(&self.area[b], h)
    }

    pub fn volume(&self, b: usize, h: f64) -> f64 {
        self.at(&self.volume[b], h)
    }

    /// The level that holds volume `v` in basin `b`.
    pub fn level(&self, b: usize, v: f64) -> f64 {
        let t = &self.volume[b];
        if t.len() < 2 {
            return self.level0;
        }
        let v = v.max(0.0);
        let i = t.partition_point(|&x| x < v).clamp(1, t.len() - 1);
        let (a, c) = (t[i - 1], t[i]);
        let f = if c > a {
            ((v - a) / (c - a)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.level0 + (i as f64 - 1.0 + f) * self.step
    }
}

/// What happened this step, for the sound and the hands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A canal's gate: river (0 Amu, 1 Syr), which canal, now open.
    Gate {
        river: usize,
        canal: usize,
        open: bool,
    },
    /// The dike: a piece laid (0..1 of it), finished, or burst.
    DikePiece(f32),
    DikeDone,
    DikeBurst,
    /// Two basins parted (their pass came out of the water) or met again.
    Parted(usize, usize),
    Met(usize, usize),
}

/// The rules that can be switched off (`toy_kit::switches`).
pub const RULES: [&str; 3] = [
    "The sun takes the water",
    "Canals take the rivers",
    "Salt stays behind",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sea {
    /// Each basin's water (km3) and salt (km3 x g/L).
    pub volume: [f64; 3],
    pub salt: [f64; 3],
    /// Each canal's gate, open (Amu's, then Syr's).
    pub gates: [Vec<bool>; 2],
    /// The dike: how much of it is laid (0..1; it holds only once whole), and whether a finger has touched it.
    pub dike: f64,
    pub building: bool,
    pub touched_dike: bool,
    pub year: f64,
    /// What runs from the Small Aral south over its pass now, km3 a year (eased).
    #[serde(skip)]
    pub spill: f64,
    pub on: [bool; 3],
    #[serde(skip)]
    pub level: [f64; 3],
    #[serde(skip)]
    pub events: Vec<Event>,
    #[serde(skip)]
    joined: [bool; 3],
}

/// The pairs of basins that share a pass: (a, b, index into `joined`).
const PAIRS: [(usize, usize); 3] = [(NORTH, EAST), (WEST, EAST), (NORTH, WEST)];

impl Sea {
    pub fn new(h: &Hyps) -> Sea {
        let volume: [f64; 3] = std::array::from_fn(|b| h.volume(b, LEVEL_1960));
        let mut s = Sea {
            volume,
            salt: volume.map(|v| v * SALT_1960),
            gates: [vec![true; CANALS[0]], vec![true; CANALS[1]]],
            dike: 0.0,
            building: false,
            touched_dike: false,
            year: YEAR_0,
            spill: 0.0,
            on: [true; 3],
            level: [LEVEL_1960; 3],
            events: Vec::with_capacity(16),
            joined: [true; 3],
        };
        s.levels(h);
        s
    }

    pub fn levels(&mut self, h: &Hyps) {
        for b in 0..3 {
            self.level[b] = h.level(b, self.volume[b]);
        }
    }

    /// Makes a restored sea whole: finite, in bounds, the right number of gates.
    pub fn mend(&mut self, h: &Hyps) {
        for b in 0..3 {
            let top = h.volume(b, 60.0);
            if !self.volume[b].is_finite() {
                self.volume[b] = h.volume(b, LEVEL_1960);
            }
            self.volume[b] = self.volume[b].clamp(0.0, top);
            if !self.salt[b].is_finite() || self.salt[b] < 0.0 {
                self.salt[b] = self.volume[b] * SALT_1960;
            }
            self.salt[b] = self.salt[b].min(h.volume(b, LEVEL_1960) * SALT_1960 * 3.0);
        }
        for r in 0..2 {
            self.gates[r].resize(CANALS[r], true);
        }
        if !self.dike.is_finite() {
            self.dike = 0.0;
        }
        self.dike = self.dike.clamp(0.0, 1.0);
        if !self.year.is_finite() {
            self.year = YEAR_0;
        }
        self.year = self.year.clamp(YEAR_0, 1e6);
        self.events.clear();
        self.levels(h);
        self.joined = PAIRS.map(|(a, b)| self.level[a].min(self.level[b]) > self.pass(a, b, h));
    }

    /// Salinity, g/L.
    pub fn salinity(&self, b: usize) -> f64 {
        if !self.on[2] {
            return SALT_1960;
        }
        if self.volume[b] < 0.05 {
            return 400.0;
        }
        (self.salt[b] / self.volume[b]).min(400.0)
    }

    pub fn fish_live(&self, b: usize) -> bool {
        self.volume[b] > 0.3 && self.salinity(b) < FISH_LIVE
    }

    /// What river `r` brings the sea now, km3 a year.
    pub fn river(&self, r: usize) -> f64 {
        let natural = [AMU, SYR][r];
        if !self.on[1] {
            return natural;
        }
        let open = self.gates[r].iter().filter(|&&g| g).count() as f64;
        (natural - open * TAKES[r]).max(0.0)
    }

    /// Whether a canal is drawing water (open, and the rule on).
    pub fn canal_flows(&self, r: usize, c: usize) -> bool {
        self.on[1] && self.gates[r].get(c).copied().unwrap_or(false)
    }

    pub fn dike_holds(&self) -> bool {
        self.dike >= 1.0
    }

    /// The height at which basins `a` and `b` meet (99: never).
    pub fn pass(&self, a: usize, b: usize, h: &Hyps) -> f64 {
        match (a.min(b), a.max(b)) {
            (NORTH, EAST) => {
                if self.dike_holds() {
                    DIKE
                } else {
                    NATURAL_PASS
                }
            }
            (WEST, EAST) => h.west_east,
            _ => 99.0,
        }
    }

    pub fn toggle_gate(&mut self, r: usize, c: usize) {
        if let Some(g) = self.gates.get_mut(r).and_then(|g| g.get_mut(c)) {
            *g = !*g;
            let open = *g;
            self.events.push(Event::Gate {
                river: r,
                canal: c,
                open,
            });
        }
    }

    /// A finger on the dike: lays it if it is not there (or not whole), bursts it if it is.
    pub fn touch_dike(&mut self) {
        self.touched_dike = true;
        if self.dike_holds() {
            self.dike = 0.0;
            self.building = false;
            self.events.push(Event::DikeBurst);
        } else {
            self.building = true;
        }
    }

    pub fn set(&mut self, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }

    /// `dt` seconds of the toy: `dt * YEARS_A_SECOND` years of the sea's.
    pub fn step(&mut self, h: &Hyps, dt: f64) {
        let years = dt * YEARS_A_SECOND;
        self.year += years;
        self.build(dt);
        // the rivers in, the sun out
        let mouths = [EAST, NORTH];
        for r in 0..2 {
            self.volume[mouths[r]] += self.river(r) * years;
        }
        for b in 0..3 {
            self.volume[b] += GROUND[b] * years;
        }
        if self.on[0] {
            for b in 0..3 {
                let out = EVAPORATION * h.area(b, self.level[b]) / 1000.0 * years;
                self.volume[b] = (self.volume[b] - out).max(0.0);
            }
        }
        self.levels(h);
        let spilling =
            self.level[NORTH] > self.pass(NORTH, EAST, h) && self.level[EAST] < self.level[NORTH];
        if !spilling {
            self.spill *= (-dt * 3.0).exp();
        }
        // water over a pass runs to the lower side
        for (k, &pair) in PAIRS.iter().enumerate() {
            self.over_pass(h, k, pair, years, dt);
        }
        self.levels(h);
        // history: the dike goes up in 2005 if no finger has been at it
        if self.year >= DIKE_YEAR && !self.touched_dike && self.dike == 0.0 && !self.building {
            self.building = true;
        }
    }

    /// Water over the pass between basins `a` and `b` (pair `k`) runs to the lower side.
    fn over_pass(&mut self, h: &Hyps, k: usize, (a, b): (usize, usize), years: f64, dt: f64) {
        let pass = self.pass(a, b, h);
        let (hi, lo) = if self.level[a] >= self.level[b] {
            (a, b)
        } else {
            (b, a)
        };
        let top = self.level[hi];
        let joined = self.level[lo] > pass;
        if joined != self.joined[k] {
            self.events.push(if joined {
                Event::Met(a, b)
            } else {
                Event::Parted(a, b)
            });
            self.joined[k] = joined;
        }
        if top <= pass {
            return;
        }
        let floor = self.level[lo].max(pass);
        let (ah, al) = (h.area(hi, top).max(1.0), h.area(lo, floor).max(1.0));
        // the volume that would bring them level (or the high one down to the pass)
        let need = if self.level[lo] > pass {
            (top - self.level[lo]) * ah * al / (ah + al) / 1000.0
        } else {
            (top - pass) * ah / 1000.0
        };
        // joined seas level in a moment; a spill down a channel or through the gates takes some months
        let tau = if joined { 0.15 } else { 0.4 };
        let moved = need.max(0.0) * (1.0 - (-years / tau).exp());
        let moved = moved.min(self.volume[hi]);
        if k == 0 && hi == NORTH && !joined && years > 0.0 {
            let rate = moved / years;
            self.spill += (rate - self.spill) * (1.0 - (-dt * 3.0).exp());
        }
        if moved > 0.0 {
            let carried = self.salt[hi] * moved / self.volume[hi].max(1e-9);
            self.volume[hi] -= moved;
            self.volume[lo] += moved;
            self.salt[hi] -= carried;
            self.salt[lo] += carried;
        }
    }

    /// The dike goes up a piece at a time, over a couple of seconds.
    fn build(&mut self, dt: f64) {
        if !self.building {
            return;
        }
        let before = (self.dike * 8.0).floor();
        self.dike = (self.dike + dt / 2.4).min(1.0);
        if (self.dike * 8.0).floor() > before && self.dike < 1.0 {
            self.events.push(Event::DikePiece(self.dike as f32));
        }
        if self.dike >= 1.0 {
            self.building = false;
            self.events.push(Event::DikeDone);
        }
    }
}
