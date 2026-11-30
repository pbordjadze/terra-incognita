//! The mist: a sea of cloud below the summit, in banks that climb over the ridge's edge, stay, and
//! drain away again. On the stage it is Robertson's smoke ("on this light and undulating vapour",
//! Mémoires I p. 354): a grid of smoke density over the lower screen, carried by a slow wind and its
//! eddies (semi-Lagrangian advection), fed from below while a bank is in and left to thin when it
//! goes. The lanterns' light shows only where there is smoke to catch it.

use crate::glass::noise;

/// Grid cells across and down.
pub const GW: usize = 40;
pub const GH: usize = 64;
/// The grid covers the screen from this fraction of its height down to the bottom.
pub const TOP: f32 = 0.22;

pub struct Mist {
    /// density 0..~1 a cell
    pub rho: Vec<f32>,
    /// the wind a cell (cells a second)
    vel: Vec<[f32; 2]>,
    tmp: Vec<f32>,
    /// where the bank's top stands, screen fraction (smaller is higher)
    pub top: f32,
    t: f32,
    seed: u32,
}

impl Mist {
    pub fn new(seed: u32) -> Mist {
        Mist {
            rho: vec![0.0; GW * GH],
            vel: vec![[0.0; 2]; GW * GH],
            tmp: vec![0.0; GW * GH],
            top: 1.1,
            t: 0.0,
            seed,
        }
    }

    /// Density at a screen point given as fractions of the screen (bilinear).
    pub fn at(&self, fx: f32, fy: f32) -> f32 {
        let gx = (fx * GW as f32 - 0.5).clamp(0.0, GW as f32 - 1.001);
        let gy = ((fy - TOP) / (1.0 - TOP) * GH as f32 - 0.5).clamp(0.0, GH as f32 - 1.001);
        sample(&self.rho, gx, gy)
    }

    /// One step: `bank` 0..1 is how much cloud the valley is sending up, `top` the screen fraction its
    /// upper surface reaches when fully in, `wind` cells a second across.
    pub fn step(&mut self, dt: f32, bank: f32, top: f32, wind: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        // the surface climbs from below the rocks to `top` as the bank comes in, and sinks as it goes
        let want = top + (1.0 - bank) * (1.05 - top);
        self.top += (want - self.top) * (1.0 - (-dt / 2.2).exp());
        let t = self.t;
        for j in 0..GH {
            for i in 0..GW {
                // eddies: the curl of a slowly drifting noise, plus the wind along the valley
                let (x, y) = (i as f32 * 0.11, j as f32 * 0.11);
                let e = 0.07;
                let n = |x: f32, y: f32| noise(x + t * 0.05, y - t * 0.03, self.seed);
                let dx = (n(x, y + e) - n(x, y - e)) / (2.0 * e);
                let dy = (n(x + e, y) - n(x - e, y)) / (2.0 * e);
                self.vel[j * GW + i] = [wind + dx * 1.4, -dy * 1.1 - 0.15];
            }
        }
        // carried by the wind (semi-Lagrangian: each cell takes what was upwind of it)
        for j in 0..GH {
            for i in 0..GW {
                let v = self.vel[j * GW + i];
                let sx = (i as f32 - v[0] * dt).rem_euclid(GW as f32);
                let sy = (j as f32 - v[1] * dt).clamp(0.0, GH as f32 - 1.001);
                self.tmp[j * GW + i] = sample_wrap(&self.rho, sx, sy);
            }
        }
        std::mem::swap(&mut self.rho, &mut self.tmp);
        // fed toward the bank's body below its surface, a billowed edge; thinned above it
        let surface = self.top;
        for j in 0..GH {
            let fy = TOP + (j as f32 + 0.5) / GH as f32 * (1.0 - TOP);
            for i in 0..GW {
                let fx = (i as f32 + 0.5) / GW as f32;
                let billow = (noise(fx * 5.0 - t * 0.08, t * 0.05, self.seed ^ 7) - 0.5) * 0.07
                    + (noise(fx * 13.0 + t * 0.11, 3.0, self.seed ^ 9) - 0.5) * 0.025;
                let edge = surface + billow;
                let body = ((fy - edge) / 0.06).clamp(0.0, 1.0);
                let lumps =
                    0.65 + 0.7 * noise(fx * 6.0 + t * 0.04, fy * 5.0 - t * 0.02, self.seed ^ 3);
                let target = body * lumps * bank.max(0.0);
                let k = &mut self.rho[j * GW + i];
                let rate = if target > *k { 0.9 } else { 0.6 };
                *k += (target - *k) * (1.0 - (-dt * rate).exp());
                if !k.is_finite() {
                    *k = 0.0;
                }
                *k = k.clamp(0.0, 1.5);
            }
        }
    }

    /// The grid as half floats, density only, row by row (for the texture).
    pub fn texels(&self, out: &mut Vec<u16>) {
        out.clear();
        out.extend(self.rho.iter().map(|&r| toy_kit::field::half(r)));
    }
}

fn sample(g: &[f32], x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as usize, y.floor() as usize);
    let (fx, fy) = (x - i as f32, y - j as f32);
    let i1 = (i + 1).min(GW - 1);
    let j1 = (j + 1).min(GH - 1);
    let a = g[j * GW + i] + (g[j * GW + i1] - g[j * GW + i]) * fx;
    let b = g[j1 * GW + i] + (g[j1 * GW + i1] - g[j1 * GW + i]) * fx;
    a + (b - a) * fy
}

fn sample_wrap(g: &[f32], x: f32, y: f32) -> f32 {
    let i = x.floor() as usize % GW;
    let j = (y.floor() as usize).min(GH - 1);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let i1 = (i + 1) % GW;
    let j1 = (j + 1).min(GH - 1);
    let a = g[j * GW + i] + (g[j * GW + i1] - g[j * GW + i]) * fx;
    let b = g[j1 * GW + i] + (g[j1 * GW + i1] - g[j1 * GW + i]) * fx;
    a + (b - a) * fy
}
