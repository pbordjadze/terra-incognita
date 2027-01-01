//! The hot springs on the shore at Loburu: pools of near-boiling water (up to about 99 °C at the vents)
//! that simmer and steam all the time, and geysers among them that spout every few minutes, a few metres
//! high. A tap on a spring sets it spouting; its steam drifts out over the lake on the wind, over the
//! flock.

use crate::flock::Rng;

/// A spring on the shore (m: across, out from the eye) and its geyser's top height (m).
pub const SPRINGS: [([f32; 2], f32); 2] = [([-0.55, 1.12], 2.6), ([0.72, 1.3], 1.8)];
/// The most puffs of steam and drops of spray held at once.
const PUFFS: usize = 90;
const DROPS: usize = 140;
/// The wind off the shore (m/s: across, out over the lake).
const WIND: [f32; 2] = [0.22, 0.45];

#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub p: [f32; 3],
    pub r: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub p: [f32; 3],
    pub v: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    /// how far into a spout (s; infinite when quiet) and the column's height now (m)
    pub spout: f32,
    pub column: f32,
    /// the next spout by itself (s)
    pub next: f32,
    /// the next simmering puff (s)
    puff_t: f32,
    /// a bubble's rise on the pool (0..1)
    pub bubble: f32,
}

pub struct Springs {
    pub springs: [Spring; 2],
    pub puffs: Vec<Puff>,
    pub drops: Vec<Drop>,
    rng: Rng,
    /// what the sound hears since it last asked: bubbles, and the spouts' roar now (0..1)
    pub bubbles: u32,
    pub roar: f32,
    pub spouted: u32,
}

/// How long a spout lasts (s), and its rise.
const SPOUT: f32 = 3.6;

impl Springs {
    pub fn new(seed: u64) -> Springs {
        let mut s = Springs {
            springs: [Spring::default(); 2],
            puffs: Vec::with_capacity(PUFFS),
            drops: Vec::with_capacity(DROPS),
            rng: Rng::new(seed ^ 0x5eed),
            bubbles: 0,
            roar: 0.0,
            spouted: 0,
        };
        s.springs[0].spout = f32::INFINITY;
        s.springs[1].spout = f32::INFINITY;
        // the left one spouts a few seconds in, by itself; the right later
        s.springs[0].next = 3.5;
        s.springs[1].next = 19.0;
        // a little steam already on the air
        for _ in 0..16 {
            let i = (s.rng.unit() * 2.0) as usize % 2;
            let age = s.rng.unit() * 5.0;
            s.puff(i, 0.2, age);
        }
        s
    }

    fn puff(&mut self, i: usize, y: f32, age: f32) {
        if self.puffs.len() >= PUFFS {
            self.puffs.remove(0);
        }
        let (c, _) = SPRINGS[i];
        let p = [
            c[0] + self.rng.signed() * 0.15 + WIND[0] * age,
            y + 0.35 * age,
            c[1] + self.rng.signed() * 0.15 + WIND[1] * age,
        ];
        self.puffs.push(Puff {
            p,
            r: 0.1 + 0.08 * self.rng.unit() + 0.1 * age,
            age,
            life: 5.0 + 3.0 * self.rng.unit(),
        });
    }

    /// Sets spring `i` spouting (or boosts it, already going).
    pub fn spout(&mut self, i: usize) {
        if let Some(s) = self.springs.get_mut(i) {
            if s.spout.is_finite() && s.spout < SPOUT * 0.6 {
                s.spout = s.spout.min(0.3);
            } else {
                s.spout = 0.0;
            }
            s.next = 25.0 + 15.0 * self.rng.unit();
            self.spouted += 1;
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        let mut roar: f32 = 0.0;
        for i in 0..2 {
            let mut s = self.springs[i];
            s.next -= dt;
            if s.next <= 0.0 {
                self.springs[i] = s;
                self.spout(i);
                s = self.springs[i];
            }
            let top = SPRINGS[i].1;
            if s.spout.is_finite() {
                s.spout += dt;
                let rise = (s.spout / 0.35).min(1.0);
                let fall = ((SPOUT - s.spout) / 1.2).clamp(0.0, 1.0);
                let surge = 1.0 + 0.12 * (s.spout * 9.0).sin();
                s.column = top * rise * fall * surge;
                roar = roar.max(rise * fall);
                if s.spout > SPOUT {
                    s.spout = f32::INFINITY;
                    s.column = 0.0;
                }
            }
            s.bubble += dt * (1.3 + 2.0 * s.column);
            if s.bubble >= 1.0 {
                s.bubble -= 1.0;
                self.bubbles += 1;
            }
            s.puff_t -= dt;
            let busy = s.column > 0.05;
            if s.puff_t <= 0.0 {
                s.puff_t = if busy { 0.06 } else { 0.3 };
                self.springs[i] = s;
                let y = if busy {
                    s.column * self.rng.unit()
                } else {
                    0.1
                };
                self.puff(i, y, 0.0);
                if busy {
                    self.spray(i, s.column);
                }
                s = self.springs[i];
            }
            self.springs[i] = s;
        }
        self.roar = roar;
        for p in &mut self.puffs {
            p.age += dt;
            p.p[0] += WIND[0] * dt;
            p.p[1] += 0.35 * dt / (1.0 + 0.3 * p.age);
            p.p[2] += WIND[1] * dt;
            p.r += 0.1 * dt;
        }
        self.puffs.retain(|p| p.age < p.life);
        for d in &mut self.drops {
            d.v[1] -= 9.8 * dt;
            for k in 0..3 {
                d.p[k] += d.v[k] * dt;
            }
        }
        self.drops.retain(|d| d.p[1] > -0.05);
    }

    fn spray(&mut self, i: usize, column: f32) {
        let (c, _) = SPRINGS[i];
        for _ in 0..4 {
            if self.drops.len() >= DROPS {
                break;
            }
            let up = (2.0 * 9.8 * column).sqrt() * (0.5 + 0.5 * self.rng.unit());
            self.drops.push(Drop {
                p: [c[0], column * (0.6 + 0.4 * self.rng.unit()), c[1]],
                v: [
                    self.rng.signed() * 0.7 + WIND[0],
                    up * 0.3,
                    self.rng.signed() * 0.5 + WIND[1],
                ],
            });
        }
    }

    /// How thick the steam is over a point of the lake (0..1): the flock's veil.
    pub fn veil(&self, p: [f32; 2]) -> f32 {
        let mut v: f32 = 0.0;
        for q in &self.puffs {
            let d = ((q.p[0] - p[0]).powi(2) + (q.p[2] - p[1]).powi(2)).sqrt();
            v += (1.0 - d / (q.r * 1.5)).max(0.0) * (1.0 - q.age / q.life);
        }
        v.min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_spouts_and_the_steam_is_bounded() {
        let mut s = Springs::new(1);
        s.spout(1);
        let mut most: f32 = 0.0;
        for _ in 0..600 {
            s.step(1.0 / 60.0);
            most = most.max(s.springs[1].column);
            assert!(s.puffs.len() <= PUFFS && s.drops.len() <= DROPS);
        }
        assert!(most > 0.9, "{most}");
    }
}
