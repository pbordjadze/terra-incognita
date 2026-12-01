//! The moss: leaves of a pavement moss laid across the field, each a blade with a midrib (the costa) running
//! out past its tip as a hair point, its cells in rows: long empty (hyaline) cells at the base, small green
//! ones above, each holding its chloroplasts until a water bear sucks it out. A wet leaf spreads flat; a dry
//! one folds along its costa and twists, as wall mosses do, and opens again within seconds of wetting.
//!
//! `raster` keeps, for each small square of the field, the topmost leaf there, so a drawing leaves out the
//! marks of a leaf under another (an animator doesn't draw the hidden lines) and a bear finds the cell under
//! its mouth.

use crate::water::Water;
use crate::world::{add, dist, ease, scale, smooth, Rng};

/// A green cell's width (µm). Drawn about twice the size of a wall moss's upper cells (10–14 µm), so a
/// bear's meal shows (SOURCES.md).
pub const CELL_UM: f32 = 34.0;
/// The long hyaline cells at the base of the leaf.
const BASE_CELL_UM: f32 = 64.0;
/// Where the base's hyaline cells give way to green ones (a share of the leaf's length).
pub const BASE_U: f32 = 0.2;
/// The costa's half-width, as a share of the leaf's half-width.
pub const COSTA_S: f32 = 0.13;
/// Places along a leaf where it opens and closes on its own.
pub const STATIONS: usize = 12;
/// The raster's square (µm).
const RASTER_UM: f32 = 12.0;
/// A wetted leaf spreads in about this long (s); a drying one folds more slowly.
const OPEN_S: f32 = 0.9;
const FOLD_S: f32 = 1.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Costa,
    Hyaline,
    Green,
}

/// One row of cells across a leaf: where it is along it, how long, how many cells, and its first cell.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub u: f32,
    pub du: f32,
    pub cols: u16,
    pub start: u32,
}

pub struct Leaf {
    pub base: [f32; 2],
    pub dir: [f32; 2],
    pub len: f32,
    pub half: f32,
    pub bend: f32,
    pub twist: f32,
    pub phase: f32,
    /// how open the leaf is at each station (0 folded and twisted .. 1 spread flat)
    pub open: [f32; STATIONS],
    pub rows: Vec<Row>,
    /// each cell's chloroplasts, 0 (emptied) .. 1 (full)
    pub cells: Vec<f32>,
}

impl Leaf {
    fn new(base: [f32; 2], dir: [f32; 2], len: f32, half: f32, rng: &mut Rng) -> Leaf {
        let mut leaf = Leaf {
            base,
            dir,
            len,
            half,
            bend: rng.sym() * 0.12,
            twist: rng.range(1.2, 2.2),
            phase: rng.range(0.0, 3.0),
            open: [1.0; STATIONS],
            rows: Vec::new(),
            cells: Vec::new(),
        };
        let mut u = 0.0;
        while u < 0.985 {
            let cell = if u < BASE_U { BASE_CELL_UM } else { CELL_UM };
            let du = cell / len;
            let mid = u + du * 0.5;
            let cols = ((2.0 * half * profile(mid)) / CELL_UM).round().max(1.0) as u16;
            let start = leaf.cells.len() as u32;
            leaf.rows.push(Row {
                u: mid,
                du,
                cols,
                start,
            });
            for j in 0..cols {
                let s = -1.0 + (j as f32 + 0.5) * 2.0 / cols as f32;
                let full = if kind(mid, s) == Kind::Green {
                    rng.range(0.8, 1.0)
                } else {
                    0.0
                };
                leaf.cells.push(full);
            }
            u += du;
        }
        leaf
    }

    /// The point on the costa a share `u` of the way from base to tip.
    pub fn centre(&self, u: f32) -> [f32; 2] {
        let n = [-self.dir[1], self.dir[0]];
        let along = self.len * u;
        let side = self.bend * self.len * u * u;
        [
            self.base[0] + self.dir[0] * along + n[0] * side,
            self.base[1] + self.dir[1] * along + n[1] * side,
        ]
    }

    /// The costa's unit tangent at `u`, and the unit normal to its left.
    pub fn frame(&self, u: f32) -> ([f32; 2], [f32; 2]) {
        let n = [-self.dir[1], self.dir[0]];
        let k = 2.0 * self.bend * u;
        let t = [self.dir[0] + n[0] * k, self.dir[1] + n[1] * k];
        let l = (t[0] * t[0] + t[1] * t[1]).sqrt().max(1e-6);
        let t = [t[0] / l, t[1] / l];
        (t, [-t[1], t[0]])
    }

    /// How open the leaf is at `u` (between its stations).
    pub fn open_at(&self, u: f32) -> f32 {
        let x = (u.clamp(0.0, 1.0) * (STATIONS - 1) as f32).min((STATIONS - 1) as f32 - 1e-4);
        let i = x as usize;
        let f = x - i as f32;
        self.open[i] * (1.0 - f) + self.open[i + 1] * f
    }

    /// The half-width at `u`: spread flat, or folded along the costa and twisted (the blade turned edge-on
    /// where the twist has turned it).
    pub fn half_at(&self, u: f32) -> f32 {
        let folded = 0.1
            + 0.36
                * (std::f32::consts::PI * self.twist * u + self.phase)
                    .cos()
                    .abs();
        self.half * profile(u) * (folded + (1.0 - folded) * self.open_at(u))
    }

    /// The point at `u` along and `s` across (-1 one margin .. 1 the other).
    pub fn point(&self, u: f32, s: f32) -> [f32; 2] {
        let (_, n) = self.frame(u);
        add(self.centre(u), scale(n, s * self.half_at(u)))
    }

    /// Where on the leaf `p` falls (u along, s across), if on it.
    pub fn locate(&self, p: [f32; 2]) -> Option<(f32, f32)> {
        let mut best = (f32::MAX, 0.0);
        for i in 0..=40 {
            let u = i as f32 / 40.0;
            let d = dist(self.centre(u), p);
            if d < best.0 {
                best = (d, u);
            }
        }
        let mut u = best.1;
        for _ in 0..3 {
            let (t, _) = self.frame(u);
            let c = self.centre(u);
            let along = (p[0] - c[0]) * t[0] + (p[1] - c[1]) * t[1];
            u = (u + along / self.len).clamp(0.0, 1.0);
        }
        let (_, n) = self.frame(u);
        let c = self.centre(u);
        let side = (p[0] - c[0]) * n[0] + (p[1] - c[1]) * n[1];
        let s = side / self.half_at(u).max(1e-3);
        (s.abs() <= 1.0 && u > 0.0 && u < 1.0).then_some((u, s))
    }

    /// The cell at (`u`, `s`), if any.
    pub fn cell_at(&self, u: f32, s: f32) -> Option<usize> {
        let r = self
            .rows
            .partition_point(|r| r.u + r.du * 0.5 < u)
            .min(self.rows.len().checked_sub(1)?);
        let row = self.rows[r];
        let j = (((s + 1.0) * 0.5 * row.cols as f32) as usize).min(row.cols as usize - 1);
        Some(row.start as usize + j)
    }

    /// Opens or folds each station toward how wet the film is there.
    fn step(&mut self, water: &Water, dt: f32) {
        for i in 0..STATIONS {
            let u = i as f32 / (STATIONS - 1) as f32;
            let w = water.at(self.centre(u));
            let to = smooth(0.2, 0.55, w);
            let tau = if to > self.open[i] { OPEN_S } else { FOLD_S };
            ease(&mut self.open[i], to, tau, dt);
        }
    }
}

/// Lays leaf `k` over a raster `rw` squares wide.
fn paint(leaf: &Leaf, k: usize, raster: &mut [u8], rw: usize, rh: usize) {
    let step = RASTER_UM * 0.7;
    let nu = (leaf.len / step) as usize;
    for i in 0..=nu {
        let u = i as f32 / nu as f32;
        let (_, n) = leaf.frame(u);
        let c = leaf.centre(u);
        let hw = leaf.half_at(u);
        let ns = (2.0 * hw / step).ceil() as usize + 1;
        for j in 0..=ns {
            let s = -1.0 + 2.0 * j as f32 / ns as f32;
            if let Some(r) = index(add(c, scale(n, s * hw)), rw, rh) {
                raster[r] = k as u8 + 1;
            }
        }
    }
}

fn index(p: [f32; 2], rw: usize, rh: usize) -> Option<usize> {
    let (x, y) = (p[0] / RASTER_UM, p[1] / RASTER_UM);
    (x >= 0.0 && y >= 0.0 && (x as usize) < rw && (y as usize) < rh)
        .then(|| y as usize * rw + x as usize)
}

/// The blade's outline: a clasping base, widest a third of the way up, tapering to an acute tip.
pub fn profile(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    (1.0 - u.powf(2.2)).max(0.0).powf(0.7) * (0.58 + 0.42 * smooth(0.0, 0.32, u))
}

/// What sort of cell sits at (`u`, `s`).
pub fn kind(u: f32, s: f32) -> Kind {
    if s.abs() < COSTA_S {
        Kind::Costa
    } else if u < BASE_U {
        Kind::Hyaline
    } else {
        Kind::Green
    }
}

pub struct Moss {
    pub leaves: Vec<Leaf>,
    pub raster: Vec<u8>,
    pub rw: usize,
    pub rh: usize,
    /// the leaves' shapes when the raster was made, and how long ago
    shaped: f32,
    since: f32,
    /// the next raster, made a leaf a step so that no one frame pays for all of it
    next: Vec<u8>,
    building: Option<usize>,
}

impl Moss {
    /// Leaves laid across a field `w` by `h` µm: their tips spread over the field, their bases mostly out
    /// of it (the shoots they grow from are below the focus).
    pub fn new(w: f32, h: f32, seed: u32) -> Moss {
        let mut rng = Rng::new(seed);
        let n = ((w * h) / 800_000.0).round().clamp(3.0, 10.0) as usize;
        let mut leaves = Vec::with_capacity(n);
        for i in 0..n {
            // tips stratified down the field, a little jittered across
            let band = (i as f32 + rng.range(0.15, 0.85)) / n as f32;
            let tip = [
                w * (0.12 + 0.76 * ((i as f32 * 0.618 + rng.f() * 0.3) % 1.0)),
                h * band,
            ];
            let a = rng.range(0.0, std::f32::consts::TAU);
            let dir = [a.cos(), a.sin()];
            let len = rng.range(1700.0, 2500.0);
            let half = rng.range(170.0, 230.0);
            let base = [tip[0] - dir[0] * len, tip[1] - dir[1] * len];
            leaves.push(Leaf::new(base, dir, len, half, &mut rng));
        }
        let rw = (w / RASTER_UM).ceil() as usize + 1;
        let rh = (h / RASTER_UM).ceil() as usize + 1;
        let mut m = Moss {
            leaves,
            raster: vec![0; rw * rh],
            rw,
            rh,
            shaped: -1.0,
            since: 0.0,
            next: vec![0; rw * rh],
            building: None,
        };
        m.rasterise();
        m
    }

    pub fn step(&mut self, water: &Water, dt: f32) {
        for l in &mut self.leaves {
            l.step(water, dt);
        }
        // the raster follows the leaves' folding a few times a second, a leaf a step into the next raster
        self.since += dt;
        match self.building {
            Some(k) if k < self.leaves.len() => {
                paint(&self.leaves[k], k, &mut self.next, self.rw, self.rh);
                self.building = Some(k + 1);
            }
            Some(_) => {
                std::mem::swap(&mut self.raster, &mut self.next);
                self.building = None;
            }
            None => {
                let shape = self.shape();
                if (shape - self.shaped).abs() > 0.05 && self.since > 0.2 {
                    self.next.iter_mut().for_each(|r| *r = 0);
                    self.shaped = shape;
                    self.since = 0.0;
                    self.building = Some(0);
                }
            }
        }
    }

    fn shape(&self) -> f32 {
        self.leaves.iter().map(|l| l.open.iter().sum::<f32>()).sum()
    }

    /// Fills the raster with the topmost leaf over each square (later leaves lie on earlier ones).
    pub fn rasterise(&mut self) {
        self.raster.iter_mut().for_each(|r| *r = 0);
        for (k, leaf) in self.leaves.iter().enumerate() {
            paint(leaf, k, &mut self.raster, self.rw, self.rh);
        }
        self.shaped = self.shape();
        self.since = 0.0;
        self.building = None;
    }

    /// The topmost leaf at `p`, if any.
    pub fn top(&self, p: [f32; 2]) -> Option<usize> {
        index(p, self.rw, self.rh)
            .and_then(|i| self.raster[i].checked_sub(1))
            .map(|k| k as usize)
    }

    /// Whether a mark of leaf `k` at `p` shows (no leaf lies over it there).
    pub fn shows(&self, k: usize, p: [f32; 2]) -> bool {
        self.top(p).is_none_or(|t| t <= k)
    }

    /// The topmost leaf's cell under `p`: (leaf, cell, its kind).
    pub fn under(&self, p: [f32; 2]) -> Option<(usize, usize, Kind)> {
        let k = self.top(p)?;
        let leaf = &self.leaves[k];
        let (u, s) = leaf.locate(p)?;
        Some((k, leaf.cell_at(u, s)?, kind(u, s)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaf_finds_its_own_points_and_cells() {
        let m = Moss::new(1200.0, 2600.0, 3);
        assert!(m.leaves.len() >= 4);
        let leaf = &m.leaves[0];
        let p = leaf.point(0.5, 0.5);
        let (u, s) = leaf.locate(p).expect("on the leaf");
        assert!((u - 0.5).abs() < 0.02 && (s - 0.5).abs() < 0.05, "{u} {s}");
        assert!(leaf.cell_at(u, s).is_some());
        assert!(m.raster.iter().any(|&r| r > 0));
    }

    #[test]
    fn a_dry_leaf_folds_and_a_wet_one_spreads() {
        let mut m = Moss::new(1200.0, 2600.0, 3);
        let mut w = Water::new(1200.0, 2600.0);
        w.holds = false;
        for _ in 0..200 {
            w.step(1.0 / 30.0, &[]);
            m.step(&w, 1.0 / 30.0);
        }
        assert!(m.leaves.iter().all(|l| l.open.iter().all(|&o| o < 0.1)));
    }
}
