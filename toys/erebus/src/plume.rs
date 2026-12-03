//! The summit behind: the crater's lava lake, its plume, and the gas bubbles that burst in it. Erebus's
//! lake of phonolite has stood open in the inner crater since at least the early 1970s; its activity is
//! mostly Strombolian, a great bubble of gas rising and bursting at the surface (up to 40 m across, Gerst
//! et al. 2013) and throwing bombs onto the crater floor and rim. Here the summit is the far backdrop (world
//! metres on the same scale as the towers, as a painted background is), and a burst comes every half minute
//! or so instead of the real few a day.

use crate::rng::Rng;

/// The crater's lip, where the plume leaves and the bombs are thrown from (world m, a backdrop).
pub const CRATER: [f64; 2] = [2.6, 13.4];
const MAX_PUFFS: usize = 90;
const MAX_BOMBS: usize = 70;

#[derive(Clone, Copy, Debug)]
pub struct Bomb {
    pub p: [f64; 2],
    pub v: [f64; 2],
    /// where it was a moment ago (the shutter's streak)
    pub was: [f64; 2],
    pub age: f64,
    pub heat: f64,
    pub landed: bool,
}

pub struct Plume {
    pub puffs: Vec<crate::sim::Puff>,
    pub bombs: Vec<Bomb>,
    /// the lake's glow on the plume's underside (0..1) and a burst's flash
    pub glow: f64,
    pub flash: f64,
    next: f64,
    since: f64,
    t: f64,
}

impl Plume {
    pub fn new() -> Plume {
        Plume {
            puffs: Vec::with_capacity(MAX_PUFFS),
            bombs: Vec::with_capacity(MAX_BOMBS),
            glow: 0.6,
            flash: 0.0,
            next: 1.0,
            since: 0.0,
            t: 0.0,
        }
    }

    /// The next burst in `s` seconds.
    pub fn burst_in(&mut self, s: f64) {
        self.next = self.t + s.max(0.0);
    }

    /// One step; `on` lets the lake burst by itself. A burst's size comes back when one happens.
    pub fn step(&mut self, dt: f64, wind: f64, on: bool, rng: &mut Rng) -> Option<f64> {
        self.t += dt;
        // the lake's slow breathing on the plume (its real cycle is about ten minutes; here faster)
        self.glow = 0.55 + 0.2 * (self.t * std::f64::consts::TAU / 47.0).sin();
        self.flash *= (-dt / 0.45).exp();
        self.since += dt * 7.0;
        while self.since >= 1.0 {
            self.since -= 1.0;
            self.puff(rng, 1.0);
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.v[0] += (wind * 1.6 - p.v[0]) * dt * 0.5;
            p.p[0] += p.v[0] * dt;
            p.p[1] += p.v[1] * dt;
            p.v[1] *= 1.0 - dt * 0.08;
            p.r += dt * 0.28;
        }
        self.puffs.retain(|p| p.age < p.life);
        self.bombs_step(dt);
        if on && self.t >= self.next {
            let size = 0.4 + 0.6 * rng.unit();
            self.burst(size, rng);
            return Some(size);
        }
        None
    }

    /// A bubble bursts: the flash, a gout of gas, and bombs thrown out of the crater.
    pub fn burst(&mut self, size: f64, rng: &mut Rng) {
        self.flash = (self.flash + 0.6 + 0.6 * size).min(1.4);
        self.next = self.t + 18.0 + 22.0 * rng.unit();
        let n = (14.0 + 30.0 * size) as usize;
        for _ in 0..n {
            if self.bombs.len() >= MAX_BOMBS {
                self.bombs.remove(0);
            }
            let a = std::f64::consts::FRAC_PI_2 + rng.signed() * 0.75;
            let s = (2.0 + 3.2 * rng.unit()) * (0.7 + 0.5 * size);
            let p = [CRATER[0] + rng.signed() * 0.4, CRATER[1] - 0.2];
            self.bombs.push(Bomb {
                p,
                v: [a.cos() * s, a.sin() * s],
                was: p,
                age: 0.0,
                heat: 0.8 + 0.2 * rng.unit(),
                landed: false,
            });
        }
        for _ in 0..8 {
            self.puff(rng, 1.8);
        }
    }

    fn puff(&mut self, rng: &mut Rng, push: f64) {
        if self.puffs.len() >= MAX_PUFFS {
            self.puffs.swap_remove(0);
        }
        let seed = rng.next_u32();
        self.puffs.push(crate::sim::Puff {
            p: [CRATER[0] + rng.signed() * 0.5, CRATER[1] + 0.2],
            v: [rng.signed() * 0.2, (0.5 + 0.4 * rng.unit()) * push],
            r: 0.35 + 0.25 * rng.unit(),
            age: 0.0,
            life: 9.0 + 5.0 * rng.unit(),
            seed,
        });
    }

    fn bombs_step(&mut self, dt: f64) {
        for b in &mut self.bombs {
            b.age += dt;
            b.was = b.p;
            b.heat *= (-dt / 2.2).exp();
            if b.landed {
                continue;
            }
            // a gentler gravity: the summit is far off and its bombs fly hundreds of metres
            b.v[1] -= 3.0 * dt;
            b.p[0] += b.v[0] * dt;
            b.p[1] += b.v[1] * dt;
            let slope = cone(b.p[0]);
            if b.p[1] <= slope && b.v[1] < 0.0 {
                b.p[1] = slope;
                b.landed = true;
            }
        }
        self.bombs.retain(|b| b.heat > 0.05);
    }
}

impl Default for Plume {
    fn default() -> Plume {
        Plume::new()
    }
}

/// The summit cone's outline (world m, the backdrop): its height above the plateau at `x`.
pub fn cone(x: f64) -> f64 {
    let d = x - CRATER[0];
    // a broad shield below, the steeper summit cone above, its top rounded, a notch for the crater
    let shield = 4.2 - 0.2 * d.abs();
    let a = d.abs();
    let summit = CRATER[1] + 0.3 - 0.95 * (a * a + 0.8).sqrt() + 0.85;
    let notch = -0.4 * (-(d * d) / 0.5).exp();
    // the skyline broken by ridges and outcrops away from the crater
    let rough =
        (1.0 - (-(d * d) / 3.0).exp()) * (0.18 * (x * 2.3).sin() + 0.08 * (x * 5.1 + 1.0).sin());
    shield.max(summit + notch).max(1.2) + rough
}
