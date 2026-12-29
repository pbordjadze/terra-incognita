//! The 1992 spill as a particle system, in William Reeves' sense (Lucasfilm, 1983): 28,800 particles generated
//! together at 44.7 N, 178.1 E, each given its attributes at birth as a mean and a variance (its kind and colour,
//! how bright, how fast it goes beside the water), then moved every step by the sea (`sea.rs`), changing
//! colour as it ages (the ducks and beavers bleach) and stopped where it runs ashore. The eddies' scatter is
//! the one stochastic thing after birth, so it comes from a reproducible generator keyed by the particle and the
//! step, as the paper advises, and every phone that runs the same steps runs the same sea.
//!
//! The spill keeps its own calendar (`day`: days since January 10, 1992). After `CYCLE` days the storm comes
//! again: the old toys' light dies away over the cycle's last weeks and they are born again at the spill
//! (invented, so that there are always 1992 toys at sea; SOURCES.md).

use crate::sea::{self, Sea};

/// The spill: 44.7 N, 178.1 E (Ebbesmeyer and Ingraham 1994).
pub const SPILL: (f32, f32) = (178.1, 44.7);
/// The toys in the container: 7,200 each of yellow ducks, blue turtles, green frogs and red beavers.
pub const COUNT: usize = 28_800;
/// One step of the sea (days); every phone steps the same.
pub const STEP: f64 = 0.125;
/// A step moves one of this many parts of the toys, in turn, each by this many steps' worth.
pub const PARTS: usize = 8;
/// The storm comes back after this many days (three years: about one circuit of the subpolar gyre).
pub const CYCLE: f64 = 1096.0;
/// The old toys fade out over the cycle's last this many days.
const FADE: f64 = 45.0;
/// The eddies' diffusivity (m^2/s): an invented, typical figure for the open ocean's mixing at this scale.
const DIFFUSE: f32 = 1800.0;
/// A toy that reaches the coast stays there this often, and is turned back the rest.
const STRAND: u32 = 35;
/// A beached toy lies this many days (mean, spread) before a storm surf takes it out again. Invented: beached
/// floating things are lifted off again by high tides and storms, but no source measures how long these lay.
const BEACHED: (f32, f32) = (110.0, 80.0);
/// How far along the coast (km, at most) a toy is washed from where it struck before it lies still.
const LONGSHORE_KM: f32 = 260.0;
/// Spill toys caught round one of the people's toys at once, and how near they must pass (km).
pub const RAFT_MOST: u8 = 10;
pub const RAFT_KM: f32 = 22.0;

/// The kinds, in the container's order: the moulded plastics' colours, softened as a light on film shows
/// them (yellow ducks, blue turtles, green frogs, red beavers), so where they crowd their light sums warm.
pub const KINDS: [[f32; 3]; 4] = [
    [1.0, 0.80, 0.30],  // duck
    [0.36, 0.58, 0.96], // turtle
    [0.46, 0.84, 0.38], // frog
    [0.96, 0.40, 0.24], // beaver
];

pub fn hash(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B).rotate_left(13);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// Uniform in -1..1.
pub fn unit(a: u32, b: u32) -> f32 {
    (hash(a, b) >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// Mean plus a uniform share of the variance, the paper's `Mean + Rand() * Var`.
fn mv(mean: f32, var: f32, a: u32, b: u32) -> f32 {
    mean + unit(a, b) * var
}

/// What a spill toy is doing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Afloat,
    /// on the beach until this day, when the surf lifts it off again
    Ashore {
        until: f32,
    },
    /// caught round one of the people's toys (its index in the frame's list), at this angle and reach
    Raft {
        with: u8,
        until: f32,
    },
}

pub struct Spill {
    pub lon: Vec<f32>,
    pub lat: Vec<f32>,
    /// where each was a step ago, for the frames between steps and the motion blur
    pub plon: Vec<f32>,
    pub plat: Vec<f32>,
    /// the sea's carry under each (degrees a day east and north, its own pace in it), for its streak
    pub vlon: Vec<f32>,
    pub vlat: Vec<f32>,
    pub state: Vec<State>,
    /// born with: how fast beside the mean drift, how bright
    pace: Vec<f32>,
    pub glow: Vec<f32>,
    /// steps since the spill (this cycle), and the cycles since the world opened
    pub steps: u64,
    pub cycle: u32,
    /// how many sit round each of the people's toys
    raft_n: Vec<u8>,
    /// toys that reached the coast this step (for the sound): their places
    pub landed: Vec<(f32, f32)>,
}

/// The rules the sheet can switch off that the spill follows.
#[derive(Clone, Copy)]
pub struct Rules {
    pub wind: bool,
    pub shores: bool,
    pub rafts: bool,
}

impl Spill {
    pub fn new() -> Spill {
        let mut s = Spill {
            lon: vec![0.0; COUNT],
            lat: vec![0.0; COUNT],
            plon: vec![0.0; COUNT],
            plat: vec![0.0; COUNT],
            vlon: vec![0.0; COUNT],
            vlat: vec![0.0; COUNT],
            state: vec![State::Afloat; COUNT],
            pace: vec![1.0; COUNT],
            glow: vec![1.0; COUNT],
            steps: 0,
            cycle: 0,
            raft_n: Vec::new(),
            landed: Vec::new(),
        };
        s.generate();
        s
    }

    /// All 28,800 born at once at the spill: within a few kilometres of the container, each with its pace
    /// and brightness drawn from its mean and variance.
    fn generate(&mut self) {
        let c = self.cycle.wrapping_mul(7919);
        for i in 0..COUNT {
            let k = i as u32 ^ c;
            let r = 0.04 * (0.5 + 0.5 * unit(k, 1)).sqrt();
            let a = std::f32::consts::PI * unit(k, 2);
            self.lon[i] = SPILL.0 + r * a.cos() / SPILL.1.to_radians().cos();
            self.lat[i] = SPILL.1 + r * a.sin();
            self.pace[i] = mv(1.0, 0.4, k, 3);
            self.glow[i] = mv(1.0, 0.35, k, 4);
            self.state[i] = State::Afloat;
        }
        self.plon.copy_from_slice(&self.lon);
        self.plat.copy_from_slice(&self.lat);
        self.vlon.fill(0.0);
        self.vlat.fill(0.0);
        self.steps = 0;
    }

    /// The storm again, for cycle `cycle` (a phone joining a world further on).
    pub fn restart(&mut self, cycle: u32) {
        self.cycle = cycle;
        self.generate();
    }

    /// Days since the spill, this cycle.
    pub fn day(&self) -> f64 {
        self.steps as f64 * STEP
    }

    /// The month (0 = January, fractional) on the spill's calendar: it began on January 10.
    pub fn month(&self) -> f32 {
        (((self.day() + 9.0) / 30.44) % 12.0) as f32
    }

    /// How brightly the old toys still show (the cycle's last weeks fade them out).
    pub fn fade(&self) -> f32 {
        ((CYCLE - self.day()) / FADE).clamp(0.0, 1.0) as f32
    }

    /// How far a duck or beaver has bleached towards white (0 new .. 1 white): over about three years at sea.
    pub fn bleach(&self) -> f32 {
        (self.day() / 1000.0).clamp(0.0, 0.85) as f32
    }

    /// One step of `days`. A step of `STEP` moves an eighth of the toys, in turn, each by eight steps' worth
    /// (a day, so a frame does an eighth of the work); a longer one, while catching up, moves them all. `toys`: the
    /// people's toys this frame, where. Returns whether the storm came again (a new cycle began).
    pub fn step(&mut self, sea: &Sea, days: f64, rules: Rules, toys: &[(f32, f32)]) -> bool {
        self.landed.clear();
        if self.day() + days >= CYCLE {
            self.cycle = self.cycle.wrapping_add(1);
            self.generate();
            return true;
        }
        let month = self.month();
        let n = (days / STEP).round().max(1.0) as u64;
        let part = (n == 1).then_some((self.steps % PARTS as u64) as usize);
        let key = self.steps as u32;
        self.steps += n;
        let days = if part.is_some() {
            PARTS as f64 * STEP
        } else {
            days
        };
        let sigma = (2.0 * DIFFUSE * days as f32 * 86_400.0).sqrt();
        let d = days as f32;
        let near = Near::new(toys);
        self.raft_n.clear();
        self.raft_n.resize(toys.len(), 0);
        for i in 0..COUNT {
            if let State::Raft { with, .. } = self.state[i] {
                if (with as usize) < toys.len() {
                    self.raft_n[with as usize] += 1;
                }
            }
        }
        let pass = Pass {
            sea,
            month,
            rules,
            key,
            sigma,
            d,
            today: self.day() as f32,
            near,
        };
        for i in 0..COUNT {
            if part.is_some_and(|q| (i >> 2) % PARTS != q) {
                continue;
            }
            self.move_toy(i, &pass);
        }
        false
    }

    /// One toy's day (or the leap's days) on `p`'s sea.
    fn move_toy(&mut self, i: usize, p: &Pass) {
        let (lon, lat) = (self.lon[i], self.lat[i]);
        self.plon[i] = lon;
        self.plat[i] = lat;
        (self.vlon[i], self.vlat[i]) = (0.0, 0.0);
        match self.state[i] {
            State::Ashore { until } => {
                if p.rules.shores && p.today < until {
                    return;
                }
                // let go, the surf carries it back out past the breakers
                let out = 25.0 + 70.0 * (0.5 + 0.5 * unit(i as u32, 12));
                (self.lon[i], self.lat[i]) = p.sea.offshore(lon, lat, out);
                self.state[i] = State::Afloat;
                return;
            }
            State::Raft { with, until } => {
                let w = with as usize;
                // (a raft holds while its person's toy is near: one dropped again elsewhere leaves it behind)
                let held = p.near.toys.get(w).is_some_and(|&(ol, oa)| {
                    let dl = (((ol - lon + 540.0) % 360.0) - 180.0) * lat.to_radians().cos();
                    dl * dl + (oa - lat) * (oa - lat) < (3.0 * RAFT_KM / 111.2).powi(2)
                });
                if p.rules.rafts && held && p.today < until {
                    let (ol, oa) = p.near.toys[w];
                    // round the toy it sits with, a few kilometres off, turning slowly
                    let a = unit(i as u32, 9) * std::f32::consts::PI
                        + p.today * 0.4 * (1.0 + unit(i as u32, 10));
                    let r = (5.0 + 9.0 * (0.5 + 0.5 * unit(i as u32, 11))) / 111.0;
                    self.lon[i] = ol + r * a.cos() / oa.to_radians().cos().max(0.1);
                    self.lat[i] = oa + r * a.sin();
                    return;
                }
                self.state[i] = State::Afloat;
            }
            State::Afloat => {}
        }
        let v = p.sea.drift(p.month, lon, lat, p.rules.wind);
        let pace = self.pace[i];
        let k = i as u32;
        let eddy = [
            p.sigma * (unit(k, p.key ^ 0xA5) + unit(k, p.key ^ 0x5A)) * 0.87,
            p.sigma * (unit(k, p.key ^ 0x3C) + unit(k, p.key ^ 0xC3)) * 0.87,
        ];
        let step = [
            v[0] * pace + eddy[0] / (p.d * 86_400.0),
            v[1] * pace + eddy[1] / (p.d * 86_400.0),
        ];
        let (nl, na) = sea::moved(lon, lat, step, p.d);
        if !p.sea.is_sea(nl, na) {
            // (it stays at the water's edge, where it was, so that let go it floats off from there)
            if p.rules.shores && hash(k, p.key) % 100 < STRAND {
                let stay = mv(BEACHED.0, BEACHED.1, k, p.key ^ 0x5EA);
                self.state[i] = State::Ashore {
                    until: p.today + stay.max(10.0),
                };
                // the surf carries it along the beach before it lies still, so a coast holds a line of toys
                (self.lon[i], self.lat[i]) = longshore(p.sea, lon, lat, unit(k, p.key ^ 0x10E));
                if self.landed.len() < 64 {
                    self.landed.push((nl, na));
                }
                return;
            }
            // turned back: it goes the other way, off the shore
            let (bl, ba) = sea::moved(lon, lat, [-step[0], -step[1]], p.d);
            (self.lon[i], self.lat[i]) = if p.sea.is_sea(bl, ba) {
                (bl, ba)
            } else {
                p.sea.offshore(lon, lat, 15.0)
            };
            return;
        }
        self.lon[i] = nl;
        self.lat[i] = na;
        let deg = 86_400.0 / sea::R * 180.0 / std::f32::consts::PI;
        self.vlon[i] = v[0] * pace * deg / lat.to_radians().cos().max(0.05);
        self.vlat[i] = v[1] * pace * deg;
        if p.rules.rafts && !p.near.cells.is_empty() && hash(k, p.key ^ 77).is_multiple_of(4) {
            if let Some(w) = p.near.find(nl, na, &self.raft_n) {
                self.raft_n[w] += 1;
                let stay = 20.0 + 50.0 * (0.5 + 0.5 * unit(k, p.key ^ 99));
                self.state[i] = State::Raft {
                    with: w as u8,
                    until: p.today + stay,
                };
            }
        }
    }

    /// How far (0..1) toy `i` is between where it was and where it is, `frac` of the way to the next step.
    pub fn alpha(&self, i: usize, frac: f32) -> f32 {
        let q = ((i >> 2) % PARTS) as i64;
        let since = (self.steps as i64 - 1 - q).rem_euclid(PARTS as i64) as f32;
        ((since + frac) / PARTS as f32).clamp(0.0, 1.0)
    }

    /// How many are still afloat, ashore and in rafts.
    pub fn census(&self) -> [usize; 3] {
        let mut c = [0; 3];
        for s in &self.state {
            c[match s {
                State::Afloat => 0,
                State::Ashore { .. } => 1,
                State::Raft { .. } => 2,
            }] += 1;
        }
        c
    }
}

impl Default for Spill {
    fn default() -> Spill {
        Spill::new()
    }
}

/// A place at the water's edge `along` (-1..1) of `LONGSHORE_KM` along the coast from (lon, lat), walked in
/// legs of 20 km: each leg goes across the coast's distance's slope (the coast's direction there, kept turning
/// the same way), and the walk stops where the coast turns too sharply to follow.
fn longshore(sea: &Sea, lon: f32, lat: f32, along: f32) -> (f32, f32) {
    let slope = |lon: f32, lat: f32| {
        let (c, d) = (lat.to_radians().cos().max(0.1), 0.25);
        let gx = sea.shore(lon + d / c, lat) - sea.shore(lon - d / c, lat);
        let gy = sea.shore(lon, lat + d) - sea.shore(lon, lat - d);
        let g = (gx * gx + gy * gy).sqrt();
        (g.is_finite() && g > 1e-3).then(|| (-gy / g, gx / g))
    };
    let mut at = (lon, lat);
    let mut way: Option<(f32, f32)> = None;
    for _ in 0..(along.abs() * LONGSHORE_KM / 20.0) as usize {
        let Some(mut t) = slope(at.0, at.1) else {
            break;
        };
        let w = way.unwrap_or((t.0 * along.signum(), t.1 * along.signum()));
        if t.0 * w.0 + t.1 * w.1 < 0.0 {
            t = (-t.0, -t.1);
        }
        way = Some(t);
        let c = at.1.to_radians().cos().max(0.1);
        let to = (at.0 + t.0 * 20.0 / 111.0 / c, at.1 + t.1 * 20.0 / 111.0);
        if !sea.is_sea(to.0, to.1) || sea.shore(to.0, to.1) < -45.0 {
            break;
        }
        at = to;
    }
    // and up the beach to the water's very edge, so the coast's toys lie in one line along it
    if let Some(t) = slope(at.0, at.1) {
        let (gx, gy) = (t.1, -t.0);
        let up = (-sea.shore(at.0, at.1) - 6.0).clamp(0.0, 40.0);
        let c = at.1.to_radians().cos().max(0.1);
        let to = (at.0 + gx * up / 111.0 / c, at.1 + gy * up / 111.0);
        if sea.is_sea(to.0, to.1) {
            at = to;
        }
    }
    at
}

/// What one step shares with each toy it moves.
struct Pass<'a> {
    sea: &'a Sea,
    month: f32,
    rules: Rules,
    key: u32,
    sigma: f32,
    d: f32,
    today: f32,
    near: Near<'a>,
}

/// The people's toys binned by two-degree cell, so each spill toy asks only its own cell.
struct Near<'a> {
    toys: &'a [(f32, f32)],
    cells: Vec<(u16, u8)>,
}

fn cell(lon: f32, lat: f32) -> u16 {
    let x = (((lon + 180.0) / 2.0) as i32).rem_euclid(180) as u16;
    let y = (((90.0 - lat) / 2.0) as i32).clamp(0, 89) as u16;
    y * 180 + x
}

impl<'a> Near<'a> {
    fn new(toys: &'a [(f32, f32)]) -> Near<'a> {
        let mut cells = Vec::with_capacity(toys.len() * 9);
        for (i, &(lon, lat)) in toys.iter().enumerate().take(255) {
            for dy in [-0.3f32, 0.0, 0.3] {
                for dx in [-0.45f32, 0.0, 0.45] {
                    let c = cell(lon + dx, lat + dy);
                    if !cells.contains(&(c, i as u8)) {
                        cells.push((c, i as u8));
                    }
                }
            }
        }
        cells.sort_unstable();
        Near { toys, cells }
    }

    /// One of the people's toys within `RAFT_KM` whose raft has room, if any.
    fn find(&self, lon: f32, lat: f32, full: &[u8]) -> Option<usize> {
        let c = cell(lon, lat);
        let start = self.cells.partition_point(|e| e.0 < c);
        let k = lat.to_radians().cos();
        let reach = (RAFT_KM / 111.2) * (RAFT_KM / 111.2);
        for &(cc, i) in &self.cells[start..] {
            if cc != c {
                break;
            }
            if full[i as usize] >= RAFT_MOST {
                continue;
            }
            let (tl, ta) = self.toys[i as usize];
            let dl = (((tl - lon + 540.0) % 360.0) - 180.0) * k;
            let da = ta - lat;
            if dl * dl + da * da < reach {
                return Some(i as usize);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sea() -> Sea {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../build/floatees/assets");
        let c = toy_kit::gpu::textures::decode(
            &std::fs::read(dir.join("ocean-currents.png")).unwrap(),
            4,
        )
        .unwrap();
        let w = std::fs::read(dir.join("floatees-wind.bin")).unwrap();
        let m = toy_kit::gpu::textures::decode(
            &std::fs::read(dir.join("floatees-sea.png")).unwrap(),
            4,
        )
        .unwrap();
        Sea::new(&c.data, c.width as usize, &w, &m.data, m.width as usize).unwrap()
    }

    /// Left alone the sea stays alive: from the opening's autumn of 1992 to the storm again, most of the toys
    /// are still afloat (beached ones go back out), and the coast holds some. By hand (it needs the assets):
    /// cargo test --release -p floatees -- --ignored stays_alive --nocapture
    #[test]
    #[ignore = "needs the assets: tools/toys/assets.py floatees --link"]
    fn stays_alive() {
        let sea = sea();
        let mut s = Spill::new();
        let r = Rules {
            wind: true,
            shores: true,
            rafts: true,
        };
        for day in 0..1090 {
            for _ in 0..8 {
                s.step(&sea, STEP, r, &[]);
            }
            let c = s.census();
            if day % 30 == 0 || day == 1089 {
                println!("day {day}: afloat {} ashore {}", c[0], c[1]);
            }
            if day >= 272 {
                assert!(c[0] * 10 >= COUNT * 3, "day {day}: only {} afloat", c[0]);
                assert!(
                    day < 400 || c[1] * 50 >= COUNT,
                    "day {day}: only {} ashore",
                    c[1]
                );
            }
        }
    }

    #[test]
    #[ignore = "a timing, by hand: cargo test --release -p floatees -- --ignored step_cost --nocapture"]
    fn step_cost() {
        let sea = sea();
        let mut s = Spill::new();
        let r0 = Rules {
            wind: true,
            shores: true,
            rafts: true,
        };
        for _ in 0..272 {
            s.step(&sea, 1.0, r0, &[]);
        }
        let r = Rules {
            wind: true,
            shores: true,
            rafts: true,
        };
        let toys = vec![(178.0, 44.0); 40];
        let t0 = std::time::Instant::now();
        for _ in 0..40 {
            let t1 = std::time::Instant::now();
            s.step(&sea, STEP, r, &toys);
            print!("{:.1} ", t1.elapsed().as_secs_f64() * 1000.0);
        }
        println!(
            "step: {:.2} ms {:?}",
            t0.elapsed().as_secs_f64() * 1000.0 / 40.0,
            s.census()
        );
    }
}
