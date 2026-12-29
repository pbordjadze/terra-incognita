//! The hand that inks and paints a cel: a world place (the duel's frame, points) to the cel's pixels, flat
//! paint (`Fill`) inside an ink line (the kit's round strokes). Each drawing is traced again, so the line
//! of what moves wanders a little from one drawing to the next, as hand-traced cels do; the board under
//! them is painted once and holds still.

use crate::fill::Fill;
use toy_kit::paint::Painter;

/// Where the world sits on the cel: its origin and the pixels of one world point across and deep.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: [f64; 2],
    pub ex: [f64; 2],
    pub ey: [f64; 2],
    /// pixels a point
    pub ppp: f64,
}

impl Frame {
    pub fn px(&self, w: [f64; 2]) -> [f32; 2] {
        [
            (self.o[0] + w[0] * self.ex[0] + w[1] * self.ey[0]) as f32,
            (self.o[1] + w[0] * self.ex[1] + w[1] * self.ey[1]) as f32,
        ]
    }
}

/// A small, repeatable random number (a drawing's boil, a painter's hand).
#[derive(Clone, Copy)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.uniform() * 2.0 - 1.0
    }
}

pub struct Pen<'a> {
    pub f: Frame,
    pub fill: &'a mut Fill,
    pub ink: &'a mut Painter,
    pub rng: Rng,
    /// How far a traced line wanders (points).
    pub boil: f64,
    /// The ink's colour.
    pub ink_c: [f32; 4],
}

/// A colour from 0..255 sRGB-ish numbers (the paints' own, as mixed).
pub const fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

impl Pen<'_> {
    fn wander(&mut self) -> [f64; 2] {
        [self.rng.signed() * self.boil, self.rng.signed() * self.boil]
    }

    /// Flat paint inside the outline `pts` (world).
    pub fn paint(&mut self, pts: &[[f64; 2]], c: [f32; 4]) {
        let mut v = [[0f32; 2]; 48];
        let n = pts.len().min(48);
        for i in 0..n {
            v[i] = self.f.px(pts[i]);
        }
        self.fill.poly(&v[..n], c);
    }

    /// Paint graded between the colours at the outline's corners (`cs`, one a corner): a wash blended wet.
    pub fn paint_graded(&mut self, pts: &[[f64; 2]], cs: &[[f32; 4]]) {
        let mut v = [[0f32; 2]; 8];
        let n = pts.len().min(8);
        for i in 0..n {
            v[i] = self.f.px(pts[i]);
        }
        self.fill.poly_shaded(&v[..n], cs);
    }

    /// An ink stroke from `a` to `b`, `w` points wide.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        let c = self.ink_c;
        self.line_c(a, b, w, c);
    }

    pub fn line_c(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: [f32; 4]) {
        let (da, db) = (self.wander(), self.wander());
        let pa = self.f.px([a[0] + da[0], a[1] + da[1]]);
        let pb = self.f.px([b[0] + db[0], b[1] + db[1]]);
        let r = (w * 0.5 * self.f.ppp) as f32;
        self.ink.line(pa, pb, r.max(0.5), 0.8, c);
    }

    /// An ink outline round `pts` (closed).
    pub fn outline(&mut self, pts: &[[f64; 2]], w: f64) {
        for i in 0..pts.len() {
            self.line(pts[i], pts[(i + 1) % pts.len()], w);
        }
    }

    /// Painted and inked: the cel's usual shape.
    pub fn shape(&mut self, pts: &[[f64; 2]], c: [f32; 4], w: f64) {
        self.paint(pts, c);
        self.outline(pts, w);
    }

    /// A painted disc (world centre, radius in points), outlined when `w > 0`.
    pub fn disc(&mut self, c: [f64; 2], r: f64, col: [f32; 4], w: f64) {
        let mut pts = [[0.0; 2]; 20];
        for (i, p) in pts.iter_mut().enumerate() {
            let a = i as f64 / 20.0 * std::f64::consts::TAU;
            *p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        }
        self.paint(&pts, col);
        if w > 0.0 {
            self.outline(&pts, w);
        }
    }
}

/// A place in a local frame: `at` + `u` along `right` + `v` along `up` (both unit, world).
pub fn local(at: [f64; 2], right: [f64; 2], up: [f64; 2], u: f64, v: f64) -> [f64; 2] {
    [
        at[0] + right[0] * u + up[0] * v,
        at[1] + right[1] * u + up[1] * v,
    ]
}
