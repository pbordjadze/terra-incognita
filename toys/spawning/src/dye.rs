//! The dish on the projector: two liquids between clock glasses, as a liquid light show's were. Water dyed
//! with food colouring (`water`: cyan, magenta and yellow dye a cell, and the milk of the sperm), and drops
//! of oil in it (`oil.rs`), each dyed, held round by its surface tension. Oil and water don't mix: where a
//! drop is, it pushes the water and its dye aside (`water.wgsl`).
//!
//! The water is a grid on the CPU, carried each step along one stirring flow: the lamp's heat in slow
//! overturning eddies, the wind along the surface, a hand's swirls where a finger drags (and where the hand
//! at the projector rocks the dish), and the rising bundles shouldering the oil aside. The drops ride the
//! same flow (`vel`). Above the surface is the sky's own glass (`water.wgsl`), which no flow reaches.

use crate::oil::Oil;

/// Cells across and down (the field is three grids side by side: the water, the oil's shape, its dye).
pub const NX: usize = 64;
pub const NY: usize = 138;
/// The most swirls going at once, and how long one lasts (seconds).
const SWIRLS: usize = 10;
const SWIRL_S: f32 = 5.0;
/// How strongly the lamp's heat stirs the dish.
const STIR: f32 = 0.2;

/// A hand's swirl: where (cells), how strong (cells a second at its edge) and how old.
#[derive(Clone, Copy, Debug)]
pub struct Swirl {
    pub x: f32,
    pub y: f32,
    pub spin: f32,
    pub age: f32,
}

pub struct Dye {
    pub water: Vec<[f32; 4]>,
    pub oil: Oil,
    /// the three grids, row by row, for the field (`cells`)
    both: Vec<[f32; 4]>,
    spare_w: Vec<[f32; 4]>,
    /// the flow at each cell this step (cells a second), for the drops
    vel: Vec<[f32; 4]>,
    /// bundles rising a cell this frame (counted, then blurred once)
    crowd: Vec<f32>,
    spare_c: Vec<f32>,
    pub swirls: Vec<Swirl>,
    cols: Vec<[f32; 5]>,
    rows: Vec<[f32; 4]>,
    /// the eddies' clock (seconds): the shared night's, so friends' dishes stir alike
    pub t: f32,
}

impl Default for Dye {
    fn default() -> Dye {
        Dye::new()
    }
}

fn sample(c: &[[f32; 4]], x: f32, y: f32) -> [f32; 4] {
    let x = x.clamp(0.0, (NX - 1) as f32);
    let y = y.clamp(0.0, (NY - 1) as f32);
    let i = (x as usize).min(NX - 2);
    let j = (y as usize).min(NY - 2);
    let fx = x - i as f32;
    let fy = y - j as f32;
    let a = c[j * NX + i];
    let b = c[j * NX + i + 1];
    let d = c[(j + 1) * NX + i];
    let e = c[(j + 1) * NX + i + 1];
    let mut o = [0.0; 4];
    for k in 0..4 {
        o[k] = (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (d[k] * (1.0 - fx) + e[k] * fx) * fy;
    }
    o
}

/// The surface's row (cells from the top).
fn surface_row() -> f32 {
    crate::water::SURFACE * NY as f32
}

/// The look of the water: the twilight left (`sun`), and how much of it is the dawn's (pale) rather than
/// the dusk's (orange and rose).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub sun: f32,
    pub dawn: f32,
}

impl Dye {
    pub fn new() -> Dye {
        let n = NX * NY;
        let mut d = Dye {
            water: vec![[0.0; 4]; n],
            oil: Oil::new(),
            both: vec![[0.0; 4]; 3 * n],
            spare_w: vec![[0.0; 4]; n],
            vel: vec![[0.0; 4]; n],
            crowd: vec![0.0; n],
            spare_c: vec![0.0; n],
            swirls: Vec::with_capacity(SWIRLS),
            cols: vec![[0.0; 5]; NX],
            rows: vec![[0.0; 4]; NY],
            t: 0.0,
        };
        d.fill(Light {
            sun: 1.0,
            dawn: 0.0,
        });
        d
    }

    /// The water as it settles to in this light, everywhere (a new night begun in it, unseen).
    pub fn fill(&mut self, light: Light) {
        for j in 0..NY {
            for i in 0..NX {
                self.water[j * NX + i] = target(j as f32 / NY as f32, light);
            }
        }
        self.swirls.clear();
    }

    /// The three grids side by side, row by row (the field's grid is `3 NX` across): the water, the oil's
    /// distances, the oil's dye.
    pub fn cells(&mut self) -> &[[f32; 4]] {
        self.oil.splat();
        for j in 0..NY {
            let row = j * 3 * NX;
            let (a, b) = (j * NX, (j + 1) * NX);
            self.both[row..row + NX].copy_from_slice(&self.water[a..b]);
            self.both[row + NX..row + 2 * NX].copy_from_slice(&self.oil.geo[a..b]);
            self.both[row + 2 * NX..row + 3 * NX].copy_from_slice(&self.oil.ink[a..b]);
        }
        &self.both
    }

    /// The eddies' sines for this step, a column's and a row's (so no cell needs its own).
    fn tables(&mut self) {
        use std::f32::consts::TAU;
        let t = self.t;
        for (i, c) in self.cols.iter_mut().enumerate() {
            let u = (i as f32 + 0.5) / NX as f32;
            let a = TAU * (u * 1.3 + t * 0.031);
            let cu = TAU * (u * 2.7 + t * 0.047);
            let lift = -0.6 * (-((u - 0.5) * (u - 0.5)) / 0.03).exp();
            *c = [a.sin(), a.cos(), cu.sin(), cu.cos(), lift];
        }
        for (j, r) in self.rows.iter_mut().enumerate() {
            let v = (j as f32 + 0.5) / NY as f32;
            let b = TAU * (v * 2.1 - t * 0.023);
            let cv = TAU * (v * 1.4 + t * 0.013);
            *r = [b.sin(), b.cos(), cv.sin(), cv.cos()];
        }
    }

    /// The stirring flow at a cell (cells a second): a few slow overturning eddies, the lamp's heat lifting
    /// the middle, the wind along the surface, and the hands' swirls.
    fn flow(&self, i: usize, j: usize, wind: f32) -> (f32, f32) {
        use std::f32::consts::TAU;
        let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
        let [sa, ca, scu, ccu, lift] = self.cols[i];
        let [sb, cb, scv, ccv] = self.rows[j];
        // c = cu − cv
        let cc = ccu * ccv + scu * scv;
        // ψ = sin a · sin b + 0.45 sin c; u = ∂ψ/∂y, v = −∂ψ/∂x (in cells)
        let dpsi_dv = sa * cb * TAU * 2.1 + 0.45 * cc * -TAU * 1.4;
        let dpsi_du = ca * sb * TAU * 1.3 + 0.45 * cc * TAU * 2.7;
        let near = (y - surface_row()).max(0.0);
        let surf = (1.0 - near / 8.0).max(0.0);
        let mut fx = dpsi_dv * STIR + wind * NX as f32 * surf;
        let mut fy = -dpsi_du * STIR * (NY as f32 / NX as f32) * 0.5 + lift;
        for s in &self.swirls {
            let (dx, dy) = (x - s.x, y - s.y);
            let q = dx * dx + dy * dy;
            // (it winds up in its first half second and slows as it ages)
            let fade = (s.age / 0.5).min(1.0) * (1.0 - s.age / SWIRL_S).max(0.0);
            // a vortex with a soft core, eight cells across, thinning with distance
            let far = 1.0 / (1.0 + q / 500.0);
            let w = s.spin * fade * 9.0 / (q + 36.0) * far * far;
            fx += -dy * w;
            fy += dx * w;
        }
        (fx, fy)
    }

    /// The flow at a place in cells, as last stepped.
    pub fn flow_at(&self, x: f32, y: f32) -> (f32, f32) {
        let v = sample(&self.vel, x - 0.5, y - 0.5);
        (v[0], v[1])
    }

    /// Counts a rising bundle at a place (fractions of the screen), for the push it gives the oil.
    pub fn crowd_at(&mut self, x: f32, y: f32) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        let i = (x * NX as f32) as i32;
        let j = (y * NY as f32) as i32;
        if i >= 0 && j >= 0 && (i as usize) < NX && (j as usize) < NY {
            self.crowd[j as usize * NX + i as usize] += 1.0;
        }
    }

    /// A hand's swirl at a place (fractions of the screen), `spin` its strength.
    pub fn swirl(&mut self, x: f32, y: f32, spin: f32) {
        if !x.is_finite() || !y.is_finite() || !spin.is_finite() {
            return;
        }
        if self.swirls.len() >= SWIRLS {
            self.swirls.remove(0);
        }
        self.swirls.push(Swirl {
            x: x.clamp(0.0, 1.0) * NX as f32,
            y: y.clamp(crate::water::SURFACE, 1.0) * NY as f32,
            spin: spin.clamp(-30.0, 30.0),
            age: 0.0,
        });
    }

    /// The crowd of bundles blurred once.
    fn blur_crowd(&mut self) {
        for j in 0..NY {
            for i in 0..NX {
                let mut s = 0.0;
                for (di, dj) in [(0i32, 0i32), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (a, b) = (i as i32 + di, j as i32 + dj);
                    if a >= 0 && b >= 0 && (a as usize) < NX && (b as usize) < NY {
                        s += self.crowd[b as usize * NX + a as usize];
                    }
                }
                self.spare_c[j * NX + i] = (s * 0.2).min(6.0);
            }
        }
        std::mem::swap(&mut self.crowd, &mut self.spare_c);
    }

    /// The slope of the bundles' crowd at a place (cells), which shoulders the oil aside.
    fn shove_at(&self, x: f32, y: f32) -> (f32, f32) {
        let at = |i: i32, j: i32| {
            let i = i.clamp(0, NX as i32 - 1) as usize;
            let j = j.clamp(0, NY as i32 - 1) as usize;
            self.crowd[j * NX + i]
        };
        let (i, j) = (x as i32, y as i32);
        (at(i + 2, j) - at(i - 2, j), at(i, j + 2) - at(i, j - 2))
    }

    /// One step: `light` the water settles toward, `wind` the surface's drift (fractions a second).
    pub fn step(&mut self, dt: f32, light: Light, wind: f32, motion: bool) {
        let dt = dt.clamp(0.0, 0.1);
        if motion {
            for s in self.swirls.iter_mut() {
                s.age += dt;
            }
            self.swirls.retain(|s| s.age < SWIRL_S);
        }
        self.blur_crowd();
        self.tables();
        // (the hand wipes the dish quickly at dawn; the next dusk comes into it slowly)
        let quick = if self.oil.wiping {
            5.0 * light.dawn
        } else {
            0.0
        };
        for j in 0..NY {
            let goal = target(j as f32 / NY as f32, light);
            for i in 0..NX {
                let (x, y) = (i as f32 + 0.5, j as f32 + 0.5);
                let (u, v) = if motion {
                    self.flow(i, j, wind)
                } else {
                    (0.0, 0.0)
                };
                self.vel[j * NX + i] = [u, v, 0.0, 0.0];
                let c = sample(&self.water, x - 0.5 - u * dt, y - 0.5 - v * dt);
                self.spare_w[j * NX + i] = settle(c, goal, dt * (1.0 + quick));
            }
        }
        std::mem::swap(&mut self.water, &mut self.spare_w);
        if motion {
            let top = surface_row();
            let mut oil = std::mem::take(&mut self.oil);
            oil.step(dt, top, &|x, y| self.flow_at(x, y), &|x, y| {
                self.shove_at(x, y)
            });
            self.oil = oil;
        }
        self.crowd.fill(0.0);
    }

    /// Adds water dye `k` (0 cyan, 1 magenta, 2 yellow, 3 milk) around a place (fractions of the screen),
    /// `r` cells across.
    pub fn stain(&mut self, x: f32, y: f32, k: usize, amount: f32, r: f32) {
        if k > 3 {
            return;
        }
        let mut add = [0.0; 4];
        add[k] = amount;
        each_near(x, y, r, |i, q| {
            let c = &mut self.water[i];
            for (v, a) in c.iter_mut().zip(add) {
                *v = (*v + a * q).min(4.0);
            }
        });
    }

    /// Adds water dyed a tint (cyan, magenta, yellow) around a place: poured in, it takes the place of the
    /// water there, so the blue thins where a colour without it goes.
    pub fn tint(&mut self, x: f32, y: f32, tint: [f32; 3], amount: f32, r: f32) {
        if tint.iter().any(|v| !v.is_finite()) || !amount.is_finite() {
            return;
        }
        let thin = (1.0 - tint[0]).clamp(0.0, 1.0) * 0.6;
        each_near(x, y, r, |i, q| {
            let c = &mut self.water[i];
            let a = (amount * q).clamp(0.0, 1.0);
            c[0] *= 1.0 - thin * a;
            for k in 0..3 {
                c[k] = (c[k] + tint[k] * a).min(4.0);
            }
        });
    }
}

/// A cell's dye eased toward the light's (the reef's colours linger, thinning slowly).
fn settle(mut c: [f32; 4], goal: [f32; 4], dt: f32) -> [f32; 4] {
    let relax = [0.12, 0.2, 0.2, 0.0];
    let fade = [0.0, 0.0, 0.0, 0.08];
    for k in 0..4 {
        // (the yellow thins fastest, so the sunset's leavings don't brown the night)
        let rate = if c[k] > goal[k] && k < 3 {
            [0.04, 0.035, 0.35][k]
        } else {
            relax[k]
        };
        c[k] += (goal[k] - c[k]) * (rate * dt).min(1.0);
        c[k] *= 1.0 - fade[k] * dt;
        c[k] = crate::fin(c[k]).clamp(0.0, 4.0);
    }
    c
}

/// Each cell near a place (fractions of the screen), within `r` cells, with its weight (a soft disc).
fn each_near(x: f32, y: f32, r: f32, mut f: impl FnMut(usize, f32)) {
    if !x.is_finite() || !y.is_finite() || !r.is_finite() || r <= 0.0 {
        return;
    }
    let (cx, cy) = (x * NX as f32, y * NY as f32);
    let r = r.min(12.0);
    let reach = r.ceil() as i32 + 1;
    for dj in -reach..=reach {
        for di in -reach..=reach {
            let i = cx as i32 + di;
            let j = cy as i32 + dj;
            if i < 0 || j < 0 || i >= NX as i32 || j >= NY as i32 {
                continue;
            }
            let q = ((i as f32 + 0.5 - cx).powi(2) + (j as f32 + 0.5 - cy).powi(2)) / (r * r);
            if q < 1.6 {
                f(j as usize * NX + i as usize, (-q * q).exp());
            }
        }
    }
}

/// What the water's dyes tend to at depth `y` (0 the top, 1 the bottom) in a light: the night's deep blue
/// (cyan with some magenta, more with depth); at dusk the sunset's light let down near the surface, a clean
/// orange (yellow, a little magenta) over a band of rose (magenta alone), the cyan thinned under both; at
/// dawn the water thinned pale, a little gold at the top.
pub fn target(y: f32, light: Light) -> [f32; 4] {
    let s = crate::water::SURFACE;
    let d = ((y - s) / (1.0 - s)).clamp(0.0, 1.0);
    let sun = light.sun.clamp(0.0, 1.0);
    let dawn = light.dawn.clamp(0.0, 1.0);
    let night = 1.0 - sun;
    let near = (1.0 - d / 0.5).max(0.0);
    let dusk = sun * (1.0 - dawn);
    // (the orange goes first as the light goes, the rose after it, so the night's cyan meets rose, violet,
    // never the yellow, which would green it)
    let orange = dusk.powi(3) * near.powi(3);
    let rose = dusk * (4.0 * near * (1.0 - near)).powi(2) * near.sqrt();
    let warm = orange.max(rose).min(1.0);
    let day = sun * dawn;
    let cyan = (0.62 + 0.55 * d + 0.3 * night) * (1.0 - 0.95 * warm.sqrt()) * (1.0 - 0.45 * day);
    let magenta =
        (0.3 + 0.16 * d) * (1.0 - 0.6 * day) * (1.0 - 0.6 * orange) + 0.28 * orange + 1.05 * rose;
    let yellow = 0.02 + 1.25 * orange + 0.3 * day * near;
    [cyan, magenta, yellow, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_bounded_and_finite() {
        let mut d = Dye::new();
        for n in 0..1200 {
            d.stain(0.5, 0.2, n % 4, 3.0, 2.0);
            d.tint(0.4, 0.7, [0.0, 1.2, 0.2], 1.0, 3.0);
            d.oil.pour(0.4, 0.7, [0.0, 1.2, 0.2], 2.5, n % 2 == 0);
            d.crowd_at(0.4, 0.6);
            if n % 50 == 0 {
                d.swirl(0.5, 0.5, 20.0);
            }
            let sun = (1.0 - n as f32 / 300.0).max(0.0);
            d.step(1.0 / 30.0, Light { sun, dawn: 0.0 }, 0.05, true);
        }
        let fine = |c: &[[f32; 4]]| {
            c.iter()
                .all(|c| c.iter().all(|v| v.is_finite() && (0.0..=4.0).contains(v)))
        };
        assert!(fine(&d.water));
        assert_eq!(d.cells().len(), 3 * NX * NY);
    }

    #[test]
    fn a_drop_rises_and_a_swirl_carries_it_round() {
        let mut d = Dye::new();
        d.oil.pour(0.5, 0.7, [0.0, 1.0, 0.0], 3.0, false);
        let y0 = d.oil.blobs[0].y;
        for _ in 0..300 {
            d.step(1.0 / 30.0, Light::default(), 0.0, true);
        }
        assert!(d.oil.blobs[0].y < y0 - 2.0, "{} {y0}", d.oil.blobs[0].y);
        let b = d.oil.blobs[0];
        d.swirl(b.x / NX as f32 + 0.1, b.y / NY as f32, 30.0);
        for _ in 0..30 {
            d.step(1.0 / 30.0, Light::default(), 0.0, true);
        }
        let c = d.oil.blobs[0];
        assert!((c.x - b.x).hypot(c.y - b.y) > 3.0, "{b:?} {c:?}");
    }

    #[test]
    fn the_dusk_is_orange_over_rose_and_the_dawn_pale() {
        let dusk = Light {
            sun: 1.0,
            dawn: 0.0,
        };
        let top = target(0.17, dusk);
        assert!(top[2] > 2.0 * top[1] && top[0] < 0.2, "{top:?}");
        let band = target(0.33, dusk);
        assert!(band[1] > 2.0 * band[2], "{band:?}");
        let dawn = target(
            0.3,
            Light {
                sun: 0.7,
                dawn: 1.0,
            },
        );
        let night = target(0.3, Light::default());
        assert!(
            dawn.iter().sum::<f32>() < night.iter().sum::<f32>(),
            "{dawn:?}"
        );
    }
}
