//! Cutting a piece: an outline (points, about its pin), the holes cut out of it, the sawtooth along it,
//! laid into the atlas at the scissors' scale. The figure's maker drew in points; the paper is cut in
//! pixels (`cut::PX` a point).

use crate::cut::{snip, Atlas, Rng, Sheet, Tile, PX};
use crate::xf::Piece;

/// What to cut from one sheet of paper.
#[derive(Default, Clone)]
pub struct Pattern {
    /// Outlines of paper (points about the pin), laid together.
    pub paper: Vec<Vec<[f32; 2]>>,
    /// Holes cut out (points).
    pub holes: Vec<Vec<[f32; 2]>>,
    /// Crescents cut out (each two rings: points).
    pub moons: Vec<[Vec<[f32; 2]>; 2]>,
    /// The scissors' snip, points (0: cut the outline as given).
    pub snip: f32,
    /// The hand's wobble, points.
    pub wobble: f32,
}

/// Room around a piece for its shadow, pixels.
const MARGIN: f32 = 14.0;

impl Pattern {
    pub fn new(snip: f32, wobble: f32) -> Pattern {
        Pattern {
            snip,
            wobble,
            ..Default::default()
        }
    }

    pub fn paper(mut self, p: Vec<[f32; 2]>) -> Pattern {
        self.paper.push(p);
        self
    }

    pub fn hole(mut self, p: Vec<[f32; 2]>) -> Pattern {
        self.holes.push(p);
        self
    }

    pub fn moon(mut self, m: [Vec<[f32; 2]>; 2]) -> Pattern {
        self.moons.push(m);
        self
    }

    /// Cuts it at `scale` (a figure cut larger) into the atlas; `grain` seeds the hand and the fibre.
    pub fn cut(&self, atlas: &mut Atlas, scale: f32, grain: u32) -> Piece {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ grain as u64);
        let k = PX * scale;
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in self.paper.iter().flatten() {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        if lo[0] > hi[0] {
            return Piece::default();
        }
        let w = ((hi[0] - lo[0]) * k + MARGIN * 2.0).ceil() as u32;
        let h = ((hi[1] - lo[1]) * k + MARGIN * 2.0).ceil() as u32;
        let tile = atlas.alloc(w, h);
        let to_px = |p: [f32; 2]| [(p[0] - lo[0]) * k + MARGIN, (p[1] - lo[1]) * k + MARGIN];
        let mut sheet = Sheet::new(tile.w as usize, tile.h as usize);
        let scissor = |poly: &Vec<[f32; 2]>, rng: &mut Rng| {
            let px: Vec<[f32; 2]> = poly.iter().map(|&p| to_px(p)).collect();
            if self.snip > 0.0 {
                snip(&px, self.snip * k, self.wobble * k, rng)
            } else {
                px
            }
        };
        for p in &self.paper {
            let poly = scissor(p, &mut rng);
            sheet.add(&poly);
        }
        for p in &self.holes {
            let poly = scissor(p, &mut rng);
            sheet.cut(&poly);
        }
        for m in &self.moons {
            let a: Vec<[f32; 2]> = m[0].iter().map(|&p| to_px(p)).collect();
            let b: Vec<[f32; 2]> = m[1].iter().map(|&p| to_px(p)).collect();
            sheet.cut_crescent(&[a, b]);
        }
        atlas.put(tile, &sheet, grain);
        let pin = to_px([0.0, 0.0]);
        Piece { tile, pivot: pin }
    }

    /// Cuts it into a tile already set aside, its pin at `pin` (pixels in the tile); paper falling
    /// outside the tile is lost.
    pub fn cut_at(&self, atlas: &mut Atlas, tile: Tile, pin: [f32; 2], grain: u32) -> Piece {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ grain as u64);
        let k = PX;
        let to_px = |p: [f32; 2]| [p[0] * k + pin[0], p[1] * k + pin[1]];
        let mut sheet = Sheet::new(tile.w as usize, tile.h as usize);
        let scissor = |poly: &Vec<[f32; 2]>, rng: &mut Rng| {
            let px: Vec<[f32; 2]> = poly.iter().map(|&p| to_px(p)).collect();
            if self.snip > 0.0 {
                snip(&px, self.snip * k, self.wobble * k, rng)
            } else {
                px
            }
        };
        for p in &self.paper {
            sheet.add(&scissor(p, &mut rng));
        }
        for p in &self.holes {
            sheet.cut(&scissor(p, &mut rng));
        }
        for m in &self.moons {
            let a: Vec<[f32; 2]> = m[0].iter().map(|&p| to_px(p)).collect();
            let b: Vec<[f32; 2]> = m[1].iter().map(|&p| to_px(p)).collect();
            sheet.cut_crescent(&[a, b]);
        }
        atlas.put(tile, &sheet, grain);
        Piece { tile, pivot: pin }
    }
}

/// A tapered strip from `a` to `b`, `wa` wide at `a` and `wb` at `b`, its ends rounded (a leg, a stem).
pub fn strip(a: [f32; 2], b: [f32; 2], wa: f32, wb: f32) -> Vec<[f32; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let (t, n) = ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l]);
    let mut out = Vec::new();
    let cap = |c: [f32; 2], r: f32, from: f32, out: &mut Vec<[f32; 2]>| {
        for i in 0..=6 {
            let a = from + i as f32 / 6.0 * std::f32::consts::PI;
            let (s, co) = a.sin_cos();
            out.push([
                c[0] + (t[0] * co + n[0] * s) * r,
                c[1] + (t[1] * co + n[1] * s) * r,
            ]);
        }
    };
    // around b's end from +n to -n through +t, then a's from -n to +n through -t
    cap(b, wb * 0.5, -std::f32::consts::FRAC_PI_2, &mut out);
    cap(a, wa * 0.5, std::f32::consts::FRAC_PI_2, &mut out);
    out
}

/// An ellipse at `c` with radii `r`, turned by `a`, as `n` points.
pub fn ellipse(c: [f32; 2], r: [f32; 2], a: f32, n: usize) -> Vec<[f32; 2]> {
    let (s, co) = a.sin_cos();
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (r[0] * t.cos(), r[1] * t.sin());
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect()
}
