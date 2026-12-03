//! The spring field: a grid of cells over Dallol's salt (one is about half a metre), each with the
//! salt's height, the brine standing on it, when its salt was laid down and when its brine welled up
//! (their ages are their colours, `colour.rs`).
//!
//! Brine at about 108 °C wells up at the springs and runs downhill from cell to cell, filling each
//! pool behind its rim and spilling over the lowest lip to the next; where it runs thin and fast over a
//! lip, and where it evaporates, its salt falls out almost at once (Kotopoulou et al. 2018): so the
//! springs build cones and chimneys round themselves and the runs build up the rims that dam the pools.
//! Gas (mostly CO2) comes up with it and bursts at the springs. A spring whose head can't lift its brine
//! over its own chimney, or that has run its time, goes dry, and another opens nearby ("in the range of
//! days", here in a minute or so).

use crate::vent::Vent;
use crate::view::{self, GD, GW};

/// The rules, as their switches name them.
pub const RULES: [&str; 3] = [
    "Salt falls out as it cools",
    "Iron rusts in the air",
    "Gas rises with the brine",
];
pub const DEPOSIT: usize = 0;
pub const RUST: usize = 1;
pub const BUBBLES: usize = 2;

/// The simulation's step (s): 30 a second.
pub const STEP: f32 = 1.0 / 30.0;
/// The most flying drops (a geyser's).
const MOST_DROPS: usize = 420;
/// How much of a height difference a cell passes to a lower neighbour each step.
const FLOW: f32 = 0.22;
/// Brine lost to the air each second, and the salt it leaves (a share of what evaporates).
const EVAPORATE: f32 = 0.006;
const SALT_OF_EVAPORATED: f32 = 0.5;
/// Salt laid at a lip, a share of the brine running over it, while it is hot.
const LIP: f32 = 0.03;
/// Fresh salt this thick makes a cell's surface new (white again).
const FRESH: f32 = 0.04;
/// A pristine plain's salt: never touched by the springs (its `born`).
pub const PLAIN: f32 = f32::NEG_INFINITY;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A bubble burst on the screen at (x, y), `size` 0..1.
    Pop { x: f32, y: f32, size: f32 },
    /// A spring's chimney rose.
    Grow { x: f32 },
    /// A spring opened.
    Open { x: f32 },
    /// A spring went dry.
    Dry { x: f32 },
    /// A held spring threw its brine up.
    Geyser { x: f32 },
    /// A foot broke the wet crust.
    Crunch { x: f32 },
}

/// A drop in flight: the cell it is over, its height, and its rise (height units a second).
#[derive(Clone, Copy)]
pub struct Drop {
    pub gx: f32,
    pub j: f32,
    pub h: f32,
    pub vx: f32,
    pub vj: f32,
    pub vh: f32,
    pub born: f32,
}

pub struct Field {
    /// The salt's height (units; the plain is 0, a unit about a third of a metre).
    pub height: Vec<f32>,
    /// The brine standing on it (units deep).
    pub brine: Vec<f32>,
    /// When the salt's surface was laid down (s of `t`; `PLAIN` for the untouched plain).
    pub born: Vec<f32>,
    /// When its brine welled up, on average (s of `t`).
    pub welled: Vec<f32>,
    /// Salt laid since the surface was last made new.
    laid: Vec<f32>,
    /// Brine run out of each cell this step (for the lips).
    out: Vec<f32>,
    moved: Vec<f32>,
    moved_age: Vec<f32>,
    /// The land as it was laid, cell by cell (`land::ground`).
    pub ground: Vec<crate::land::Ground>,
    /// The seed the land was laid from (the far terraces follow it too).
    pub seed: u32,
    pub vents: Vec<Vent>,
    pub drops: Vec<Drop>,
    pub events: Vec<Event>,
    pub on: [bool; 3],
    pub t: f32,
    pub tick: u32,
    pub rng: u32,
    acc: f32,
    pub next_open: f32,
    /// The cell the guide stands on: no spring opens by itself within a few cells of it.
    pub keep_clear: (f32, f32),
}

#[inline]
pub fn at(gx: usize, j: usize) -> usize {
    j * GW + gx
}

impl Field {
    pub fn empty(seed: u32) -> Field {
        let n = GW * GD;
        Field {
            height: vec![0.0; n],
            brine: vec![0.0; n],
            born: vec![PLAIN; n],
            welled: vec![0.0; n],
            laid: vec![0.0; n],
            out: vec![0.0; n],
            moved: vec![0.0; n],
            moved_age: vec![0.0; n],
            ground: Vec::with_capacity(n),
            seed,
            vents: Vec::with_capacity(8),
            drops: Vec::with_capacity(MOST_DROPS),
            events: Vec::with_capacity(64),
            on: [true; 3],
            t: 0.0,
            tick: 0,
            rng: seed | 1,
            acc: 0.0,
            next_open: 20.0,
            keep_clear: (-99.0, -99.0),
        }
    }

    pub fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The top of whatever stands at a cell: salt and the brine on it.
    pub fn top(&self, gx: usize, j: usize) -> f32 {
        let i = at(gx.min(GW - 1), j.min(GD - 1));
        self.height[i] + self.brine[i]
    }

    /// Runs the field on by `dt` seconds, in whole steps.
    pub fn advance(&mut self, dt: f32) {
        self.acc = (self.acc + dt).min(0.2);
        while self.acc >= STEP {
            self.acc -= STEP;
            self.step();
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        self.t += STEP;
        crate::vent::run(self);
        self.fly();
        self.flow();
        self.lay();
    }

    /// Brine runs to lower neighbours, each cell sharing what it has among them by how much lower
    /// they stand; its age goes with it, mixed by amount.
    fn flow(&mut self) {
        self.moved.iter_mut().for_each(|m| *m = 0.0);
        self.moved_age.iter_mut().for_each(|m| *m = 0.0);
        self.out.iter_mut().for_each(|m| *m = 0.0);
        for j in 0..GD {
            for gx in 0..GW {
                self.share(gx, j);
            }
        }
        for i in 0..GW * GD {
            let add = self.moved[i];
            if add <= 0.0 {
                continue;
            }
            let have = self.brine[i];
            let age = self.moved_age[i] / add;
            self.welled[i] = if have > 1e-4 {
                (self.welled[i] * have + age * add) / (have + add)
            } else {
                age
            };
            self.brine[i] = have + add;
        }
    }

    fn share(&mut self, gx: usize, j: usize) {
        let i = at(gx, j);
        let w = self.brine[i];
        if w <= 1e-4 {
            return;
        }
        let s = self.height[i] + w;
        let mut drops = [(0usize, 0.0f32); 4];
        let mut total = 0.0;
        for (k, (dx, dj)) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().enumerate() {
            let (nx, nj) = (gx as i32 + dx, j as i32 + dj);
            if nx < 0 || nj < 0 || nx >= GW as i32 || nj >= GD as i32 {
                // the field's edge: the terraces beyond it, as they were laid; what runs there is lost
                let g = crate::land::ground(nx, nj, self.seed);
                let d = (s - g.height - g.brine).max(0.0);
                drops[k] = (usize::MAX, d);
                total += d;
                continue;
            }
            let n = at(nx as usize, nj as usize);
            let d = (s - self.height[n] - self.brine[n]).max(0.0);
            drops[k] = (n, d);
            total += d;
        }
        if total <= 1e-5 {
            return;
        }
        let give = (total * FLOW).min(w);
        let age = self.welled[i];
        for (n, d) in drops {
            if d <= 0.0 {
                continue;
            }
            let part = give * d / total;
            if n != usize::MAX {
                self.moved[n] += part;
                self.moved_age[n] += part * age;
            }
        }
        self.brine[i] -= give;
        self.out[i] += give;
    }

    /// Evaporation everywhere, and salt laid where the brine evaporates and where it runs thin over
    /// a lip, fastest while it is hot (near the spring).
    fn lay(&mut self) {
        let deposit = self.on[DEPOSIT];
        let t = self.t;
        for i in 0..GW * GD {
            let w = self.brine[i];
            if w <= 0.0 {
                continue;
            }
            let gone = (EVAPORATE * STEP).min(w);
            self.brine[i] = w - gone;
            if !deposit {
                continue;
            }
            let hot = (1.0 - (t - self.welled[i]) / 20.0).clamp(0.0, 1.0);
            let thin = (1.0 - w / 0.25).clamp(0.0, 1.0);
            let salt = gone * SALT_OF_EVAPORATED + LIP * self.out[i] * thin * (0.3 + hot);
            self.height[i] += salt;
            self.laid[i] += salt;
            if self.laid[i] >= FRESH {
                self.laid[i] = 0.0;
                self.born[i] = t;
            }
        }
    }

    /// The geyser's drops fly and land as brine.
    fn fly(&mut self) {
        let mut i = 0;
        while i < self.drops.len() {
            let mut d = self.drops[i];
            d.vh -= 34.0 * STEP;
            d.gx += d.vx * STEP;
            d.j += d.vj * STEP;
            d.h += d.vh * STEP;
            let Some((gx, j)) = view::on_grid(d.gx, d.j) else {
                self.drops.swap_remove(i);
                continue;
            };
            let k = at(gx, j);
            if d.vh < 0.0 && d.h <= self.height[k] + self.brine[k] {
                let add = 0.02;
                let have = self.brine[k];
                self.welled[k] = (self.welled[k] * have + d.born * add) / (have + add);
                self.brine[k] = have + add;
                self.drops.swap_remove(i);
                continue;
            }
            self.drops[i] = d;
            i += 1;
        }
    }

    pub fn throw(&mut self, d: Drop) {
        if self.drops.len() < MOST_DROPS {
            self.drops.push(d);
        }
    }

    /// Brine poured onto a cell, new.
    pub fn pour(&mut self, gx: usize, j: usize, amount: f32) {
        let i = at(gx, j);
        let have = self.brine[i];
        self.welled[i] = if have > 1e-4 {
            (self.welled[i] * have + self.t * amount) / (have + amount)
        } else {
            self.t
        };
        self.brine[i] = have + amount;
    }

    /// Salt laid on a cell, new.
    pub fn build(&mut self, gx: usize, j: usize, amount: f32) {
        let i = at(gx, j);
        self.height[i] += amount;
        self.born[i] = self.t;
    }
}
