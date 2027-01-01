//! The water over the reef: bundles rising from the polyps, breaking at the surface into eggs and a cloud
//! of sperm, the slick drifting, eggs fertilised where they meet another colony's sperm, and the fish that
//! eat what they can see until they are full.
//!
//! Places are fractions of the screen (x of its width, y of its height from the top). The sperm is a
//! concentration in bins along the surface, one row a colony; the eggs and bundles are drops.

use crate::reef::{back_bed, bed, Colony};
use crate::rng::{hash, Rng};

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
    /// a larva settled on the reef at dawn: the night's count, seen
    Settled,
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
    /// last night's larvae, still on the reef as the next night begins (fading: `age`)
    pub settled: Vec<Drop>,
    /// a stream for each colony's bundles, so its letting go is the same on every phone
    streams: Vec<Rng>,
    /// steps since the night began (for the fertilising's draws)
    pub steps: u64,
    pub sperm: [[f32; BINS]; ROWS],
    spare: [f32; BINS],
    pub fish: Vec<Fish>,
    /// Larvae made tonight from each colony's eggs.
    pub larvae: [u32; ROWS],
    /// The surface's drift (fractions a second), the wind a finger gives it, and the sea's own.
    pub wind: f32,
    pub current: f32,
    /// The rules: the reef's own fish fill up; an egg needs another colony's sperm.
    pub fill_up: bool,
    pub cross: bool,
    /// the dawn: the larvae leave the surface (`dawn`), and the seconds since they began to
    pub settling: bool,
    dawn_t: f32,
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
/// The most larvae kept on the reef from last night.
const SETTLED: usize = 1600;
/// Seconds last night's larvae stay lit on the reef into the next.
pub const SETTLED_S: f32 = 14.0;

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
            settled: Vec::with_capacity(SETTLED),
            streams: (0..ROWS)
                .map(|i| Rng::new(seed ^ (i as u64) << 20))
                .collect(),
            steps: 0,
            sperm: [[0.0; BINS]; ROWS],
            spare: [0.0; BINS],
            fish,
            larvae: [0; ROWS],
            wind: 0.0,
            current: 0.004,
            fill_up: true,
            cross: true,
            settling: false,
            dawn_t: 0.0,
            broke_at: Vec::with_capacity(BROKE),
            met: Vec::with_capacity(MET),
        }
    }

    /// A bundle let go from a polyp at `x, y`.
    pub fn bundle(&mut self, x: f32, y: f32, from: usize) {
        if self.drops.len() >= MOST_DROPS || !x.is_finite() || !y.is_finite() {
            return;
        }
        let row = from.min(ROWS - 1);
        let r = self.streams[row].range(2.2, 3.4);
        let phase = self.streams[row].range(0.0, std::f32::consts::TAU);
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

    /// A new night (`seed` its own): the water cleared but for the larvae settled on the reef, which stay
    /// lit a while; the fish hungry again; each colony's stream begun again from the night's seed.
    pub fn clear(&mut self, seed: u64) {
        self.settled.clear();
        for d in self.drops.iter().filter(|d| d.kind == Kind::Settled) {
            if self.settled.len() < SETTLED {
                self.settled.push(Drop { age: 0.0, ..*d });
            }
        }
        self.drops.clear();
        for (i, s) in self.streams.iter_mut().enumerate() {
            *s = Rng::new(seed ^ ((i as u64 + 1) << 24));
        }
        self.steps = 0;
        self.dawn_t = 0.0;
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
        self.steps += 1;
        for d in self.settled.iter_mut() {
            d.age += dt;
        }
        self.settled.retain(|d| d.age < SETTLED_S);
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
                Kind::Settled => {}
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
                    // (each egg's place and size from its bundle's own phase, the same on every phone)
                    let key = d.phase.to_bits() as u64;
                    for k in 1..EGGS as u64 {
                        if self.drops.len() >= MOST_DROPS {
                            break;
                        }
                        let mut e = d;
                        e.x += (hash(key, k) - 0.5) * 0.04;
                        e.phase = hash(key, k + 10) * std::f32::consts::TAU;
                        e.r = 1.2 + 0.8 * hash(key, k + 20);
                        e.age = 0.01;
                        self.drops.push(e);
                    }
                    self.drops[i].age = 0.01;
                    self.drops[i].r = 1.2 + 0.8 * hash(key, 30);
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
            if hash(d.phase.to_bits() as u64 ^ (d.from as u64) << 40, self.steps) < p {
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
                    if d.gone > 0.0 || d.kind == Kind::Settled {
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

    /// Lets the reef's colonies' bundles go from their polyps this step (from each colony's own stream; a
    /// colony heard late lets go what it should have already, risen as far as it would have).
    pub fn emit(&mut self, colonies: &mut [Colony], dt: f32, size: [f32; 2]) -> [u32; ROWS] {
        let mut n = [0u32; ROWS];
        for (ci, c) in colonies.iter_mut().enumerate().take(ROWS) {
            if c.emitting <= 0.0 {
                continue;
            }
            let span = dt + c.behind.min(c.emitting);
            let late = c.behind;
            c.behind = 0.0;
            let unit = c.unit(size[0]);
            let share = (c.to_emit * span / c.emitting.max(span)).min(c.to_emit);
            c.emitting -= span;
            let whole = share.floor()
                + if self.streams[ci].f() < share.fract() {
                    1.0
                } else {
                    0.0
                };
            c.to_emit -= whole;
            let foot = c.foot(size);
            for k in 0..whole as usize {
                let p = c.polyps[self.streams[ci].below(c.polyps.len())];
                let ahead = late * (1.0 - k as f32 / whole.max(1.0));
                let y = (foot[1] + p[1] * unit) / size[1] - RISE * ahead;
                self.bundle((foot[0] + p[0] * unit) / size[0], y, ci);
                n[ci] += 1;
            }
            if c.emitting <= 0.0 {
                c.to_emit = 0.0;
            }
        }
        n
    }

    /// The dawn: the larvae swim down toward the reef to settle, and the eggs no sperm found thin away.
    pub fn dawn(&mut self, dt: f32) {
        self.dawn_t += dt;
        for d in self.drops.iter_mut() {
            match d.kind {
                Kind::Embryo => {
                    // (each leaves in its own time, at its own pace and slant, so the falling larvae
                    // thin out as a cloud: a shared start or slowest pace would draw a ruled edge)
                    let key = d.phase.to_bits() as u64 ^ (d.from as u64) << 40;
                    d.age += dt;
                    d.x += (d.age * 1.1 + d.phase * 3.0).sin() * 0.03 * dt;
                    if self.dawn_t < 2.0 * hash(key, 1) {
                        continue;
                    }
                    d.y += dt * (0.07 + 0.1 * hash(key, 2));
                    d.x += (hash(key, 3) - 0.5) * 0.06 * dt;
                    // (each comes to rest somewhere on the reef, from the far reef's top to the bed)
                    let x = d.x.clamp(0.0, 1.0);
                    let depth = (d.phase * 3.71).sin() * 0.5 + 0.5;
                    let rest = back_bed(x) - 0.01 + (bed(x) - back_bed(x) + 0.02) * depth;
                    if d.y >= rest {
                        d.y = rest;
                        d.kind = Kind::Settled;
                        d.age = 0.0;
                    }
                }
                Kind::Settled => {
                    d.age += dt;
                    continue;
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
        // at dawn they settle on the reef and stay there, and a new night keeps them a while
        w.settling = true;
        for _ in 0..600 {
            w.dawn(1.0 / 30.0);
        }
        let settled = w.drops.iter().filter(|d| d.kind == Kind::Settled).count();
        assert!(settled > 150, "{settled}");
        w.clear(9);
        assert_eq!(w.settled.len(), settled);
    }

    #[test]
    fn the_same_night_lets_go_the_same_on_two_phones() {
        let mut reef = crate::reef::grow();
        let mut a = Water::new(5);
        let mut b = Water::new(77);
        a.clear(42);
        b.clear(42);
        a.fish.clear();
        b.fish.clear();
        reef[3].spawn(1.0);
        let mut reef_b = crate::reef::grow();
        reef_b[3].spawn(1.0);
        for _ in 0..200 {
            a.emit(&mut reef, 1.0 / 30.0, [390.0, 850.0]);
            b.emit(&mut reef_b, 1.0 / 30.0, [390.0, 850.0]);
            a.step(1.0 / 30.0, 0.0, 2.0);
            b.step(1.0 / 30.0, 0.0, 2.0);
        }
        assert_eq!(a.drops.len(), b.drops.len());
        assert!(a
            .drops
            .iter()
            .zip(&b.drops)
            .all(|(p, q)| p.x == q.x && p.y == q.y && p.kind == q.kind));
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
