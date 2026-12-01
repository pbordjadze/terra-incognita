//! The steam: puffs of paraffin paper drifting on the wind, rising and spreading. Each puff keeps its cut while
//! it is moved a little each frame, and is swapped for a bigger, thinner one every third of a second as it
//! spreads (paper can be moved but not stretched: a growing cloud is a run of new cuts). The side toward the low
//! sun carries a sheet of rose, the side away a sheet of violet, the colours laid side by side rather than mixed.
//!
//! Steam shows only because the air is cold enough to condense it into droplets: with that rule off the puffs
//! are still there, but clear (nothing is laid).

use crate::cut::{outline, puff, Cuts, Mat, Rng};
use crate::scene::{far_springs, Camera};

pub struct Puff {
    p: [f32; 3],
    v: [f32; 3],
    r: f32,
    grow: f32,
    age: f32,
    life: f32,
    seed: u32,
    /// how thin it is born (a fountain's steam is thin at once: the water shows through)
    thin: f32,
}

pub struct Steam {
    pub puffs: Vec<Puff>,
    /// the wind along the glass (m/s, + to the right)
    pub wind: f32,
    wisp: f32,
    gust: f32,
    rng: Rng,
}

const ROSE: [f32; 3] = [1.0, 0.86, 0.86];
const SHADE: [f32; 3] = [0.84, 0.82, 1.0];

impl Default for Steam {
    fn default() -> Self {
        Self::new()
    }
}

impl Steam {
    pub fn new() -> Steam {
        Steam {
            puffs: Vec::new(),
            wind: 2.2,
            wisp: 0.0,
            gust: 0.0,
            rng: Rng::new(4242),
        }
    }

    /// A puff of `r` m at `p`, rising at `up` m/s.
    pub fn puff_at(&mut self, p: [f32; 3], r: f32, up: f32) {
        self.puff_thin(p, r, up, 0.0);
    }

    /// A puff born `thin` (0 dense .. 1 clear).
    pub fn puff_thin(&mut self, p: [f32; 3], r: f32, up: f32, thin: f32) {
        if self.puffs.len() >= 110 {
            // the oldest goes: it had thinned to nothing anyway
            if let Some((i, _)) = self
                .puffs
                .iter()
                .enumerate()
                .max_by(|a, b| (a.1.age / a.1.life).total_cmp(&(b.1.age / b.1.life)))
            {
                self.puffs.swap_remove(i);
            }
        }
        let seed = (self.rng.f() * 1e7) as u32;
        let life = self.rng.range(5.0, 9.0) * (0.6 + r * 0.25).min(1.6);
        self.puffs.push(Puff {
            p,
            v: [self.wind * 0.3, up, 0.0],
            r,
            grow: self.rng.range(0.25, 0.55) * (0.5 + r * 0.25),
            age: 0.0,
            life,
            seed,
            thin,
        });
    }

    /// The fountain's top giving off its steam, a big cloud that keeps rising on its own heat.
    pub fn plume(&mut self, top: f32, dt: f32) {
        let n = (dt * 1.6 + self.rng.f()) as usize;
        for _ in 0..n {
            let y = top * self.rng.range(0.55, 1.0);
            let lean = self.wind * 0.012 * y * y / top.max(1.0);
            // (off the column's downwind side, so the water stays in view)
            let p = [lean + 2.2 + self.rng.f() * 1.5, y, self.rng.s() * 1.0];
            let (r, up) = (self.rng.range(1.4, 2.8), self.rng.range(1.2, 3.0));
            self.puff_thin(p, r, up, 0.6);
        }
    }

    pub fn update(&mut self, dt: f32, pool_rate: f32) {
        // the wind gusts and slackens
        self.gust += dt * 0.23;
        self.wind = 2.2 + 1.0 * (self.gust.sin() * 0.7 + (self.gust * 2.7).sin() * 0.3);
        // the pool always steams a little, and the field's other springs
        self.wisp += dt * pool_rate;
        while self.wisp >= 1.0 {
            self.wisp -= 1.0;
            let a = self.rng.f() * std::f32::consts::TAU;
            // mostly off the pool's edges, where the water is shallow and steams in the cold
            let r = 1.6 + self.rng.f().sqrt() * 2.2;
            let (s, up) = (self.rng.range(0.4, 0.8), self.rng.range(0.4, 0.9));
            self.puff_at([a.cos() * r, 0.2, a.sin() * r], s, up);
            if self.rng.f() < 0.25 {
                let s = far_springs();
                let at = s[(self.rng.f() * s.len() as f32) as usize % s.len()];
                let s = self.rng.range(2.5, 4.0);
                self.puff_at([at[0], 0.5, at[2]], s, 1.2);
            }
        }
        for p in &mut self.puffs {
            p.age += dt;
            // carried by the wind, rising on its own warmth until it has cooled to the air's
            let warm = (1.0 - p.age / p.life).max(0.0);
            p.v[0] += (self.wind - p.v[0]) * (dt * 0.8).min(1.0);
            p.v[1] += (0.25 * warm - p.v[1] * 0.25) * dt;
            for k in 0..3 {
                p.p[k] += p.v[k] * dt;
            }
            p.r += p.grow * dt;
        }
        self.puffs.retain(|p| p.age < p.life);
    }

    /// Lays the steam, far puffs first (the order doesn't matter on a light table, but the cuts are kept in
    /// a steady order so a frame's replay is the same).
    pub fn draw(&self, c: &mut Cuts, cam: &Camera, condense: bool) {
        if !condense {
            return;
        }
        for p in &self.puffs {
            let at = cam.at(p.p);
            let s = cam.scale(p.p[2]);
            // swapped for a new, bigger cut every third of a second
            let gen = (p.age / 0.33) as u32;
            let mut rng = Rng::new(p.seed.wrapping_add(gen * 977));
            let r = p.r * s;
            if r < 1.0 {
                continue;
            }
            let k = p.age / p.life;
            let thin = (p.thin + (1.0 - p.thin) * k * k * 0.9).min(0.94);
            let lobes = 3.0 + (p.seed % 4) as f32;
            let ph = rng.f() * 6.0;
            let n = 14 + (r / (5.0 * cam.size[0] / 1179.0)).min(22.0) as usize;
            // (big cuts are cut with more, gentler snips: a crumpled edge reads as tissue, not cloud)
            let jag = if r > 40.0 { 0.4 } else { 0.8 };
            let rim = outline(at, n, 0.0, &mut rng, jag, |a| {
                puff(r, r * 0.72, lobes, ph, a)
            });
            c.fan(
                at,
                &rim,
                &Mat::wax([0.98, 0.98, 0.99]).paler(thin),
                140.0 + (p.seed % 97) as f32,
                0.0,
            );
            if r > 6.0 && k < 0.8 {
                // the sun's side and the shadow's: smaller sheets, offset
                let lit = [at[0] - r * 0.28, at[1] + r * 0.12];
                let rim = outline(lit, 9, 0.0, &mut rng, 0.8, |a| {
                    puff(r * 0.55, r * 0.42, lobes, ph + 1.0, a)
                });
                c.fan(lit, &rim, &Mat::cello(ROSE).paler(thin), 141.0, 0.0);
                let dark = [at[0] + r * 0.3, at[1] - r * 0.15];
                let rim = outline(dark, 9, 0.0, &mut rng, 0.8, |a| {
                    puff(r * 0.5, r * 0.38, lobes, ph + 2.0, a)
                });
                c.fan(dark, &rim, &Mat::cello(SHADE).paler(thin), 142.0, 0.0);
            }
        }
    }

    /// How much steam is about (for the sound's wind).
    pub fn amount(&self) -> f32 {
        self.puffs
            .iter()
            .map(|p| p.r * (1.0 - p.age / p.life))
            .sum::<f32>()
            / 60.0
    }
}
