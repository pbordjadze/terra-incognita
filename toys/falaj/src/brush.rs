//! The painter's two tools, as the 1315 copy's painter had them: a cut reed pen for the ink outlines, its
//! nib cut on a slant so a stroke is thick one way and thin the other, and a brush for the flat opaque
//! colour laid inside them, stroke beside stroke. Everything is drawn in the folio's own units (a page 390
//! wide and 844 tall) and set onto the screen by `Lay`.

use crate::level::Rng;
use toy_kit::paint::Painter;

/// The pigments, as straight RGB: what a Mamluk painter's palette held (SOURCES.md).
pub mod ink {
    /// lamp-black ink, a little brown with age
    pub const INK: [f32; 3] = [0.12, 0.09, 0.07];
    /// ultramarine, lapis ground
    pub const LAPIS: [f32; 3] = [0.17, 0.27, 0.6];
    /// verdigris
    pub const VERDIGRIS: [f32; 3] = [0.2, 0.5, 0.42];
    /// a yellower green, verdigris with orpiment
    pub const LEAF: [f32; 3] = [0.36, 0.56, 0.3];
    pub const VERMILION: [f32; 3] = [0.78, 0.25, 0.14];
    pub const ORPIMENT: [f32; 3] = [0.9, 0.74, 0.32];
    pub const GOLD: [f32; 3] = [0.79, 0.6, 0.24];
    pub const WHITE: [f32; 3] = [0.95, 0.93, 0.87];
    /// red and yellow ochres, burnt umber
    pub const OCHRE: [f32; 3] = [0.76, 0.55, 0.36];
    pub const PINK: [f32; 3] = [0.84, 0.63, 0.55];
    pub const LILAC: [f32; 3] = [0.6, 0.55, 0.66];
    pub const UMBER: [f32; 3] = [0.42, 0.28, 0.17];
    pub const SOIL: [f32; 3] = [0.7, 0.56, 0.4];
    pub const WET: [f32; 3] = [0.5, 0.37, 0.26];
    pub const STONE: [f32; 3] = [0.7, 0.68, 0.62];
}

pub fn mix(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The folio on the screen: its units to pixels.
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    /// pixels a folio unit
    pub s: f64,
    /// where the folio's origin falls (px)
    pub o: [f64; 2],
    pub ppp: f64,
}

pub const PAGE: [f64; 2] = [390.0, 844.0];

impl Lay {
    pub fn new(size: [f64; 2], ppp: f64) -> Lay {
        let s = (size[0] / PAGE[0]).min(size[1] / PAGE[1]);
        Lay {
            s,
            o: [(size[0] - PAGE[0] * s) * 0.5, (size[1] - PAGE[1] * s) * 0.5],
            ppp,
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (self.o[0] + p[0] * self.s) as f32,
            (self.o[1] + p[1] * self.s) as f32,
        ]
    }
    /// A point on the screen (px) in folio units.
    pub fn folio(&self, px: [f64; 2]) -> [f64; 2] {
        [(px[0] - self.o[0]) / self.s, (px[1] - self.o[1]) / self.s]
    }
}

pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub lay: Lay,
    pub r: Rng,
    /// how much the hand wavers (folio units)
    pub waver: f64,
}

impl<'a> Brush<'a> {
    pub fn new(p: &'a mut Painter, lay: Lay, seed: u64) -> Brush<'a> {
        Brush {
            p,
            lay,
            r: Rng::new(seed),
            waver: 0.35,
        }
    }

    /// The reed pen along `pts`, `w` folio units at its broadest: the nib is cut at a slant, so strokes
    /// running one way are broad and the other way thin.
    pub fn pen(&mut self, pts: &[[f64; 2]], w: f64, c: [f32; 3], a: f32) {
        let nib = 0.6f64;
        let col = [c[0], c[1], c[2], a];
        let s = self.lay.s;
        for seg in pts.windows(2) {
            let (p0, p1) = (seg[0], seg[1]);
            let d = [p1[0] - p0[0], p1[1] - p0[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if len < 1e-6 {
                continue;
            }
            let ang = d[1].atan2(d[0]);
            let broad = 0.3 + 0.7 * (ang - nib).sin().abs();
            let r = (0.5 * w * broad * s).max(0.45 * self.lay.ppp) as f32;
            let j0 = self.jit(p0);
            let j1 = self.jit(p1);
            self.p.line(self.lay.px(j0), self.lay.px(j1), r, 0.7, col);
        }
    }

    /// The pen round a closed shape.
    pub fn outline(&mut self, poly: &[[f64; 2]], w: f64) {
        if poly.len() < 2 {
            return;
        }
        let mut pts = poly.to_vec();
        pts.push(poly[0]);
        self.pen(&pts, w, ink::INK, 0.92);
    }

    fn jit(&mut self, p: [f64; 2]) -> [f64; 2] {
        let w = self.waver;
        [p[0] + self.r.signed() * w, p[1] + self.r.signed() * w]
    }

    /// Flat opaque colour inside `poly`, laid in horizontal strokes of the brush beside each other.
    pub fn fill(&mut self, poly: &[[f64; 2]], c: [f32; 3], a: f32) {
        if poly.len() < 3 {
            return;
        }
        let (mut y0, mut y1) = (f64::MAX, f64::MIN);
        for p in poly {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        let s = self.lay.s;
        // a stroke every 1.6 px, each broad enough to meet the next
        let step = (1.6 * self.lay.ppp.max(1.0) / 3.0).max(1.0) / s;
        let r = (step * s * 0.75) as f32;
        let col = [c[0], c[1], c[2], a];
        let mut xs: [f64; 16] = [0.0; 16];
        let mut y = y0 + step * 0.5;
        while y < y1 {
            let mut n = 0;
            for i in 0..poly.len() {
                let p = poly[i];
                let q = poly[(i + 1) % poly.len()];
                if (p[1] <= y && q[1] > y) || (q[1] <= y && p[1] > y) {
                    let u = (y - p[1]) / (q[1] - p[1]);
                    if n < xs.len() {
                        xs[n] = p[0] + u * (q[0] - p[0]);
                        n += 1;
                    }
                }
            }
            let row = &mut xs[..n];
            row.sort_by(|a, b| a.total_cmp(b));
            for pair in row.as_chunks::<2>().0 {
                let (a0, a1) = (pair[0] + 0.4 * step, pair[1] - 0.4 * step);
                if a1 > a0 {
                    self.p
                        .line(self.lay.px([a0, y]), self.lay.px([a1, y]), r, 0.6, col);
                }
            }
            y += step;
        }
    }

    /// A dab of colour: a round blot `r` folio units.
    pub fn dab(&mut self, c: [f64; 2], r: f64, col: [f32; 3], a: f32) {
        let s = self.lay.s;
        self.p.disc(
            self.lay.px(c),
            (r * s) as f32,
            0.7,
            [col[0], col[1], col[2], a],
        );
    }

    /// A ring of the pen.
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, col: [f32; 3], a: f32) {
        let s = self.lay.s;
        self.p.ring(
            self.lay.px(c),
            (r * s) as f32,
            ((w * s) as f32).max(0.9 * self.lay.ppp as f32),
            0.7,
            [col[0], col[1], col[2], a],
        );
    }

    /// A filled ellipse, outlined.
    pub fn oval(&mut self, c: [f64; 2], r: [f64; 2], col: [f32; 3], w: f64) {
        let poly = oval(c, r, 0.0, std::f64::consts::TAU, 20);
        self.fill(&poly, col, 1.0);
        if w > 0.0 {
            self.outline(&poly, w);
        }
    }

    /// A light: gold leaf catching the lamp, laid additively.
    pub fn glint(&mut self, c: [f64; 2], r: f64, a: f32) {
        let s = self.lay.s;
        let g = ink::GOLD;
        self.p.glow(
            self.lay.px(c),
            self.lay.px(c),
            (r * s * 0.4) as f32,
            (r * s) as f32,
            [g[0], g[1], g[2], a],
        );
    }
}

/// Points round an ellipse from `a0` to `a1` (radians).
pub fn oval(c: [f64; 2], r: [f64; 2], a0: f64, a1: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|k| {
            let a = a0 + (a1 - a0) * k as f64 / n as f64;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// A rectangle's corners.
pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> [[f64; 2]; 4] {
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}
