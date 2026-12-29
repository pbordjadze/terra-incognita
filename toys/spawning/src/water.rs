//! The water over the reef: bundles rising from the polyps, breaking at the surface into eggs and a cloud
//! of sperm, the slick drifting, eggs fertilised where they meet another colony's sperm, and the fish that
//! eat what they can see until they are full.
//!
//! Places are fractions of the screen (x of its width, y of its height from the top). The sperm is a
//! concentration in bins along the surface, one row a colony; the eggs and bundles are drops.

use crate::reef::{bed, Colony};
use crate::rng::Rng;

/// The surface (a fraction of the height from the top).
pub const SURFACE: f32 = 0.155;
/// Bins along the surface for the sperm.
pub const BINS: usize = 64;
/// Colonies (rows of sperm).
pub const ROWS: usize = crate::reef::COLONIES;
/// The most drops in the water at once (bundles and eggs together).
pub const MOST_DROPS: usize = 3600;
/// Eggs a bundle opens into (drawn; a real bundle holds a few to a few dozen).
pub const EGGS: usize = 3;
/// How fast a bundle rises (fractions of the height a second), and how much it wanders.
const RISE: f32 = 0.085;
/// The sperm's half-life on the surface (seconds), as it thins out and dies.
const SPERM_HALF: f32 = 9.0;
/// How quickly an egg in sperm is fertilised (a rate per unit of sperm).
const FERTILISE: f32 = 0.045;
/// What an egg's own colony's sperm counts for without the cross-fertilising rule.
const SELF: f32 = 1.0;
/// How far a fish sees a drop in the dark and by day (fractions of the width).
const SEE_DARK: f32 = 0.035;
const SEE_DAY: f32 = 0.3;
/// Bites until a fish is full, and how long it takes to empty again (seconds).
const BITES: f32 = 22.0;
const DIGEST_S: f32 = 120.0;
pub const FISH: usize = 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bundle,
    Egg,
    Embryo,
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub from: u8,
    pub kind: Kind,
    pub age: f32,
    pub phase: f32,
    /// eaten (shrinking away), 0 alive
    pub gone: f32,
    /// the colony whose sperm fertilised it (an embryo's father; its own colony until then)
    pub by: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Fish {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    /// how full (0..1)
    pub full: f32,
    /// a bite's flick (fades)
    pub bite: f32,
    pub wander: f32,
    pub home: f32,
}

/// What happened in the water this step, for the sound and the score.
#[derive(Default, Clone, Copy, Debug)]
pub struct Heard {
    pub broke: u32,
    pub fertilised: u32,
    pub bites: u32,
    /// the latest fertilising's place across (0..1), for the sound's pan
    pub at: f32,
}

pub struct Water {
    pub drops: Vec<Drop>,
    pub sperm: [[f32; BINS]; ROWS],
    spare: [f32; BINS],
    pub fish: Vec<Fish>,
    /// Larvae made tonight from each colony's eggs.
    pub larvae: [u32; ROWS],
    /// The surface's drift (fractions a second), the wind a finger gives it, and the sea's own.
    pub wind: f32,
    pub current: f32,
    rng: Rng,
    /// The rules: the reef's own fish fill up; an egg needs another colony's sperm.
    pub fill_up: bool,
    pub cross: bool,
    /// the dawn: the larvae leave the surface (`dawn`)
    pub settling: bool,
    /// Where bundles opened this step (across), at most `BROKE` of them, for the dye's milk.
    pub broke_at: Vec<f32>,
    /// Eggs fertilised this step: where (x, y) and whose egg met whose sperm, at most `MET` of them.
    pub met: Vec<Met>,
}

/// An egg fertilised: where, and its mother's and father's colonies.
#[derive(Clone, Copy, Debug)]
pub struct Met {
    pub x: f32,
    pub y: f32,
    pub egg: u8,
    pub sperm: u8,
}

const MET: usize = 48;

const BROKE: usize = 48;

impl Water {
    pub fn new(seed: u64) -> Water {
        let mut rng = Rng::new(seed);
        let fish = (0..FISH)
            .map(|i| Fish {
                x: rng.f(),
                y: rng.range(0.42, 0.68),
                vx: rng.range(-0.05, 0.05),
                vy: 0.0,
                size: rng.range(0.8, 1.35) * if i % 4 == 0 { 1.3 } else { 1.0 },
                full: 0.0,
                bite: 0.0,
                wander: rng.range(0.0, std::f32::consts::TAU),
                home: rng.range(0.4, 0.68),
            })
            .collect();
        Water {
            drops: Vec::with_capacity(MOST_DROPS),
            sperm: [[0.0; BINS]; ROWS],
            spare: [0.0; BINS],
            fish,
            larvae: [0; ROWS],
            wind: 0.0,
            current: 0.004,
            rng,
            fill_up: true,
            cross: true,
            settling: false,
            broke_at: Vec::with_capacity(BROKE),
            met: Vec::with_capacity(MET),
        }
    }

    /// A bundle let go from a polyp at `x, y`.
    pub fn bundle(&mut self, x: f32, y: f32, from: usize) {
        if self.drops.len() >= MOST_DROPS || !x.is_finite() || !y.is_finite() {
            return;
        }
        let r = self.rng.range(2.2, 3.4);
        let phase = self.rng.range(0.0, std::f32::consts::TAU);
        self.drops.push(Drop {
            x,
            y,
            r,
            from: from.min(ROWS - 1) as u8,
            kind: Kind::Bundle,
            age: 0.0,
            phase,
            gone: 0.0,
            by: from.min(ROWS - 1) as u8,
        });
    }

    /// A new night: the water cleared, the fish hungry again.
    pub fn clear(&mut self) {
        self.drops.clear();
        self.sperm = [[0.0; BINS]; ROWS];
        self.larvae = [0; ROWS];
        for f in &mut self.fish {
            f.full = 0.0;
        }
    }

    fn bin(x: f32) -> usize {
        ((x.clamp(0.0, 0.9999)) * BINS as f32) as usize
    }

    /// One step: `light` is what the fish hunt by (0..1).
    pub fn step(&mut self, dt: f32, light: f32, aspect: f32) -> Heard {
        let mut heard = Heard::default();
        self.met.clear();
        let drift = self.current + self.wind;
        self.wind *= (-dt / 3.0).exp();
        self.rise(dt, drift, &mut heard);
        self.spread(dt, drift);
        self.fertilise(dt, &mut heard);
        self.hunt(dt, light, aspect, &mut heard);
        self.drops
            .retain(|d| d.gone < 1.0 && d.x > -0.1 && d.x < 1.1);
        heard
    }

    fn rise(&mut self, dt: f32, drift: f32, heard: &mut Heard) {
        let mut opened = 0;
        for d in self.drops.iter_mut() {
            d.age += dt;
            if d.gone > 0.0 {
                d.gone += dt * 4.0;
                continue;
            }
            match d.kind {
                Kind::Bundle => {
                    d.y -= RISE * dt * (0.85 + 0.15 * (d.phase * 3.0).sin());
                    d.x += ((d.age * 1.3 + d.phase).sin() * 0.006 + drift * 0.3) * dt;
                    if d.y <= SURFACE + 0.004 {
                        d.kind = Kind::Egg;
                        d.y = SURFACE + 0.003;
                        d.r *= 0.55;
                        d.age = 0.0;
                        opened += 1;
                        if self.broke_at.len() < BROKE {
                            self.broke_at.push(d.x);
                        }
                        let b = Water::bin(d.x);
                        let row = d.from as usize;
                        self.sperm[row][b] += 1.0;
                    }
                }
                Kind::Embryo if self.settling => {}
                Kind::Egg | Kind::Embryo => {
                    d.x += (drift
                        + (d.age * 0.5 + d.phase).sin()
                            * 0.004
                            * (d.phase - std::f32::consts::PI).signum())
                        * dt;
                    d.y = SURFACE + 0.004 + 0.04 * ((d.phase * 1.7).sin() * 0.5 + 0.5).powi(3);
                }
            }
        }
        // each opened bundle frees its eggs: more drops, as many as the water holds
        if opened > 0 {
            heard.broke = opened;
            let n = self.drops.len();
            for i in 0..n {
                let d = self.drops[i];
                if d.kind == Kind::Egg && d.age == 0.0 {
                    for _ in 1..EGGS {
                        if self.drops.len() >= MOST_DROPS {
                            break;
                        }
                        let mut e = d;
                        e.x += self.rng.range(-0.02, 0.02);
                        e.phase = self.rng.range(0.0, std::f32::consts::TAU);
                        e.r = self.rng.range(1.2, 2.0);
                        e.age = 0.01;
                        self.drops.push(e);
                    }
                    self.drops[i].age = 0.01;
                    self.drops[i].r = self.rng.range(1.2, 2.0);
                }
            }
        }
    }

    /// The sperm spreads along the surface, drifts and thins.
    fn spread(&mut self, dt: f32, drift: f32) {
        let keep = 0.5f32.powf(dt / SPERM_HALF);
        let k = (dt * 1.6).min(0.3);
        let shift = drift * dt * BINS as f32;
        for row in self.sperm.iter_mut() {
            for b in 0..BINS {
                let l = row[b.saturating_sub(1)];
                let r = row[(b + 1).min(BINS - 1)];
                // (the drift: take from upstream)
                let up = if shift >= 0.0 { l } else { r };
                let s = row[b] + (l + r - 2.0 * row[b]) * k + (up - row[b]) * shift.abs().min(1.0);
                self.spare[b] = crate::fin(s * keep).max(0.0);
            }
            row.copy_from_slice(&self.spare);
        }
    }

    fn fertilise(&mut self, dt: f32, heard: &mut Heard) {
        let mut total = [0.0f32; BINS];
        for row in &self.sperm {
            for b in 0..BINS {
                total[b] += row[b];
            }
        }
        for d in self.drops.iter_mut() {
            if d.kind != Kind::Egg || d.gone > 0.0 {
                continue;
            }
            let b = Water::bin(d.x);
            let own = self.sperm[d.from as usize][b];
            let other = (total[b] - own).max(0.0) + if self.cross { 0.0 } else { own * SELF };
            let p = 1.0 - (-FERTILISE * other * dt).exp();
            if self.rng.f() < p {
                // (the father: the colony with the most sperm here, the egg's own only if it may)
                let mut by = d.from;
                let mut most = 0.0;
                for (r, row) in self.sperm.iter().enumerate() {
                    let v = if r == d.from as usize { 0.0 } else { row[b] };
                    if v > most {
                        most = v;
                        by = r as u8;
                    }
                }
                d.by = by;
                if self.met.len() < MET {
                    self.met.push(Met {
                        x: d.x,
                        y: d.y,
                        egg: d.from,
                        sperm: by,
                    });
                }
                d.kind = Kind::Embryo;
                d.age = 0.0;
                self.larvae[d.from as usize] += 1;
                heard.fertilised += 1;
                heard.at = d.x;
            }
        }
    }

    fn hunt(&mut self, dt: f32, light: f32, aspect: f32, heard: &mut Heard) {
        let see = SEE_DARK + (SEE_DAY - SEE_DARK) * light.clamp(0.0, 1.0);
        for f in self.fish.iter_mut() {
            f.bite = (f.bite - dt * 3.0).max(0.0);
            if self.fill_up {
                f.full = (f.full - dt / DIGEST_S).max(0.0);
            } else {
                f.full = 0.0;
            }
            let hungry = f.full < 0.999;
            // the nearest drop it can see
            let mut best: Option<(usize, f32)> = None;
            if hungry {
                for (i, d) in self.drops.iter().enumerate() {
                    if d.gone > 0.0 {
                        continue;
                    }
                    let dx = d.x - f.x;
                    let dy = (d.y - f.y) / aspect;
                    let q = dx * dx + dy * dy;
                    if q < see * see && best.is_none_or(|b| q < b.1) {
                        best = Some((i, q));
                    }
                }
            }
            let speed = 0.06 + 0.16 * (1.0 - f.full);
            let (ax, ay) = match best {
                Some((i, q)) => {
                    let d = self.drops[i];
                    if q < 0.012 * 0.012 * f.size {
                        self.drops[i].gone = 0.01;
                        f.bite = 1.0;
                        f.full = (f.full + 1.0 / BITES).min(1.0);
                        heard.bites += 1;
                    }
                    let l = q.sqrt().max(1e-4);
                    (
                        (d.x - f.x) / l * speed,
                        (d.y - f.y) / aspect / l * speed * aspect,
                    )
                }
                None => {
                    f.wander += dt * 0.4;
                    let home = f.home + f.full * 0.08;
                    (
                        f.wander.cos() * 0.05,
                        (home - f.y) * 0.4 + f.wander.sin() * 0.01,
                    )
                }
            };
            let k = (dt * 2.5).min(1.0);
            f.vx += (ax - f.vx) * k;
            f.vy += (ay - f.vy) * k;
            f.x += f.vx * dt;
            f.y += f.vy * dt;
            if f.x < -0.08 {
                f.x = 1.08;
            } else if f.x > 1.08 {
                f.x = -0.08;
            }
            f.y = f.y.clamp(SURFACE + 0.012, bed(f.x.clamp(0.0, 1.0)) - 0.12);
            if !f.x.is_finite() || !f.y.is_finite() {
                *f = Fish {
                    x: 0.5,
                    y: f.home,
                    vx: 0.0,
                    vy: 0.0,
                    ..*f
                };
            }
        }
    }

    /// Lets the reef's colonies' bundles go from their polyps this step.
    pub fn emit(&mut self, colonies: &mut [Colony], dt: f32, size: [f32; 2]) -> [u32; ROWS] {
        let mut n = [0u32; ROWS];
        for (ci, c) in colonies.iter_mut().enumerate() {
            if c.emitting <= 0.0 {
                continue;
            }
            let unit = c.unit(size[0]);
            let share = (c.to_emit * dt / c.emitting.max(dt)).min(c.to_emit);
            c.emitting -= dt;
            let whole = share.floor()
                + if self.rng.f() < share.fract() {
                    1.0
                } else {
                    0.0
                };
            c.to_emit -= whole;
            for _ in 0..whole as usize {
                let p = c.polyps[self.rng.below(c.polyps.len())];
                let foot = c.foot(size);
                self.bundle(
                    (foot[0] + p[0] * unit) / size[0],
                    (foot[1] + p[1] * unit) / size[1],
                    ci,
                );
                n[ci.min(ROWS - 1)] += 1;
            }
            if c.emitting <= 0.0 {
                c.to_emit = 0.0;
            }
        }
        n
    }

    /// The dawn: the larvae swim down toward the reef to settle, and the eggs no sperm found thin away.
    pub fn dawn(&mut self, dt: f32) {
        for d in self.drops.iter_mut() {
            match d.kind {
                Kind::Embryo => {
                    let h = (d.phase * 7.13).sin() * 0.5 + 0.5;
                    d.y += dt * (0.03 + 0.1 * h * h);
                    d.x += (d.age * 1.1 + d.phase * 3.0).sin() * 0.03 * dt;
                    d.age += dt;
                    if d.y > bed(d.x.clamp(0.0, 1.0)) - 0.1 {
                        d.r -= dt * 1.5;
                    }
                }
                _ => d.r -= dt * 0.6,
            }
            if d.r < 0.2 {
                d.gone = 1.0;
            }
        }
    }

    /// How many bundles are rising now.
    pub fn rising(&self) -> usize {
        self.drops
            .iter()
            .filter(|d| d.kind == Kind::Bundle && d.gone == 0.0)
            .count()
    }

    /// The surface's wind from a finger (fractions a second), held to a breeze.
    pub fn blow(&mut self, v: f32) {
        if v.is_finite() {
            self.wind = (self.wind + v).clamp(-0.06, 0.06);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rise_all(w: &mut Water, s: f32) {
        let mut t = 0.0;
        while t < s {
            w.step(1.0 / 30.0, 0.0, 2.0);
            t += 1.0 / 30.0;
        }
    }

    #[test]
    fn one_colony_alone_makes_no_larvae() {
        let mut w = Water::new(1);
        w.fish.clear();
        for i in 0..60 {
            w.bundle(0.5 + i as f32 * 0.001, 0.8, 2);
        }
        rise_all(&mut w, 20.0);
        assert_eq!(w.larvae.iter().sum::<u32>(), 0);
        assert!(w.drops.iter().all(|d| d.kind == Kind::Egg));
    }

    #[test]
    fn two_colonies_together_make_larvae() {
        let mut w = Water::new(1);
        w.fish.clear();
        for i in 0..60 {
            w.bundle(0.5 + i as f32 * 0.001, 0.8, 2);
            w.bundle(0.52 + i as f32 * 0.001, 0.8, 3);
        }
        rise_all(&mut w, 20.0);
        assert!(w.larvae[2] > 100 && w.larvae[3] > 100, "{:?}", w.larvae);
    }

    #[test]
    fn hungry_fish_eat_a_lone_colony_by_day() {
        let mut w = Water::new(3);
        for i in 0..40 {
            w.bundle(0.3 + i as f32 * 0.01, 0.7, 1);
        }
        let mut t = 0.0;
        while t < 10.0 {
            w.step(1.0 / 30.0, 1.0, 2.0);
            t += 1.0 / 30.0;
        }
        let left = w.drops.iter().filter(|d| d.gone == 0.0).count();
        assert!(left < 40 * EGGS / 2, "{left}");
    }
}
