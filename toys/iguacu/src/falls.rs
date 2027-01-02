//! The falls and the swifts. Lengths are in screen widths (x 0..1 across, y 0..`a` down), seconds are
//! seconds.
//!
//! The falls are a row of columns (`NC`), each pouring `q` (1 an ordinary day's water) between rock
//! islands that pour nothing; a held finger swells the columns under it, and the swell drains away when
//! it lets go. Behind the curtain is the wet rock with its ledges (`Slot`s), and on the islands' open
//! faces a few more.
//!
//! The falls are the Garganta do Diabo's U seen from its open end: the far middle of the horseshoe high
//! on the screen and short (far away), its arms coming forward down both sides and falling further
//! (`lip_at`, `base_at`, `near`). The water is heavy sheets with a few thin places between them, where
//! the rock shows through.
//!
//! The great dusky swifts: a flock wheeling in front of the falls in the afternoon (their fluttery
//! flight), birds leaving it by ones and twos to dive at the curtain, go through the water and cling to
//! the wet rock behind; after a while one drops off the ledge and bursts out through the water again to
//! rejoin the flock. Where the water is heavier than this toy lets a swift punch through it beats the
//! bird down, and it tumbles out of the spray below and climbs back to the flock.
//!
//! Real: they roost and nest on wet rock beside and behind waterfalls, flying through the falling water
//! to reach it; they gather in flocks of hundreds; early morning and late afternoon are when they leave
//! and return; they don't stay under the heaviest water. Drawn: how they pick their water, the
//! beating-down, and the cycle compressed to a minute (SOURCES.md).

use crate::stand::hash;

/// Columns of the falls.
pub const NC: usize = 64;
/// Swifts.
pub const N: usize = 56;
/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Roost behind the water",
    "Avoid the heaviest water",
    "Fly as one flock",
];

/// Where the rock islands stand between the cascades (x) and how wide they are.
pub const ISLANDS: [(f32, f32); 2] = [(0.2, 0.035), (0.81, 0.03)];
/// The thin places in the curtain (x, half width), where the rock and its ledges show through.
pub const THIN: [(f32, f32); 3] = [(0.33, 0.05), (0.6, 0.06), (0.92, 0.03)];
/// Seconds a swift is in the water, going through.
pub const THROUGH: f32 = 0.3;
/// Water heavier than this beats a swift down (the toy's game, not the birds').
pub const HEAVY: f32 = 1.55;
/// Water thinner than this is a gap a swift flies straight into.
pub const GAP: f32 = 0.08;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Fly,
    /// Diving at its ledge.
    Dive,
    /// In the water, going through.
    Through,
    /// Clinging to the rock.
    Cling,
    /// Dropping off the ledge and out through the water.
    Out,
    /// Beaten down by heavy water, tumbling out of the spray.
    Tumble,
}

#[derive(Clone, Copy, Debug)]
pub struct Swift {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub act: Act,
    /// Seconds in this act.
    pub age: f32,
    pub slot: Option<usize>,
    /// Its wingbeat's phase (turns).
    pub wing: f32,
    pub seed: f32,
    /// Near (big) to far (small): 0.75..1.25.
    pub depth: f32,
    /// Seconds it means to stay on its ledge.
    pub stay: f32,
    /// Where it wanders when it flies alone.
    pub own: [f32; 2],
    pub own_t: f32,
}

/// A ledge on the rock a swift can cling to.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub p: [f32; 2],
    pub taken: bool,
    /// On an island's open face, not behind the water.
    pub open: bool,
}

/// A splash where a swift went through the water.
#[derive(Clone, Copy, Debug)]
pub struct Splash {
    pub p: [f32; 2],
    pub age: f32,
    /// Bursting outward (a swift leaving) rather than in.
    pub out: bool,
    pub big: bool,
    /// The swift went through to its ledge, and is seen in the tear until it heals.
    pub bird: bool,
}

/// What the sound hears since it last listened.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    /// Swifts through the water: each one's x.
    pub through: [f32; 8],
    pub n_through: usize,
    pub out: [f32; 8],
    pub n_out: usize,
    pub beaten: usize,
    /// The falls' water, mean (1 an ordinary day).
    pub water: f32,
    /// Swifts on the wing.
    pub flying: usize,
}

pub struct Falls {
    pub a: f32,
    pub lip: f32,
    pub base: f32,
    pub q: [f32; NC],
    base_q: [f32; NC],
    pub swell: [f32; NC],
    pub swifts: Vec<Swift>,
    pub slots: Vec<Slot>,
    pub splashes: Vec<Splash>,
    pub on: [bool; 3],
    /// Fingers held on the falls: (id, x, seconds held).
    pub holds: Vec<(u64, f32, f32)>,
    pub t: f32,
    /// The falls' water now, mean over the columns (1 an ordinary day).
    pub mean: f32,
    rng: u32,
    pub heard: Heard,
}

pub fn col_x(i: usize) -> f32 {
    (i as f32 + 0.5) / NC as f32
}

pub fn col_of(x: f32) -> usize {
    ((x.clamp(0.0, 0.9999)) * NC as f32) as usize
}

/// How much of an island stands at `x` (1 on it, 0 off).
pub fn island(x: f32) -> f32 {
    // the banks at either side pour nothing either
    let bank =
        1.0 - ((x - BANK) / 0.015).clamp(0.0, 1.0) * ((1.0 - BANK - x) / 0.015).clamp(0.0, 1.0);
    ISLANDS
        .iter()
        .map(|&(c, w)| {
            let d = (x - c).abs() / (0.5 * w);
            (1.0 - ((d - 0.7) / 0.3).clamp(0.0, 1.0)).clamp(0.0, 1.0)
        })
        .fold(bank, f32::max)
}

/// How far the forested banks reach in from each side (widths).
pub const BANK: f32 = 0.045;

/// How much higher (negative) or lower each cascade's brink stands than the falls' line, left to right.
const CASCADE_LIP: [f32; 3] = [0.012, -0.006, 0.01];

/// How near the falls are at `x`: 1 at the horseshoe's arms by the screen's sides, 0.55 at its far
/// middle. Sizes on the falls (the drop, the strands, a clinging swift) go by it.
pub fn near(x: f32) -> f32 {
    let u = (2.0 * x.clamp(0.0, 1.0) - 1.0).abs();
    0.55 + 0.45 * u.powf(1.5)
}

impl Falls {
    pub fn new(a: f32) -> Falls {
        let a = if a.is_finite() {
            a.clamp(0.3, 4.0)
        } else {
            2.0
        };
        let mut f = Falls {
            a,
            lip: 0.0,
            base: 0.0,
            q: [0.0; NC],
            base_q: [0.0; NC],
            swell: [0.0; NC],
            swifts: Vec::with_capacity(N),
            slots: Vec::with_capacity(256),
            splashes: Vec::with_capacity(48),
            on: [true; 3],
            holds: Vec::with_capacity(8),
            t: 0.0,
            mean: 1.0,
            rng: 0x1A2B_3C4D,
            heard: Heard::default(),
        };
        f.shape(a);
        f.open();
        f
    }

    /// The falls' height on a screen `a` widths tall, the cascades' water and the ledges.
    pub fn shape(&mut self, a: f32) {
        let a = if a.is_finite() {
            a.clamp(0.3, 4.0)
        } else {
            2.0
        };
        let old = (self.lip, self.base);
        self.a = a;
        self.lip = a * 0.3;
        self.base = self.base_at(0.0).max(self.base_at(1.0));
        for i in 0..NC {
            let x = col_x(i);
            let k = ISLANDS.iter().filter(|&&(c, _)| c < x).count();
            let strength = [1.15, 1.3, 1.1][k];
            let strands = 0.85 + 0.15 * (x * 61.0 + (x * 23.0).sin() * 2.0).sin().abs();
            let thin = THIN
                .iter()
                .map(|&(c, w)| 1.0 - 0.88 * (-((x - c) / w).powi(2)).exp())
                .product::<f32>();
            self.base_q[i] = strength * strands * thin * (1.0 - island(x));
        }
        self.slots.clear();
        for row in 0..5 {
            let mut x = 0.02 + 0.017 * (row % 2) as f32;
            while x < 0.99 {
                let l = self.lip_at(x);
                let y = l + (self.base_at(x) - l) * (0.12 + 0.17 * row as f32);
                let jy = (hash(x * 9.0, row as f32) - 0.5) * 0.012;
                let on_island = island(x) > 0.5;
                if x < BANK + 0.01 || x > 1.0 - BANK - 0.01 {
                    x += 0.034;
                    continue;
                }
                // the islands' open faces hold a few ledges too, out of the water
                if !on_island || row % 2 == 0 {
                    self.slots.push(Slot {
                        p: [x, y + jy],
                        taken: false,
                        open: on_island,
                    });
                }
                x += 0.034;
            }
        }
        // a swift on its ledge or bound for one stays with the same ledge number (the layout is the same,
        // only its height changes), as long as it fits
        if old.1 > old.0 {
            for s in &mut self.swifts {
                if let Some(k) = s.slot {
                    if k >= self.slots.len() {
                        s.slot = None;
                        s.act = Act::Fly;
                    } else {
                        self.slots[k].taken = true;
                        if s.act == Act::Cling {
                            s.p = self.slots[k].p;
                        }
                    }
                }
                s.p[1] = s.p[1].clamp(0.0, a);
            }
        }
        self.pour(0.0);
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 16_777_216.0
    }

    /// The opening: the flock already wheeling, nearly half the swifts on their ledges, and two diving.
    pub fn open(&mut self) {
        self.swifts.clear();
        for s in &mut self.slots {
            s.taken = false;
        }
        for i in 0..N {
            let seed = i as f32 * 1.618 + 0.3;
            let ang = self.rand() * std::f32::consts::TAU;
            let r = 0.12 + 0.18 * self.rand();
            let c = self.centre(0.0);
            let mut s = Swift {
                p: [c[0] + r * ang.cos(), c[1] + 0.5 * r * ang.sin()],
                v: [-ang.sin() * 0.3, ang.cos() * 0.15],
                act: Act::Fly,
                age: self.rand() * 3.0,
                slot: None,
                wing: self.rand(),
                seed,
                depth: 0.75 + 0.5 * self.rand(),
                stay: 3.0 + 18.0 * self.rand(),
                own: [self.rand(), self.lip * self.rand()],
                own_t: 0.0,
            };
            if i % 9 < 4 {
                let x = self.rand();
                if let Some(k) = self.free_slot(x, false) {
                    self.slots[k].taken = true;
                    s.slot = Some(k);
                    s.act = Act::Cling;
                    s.p = self.slots[k].p;
                    s.v = [0.0, 0.0];
                }
            }
            self.swifts.push(s);
        }
        // two already on their way in, the first splash in under half a second
        for (n, x) in [(1usize, 0.3f32), (2, 0.55)] {
            if let Some(k) = self.free_slot(x, false) {
                let p = self.slots[k].p;
                self.slots[k].taken = true;
                let s = &mut self.swifts[n];
                s.slot = Some(k);
                s.act = Act::Dive;
                s.p = [p[0] - 0.06, p[1] - 0.12 - 0.05 * n as f32];
                s.v = [0.2, 0.6];
            }
        }
    }

    /// The flock's middle as it drifts in front of the falls.
    fn centre(&self, t: f32) -> [f32; 2] {
        [
            0.5 + 0.18 * (t * 0.09).sin() + 0.06 * (t * 0.23).sin(),
            self.lip + self.a * (0.12 + 0.06 * (t * 0.07 + 1.0).sin()),
        ]
    }

    /// The brink's height at `x`: the horseshoe's far middle stands higher on the screen, its arms lower.
    pub fn lip_at(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        let u = (2.0 * x - 1.0).abs();
        let k = ISLANDS.iter().filter(|&&(c, _)| c < x).count();
        self.lip + 0.38 * u.powi(3) + CASCADE_LIP[k]
    }

    /// Where the water lands at `x`: the arms fall furthest, being nearest.
    pub fn base_at(&self, x: f32) -> f32 {
        self.lip_at(x) + 0.4 * self.a * near(x)
    }

    /// The water at `x` now.
    pub fn water(&self, x: f32) -> f32 {
        self.q[col_of(x)]
    }

    /// A free ledge near `x`, behind the water (`open` false) or on an island's face.
    fn free_slot(&mut self, x: f32, open: bool) -> Option<usize> {
        let r = self.rand();
        let mut best = None;
        let mut bd = f32::INFINITY;
        for (k, s) in self.slots.iter().enumerate() {
            if s.taken || s.open != open {
                continue;
            }
            let d = (s.p[0] - x).abs() + 0.02 * hash(k as f32, r * 31.0);
            if d < bd {
                bd = d;
                best = Some(k);
            }
        }
        best
    }

    /// Where a swift leaving the flock aims: the lightest of a few looks at the water, keeping off the
    /// heaviest (or any water at all with that rule off), behind the curtain (or on an island's face with
    /// that rule off).
    fn choose(&mut self) -> Option<usize> {
        if !self.on[0] {
            let x = self.rand();
            return self.free_slot(x, true);
        }
        let mut pick = self.rand();
        if self.on[1] {
            let mut best = f32::INFINITY;
            for _ in 0..7 {
                let x = 0.02 + 0.96 * self.rand();
                let q = self.water(x);
                if q > GAP * 0.5 && island(x) < 0.2 && q < best {
                    best = q;
                    pick = x;
                }
            }
        }
        self.free_slot(pick, false)
    }

    /// A tap on the falls at (x, y): the nearest few swifts on the wing dive for ledges there; if hardly
    /// any are flying, the ones clinging nearest burst out instead.
    pub fn call(&mut self, x: f32, y: f32) {
        let mut near: Vec<(f32, usize)> = self
            .swifts
            .iter()
            .enumerate()
            .filter(|(_, s)| s.act == Act::Fly)
            .map(|(i, s)| ((s.p[0] - x).hypot(s.p[1] - y), i))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        if near.len() < 5 {
            let mut clinging: Vec<(f32, usize)> = self
                .swifts
                .iter()
                .enumerate()
                .filter(|(_, s)| s.act == Act::Cling)
                .map(|(i, s)| ((s.p[0] - x).hypot(s.p[1] - y), i))
                .collect();
            clinging.sort_by(|a, b| a.0.total_cmp(&b.0));
            for &(_, i) in clinging.iter().take(4) {
                self.leave(i);
            }
            return;
        }
        for &(_, i) in near.iter().take(4) {
            let open = !self.on[0];
            let jitter = (self.rand() - 0.5) * 0.06;
            if let Some(k) = self.free_slot(x + jitter, open) {
                self.slots[k].taken = true;
                let s = &mut self.swifts[i];
                s.slot = Some(k);
                s.act = Act::Dive;
                s.age = 0.0;
            }
        }
    }

    fn leave(&mut self, i: usize) {
        let r = self.rand();
        let s = &mut self.swifts[i];
        let mut open = false;
        if let Some(k) = s.slot.take() {
            if let Some(sl) = self.slots.get_mut(k) {
                sl.taken = false;
                open = sl.open;
            }
        }
        s.act = Act::Out;
        s.age = 0.0;
        s.v = [(r - 0.5) * 0.5, 0.25];
        let p = s.p;
        let q = self.water(p[0]);
        if q > GAP && !open {
            self.splash(p, true, q > 1.0, false);
            let h = &mut self.heard;
            if h.n_out < 8 {
                h.out[h.n_out] = p[0];
                h.n_out += 1;
            }
        }
    }

    fn splash(&mut self, p: [f32; 2], out: bool, big: bool, bird: bool) {
        if self.splashes.len() >= 40 {
            self.splashes.remove(0);
        }
        self.splashes.push(Splash {
            p,
            age: 0.0,
            out,
            big,
            bird,
        });
    }

    /// A finger held on the falls at x (it swells the water there the longer it holds).
    pub fn hold(&mut self, id: u64, x: f32) {
        let x = if x.is_finite() {
            x.clamp(0.0, 1.0)
        } else {
            0.5
        };
        if let Some(h) = self.holds.iter_mut().find(|h| h.0 == id) {
            h.1 = x;
        } else if self.holds.len() < 6 {
            self.holds.push((id, x, 0.0));
        }
    }

    /// The finger lets go; true if it was a tap rather than a hold.
    pub fn release(&mut self, id: u64) -> bool {
        let held = self.holds.iter().find(|h| h.0 == id).map(|h| h.2);
        self.holds.retain(|h| h.0 != id);
        held.is_some_and(|s| s < 0.3)
    }

    fn pour(&mut self, dt: f32) {
        let decay = (-dt / 5.0).exp();
        for i in 0..NC {
            self.swell[i] *= decay;
        }
        for h in &mut self.holds {
            h.2 += dt;
            if h.2 < 0.3 {
                continue;
            }
            for i in 0..NC {
                let d = (col_x(i) - h.1) / 0.07;
                self.swell[i] += 1.2 * dt * (-d * d).exp();
            }
        }
        let mut sum = 0.0;
        for i in 0..NC {
            self.swell[i] = self.swell[i].clamp(0.0, 1.8);
            // a flood spills over the islands too
            let over = island(col_x(i)) * (self.swell[i] - 0.6).max(0.0);
            self.q[i] = (self.base_q[i] + self.swell[i] * (1.0 - island(col_x(i))) + over).min(2.6);
            sum += self.q[i];
        }
        self.mean = sum / NC as f32;
        self.heard.water = self.mean;
    }

    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.pour(dt);
        for s in &mut self.splashes {
            s.age += dt;
        }
        self.splashes.retain(|s| s.age < 1.6);
        let c = self.centre(self.t);
        let mut flying = 0;
        let clinging = self.swifts.iter().filter(|s| s.act == Act::Cling).count();
        for i in 0..self.swifts.len() {
            let act = self.swifts[i].act;
            self.swifts[i].age += dt;
            self.swifts[i].wing += dt * if act == Act::Cling { 0.0 } else { 7.0 };
            match act {
                Act::Fly => {
                    flying += 1;
                    self.fly(i, c, dt);
                    let want = clinging < N * 11 / 20;
                    let r = self.rand();
                    if want && self.swifts[i].age > 2.0 && r < dt * 0.09 {
                        if let Some(k) = self.choose() {
                            self.slots[k].taken = true;
                            let s = &mut self.swifts[i];
                            s.slot = Some(k);
                            s.act = Act::Dive;
                            s.age = 0.0;
                        }
                    }
                }
                Act::Dive => self.dive(i, dt),
                Act::Through => {
                    if self.swifts[i].age > THROUGH {
                        let r = self.rand();
                        let s = &mut self.swifts[i];
                        s.act = Act::Cling;
                        s.age = 0.0;
                        s.stay = 8.0 + 22.0 * r;
                        s.v = [0.0, 0.0];
                    }
                }
                Act::Cling => {
                    if let Some(k) = self.swifts[i].slot {
                        if let Some(sl) = self.slots.get(k) {
                            self.swifts[i].p = sl.p;
                        }
                    }
                    if self.swifts[i].age > self.swifts[i].stay {
                        self.leave(i);
                    }
                }
                Act::Out | Act::Tumble => self.away(i, dt),
            }
        }
        self.heard.flying = flying;
    }

    /// One swift on the wing: round the flock's middle, matching its neighbours (or alone, wandering).
    fn fly(&mut self, i: usize, c: [f32; 2], dt: f32) {
        let together = self.on[2];
        let jitter = [self.rand() - 0.5, self.rand() - 0.5];
        let s = self.swifts[i];
        let mut acc;
        if together {
            let ang = self.t * 0.9 * (0.8 + 0.4 * hash(s.seed, 1.0)) + s.seed * 2.3;
            let r = 0.12 + 0.16 * hash(s.seed, 2.0);
            let goal = [c[0] + r * ang.cos(), c[1] + 0.8 * r * ang.sin()];
            acc = [(goal[0] - s.p[0]) * 3.0, (goal[1] - s.p[1]) * 3.0];
            let (mut al, mut n) = ([0.0f32, 0.0f32], 0.0f32);
            for o in &self.swifts {
                if o.act != Act::Fly {
                    continue;
                }
                let d = [o.p[0] - s.p[0], o.p[1] - s.p[1]];
                let dd = d[0] * d[0] + d[1] * d[1];
                if dd < 0.0064 && dd > 1e-8 {
                    al[0] += o.v[0];
                    al[1] += o.v[1];
                    n += 1.0;
                    if dd < 0.0004 {
                        acc[0] -= d[0] / dd * 0.004;
                        acc[1] -= d[1] / dd * 0.004;
                    }
                }
            }
            if n > 0.0 {
                acc[0] += (al[0] / n - s.v[0]) * 1.5;
                acc[1] += (al[1] / n - s.v[1]) * 1.5;
            }
        } else {
            let mut s2 = s;
            s2.own_t -= dt;
            if s2.own_t <= 0.0 {
                s2.own = [
                    0.05 + 0.9 * self.rand(),
                    self.a * (0.05 + 0.85 * self.rand()),
                ];
                s2.own_t = 1.5 + 2.5 * self.rand();
            }
            self.swifts[i].own = s2.own;
            self.swifts[i].own_t = s2.own_t;
            acc = [(s2.own[0] - s.p[0]) * 2.0, (s2.own[1] - s.p[1]) * 2.0];
        }
        // their fluttery flight
        acc[0] += jitter[0] * 2.4;
        acc[1] += jitter[1] * 2.4;
        let s = &mut self.swifts[i];
        s.v[0] += acc[0] * dt;
        s.v[1] += acc[1] * dt;
        limit(&mut s.v, 0.18, 0.45);
        s.p[0] += s.v[0] * dt;
        s.p[1] += s.v[1] * dt;
        s.p[0] = s.p[0].clamp(-0.1, 1.1);
        s.p[1] = s.p[1].clamp(-0.05, self.a);
    }

    fn dive(&mut self, i: usize, dt: f32) {
        let Some(k) = self.swifts[i].slot else {
            self.swifts[i].act = Act::Fly;
            return;
        };
        let Some(sl) = self.slots.get(k).copied() else {
            self.swifts[i].slot = None;
            self.swifts[i].act = Act::Fly;
            return;
        };
        let s = &mut self.swifts[i];
        let d = [sl.p[0] - s.p[0], sl.p[1] - s.p[1]];
        let l = d[0].hypot(d[1]).max(1e-4);
        let speed = 0.6;
        let want = [d[0] / l * speed, d[1] / l * speed];
        let k_turn = (dt * 6.0).min(1.0);
        s.v[0] += (want[0] - s.v[0]) * k_turn;
        s.v[1] += (want[1] - s.v[1]) * k_turn;
        s.p[0] += s.v[0] * dt;
        s.p[1] += s.v[1] * dt;
        if l > 0.03 && s.age < 6.0 {
            return;
        }
        let p = sl.p;
        let q = self.q[col_of(p[0])];
        if sl.open || q < GAP {
            let s = &mut self.swifts[i];
            s.act = Act::Through;
            s.age = THROUGH;
            s.p = p;
            return;
        }
        if q > HEAVY {
            // beaten down: the ledge stays free
            self.slots[k].taken = false;
            let s = &mut self.swifts[i];
            s.slot = None;
            s.act = Act::Tumble;
            s.age = 0.0;
            s.v = [0.0, 0.5];
            self.splash(p, false, true, false);
            self.heard.beaten += 1;
            return;
        }
        let s = &mut self.swifts[i];
        s.act = Act::Through;
        s.age = 0.0;
        s.p = p;
        self.splash(p, false, q > 1.0, true);
        let h = &mut self.heard;
        if h.n_through < 8 {
            h.through[h.n_through] = p[0];
            h.n_through += 1;
        }
    }

    /// A swift leaving a ledge, or beaten down: it drops, then climbs back to the flock.
    fn away(&mut self, i: usize, dt: f32) {
        let base = self.base_at(self.swifts[i].p[0]);
        let s = &mut self.swifts[i];
        let drop = if s.act == Act::Tumble { 1.4 } else { 0.5 };
        if s.age < 0.5 {
            s.v[1] += drop * dt;
        } else {
            s.v[1] -= 1.2 * dt;
        }
        if s.act == Act::Tumble && s.p[1] > base {
            s.v[1] = s.v[1].min(0.1);
        }
        s.p[0] += s.v[0] * dt;
        s.p[1] += s.v[1] * dt;
        if s.age > 1.2 {
            s.act = Act::Fly;
            s.age = 0.0;
        }
    }
}

fn limit(v: &mut [f32; 2], lo: f32, hi: f32) {
    let l = v[0].hypot(v[1]);
    if !l.is_finite() {
        *v = [0.2, 0.0];
        return;
    }
    let k = if l > hi {
        hi / l
    } else if l < lo && l > 1e-6 {
        lo / l
    } else {
        1.0
    };
    v[0] *= k;
    v[1] *= k;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swifts_go_through_and_some_come_out() {
        let mut f = Falls::new(2.17);
        let mut through = 0;
        let mut out = 0;
        for _ in 0..(60 * 60) {
            f.step(1.0 / 60.0);
            through += f.heard.n_through;
            out += f.heard.n_out;
            f.heard = Heard::default();
        }
        assert!(through > 10, "{through}");
        assert!(out > 5, "{out}");
        assert!(f
            .swifts
            .iter()
            .all(|s| s.p[0].is_finite() && s.p[1].is_finite()));
    }

    #[test]
    fn a_held_finger_floods_the_water_under_it() {
        let mut f = Falls::new(2.17);
        let before = f.water(0.3);
        f.hold(1, 0.3);
        for _ in 0..240 {
            f.step(1.0 / 60.0);
        }
        assert!(f.water(0.3) > before + 0.8);
        assert!(!f.release(1));
    }
}
