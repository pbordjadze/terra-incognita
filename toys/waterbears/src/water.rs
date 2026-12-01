//! The film of water on the moss, as a grid of how wet each place is (0 dry .. 1 a full film). The moss
//! holds it by capillarity, so a wet place stays wet and the film creeps slowly back into a dry one
//! (diffusion); a finger is the sun and dries where it goes; a drop lands as a lens that spreads in a
//! fraction of a second. With the moss's hold switched off the film drains and evaporates in seconds.

use crate::world::{dist, smooth};

/// The grid's cell (µm).
pub const CELL: f32 = 30.0;
/// How fast the film creeps (µm² a second, as a diffusion).
const CREEP: f32 = 2600.0;
/// How fast the film goes with the moss's hold switched off (a second, of a full film).
const DRAIN: f32 = 0.55;
/// The sun under a finger: how far it reaches (µm) and how fast it dries the film there (a second).
pub const SUN_R: f32 = 300.0;
const SUN_RATE: f32 = 4.0;
/// A lens spreads to its full size in about this long (s), and is gone into the film after `LENS_S`.
const SPREAD_S: f32 = 0.16;
pub const LENS_S: f32 = 1.1;

/// A drop that has just landed: where, how long ago, how far it will spread (µm).
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub at: [f32; 2],
    pub age: f32,
    pub r: f32,
}

impl Lens {
    /// How far it has spread now (µm).
    pub fn radius(&self) -> f32 {
        self.r * (1.0 - (-self.age / SPREAD_S).exp()).max(0.05)
    }
}

pub struct Water {
    pub gw: usize,
    pub gh: usize,
    pub wet: Vec<f32>,
    tmp: Vec<f32>,
    pub lenses: Vec<Lens>,
    /// the moss holds its film (a switch)
    pub holds: bool,
}

impl Water {
    /// A film over `w` by `h` µm, wet but for a dry bay in one corner, where the opening's tun waits.
    pub fn new(w: f32, h: f32) -> Water {
        let gw = (w / CELL).ceil() as usize + 2;
        let gh = (h / CELL).ceil() as usize + 2;
        let mut wet = vec![1.0; gw * gh];
        let bay = [w * 0.86, h * 0.11];
        for gy in 0..gh {
            for gx in 0..gw {
                let p = [gx as f32 * CELL, gy as f32 * CELL];
                let d =
                    ((p[0] - bay[0]) / (w * 0.42)).powi(2) + ((p[1] - bay[1]) / (h * 0.1)).powi(2);
                wet[gy * gw + gx] = smooth(0.7, 1.15, d);
            }
        }
        Water {
            gw,
            gh,
            tmp: wet.clone(),
            wet,
            lenses: Vec::with_capacity(64),
            holds: true,
        }
    }

    /// How wet it is at `p` (µm), bilinear.
    pub fn at(&self, p: [f32; 2]) -> f32 {
        let x = (p[0] / CELL).clamp(0.0, (self.gw - 1) as f32 - 1e-3);
        let y = (p[1] / CELL).clamp(0.0, (self.gh - 1) as f32 - 1e-3);
        if !(x.is_finite() && y.is_finite()) {
            return 0.0;
        }
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let g = |i: usize, j: usize| self.wet[j * self.gw + i];
        let a = g(ix, iy) * (1.0 - fx) + g(ix + 1, iy) * fx;
        let b = g(ix, iy + 1) * (1.0 - fx) + g(ix + 1, iy + 1) * fx;
        a * (1.0 - fy) + b * fy
    }

    /// The mean wetness: how much of the field has its film.
    pub fn mean(&self) -> f32 {
        self.wet.iter().sum::<f32>() / self.wet.len().max(1) as f32
    }

    /// A drop lands at `p` and spreads to `r` µm.
    pub fn drop(&mut self, p: [f32; 2], r: f32) {
        if self.lenses.len() < 60 && p[0].is_finite() && p[1].is_finite() {
            self.lenses.push(Lens { at: p, age: 0.0, r });
        }
    }

    pub fn step(&mut self, dt: f32, suns: &[[f32; 2]]) {
        let dt = dt.clamp(0.0, 0.1);
        self.spread_lenses(dt);
        for s in suns {
            self.sun(*s, dt);
        }
        // the creep, in stable steps
        let k = CREEP / (CELL * CELL);
        let n = ((dt * k * 4.0) / 0.8).ceil().max(1.0) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            self.creep(h * k);
        }
        if !self.holds {
            for w in &mut self.wet {
                *w = (*w - DRAIN * dt).max(0.0);
            }
        }
    }

    fn spread_lenses(&mut self, dt: f32) {
        for l in &mut self.lenses {
            l.age += dt;
        }
        for i in 0..self.lenses.len() {
            let l = self.lenses[i];
            let r = l.radius();
            self.stamp(l.at, r, 1.0);
        }
        self.lenses.retain(|l| l.age < LENS_S);
    }

    /// Wets everything within `r` of `p` to at least `to` (a soft edge).
    fn stamp(&mut self, p: [f32; 2], r: f32, to: f32) {
        let (x0, x1, y0, y1) = self.span(p, r + CELL);
        for gy in y0..y1 {
            for gx in x0..x1 {
                let d = dist([gx as f32 * CELL, gy as f32 * CELL], p);
                let k = 1.0 - smooth(r - CELL, r + CELL * 0.5, d);
                let w = &mut self.wet[gy * self.gw + gx];
                *w = w.max(to * k);
            }
        }
    }

    fn sun(&mut self, p: [f32; 2], dt: f32) {
        let (x0, x1, y0, y1) = self.span(p, SUN_R * 1.6);
        for gy in y0..y1 {
            for gx in x0..x1 {
                let d = dist([gx as f32 * CELL, gy as f32 * CELL], p) / SUN_R;
                let k = (-d * d * 1.6).exp();
                let w = &mut self.wet[gy * self.gw + gx];
                *w = (*w - SUN_RATE * k * dt).max(0.0);
            }
        }
    }

    fn span(&self, p: [f32; 2], r: f32) -> (usize, usize, usize, usize) {
        let c = |v: f32, n: usize| (v / CELL).clamp(0.0, n as f32) as usize;
        (
            c(p[0] - r, self.gw),
            c(p[0] + r + CELL, self.gw),
            c(p[1] - r, self.gh),
            c(p[1] + r + CELL, self.gh),
        )
    }

    fn creep(&mut self, k: f32) {
        let (gw, gh) = (self.gw, self.gh);
        self.tmp.copy_from_slice(&self.wet);
        let s = &self.tmp;
        for gy in 0..gh {
            for gx in 0..gw {
                let i = gy * gw + gx;
                let c = s[i];
                let l = if gx > 0 { s[i - 1] } else { c };
                let r = if gx + 1 < gw { s[i + 1] } else { c };
                let u = if gy > 0 { s[i - gw] } else { c };
                let d = if gy + 1 < gh { s[i + gw] } else { c };
                self.wet[i] = (c + k * (l + r + u + d - 4.0 * c)).clamp(0.0, 1.0);
            }
        }
    }

    /// The film's edge at `level`, by marching squares: segments whose ends lie on the grid's edges, each
    /// end named by its edge (so a pen can wobble an end the same way in both segments that share it).
    pub fn contour(&self, level: f32, out: &mut Vec<([f32; 2], u32, [f32; 2], u32)>) {
        let (gw, gh) = (self.gw, self.gh);
        let g = |x: usize, y: usize| self.wet[y * gw + x];
        for gy in 0..gh - 1 {
            for gx in 0..gw - 1 {
                let v = [g(gx, gy), g(gx + 1, gy), g(gx + 1, gy + 1), g(gx, gy + 1)];
                let case = (v[0] > level) as u8
                    | ((v[1] > level) as u8) << 1
                    | ((v[2] > level) as u8) << 2
                    | ((v[3] > level) as u8) << 3;
                if case == 0 || case == 15 {
                    continue;
                }
                // the crossing on each edge: 0 top, 1 right, 2 bottom, 3 left
                let x = gx as f32 * CELL;
                let y = gy as f32 * CELL;
                let f = |a: f32, b: f32| ((level - a) / (b - a)).clamp(0.0, 1.0);
                let id = |e: u32| -> u32 {
                    match e {
                        0 => ((gy * gw + gx) * 2) as u32,
                        1 => ((gy * gw + gx + 1) * 2 + 1) as u32,
                        2 => (((gy + 1) * gw + gx) * 2) as u32,
                        _ => ((gy * gw + gx) * 2 + 1) as u32,
                    }
                };
                let pt = |e: u32| -> [f32; 2] {
                    match e {
                        0 => [x + CELL * f(v[0], v[1]), y],
                        1 => [x + CELL, y + CELL * f(v[1], v[2])],
                        2 => [x + CELL * f(v[3], v[2]), y + CELL],
                        _ => [x, y + CELL * f(v[0], v[3])],
                    }
                };
                for &(a, b) in edges(case) {
                    out.push((pt(a), id(a), pt(b), id(b)));
                }
            }
        }
    }
}

/// The edges a marching-squares case joins (the saddles split one way).
fn edges(case: u8) -> &'static [(u32, u32)] {
    match case {
        1 | 14 => &[(3, 0)],
        2 | 13 => &[(0, 1)],
        3 | 12 => &[(3, 1)],
        4 | 11 => &[(1, 2)],
        5 => &[(3, 0), (1, 2)],
        6 | 9 => &[(0, 2)],
        7 | 8 => &[(3, 2)],
        10 => &[(0, 1), (2, 3)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_dries_and_a_drop_wets_and_the_moss_holds_its_film() {
        let mut w = Water::new(1200.0, 2400.0);
        let p = [600.0, 1500.0];
        assert!(w.at(p) > 0.95);
        for _ in 0..30 {
            w.step(1.0 / 30.0, &[p]);
        }
        assert!(w.at(p) < 0.2, "dried {}", w.at(p));
        w.drop(p, 200.0);
        for _ in 0..10 {
            w.step(1.0 / 30.0, &[]);
        }
        assert!(w.at(p) > 0.9);
        let far = [200.0, 2350.0];
        for _ in 0..300 {
            w.step(1.0 / 30.0, &[]);
        }
        assert!(w.at(far) > 0.95, "held {}", w.at(far));
        w.holds = false;
        for _ in 0..90 {
            w.step(1.0 / 30.0, &[]);
        }
        assert!(w.at(far) < 0.05);
    }

    #[test]
    fn the_edge_is_found_where_the_film_ends() {
        let w = Water::new(1200.0, 2400.0);
        let mut segs = Vec::new();
        w.contour(0.5, &mut segs);
        assert!(!segs.is_empty());
        for (a, _, b, _) in &segs {
            assert!((w.at(*a) - 0.5).abs() < 0.2 && (w.at(*b) - 0.5).abs() < 0.2);
        }
    }
}
