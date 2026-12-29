//! The river: berembang trees (*Sonneratia caseolaris*) along the far bank of the Selangor River at
//! Kampung Kuantan, and the Pteroptyx males perched on them, each a clock that flashes when it runs out
//! (about three times a second). A flash seen nudges a watcher's clock: one that has just flashed waits a
//! little, one about to flash goes a little sooner (a phase response), so a tree falls into one rhythm in a
//! few flashes. A firefly sees only those near it, so trees apart keep rhythms of their own; a firefly that
//! flies to another tree and flashes there carries its rhythm with it (the players' taps, `pulse`).
//!
//! A night is a round: dusk, about eighty seconds of flashing, dawn. The river flashing as one before dawn
//! wins the night (`won`), and the trees are laid out again, one more of them, for the next.

use std::f32::consts::TAU;

/// The mean time between flashes (s): "up to 4 times per second" (SOURCES.md), here a little under three.
pub const PERIOD: f32 = 0.36;
/// A firefly's own clock alone: a little quicker, since a tree's flashes, each holding back those that have
/// just flashed, slow the whole tree to `PERIOD` (river_tests.rs holds it there).
const FREE_PERIOD: f32 = 0.3;
/// How long a flash stays lit (s).
pub const FLASH_S: f32 = 0.12;
/// How far a firefly sees another's flash among the leaves (world units: the river's width is 1).
pub const SEE: f32 = 0.032;
/// How far a player's flash is seen (a firefly in the open, flashing on the leaves' edge), and how many
/// perched fireflies' worth it counts (invented: a player is one firefly made stronger, so a finger matters).
pub const PLAYER_SEE: f32 = 0.07;
pub const PLAYER_WEIGHT: f32 = 0.3;
/// The world's waterline (world y, down from the top of the tallest crown's band).
pub const WATER: f32 = 0.62;
/// A night's length from dusk to full day (s), its dawn's last part, and the day's pause before the next.
pub const NIGHT_S: f32 = 84.0;
pub const DAWN_S: f32 = 12.0;
pub const DAY_S: f32 = 4.0;
/// The dusk a night opens with: the sky going dark, the fireflies coming out.
pub const DUSK_S: f32 = 5.0;
/// The river is one when its order holds this high for this long.
pub const ONE: f32 = 0.9;
const ONE_HOLD: f32 = 1.5;
/// After a night is won, dawn comes this soon.
const WON_TO_DAWN: f32 = 10.0;
/// Between one night and the next the boat moves on along the river: the trees slide off this far (world
/// units, the river's width 1) through the day's pause, and the next night's come in from as far the other
/// side through its first seconds.
pub const PAN: f32 = 1.3;
const ARRIVE_S: f32 = 3.2;

fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The rules as switches (`Toy::switches`): off, the first leaves every clock its own; the second lets every
/// firefly see the whole river.
pub const RULES: [&str; 2] = ["Nudge toward flashes", "See only nearby"];

/// How strongly a flash seen nudges: the tree's whole neighbourhood flashing at once moves a clock this
/// much of its phase response.
const PULL: f32 = 0.8;
/// The whole river's flashes, seen from afar: faint when sight is near (they hold a won river together),
/// strong when everyone sees everyone.
const FAR: f32 = 0.003;
const FAR_ALL: f32 = 0.9;
const FAR_WON: f32 = 0.35;
/// Fireflies per unit area of crown.
const DENSITY: f32 = 6500.0;
/// The most fireflies a river holds (memory and frame cost are bounded by it).
pub const MOST_FLIES: usize = 2400;
/// The most trees.
pub const MOST_TREES: usize = 5;
/// Quarter-crowns: the patches whose rhythm the keeper shares (net.rs).
pub const PATCHES_A_TREE: usize = 4;

/// A small, seeded random stream (splitmix64).
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// 0..1.
    pub fn f(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1.
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// One leaf mass of a crown: a centre and radii (world units).
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    pub c: [f32; 2],
    pub r: [f32; 2],
}

/// A berembang tree: its trunk's foot at the water, the crown's leaf masses, and its own mean pace.
#[derive(Clone, Debug)]
pub struct Tree {
    pub foot: [f32; 2],
    pub crown: [f32; 2],
    pub reach: [f32; 2],
    pub blobs: Vec<Blob>,
    pub rate: f32,
    pub seed: u64,
}

/// One perched male.
#[derive(Clone, Copy, Debug)]
pub struct Fly {
    pub p: [f32; 2],
    /// Its clock: 0 just flashed, 1 flashes.
    pub phase: f32,
    pub rate: f32,
    /// Seconds since its last flash.
    pub lit: f32,
    pub tree: u8,
    pub patch: u8,
    /// When in the dusk it comes out (s), and how bright it flashes (0..1).
    pub out: f32,
}

pub struct River {
    pub trees: Vec<Tree>,
    pub flies: Vec<Fly>,
    /// Each fly's neighbours within `SEE`: `near[start[i]..start[i + 1]]`.
    near: Vec<u32>,
    start: Vec<u32>,
    kick: Vec<f32>,
    flashed: Vec<u32>,
    /// The rules (`RULES`), on or off.
    pub on: [bool; 2],
    /// Which night (0 the first), the layout's seed, and seconds since its dusk.
    pub night: u32,
    pub seed: u64,
    pub age: f32,
    /// How ordered the river is (0..1: one rhythm is 1), and for how long it has been past `ONE`.
    pub order: f32,
    /// The river's mean clock (0..1: its fireflies flash, together, as it comes round).
    pub mean: f32,
    held: f32,
    /// When in the night the river became one (s), if it has.
    pub won_at: Option<f32>,
    /// Nights won, and whether one was just won (taken by the toy).
    pub stars: u32,
    pub just_won: bool,
    /// Flies that flashed this step in each tree (for the sound), and the river's in all.
    pub tree_flashes: [u32; MOST_TREES],
    pub flashes: u32,
    /// How long ago in this step each tree's flashes came, on average (s), and the river's (last).
    ago: [f32; MOST_TREES + 1],
    /// Flies on each tree.
    pub tree_flies: [u32; MOST_TREES],
}

/// The phase response: a watcher that has just flashed waits (negative), one about to flash hurries.
pub fn prc(phase: f32) -> f32 {
    -(TAU * phase).sin() / TAU
}

/// `x` into 0..1.
pub fn wrap(x: f32) -> f32 {
    let w = x - x.floor();
    if w.is_finite() && w < 1.0 {
        w
    } else {
        0.0
    }
}

/// A clock nudged by `dp`: held back no further than its last flash (it can't flash twice), hurried at
/// most to its next.
fn nudged(phase: f32, dp: f32) -> f32 {
    let p = phase + dp.clamp(-0.45, 0.45);
    if p.is_finite() {
        p.clamp(0.0, 0.9999)
    } else {
        0.0
    }
}

/// The shortest way round from `a` to `b` on the clock (-0.5..0.5).
pub fn toward(a: f32, b: f32) -> f32 {
    wrap(b - a + 0.5) - 0.5
}

fn inside(b: &Blob, p: [f32; 2]) -> bool {
    let dx = (p[0] - b.c[0]) / b.r[0];
    let dy = (p[1] - b.c[1]) / b.r[1];
    dx * dx + dy * dy <= 1.0
}

/// How many trees a night has.
pub fn trees_on(night: u32) -> usize {
    (3 + night as usize).min(MOST_TREES)
}

fn tree_at(rng: &mut Rng, cx: f32, half: f32, rate: f32) -> Tree {
    let seed = rng.bits();
    let rx = half * (0.86 + 0.1 * rng.f());
    let ry = rx * (1.15 + 0.2 * rng.f());
    let trunk = 0.1 + 0.07 * rng.f();
    let cy = WATER - trunk - ry * 0.75;
    let n = 8 + (rng.f() * 4.0) as usize;
    let mut blobs = Vec::with_capacity(n);
    for k in 0..n {
        // leaf masses through the crown, the outer ones lower: a broad crown whose edges droop to the water
        let u = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0) * 0.95 + rng.s() * 0.08;
        let v = rng.s() * (1.0 - u * u).max(0.0).sqrt();
        let c = [cx + u * rx * 0.74, cy + v * ry * 0.62 + u * u * ry * 0.32];
        let r = rx * (0.28 + 0.1 * rng.f());
        blobs.push(Blob {
            c,
            r: [r, r * (0.75 + 0.15 * rng.f())],
        });
    }
    Tree {
        foot: [cx + rng.s() * rx * 0.08, WATER],
        crown: [cx, cy],
        reach: [rx, ry],
        blobs,
        rate,
        seed,
    }
}

impl River {
    pub fn new(night: u32, seed: u64) -> River {
        let mut r = River {
            trees: Vec::new(),
            flies: Vec::new(),
            near: Vec::new(),
            start: Vec::new(),
            kick: Vec::new(),
            flashed: Vec::new(),
            on: [true; 2],
            night,
            seed,
            age: 0.0,
            order: 0.0,
            mean: 0.0,
            held: 0.0,
            won_at: None,
            stars: 0,
            just_won: false,
            tree_flashes: [0; MOST_TREES],
            flashes: 0,
            tree_flies: [0; MOST_TREES],
            ago: [0.0; MOST_TREES + 1],
        };
        r.lay_out(night, seed);
        r
    }

    /// The trees and their fireflies for this night, from its seed: each tree already flashing roughly as
    /// one, each in its own rhythm.
    pub fn lay_out(&mut self, night: u32, seed: u64) {
        self.night = night;
        self.seed = seed;
        let mut rng = Rng(seed ^ (night as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
        let k = trees_on(night);
        let span = 0.9 / k as f32;
        let gap = SEE * 1.7;
        self.trees.clear();
        for i in 0..k {
            let cx = 0.05 + span * (i as f32 + 0.5) + rng.s() * span * 0.06;
            // each tree's pace a little its own (a few tenths of a per cent), so trees apart drift
            let rate = 1.0 / FREE_PERIOD * (1.0 + rng.s() * 0.003);
            self.trees
                .push(tree_at(&mut rng, cx, ((span - gap) * 0.5).min(0.13), rate));
        }
        self.flies.clear();
        for (t, tree) in self.trees.iter().enumerate() {
            let area = std::f32::consts::PI * tree.reach[0] * tree.reach[1] * 1.6;
            let want = ((area * DENSITY) as usize).min(MOST_FLIES / k);
            let phase0 = rng.f();
            let mut tries = 0;
            let mut made = 0;
            while made < want && tries < want * 8 {
                tries += 1;
                let b = tree.blobs[(rng.f() * tree.blobs.len() as f32) as usize % tree.blobs.len()];
                let p = [b.c[0] + rng.s() * b.r[0], b.c[1] + rng.s() * b.r[1]];
                if !inside(&b, p) {
                    continue;
                }
                let a = (p[1] - tree.crown[1]).atan2(p[0] - tree.crown[0]);
                let patch = ((wrap(a / TAU + 0.125) * PATCHES_A_TREE as f32) as usize)
                    .min(PATCHES_A_TREE - 1);
                self.flies.push(Fly {
                    p,
                    phase: wrap(phase0 + rng.s() * 0.18),
                    rate: tree.rate * (1.0 + rng.s() * 0.03),
                    lit: 9.0,
                    tree: t as u8,
                    patch: (t * PATCHES_A_TREE + patch) as u8,
                    out: DUSK_S * 0.4 + rng.f() * 3.0,
                });
                made += 1;
            }
        }
        self.tree_flies = [0; MOST_TREES];
        for f in &self.flies {
            self.tree_flies[(f.tree as usize).min(MOST_TREES - 1)] += 1;
        }
        self.link();
        self.age = 0.0;
        self.order = 0.0;
        self.held = 0.0;
        self.won_at = None;
    }

    /// Each fly's neighbours within sight, through a grid of cells `SEE` wide.
    fn link(&mut self) {
        let n = self.flies.len();
        let cells = (1.0 / SEE).ceil() as usize + 1;
        let cell = |p: [f32; 2]| {
            let x = ((p[0] / SEE).max(0.0) as usize).min(cells - 1);
            let y = ((p[1] / SEE).max(0.0) as usize).min(cells - 1);
            (x, y)
        };
        let mut grid: Vec<Vec<u32>> = vec![Vec::new(); cells * cells];
        for (i, f) in self.flies.iter().enumerate() {
            let (x, y) = cell(f.p);
            grid[y * cells + x].push(i as u32);
        }
        self.near.clear();
        self.start.clear();
        for f in &self.flies {
            self.start.push(self.near.len() as u32);
            let (x, y) = cell(f.p);
            for gy in y.saturating_sub(1)..(y + 2).min(cells) {
                for gx in x.saturating_sub(1)..(x + 2).min(cells) {
                    for &j in &grid[gy * cells + gx] {
                        let g = &self.flies[j as usize];
                        let d = (g.p[0] - f.p[0]).hypot(g.p[1] - f.p[1]);
                        if d > 0.0 && d < SEE {
                            self.near.push(j);
                        }
                    }
                }
            }
        }
        self.start.push(self.near.len() as u32);
        self.kick = vec![0.0; n];
        self.flashed = Vec::with_capacity(n);
    }

    /// How bright the fireflies flash now: rising through the dusk's first seconds, gone by full day.
    pub fn light(&self) -> f32 {
        let dawn = ((self.age - (NIGHT_S - DAWN_S)) / DAWN_S).clamp(0.0, 1.0);
        1.0 - dawn * dawn
    }

    /// 0 at night, 1 by day: falling through the dusk, rising through the dawn.
    pub fn dawn(&self) -> f32 {
        let dusk = (1.0 - self.age / DUSK_S).clamp(0.0, 1.0);
        let dawn = ((self.age - (NIGHT_S - DAWN_S)) / DAWN_S).clamp(0.0, 1.0);
        dusk.max(dawn)
    }

    /// How far the boat has carried the view along the river (world units): the trees slide off through
    /// the day's pause, and the next night's slide in (`PAN`).
    pub fn pan(&self) -> f32 {
        let leave = (self.age - NIGHT_S) / DAY_S;
        let arrive = 1.0 - self.age / ARRIVE_S;
        PAN * (ease(arrive) - ease(leave))
    }

    /// The boat's whole way along the river since the first night (world units), going on smoothly from
    /// one night into the next (the far bank and its trees move by it).
    pub fn travel(&self) -> f32 {
        self.night.min(10_000) as f32 * 2.0 * PAN - self.pan()
    }

    /// Seconds since the river became one, if it has this night.
    pub fn won_for(&self) -> Option<f32> {
        self.won_at.map(|w| (self.age - w).max(0.0))
    }

    /// Whether the night is over and the next should be laid out (the day's pause past).
    pub fn day_over(&self) -> bool {
        self.age > NIGHT_S + DAY_S
    }

    /// A firefly flew to `p` and flashed there, `late` seconds ago (a friend's, as it reached here): the
    /// fireflies that saw it are nudged as they would have been then.
    pub fn pulse(&mut self, p: [f32; 2], late: f32) {
        if !self.on[0] || !p[0].is_finite() || !p[1].is_finite() {
            return;
        }
        let late = late.clamp(0.0, 1.0);
        // the tree it flashed in sees it whole, as each sees its own crown; the nearest leaves most
        let tree = self.tree_near(p);
        for i in 0..self.flies.len() {
            let f = self.flies[i];
            if self.age < f.out {
                continue;
            }
            let d = (f.p[0] - p[0]).hypot(f.p[1] - p[1]);
            let near = (1.0 - (d / PLAYER_SEE).powi(2)).max(0.0);
            let w = if Some(f.tree as usize) == tree {
                0.5 + 0.5 * near
            } else {
                near
            };
            if w <= 0.0 {
                continue;
            }
            let then = wrap(f.phase - f.rate * late);
            let dp = PULL * PLAYER_WEIGHT * w * prc(then);
            self.flies[i].phase = nudged(f.phase, dp);
        }
    }

    /// Time moves `dt` seconds, in steps of at most a 120th of a second, so every phone keeps the same
    /// time whatever its frame rate.
    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let n = (dt * 120.0).ceil().max(1.0);
        let mut all = [0; MOST_TREES];
        let mut flashes = 0;
        for _ in 0..n as usize {
            self.step_once(dt / n);
            for (a, f) in all.iter_mut().zip(self.tree_flashes) {
                *a += f;
            }
            flashes += self.flashes;
        }
        self.tree_flashes = all;
        self.flashes = flashes;
        self.measure(dt);
    }

    fn step_once(&mut self, dt: f32) {
        self.age += dt;
        self.flashed.clear();
        self.tree_flashes = [0; MOST_TREES];
        let flashing = self.light() > 0.02;
        for (i, f) in self.flies.iter_mut().enumerate() {
            f.lit += dt;
            f.phase += f.rate * dt;
            if f.phase >= 1.0 {
                f.phase = wrap(f.phase);
                if flashing && self.age >= f.out {
                    // (flashed this long ago, within the step)
                    f.lit = f.phase / f.rate;
                    self.flashed.push(i as u32);
                }
            }
        }
        self.flashes = self.flashed.len() as u32;
        self.ago = [0.0; MOST_TREES + 1];
        for &j in &self.flashed {
            let f = &self.flies[j as usize];
            let t = (f.tree as usize).min(MOST_TREES - 1);
            self.tree_flashes[t] += 1;
            self.ago[t] += f.lit;
            self.ago[MOST_TREES] += f.lit;
        }
        for t in 0..MOST_TREES {
            self.ago[t] /= self.tree_flashes[t].max(1) as f32;
        }
        self.ago[MOST_TREES] /= self.flashes.max(1) as f32;
        if self.on[0] {
            self.nudge();
        }
    }

    /// Every flash seen nudges its watchers' clocks.
    fn nudge(&mut self) {
        if self.flashed.is_empty() {
            return;
        }
        for k in self.kick.iter_mut() {
            *k = 0.0;
        }
        for &j in &self.flashed {
            let (a, b) = (
                self.start[j as usize] as usize,
                self.start[j as usize + 1] as usize,
            );
            for &i in &self.near[a..b] {
                self.kick[i as usize] += 1.0;
            }
        }
        let far = if !self.on[1] {
            FAR_ALL
        } else if self.won_at.is_some() {
            FAR_WON
        } else {
            FAR
        };
        let seen_far = self.flashed.len() as f32 / self.flies.len().max(1) as f32;
        let mut in_tree = [0.0f32; MOST_TREES];
        for (t, n) in in_tree.iter_mut().enumerate() {
            *n = self.tree_flashes[t] as f32 / self.tree_flies[t].max(1) as f32;
        }
        for i in 0..self.flies.len() {
            let n = (self.start[i + 1] - self.start[i]) as f32;
            let local = if self.on[1] && n > 0.0 {
                // the nearest leaves most, the rest of its own crown less
                0.5 * self.kick[i] / n
                    + 0.5 * in_tree[(self.flies[i].tree as usize).min(MOST_TREES - 1)]
            } else {
                0.0
            };
            if self.age < self.flies[i].out {
                continue;
            }
            // each nudge as the watcher's clock stood when the flashes came (their mean moment in the step),
            // so the river keeps the same time whatever the frame rate
            let f = &mut self.flies[i];
            let t = (f.tree as usize).min(MOST_TREES - 1);
            let here = prc(wrap(f.phase - f.rate * self.ago[t]));
            let there = prc(wrap(f.phase - f.rate * self.ago[MOST_TREES]));
            let dp = local * PULL * here + seen_far * far * 4.0 * there;
            f.phase = nudged(f.phase, dp);
        }
    }

    /// The river's order (how nearly all its clocks agree), and the night won once it holds.
    fn measure(&mut self, dt: f32) {
        let (mut c, mut s, mut n) = (0.0f32, 0.0f32, 0.0f32);
        for f in &self.flies {
            if self.age >= f.out {
                c += (TAU * f.phase).cos();
                s += (TAU * f.phase).sin();
                n += 1.0;
            }
        }
        self.order = if n > 0.0 { c.hypot(s) / n } else { 0.0 };
        self.mean = wrap(s.atan2(c) / TAU);
        let night = self.light() > 0.5;
        if self.won_at.is_none() && night && self.order >= ONE {
            self.held += dt;
            if self.held >= ONE_HOLD {
                // dawn comes on soon after
                self.age = self.age.max(NIGHT_S - DAWN_S - WON_TO_DAWN);
                self.won_at = Some(self.age);
                // a night won with every rule on earns its star
                if self.on.iter().all(|o| *o) {
                    self.stars += 1;
                    self.just_won = true;
                }
            }
        } else if self.order < ONE {
            self.held = 0.0;
        }
    }

    /// Each patch's mean phase and how ordered it is (net.rs shares them).
    pub fn patches(&self) -> Vec<(f32, f32)> {
        let np = self.trees.len() * PATCHES_A_TREE;
        let mut acc = vec![(0.0f32, 0.0f32, 0.0f32); np];
        for f in &self.flies {
            if let Some(a) = acc.get_mut(f.patch as usize) {
                a.0 += (TAU * f.phase).cos();
                a.1 += (TAU * f.phase).sin();
                a.2 += 1.0;
            }
        }
        acc.iter()
            .map(|(c, s, n)| {
                if *n > 0.0 {
                    (wrap(s.atan2(*c) / TAU), c.hypot(*s) / n)
                } else {
                    (0.0, 0.0)
                }
            })
            .collect()
    }

    /// Pulls each patch toward the phase the keeper says it has now (`aim`: patch, phase), by `k` of the way.
    pub fn agree(&mut self, aim: &[(usize, f32)], k: f32) {
        let mine = self.patches();
        let mut d = vec![0.0f32; mine.len()];
        for &(p, ph) in aim {
            if let Some(m) = mine.get(p) {
                if m.1 > 0.5 && ph.is_finite() {
                    d[p] = toward(m.0, ph) * k.clamp(0.0, 1.0);
                }
            }
        }
        for f in self.flies.iter_mut() {
            if let Some(dp) = d.get(f.patch as usize) {
                f.phase = wrap(f.phase + dp);
            }
        }
    }

    /// The tree a point is in or nearest (world units), if within reach of one.
    pub fn tree_near(&self, p: [f32; 2]) -> Option<usize> {
        self.trees
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let dx = (p[0] - t.crown[0]) / (t.reach[0] * 1.3);
                let dy = (p[1] - t.crown[1]) / (t.reach[1] * 1.6);
                (i, dx * dx + dy * dy)
            })
            .filter(|(_, d)| *d < 1.6)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Whether tree `t`'s fireflies agree among themselves (0..1).
    pub fn tree_order(&self, t: usize) -> f32 {
        let (mut c, mut s, mut n) = (0.0f32, 0.0f32, 0.0f32);
        for f in self.flies.iter().filter(|f| f.tree as usize == t) {
            c += (TAU * f.phase).cos();
            s += (TAU * f.phase).sin();
            n += 1.0;
        }
        if n > 0.0 {
            c.hypot(s) / n
        } else {
            0.0
        }
    }
}

#[cfg(test)]
#[path = "river_tests.rs"]
mod tests;
