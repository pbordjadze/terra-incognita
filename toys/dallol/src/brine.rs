//! The spring field, a section through Dallol's salt at the Spectrum's own pixels (one is about ten
//! centimetres): air, salt, brine and gas, each pixel with the moment it was laid down or welled up
//! (its age is its colour, `colour.rs`).
//!
//! Brine at about 108 °C wells up a spring's pipe as far as its head lets it, spills, runs down and
//! pools; where it meets the air it cools and evaporates and its salt falls out almost at once
//! (Kotopoulou et al. 2018), fastest while it is hot, near the spring, and at a lip where it thins and
//! falls: so the vents build cones and chimneys round themselves and the runs build rims that dam pools.
//! Gas (mostly CO2) comes up with it and bursts at the top. A spring whose head can't lift its brine any
//! higher, or that has run its time, goes dry, and another opens nearby ("in the range of days", here
//! in a minute or so). Old salt crumbles where it stands in the air.

use crate::vent::Vent;

pub const W: usize = 256;
pub const H: usize = 136;
/// The section's top row on the Spectrum's screen.
pub const TOP: usize = 56;

pub const AIR: u8 = 0;
pub const SALT: u8 = 1;
pub const BRINE: u8 = 2;
pub const GAS: u8 = 3;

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
/// The most brine pixels the field holds before the springs ease off.
const MOST_BRINE: usize = 7000;
/// The most flying drops (a geyser's).
const MOST_DROPS: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A bubble burst at (x, y), `size` 0..1.
    Pop { x: f32, y: f32, size: f32 },
    /// A spring's cone rose a pixel.
    Grow { x: f32 },
    /// A spring opened.
    Open { x: f32 },
    /// A spring went dry.
    Dry { x: f32 },
    /// A held spring threw its brine up.
    Geyser { x: f32 },
    /// A thin crust broke under a foot.
    Crunch { x: f32 },
}

#[derive(Clone, Copy)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub born: f32,
}

pub struct Field {
    pub cells: Vec<u8>,
    /// When each pixel was laid down or welled up (s of `t`).
    pub born: Vec<f32>,
    /// The tick each pixel last moved in (so nothing moves twice a step).
    moved: Vec<u32>,
    pub vents: Vec<Vent>,
    pub drops: Vec<Drop>,
    pub events: Vec<Event>,
    pub on: [bool; 3],
    pub t: f32,
    tick: u32,
    pub rng: u32,
    pub brine: usize,
    acc: f32,
    /// Seconds until the field opens a spring of its own, when too few are running.
    pub next_open: f32,
    /// A column the field opens no spring of its own near (where the guide stands).
    pub keep_clear: f32,
}

#[inline]
pub fn at(x: usize, y: usize) -> usize {
    y * W + x
}

impl Field {
    pub fn empty(seed: u32) -> Field {
        Field {
            cells: vec![AIR; W * H],
            born: vec![0.0; W * H],
            moved: vec![0; W * H],
            vents: Vec::with_capacity(8),
            drops: Vec::with_capacity(MOST_DROPS),
            events: Vec::with_capacity(64),
            on: [true; 3],
            t: 0.0,
            tick: 1,
            rng: seed | 1,
            brine: 0,
            acc: 0.0,
            next_open: 6.0,
            keep_clear: -100.0,
        }
    }

    pub fn rand(&mut self) -> f32 {
        // xorshift32
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= W as i32 || y < 0 || y >= H as i32 {
            // beyond the sides the brine runs off; below is rock
            return if y >= H as i32 { SALT } else { AIR };
        }
        self.cells[at(x as usize, y as usize)]
    }

    pub fn set(&mut self, x: usize, y: usize, c: u8, born: f32) {
        let i = at(x, y);
        let was = self.cells[i];
        if was == BRINE {
            self.brine -= 1;
        }
        if c == BRINE {
            self.brine += 1;
        }
        self.cells[i] = c;
        self.born[i] = born;
    }

    /// The first pixel down column `x` that isn't air or gas (the surface), or H.
    pub fn surface(&self, x: usize) -> usize {
        let x = x.min(W - 1);
        (0..H)
            .find(|&y| matches!(self.cells[at(x, y)], SALT | BRINE))
            .unwrap_or(H)
    }

    /// The first salt down column `x`, under any brine.
    pub fn ground(&self, x: usize) -> usize {
        let x = x.min(W - 1);
        (0..H).find(|&y| self.cells[at(x, y)] == SALT).unwrap_or(H)
    }

    pub fn alive(&self) -> usize {
        self.vents.iter().filter(|v| v.alive).count()
    }

    /// Runs the field on by `dt` seconds, a fixed step at a time (at most four a call).
    pub fn advance(&mut self, dt: f32) {
        self.acc = (self.acc + dt.clamp(0.0, 0.2)).min(4.0 * STEP);
        while self.acc >= STEP {
            self.acc -= STEP;
            self.step();
        }
    }

    pub fn step(&mut self) {
        self.t += STEP;
        self.tick = self.tick.wrapping_add(1).max(1);
        crate::vent::run(self);
        self.fly();
        self.flow();
        self.lay();
        self.crumble();
        if self.tick.is_multiple_of(30) {
            self.bury();
        }
    }

    /// Salt buried two pixels from any air stops rusting: its oxygen comes only slowly, from the air
    /// (each such pixel's clock is held back a second, once a second).
    fn bury(&mut self) {
        for y in 0..H {
            for x in 0..W {
                let i = at(x, y);
                if self.cells[i] != SALT {
                    continue;
                }
                let (xi, yi) = (x as i32, y as i32);
                let open = [
                    (0, -1),
                    (0, -2),
                    (-1, 0),
                    (1, 0),
                    (-2, 0),
                    (2, 0),
                    (0, 1),
                    (-1, -1),
                    (1, -1),
                ]
                .iter()
                .any(|(dx, dy)| matches!(self.get(xi + dx, yi + dy), AIR | GAS));
                if !open {
                    self.born[i] += 1.0;
                }
            }
        }
    }

    /// The geyser's drops fly and land as brine.
    fn fly(&mut self) {
        let mut i = 0;
        while i < self.drops.len() {
            let mut d = self.drops[i];
            d.vy += 220.0 * STEP;
            let (nx, ny) = (d.x + d.vx * STEP, d.y + d.vy * STEP);
            let (cx, cy) = (nx.round() as i32, ny.round() as i32);
            let gone = cx < 0 || cx >= W as i32 || cy >= H as i32;
            let hit = !gone && cy >= 0 && self.get(cx, cy) != AIR;
            if gone || hit {
                let (lx, ly) = (d.x.round() as i32, d.y.round() as i32);
                if !gone && lx >= 0 && lx < W as i32 && ly >= 0 && self.get(lx, ly) == AIR {
                    self.set(lx as usize, ly as usize, BRINE, d.born);
                }
                self.drops.swap_remove(i);
                continue;
            }
            d.x = nx;
            d.y = ny;
            self.drops[i] = d;
            i += 1;
        }
    }

    pub fn throw(&mut self, d: Drop) {
        if self.drops.len() < MOST_DROPS {
            self.drops.push(d);
        }
    }

    fn swap(&mut self, a: usize, b: usize) {
        self.cells.swap(a, b);
        self.born.swap(a, b);
        self.moved[a] = self.tick;
        self.moved[b] = self.tick;
    }

    /// Brine falls and spreads, gas rises through it; what runs off the sides is gone.
    fn flow(&mut self) {
        let flip = self.tick & 1 == 0;
        for y in (0..H).rev() {
            for k in 0..W {
                let x = if flip { k } else { W - 1 - k };
                let i = at(x, y);
                if self.moved[i] == self.tick {
                    continue;
                }
                match self.cells[i] {
                    BRINE => self.run(x, y),
                    GAS => self.rise(x, y),
                    _ => {}
                }
            }
        }
    }

    fn run(&mut self, x: usize, y: usize) {
        let i = at(x, y);
        let (xi, yi) = (x as i32, y as i32);
        if y + 1 < H && self.cells[at(x, y + 1)] == AIR {
            self.swap(i, at(x, y + 1));
            return;
        }
        let dir: i32 = if self.rand() < 0.5 { -1 } else { 1 };
        for d in [dir, -dir] {
            let nx = xi + d;
            if nx < 0 || nx >= W as i32 {
                // off the edge of the section: it runs away down the dome
                if self.rand() < 0.5 {
                    self.set(x, y, AIR, 0.0);
                    return;
                }
                continue;
            }
            if self.get(nx, yi) == AIR && self.get(nx, yi + 1) == AIR {
                self.swap(i, at(nx as usize, y + 1));
                return;
            }
        }
        // sideways along a level, up to three pixels a step
        let mut to = xi;
        for s in 1..=3 {
            let nx = xi + dir * s;
            if nx < 0 || nx >= W as i32 {
                if self.rand() < 0.3 {
                    self.set(x, y, AIR, 0.0);
                    return;
                }
                break;
            }
            if self.get(nx, yi) != AIR {
                break;
            }
            to = nx;
            if self.get(nx, yi + 1) == AIR {
                break;
            }
        }
        if to != xi {
            self.swap(i, at(to as usize, y));
        }
    }

    fn rise(&mut self, x: usize, y: usize) {
        let i = at(x, y);
        let above = self.get(x as i32, y as i32 - 1);
        if above == BRINE {
            let j = at(x, y - 1);
            self.swap(i, j);
            return;
        }
        if above == AIR || y == 0 {
            // it reaches the air and bursts
            let depth = self.t - self.born[i];
            self.cells[i] = AIR;
            let size = (0.25 + depth * 0.4).min(1.0);
            self.events.push(Event::Pop {
                x: x as f32,
                y: y as f32,
                size,
            });
            return;
        }
        // under salt: it works sideways through the brine, or dissolves into it
        let dir: i32 = if self.rand() < 0.5 { -1 } else { 1 };
        let nx = x as i32 + dir;
        if self.get(nx, y as i32) == BRINE {
            self.swap(i, at(nx as usize, y));
        } else if self.rand() < 0.05 {
            self.cells[i] = BRINE;
            self.brine += 1;
        }
    }

    /// Where brine meets the air, its salt falls out (fastest hot, near the spring, and at a lip) or it
    /// evaporates.
    fn lay(&mut self) {
        let deposit = self.on[DEPOSIT];
        let t = self.t;
        for y in 0..H {
            for x in 0..W {
                let i = at(x, y);
                if self.cells[i] != BRINE {
                    continue;
                }
                let (xi, yi) = (x as i32, y as i32);
                let air = [(0, -1), (-1, 0), (1, 0), (0, 1)]
                    .iter()
                    .filter(|(dx, dy)| self.get(xi + dx, yi + dy) == AIR)
                    .count() as f32;
                if air == 0.0 {
                    continue;
                }
                let hot = (-(t - self.born[i]) / 5.0).exp();
                let lip = self.get(xi, yi + 1) != AIR
                    && ((self.get(xi - 1, yi) == AIR && self.get(xi - 1, yi + 1) == AIR)
                        || (self.get(xi + 1, yi) == AIR && self.get(xi + 1, yi + 1) == AIR));
                // falling brine hardly has time to drop its salt; resting brine and lips do
                let resting = self.get(xi, yi + 1) != AIR;
                let mut p = 0.0;
                if deposit && (resting || lip) && !crate::vent::in_pipe(&self.vents, x, y) {
                    p = 0.004 * air * (0.25 + 1.5 * hot) * if lip { 6.0 } else { 1.0 };
                }
                let r = self.rand();
                if r < p {
                    self.set(x, y, SALT, t);
                } else if r < p + 0.0025 * air + if deposit { 0.0 } else { 0.004 } {
                    self.set(x, y, AIR, 0.0);
                }
            }
        }
    }

    /// Old salt standing in the air crumbles; salt with nothing under it falls.
    fn crumble(&mut self) {
        let t = self.t;
        for _ in 0..400 {
            let x = (self.rand() * W as f32) as usize % W;
            let y = (self.rand() * H as f32) as usize % H;
            let i = at(x, y);
            if self.cells[i] != SALT {
                continue;
            }
            let (xi, yi) = (x as i32, y as i32);
            let below = self.get(xi, yi + 1);
            if below == AIR && self.get(xi - 1, yi + 1) == AIR && self.get(xi + 1, yi + 1) == AIR {
                self.swap(i, at(x, y + 1));
                continue;
            }
            let age = t - self.born[i];
            if age > 120.0 && self.get(xi, yi - 1) == AIR && self.rand() < 0.08 {
                self.set(x, y, AIR, 0.0);
            }
        }
    }

    /// Whether the field holds as much brine as it may.
    pub fn full(&self) -> bool {
        self.brine >= MOST_BRINE
    }
}
