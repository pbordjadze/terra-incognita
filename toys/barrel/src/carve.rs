//! Carving a stamp the long way: a block's face as a height field, cut as a carver cuts one. The design is
//! laid on the block; the knife goes round its outline at a slant (a bevelled wall, so the fine parts stand
//! on a broad foot), wobbling as a hand does; a gouge clears the wood between, in short strokes that leave
//! their ridges; the knife's lines are cut into the face as V-grooves; and the block keeps its stuff's grain
//! (wood's growth lines along it, bone's pores, ivory's faint cross-hatching) and a hand-flattened face, a
//! little uneven. Ink takes to all of it as it would (`press.rs`).
//!
//! Heights: 1 is the face, about 0.7 the foot of the bevel, about 0.5 the gouged ground, 0 no block at all.

use crate::designs::{Design, Kind, Stuff};
use crate::noise::{fbm, value, Rng};

/// Texels a point of the page: one a pixel on a 3x phone.
pub const TEX: f32 = 3.0;
/// The wood left round the design when the block was sawn to shape, in texels.
const MARGIN: f32 = 7.0;
/// How far the knife's bevel runs out from the outline, in texels.
const BEVEL: f32 = 2.4;

pub struct Block {
    pub kind: Kind,
    pub stuff: Stuff,
    pub w: usize,
    pub h: usize,
    /// the face's height a texel (0: no block)
    pub height: Vec<f32>,
    /// the ink on it a texel (0..1)
    pub ink: Vec<f32>,
    /// the stuff's figure a texel (-1..1), for how the block looks
    pub grain: Vec<f32>,
}

impl Block {
    /// Bilinear height and ink at a texel position (outside: none).
    #[inline]
    pub fn sample(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        if !(x >= 0.0 && y >= 0.0) {
            return None;
        }
        let (ix, iy) = (x as usize, y as usize);
        if ix + 1 >= self.w || iy + 1 >= self.h {
            return None;
        }
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let i = iy * self.w + ix;
        let w = self.w;
        let lerp2 = |v: &[f32]| {
            let a = v[i] + (v[i + 1] - v[i]) * fx;
            let b = v[i + w] + (v[i + w + 1] - v[i + w]) * fx;
            a + (b - a) * fy
        };
        Some((lerp2(&self.height), lerp2(&self.ink)))
    }

    pub fn center(&self) -> [f32; 2] {
        [self.w as f32 * 0.5, self.h as f32 * 0.5]
    }
}

/// The design's outlines as a mask at twice the block's resolution (even-odd within each outline, the
/// outlines unioned, the holes taken out).
fn mask(d: &Design, w: usize, h: usize, to_tex: &dyn Fn([f32; 2]) -> [f32; 2]) -> Vec<bool> {
    let (w2, h2) = (w * 2, h * 2);
    let mut m = vec![false; w2 * h2];
    let mut xs: Vec<f32> = Vec::with_capacity(64);
    let mut fill = |poly: &[[f32; 2]], on: bool, m: &mut Vec<bool>| {
        let p: Vec<[f32; 2]> = poly
            .iter()
            .map(|&q| to_tex(q))
            .map(|q| [q[0] * 2.0, q[1] * 2.0])
            .collect();
        for row in 0..h2 {
            let y = row as f32 + 0.5;
            xs.clear();
            for k in 0..p.len() {
                let (a, b) = (p[k], p[(k + 1) % p.len()]);
                if (a[1] <= y) != (b[1] <= y) {
                    xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for pair in xs.chunks(2) {
                if let [x0, x1] = pair {
                    let lo = (x0 - 0.5).ceil().max(0.0) as usize;
                    let hi = ((x1 - 0.5).floor() as isize).min(w2 as isize - 1);
                    for col in lo as isize..=hi {
                        m[row * w2 + col as usize] = on;
                    }
                }
            }
        }
    };
    for poly in &d.fill {
        fill(poly, true, &mut m);
    }
    for poly in &d.holes {
        fill(poly, false, &mut m);
    }
    m
}

const BIG: f32 = 1e6;

/// The start of a distance field: 0 on the cells not like `inside`, far on the others.
fn chamfer_start(m: &[bool], inside: bool) -> Vec<f32> {
    m.iter()
        .map(|&v| if v == inside { BIG } else { 0.0 })
        .collect()
}

/// The chamfer's forward pass (1 and √2) over rows `y0..y1`, each cell's distance to the nearest cell not
/// like it so far: from above and the left.
fn chamfer_down(d: &mut [f32], w: usize, y0: usize, y1: usize) {
    let s2 = std::f32::consts::SQRT_2;
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(d[i - w] + 1.0);
                if x > 0 {
                    v = v.min(d[i - w - 1] + s2);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + s2);
                }
            }
            d[i] = v;
        }
    }
}

/// The backward pass over rows `y1..y0` (from below and the right), `h` rows in all.
fn chamfer_up(d: &mut [f32], w: usize, h: usize, y0: usize, y1: usize) {
    let s2 = std::f32::consts::SQRT_2;
    for y in (y0..y1).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + 1.0);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + 1.0);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + s2);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + s2);
                }
            }
            d[i] = v;
        }
    }
}

/// The signed distance to the outline a texel (negative on the face), from the supersampled mask and its
/// two distance fields.
fn signed(m: &[bool], out: &[f32], inn: &[f32], w: usize, h: usize) -> Vec<f32> {
    let w2 = w * 2;
    let mut sd = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let i = (y * 2 + dy) * w2 + x * 2 + dx;
                s += if m[i] { -(inn[i] - 0.5) } else { out[i] - 0.5 };
            }
            sd[y * w + x] = s * 0.25 * 0.5;
        }
    }
    sd
}

/// The stuff's figure at a texel (-1..1) and what it does to the face's height.
fn figure(stuff: Stuff, x: f32, y: f32, seed: u32) -> (f32, f32) {
    match stuff {
        Stuff::Wood => {
            // growth lines along the block, bent by the tree's own wander
            let warp = fbm(x * 0.012, y * 0.05, seed, 3) * 9.0;
            let g = ((y + warp) * 0.55).sin();
            let late = (g * 0.5 + 0.5).powi(6);
            (g, 0.010 * late - 0.004 * fbm(x * 0.3, y * 1.5, seed + 9, 2))
        }
        Stuff::Bone => {
            // the open pores of cancellous bone, a pit each
            let p = value(x * 0.45, y * 0.45, seed);
            let q = value(x * 0.11, y * 0.11, seed + 3);
            let pit = ((p - 0.74) * 6.0).clamp(0.0, 1.0);
            (q * 2.0 - 1.0, -0.035 * pit + 0.004 * (q - 0.5))
        }
        Stuff::Ivory => {
            // ivory's faint crossing lines, nearly smooth
            let a = ((x + y) * 0.21).sin() * ((x - y) * 0.21).sin();
            (a, 0.0025 * a)
        }
    }
}

/// Carves the block for `kind`, all at once (a proof's, a test's).
pub fn carve(kind: Kind, seed: u64) -> Block {
    let mut c = Carver::new(kind, seed);
    loop {
        if let Some(b) = c.step() {
            return b;
        }
    }
}

/// A carving under way, a step at a time (each a few milliseconds, so a browser's one thread never waits
/// long): the design laid on the block, the distances from its outline worked out each way, the face and
/// its bevel cut a band of rows at a time, the gouge, the knife.
pub struct Carver {
    kind: Kind,
    seed: u64,
    d: Design,
    w: usize,
    h: usize,
    stage: u8,
    row: usize,
    mask: Vec<bool>,
    out: Vec<f32>,
    inn: Vec<f32>,
    sd: Vec<f32>,
    height: Vec<f32>,
    grain: Vec<f32>,
}

impl Carver {
    pub fn new(kind: Kind, seed: u64) -> Carver {
        let d = crate::designs::design(kind);
        let wd = d.width_pt * TEX;
        let w = (wd + 2.0 * MARGIN).ceil() as usize + 2;
        let h = (wd * d.aspect + 2.0 * MARGIN).ceil() as usize + 2;
        Carver {
            kind,
            seed,
            d,
            w,
            h,
            stage: 0,
            row: 0,
            mask: Vec::new(),
            out: Vec::new(),
            inn: Vec::new(),
            sd: Vec::new(),
            height: Vec::new(),
            grain: Vec::new(),
        }
    }

    fn to_tex(&self) -> impl Fn([f32; 2]) -> [f32; 2] {
        let wd = self.d.width_pt * TEX;
        let a = self.d.aspect;
        move |q: [f32; 2]| [MARGIN + 1.0 + q[0] * wd, MARGIN + 1.0 + (a - q[1]) * wd]
    }

    /// One step of the carving; the block once it is done.
    pub fn step(&mut self) -> Option<Block> {
        let (w, h) = (self.w, self.h);
        match self.stage {
            0 => {
                let t = self.to_tex();
                self.mask = mask(&self.d, w, h, &t);
                self.out = chamfer_start(&self.mask, false);
                self.inn = chamfer_start(&self.mask, true);
            }
            1..=4 => {
                // the four passes, a band of rows at a time: outside down and up, inside down and up
                let (w2, h2) = (w * 2, h * 2);
                let band = (120_000 / w2).max(1);
                let field = if self.stage <= 2 {
                    &mut self.out
                } else {
                    &mut self.inn
                };
                let done = if self.stage % 2 == 1 {
                    let end = (self.row + band).min(h2);
                    chamfer_down(field, w2, self.row, end);
                    self.row = end;
                    end >= h2
                } else {
                    let start = (h2 - self.row).saturating_sub(band);
                    chamfer_up(field, w2, h2, start, h2 - self.row);
                    self.row = h2 - start;
                    start == 0
                };
                if !done {
                    return None;
                }
                self.row = 0;
                if self.stage == 4 {
                    self.sd = signed(&self.mask, &self.out, &self.inn, w, h);
                    self.out = Vec::new();
                    self.inn = Vec::new();
                    self.mask = Vec::new();
                    self.wander();
                    self.height = vec![0.0; w * h];
                    self.grain = vec![0.0; w * h];
                }
            }
            5 => {
                let end = (self.row + (40_000 / w).max(1)).min(h);
                self.face(self.row, end);
                self.row = end;
                if end < h {
                    return None;
                }
            }
            6 => gouge(&mut self.height, &self.sd, w, h, self.seed),
            _ => {
                let t = self.to_tex();
                knife(&mut self.height, &self.d, w, h, &t, self.seed);
                return Some(Block {
                    kind: self.kind,
                    stuff: self.d.stuff,
                    w,
                    h,
                    ink: vec![0.0; w * h],
                    height: std::mem::take(&mut self.height),
                    grain: std::mem::take(&mut self.grain),
                });
            }
        }
        self.stage += 1;
        None
    }

    /// The knife's hand: the outline wanders a little, as a cut by eye does.
    fn wander(&mut self) {
        let s = self.seed as u32;
        for y in 0..self.h {
            for x in 0..self.w {
                let (fx, fy) = (x as f32, y as f32);
                self.sd[y * self.w + x] += (value(fx / 7.0, fy / 7.0, s + 1) - 0.5) * 0.7
                    + (value(fx / 2.5, fy / 2.5, s + 2) - 0.5) * 0.25;
            }
        }
    }

    /// The face, its bevel and the rough ground, for rows `y0..y1`.
    fn face(&mut self, y0: usize, y1: usize) {
        let w = self.w;
        let s = self.seed as u32;
        for y in y0..y1 {
            for x in 0..w {
                let i = y * w + x;
                let (fx, fy) = (x as f32, y as f32);
                let (g, dh) = figure(self.d.stuff, fx, fy, s + 5);
                self.grain[i] = g;
                let dd = self.sd[i];
                // the saw's line round the block, smoother than the knife's
                let saw = MARGIN + (value(fx / 13.0, fy / 13.0, s + 3) - 0.5) * 2.0;
                if dd > saw {
                    continue;
                }
                let uneven = 0.012 * fbm(fx / 40.0, fy / 40.0, s + 4, 2);
                self.height[i] = if dd <= 0.0 {
                    // the face, its edge a little worn
                    1.0 + dh + uneven - 0.03 * (1.0 + dd / 1.8).max(0.0)
                } else if dd < BEVEL {
                    let k = dd / BEVEL;
                    1.0 - 0.30 * k * k * (3.0 - 2.0 * k) + dh * (1.0 - k)
                } else {
                    // roughly cleared, then gouged below
                    0.70 + 0.5 * dh
                };
            }
        }
    }
}

/// The gouge clears the ground between bevel and saw in short scooping strokes, each a U-shaped trough;
/// between them ridges of the first rough clearing stand.
fn gouge(height: &mut [f32], sd: &[f32], w: usize, h: usize, seed: u64) {
    let mut r = Rng::new(seed ^ 0x6005);
    let ground = sd.iter().filter(|&&v| v > BEVEL && v < MARGIN).count();
    let strokes = ground / 14 + 4;
    for _ in 0..strokes {
        // a start on the ground
        let mut tries = 0;
        let (mut x, mut y) = (0.0, 0.0);
        while tries < 12 {
            x = r.range(1.0, w as f32 - 2.0);
            y = r.range(1.0, h as f32 - 2.0);
            let v = sd[y as usize * w + x as usize];
            if v > BEVEL + 0.3 && v < MARGIN + 1.0 {
                break;
            }
            tries += 1;
        }
        if tries == 12 {
            continue;
        }
        // mostly along the grain (the block's length), as wood clears cleanest
        let ang = r.signed() * 0.6 + if r.unit() < 0.25 { 1.57 } else { 0.0 };
        let len = r.range(5.0, 13.0);
        let half = r.range(1.3, 2.0);
        let depth = r.range(0.42, 0.55);
        let (dx, dy) = (ang.cos(), ang.sin());
        let (x1, y1) = (x + dx * len, y + dy * len);
        let lo_x = (x.min(x1) - half - 1.0).max(0.0) as usize;
        let hi_x = ((x.max(x1) + half + 1.0) as usize).min(w - 1);
        let lo_y = (y.min(y1) - half - 1.0).max(0.0) as usize;
        let hi_y = ((y.max(y1) + half + 1.0) as usize).min(h - 1);
        for py in lo_y..=hi_y {
            for px in lo_x..=hi_x {
                let i = py * w + px;
                if sd[i] < BEVEL * 0.8 || height[i] <= 0.0 {
                    continue;
                }
                let (qx, qy) = (px as f32 - x, py as f32 - y);
                let along = (qx * dx + qy * dy).clamp(0.0, len);
                let (ex, ey) = (qx - along * dx, qy - along * dy);
                let across = (ex * ex + ey * ey).sqrt() / half;
                if across < 1.0 {
                    // the gouge lifts out at the stroke's end
                    let end = (1.0 - (along / len).powi(4)).max(0.3);
                    let floor = 0.70 - (0.70 - depth) * (1.0 - across * across) * end;
                    height[i] = height[i].min(floor);
                }
            }
        }
    }
}

/// The knife's lines, cut as V-grooves into the face; its hand wanders and sometimes runs on a little.
fn knife(
    height: &mut [f32],
    d: &Design,
    w: usize,
    h: usize,
    to_tex: &dyn Fn([f32; 2]) -> [f32; 2],
    seed: u64,
) {
    let mut r = Rng::new(seed ^ 0x4B1F);
    let wd = d.width_pt * TEX;
    for (line, half) in &d.cuts {
        let wv = (half * wd).max(1.15);
        let mut pts: Vec<[f32; 2]> = line.iter().map(|&q| to_tex(q)).collect();
        for p in pts.iter_mut() {
            p[0] += r.signed() * 0.35;
            p[1] += r.signed() * 0.35;
        }
        // the overrun past the line's end
        if pts.len() >= 2 && r.unit() < 0.5 {
            let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
            let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2))
                .sqrt()
                .max(1e-3);
            let k = r.range(0.5, 1.8) / l;
            pts.push([b[0] + (b[0] - a[0]) * k, b[1] + (b[1] - a[1]) * k]);
        }
        for seg in pts.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let lo_x = (a[0].min(b[0]) - wv - 1.0).max(0.0) as usize;
            let hi_x = ((a[0].max(b[0]) + wv + 1.0) as usize).min(w - 1);
            let lo_y = (a[1].min(b[1]) - wv - 1.0).max(0.0) as usize;
            let hi_y = ((a[1].max(b[1]) + wv + 1.0) as usize).min(h - 1);
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = (vx * vx + vy * vy).max(1e-6);
            for py in lo_y..=hi_y {
                for px in lo_x..=hi_x {
                    let i = py * w + px;
                    if height[i] <= 0.0 {
                        continue;
                    }
                    let (qx, qy) = (px as f32 - a[0], py as f32 - a[1]);
                    let t = ((qx * vx + qy * vy) / l2).clamp(0.0, 1.0);
                    let (ex, ey) = (qx - t * vx, qy - t * vy);
                    let rr = (ex * ex + ey * ey).sqrt() / wv;
                    if rr < 1.0 {
                        height[i] = height[i].min(0.66 + 0.34 * rr);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::designs::KINDS;

    #[test]
    fn every_block_has_a_face_and_a_ground() {
        for (i, &k) in KINDS.iter().enumerate() {
            let b = carve(k, 7 + i as u64);
            let face = b.height.iter().filter(|&&v| v > 0.95).count();
            let ground = b.height.iter().filter(|&&v| v > 0.0 && v < 0.75).count();
            assert!(face > 200, "{k:?} face {face}");
            assert!(ground > 100, "{k:?} ground {ground}");
            assert!(b.height.iter().all(|v| v.is_finite()));
        }
    }
}
