//! The hosho: a pair of gourd rattles, seeds inside, that keep the beat under mbira. Modelled as Perry Cook
//! modelled shakers (PhISEM, "physically informed stochastic event modeling", 1997): a shake gives the seeds
//! energy, which drains away; while it lasts, seeds hit the shell at random, each collision an impulse whose
//! chance and strength follow the energy left, and every impulse rings the shell's resonances.

use std::f32::consts::TAU;
use toy_kit::voice::{rest, settled, Noise};

/// A two-pole resonance (the shell's).
#[derive(Clone, Copy, Default)]
struct Res {
    a1: f32,
    a2: f32,
    y: [f32; 2],
}

impl Res {
    fn new(f: f32, r: f32, rate: f32) -> Res {
        let w = TAU * f.min(rate * 0.45) / rate;
        Res {
            a1: 2.0 * r * w.cos(),
            a2: -r * r,
            y: [0.0; 2],
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = rest(settled(x + self.a1 * self.y[0] + self.a2 * self.y[1]));
        self.y = [y, self.y[0]];
        y
    }
}

/// One rattle.
#[derive(Clone, Copy, Default)]
pub struct Hosho {
    energy: f32,
    drain: f32,
    shell: [Res; 2],
    gain: f32,
}

impl Hosho {
    pub fn new(i: usize, rate: f32) -> Hosho {
        let k = 1.0 + 0.07 * i as f32;
        Hosho {
            energy: 0.0,
            drain: (-1.0 / (0.045 * rate)).exp(),
            shell: [
                Res::new(2300.0 * k, 0.985, rate),
                Res::new(4100.0 * k, 0.975, rate),
            ],
            gain: 0.0,
        }
    }

    /// Shaken, `vel` 0..1.
    pub fn shake(&mut self, vel: f32) {
        self.energy = (self.energy + vel.clamp(0.0, 1.0)).min(1.5);
    }

    #[inline]
    pub fn tick(&mut self, noise: &mut Noise) -> f32 {
        if self.energy < 1e-4 {
            self.energy = 0.0;
            self.gain *= 0.999;
        } else {
            // a seed strikes the shell: more often, and harder, the more energy is left (about 60 seeds)
            if noise.uniform() < self.energy * 0.12 {
                self.gain = self.energy * (0.4 + 0.6 * noise.uniform());
            }
            self.energy *= self.drain;
        }
        let x = noise.white() * self.gain;
        self.gain *= 0.93;
        self.gain = rest(self.gain);
        0.12 * (self.shell[0].tick(x) + 0.6 * self.shell[1].tick(x))
    }
}
