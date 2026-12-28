//! What moves for a moment: rings on the pond where a beaver dives or slaps its tail, and sticks the
//! water tears off the dam tumbling away down the falls and the stream.

use crate::go::Go;
use crate::rng::Rng;
use crate::sim::{Event, ROW_H};

const RIPPLES: usize = 24;
const DRIFTS: usize = 24;

#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f64,
    pub z: f64,
    pub age: f64,
    pub k: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Drift {
    pub p: [f64; 3],
    pub v: [f64; 3],
    pub turn: f64,
    pub spin: f64,
    pub age: f64,
}

pub struct Fx {
    pub ripples: Vec<Ripple>,
    pub drifts: Vec<Drift>,
    rng: Rng,
}

impl Default for Fx {
    fn default() -> Fx {
        Fx {
            ripples: Vec::with_capacity(RIPPLES),
            drifts: Vec::with_capacity(DRIFTS),
            rng: Rng::new(5),
        }
    }
}

impl Fx {
    pub fn ripple(&mut self, x: f64, z: f64, k: f64) {
        if self.ripples.len() >= RIPPLES {
            self.ripples.remove(0);
        }
        self.ripples.push(Ripple { x, z, age: 0.0, k });
    }

    fn drift(&mut self, x: f64, y: f64) {
        if self.drifts.len() >= DRIFTS {
            self.drifts.remove(0);
        }
        let r = &mut self.rng;
        self.drifts.push(Drift {
            p: [x + 0.1 * r.signed(), y, -0.02],
            v: [0.3 * r.signed(), 0.4 * r.unit(), -0.9 - 0.6 * r.unit()],
            turn: r.signed() * 3.0,
            spin: r.signed() * 9.0,
            age: 0.0,
        });
    }

    /// Takes the go's events and the beavers' splashes, and moves everything on by `dt`.
    pub fn step(&mut self, go: &Go, dt: f64) {
        for e in &go.stream.events {
            match *e {
                Event::Laid { c, .. } => self.ripple(go.stream.x_mid(c), 0.35, 0.5),
                Event::Torn { c, r } => {
                    let y = (r as f64 + 0.5) * ROW_H;
                    self.drift(go.stream.x_mid(c), y);
                    self.drift(go.stream.x_mid(c), y);
                }
                Event::Spate => {}
            }
        }
        for &(x, z, k) in &go.colony.splashes {
            self.ripple(x, z, k);
        }
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < 2.4);
        let tail = go.stream.tail;
        for d in &mut self.drifts {
            d.age += dt;
            if d.p[1] > tail {
                d.v[1] -= 6.0 * dt;
            } else {
                // riding the stream out toward you
                d.p[1] = tail;
                d.v[1] = 0.0;
                d.v[2] = -1.1;
                d.spin *= 1.0 - dt;
            }
            for i in 0..3 {
                d.p[i] += d.v[i] * dt;
            }
            d.turn += d.spin * dt;
        }
        self.drifts.retain(|d| d.p[2] > -2.2 && d.age < 6.0);
    }

    pub fn clear(&mut self) {
        self.ripples.clear();
        self.drifts.clear();
    }
}
