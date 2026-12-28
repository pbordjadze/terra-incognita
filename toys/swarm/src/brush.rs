//! The two hands on a sheet: the paraffin, rubbed where the paper should stay light, and the brush of
//! watercolour ink washed over everything after. Each is laid with the kit's painter into its own texture
//! (the wax's alpha, the ink's premultiplied colour), at half the screen's resolution; the print's shader
//! (`ground.wgsl`, `compose.wgsl`) puts the paper's tooth under both and lets the wax resist the ink.
//! Positions are in points; nothing is ruled: a stroke wanders a little, as a hand's does.

pub use crate::hive::Rng;
use toy_kit::paint::Painter;

/// The sheets are drawn at this share of the screen's pixels.
pub const SHEET: f64 = 0.5;

/// Inks, as what each lets through of white light.
pub mod ink {
    pub const SEA: [f32; 3] = [0.1, 0.24, 0.42];
    pub const DEEP: [f32; 3] = [0.07, 0.17, 0.34];
    pub const GRASS: [f32; 3] = [0.34, 0.47, 0.17];
    pub const BAYBERRY: [f32; 3] = [0.12, 0.23, 0.1];
    pub const RUST: [f32; 3] = [0.62, 0.38, 0.13];
    pub const ROCK: [f32; 3] = [0.5, 0.46, 0.43];
    pub const WOOD: [f32; 3] = [0.8, 0.62, 0.4];
    pub const SEPIA: [f32; 3] = [0.38, 0.25, 0.14];
    pub const BLACK: [f32; 3] = [0.05, 0.045, 0.05];
    pub const BEE: [f32; 3] = [0.95, 0.66, 0.16];
    pub const BEE_DARK: [f32; 3] = [0.16, 0.1, 0.05];
    pub const UMBER: [f32; 3] = [0.34, 0.2, 0.09];
    pub const HONEY: [f32; 3] = [0.98, 0.72, 0.2];
    /// the paint dots the scouts of each box carry (Seeley's team marked theirs pink and blue)
    pub const SITE: [[f32; 3]; 4] = [
        [0.96, 0.32, 0.55],
        [0.25, 0.5, 0.98],
        [0.98, 0.93, 0.35],
        [0.7, 0.42, 0.98],
    ];
}

pub struct Brush<'a> {
    pub wax: &'a mut Painter,
    pub ink: &'a mut Painter,
    pub rng: Rng,
    /// sheet pixels a point
    pub k: f32,
}

impl<'a> Brush<'a> {
    pub fn new(wax: &'a mut Painter, ink: &'a mut Painter, ppp: f64, seed: u64) -> Brush<'a> {
        Brush {
            wax,
            ink,
            rng: Rng::new(seed),
            k: (ppp * SHEET) as f32,
        }
    }

    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [p[0] as f32 * self.k, p[1] as f32 * self.k]
    }

    /// A wash of ink: a soft-edged pool of `r` points.
    pub fn wash(&mut self, c: [f64; 2], r: f64, col: [f32; 3], a: f32) {
        let soft = (r * 0.35).max(1.0) as f32 * self.k;
        self.ink.disc(
            self.px(c),
            r as f32 * self.k,
            soft,
            [col[0], col[1], col[2], a],
        );
    }

    /// A stroke of ink, `r` points wide each side.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], r: f64, col: [f32; 3], alpha: f32) {
        self.ink.line(
            self.px(a),
            self.px(b),
            r as f32 * self.k,
            (0.6 * self.k).max(0.8),
            [col[0], col[1], col[2], alpha],
        );
    }

    /// A solid spot of ink (crisp-edged).
    pub fn spot(&mut self, c: [f64; 2], r: f64, col: [f32; 3], a: f32) {
        self.ink.disc(
            self.px(c),
            r as f32 * self.k,
            (0.5 * self.k).max(0.7),
            [col[0], col[1], col[2], a],
        );
    }

    /// Paraffin rubbed hard along a line: a light mark the ink will run off.
    pub fn rub(&mut self, a: [f64; 2], b: [f64; 2], r: f64, hard: f32) {
        let w = 0.6;
        let mut j = || [self.rng.signed() * w, self.rng.signed() * w];
        let (ja, jb) = (j(), j());
        let a = [a[0] + ja[0], a[1] + ja[1]];
        let b = [b[0] + jb[0], b[1] + jb[1]];
        self.wax.line(
            self.px(a),
            self.px(b),
            r as f32 * self.k,
            (0.7 * self.k).max(0.8),
            [1.0, 1.0, 1.0, hard],
        );
    }

    /// Paraffin rubbed over a patch.
    pub fn rub_patch(&mut self, c: [f64; 2], r: f64, hard: f32) {
        self.wax.disc(
            self.px(c),
            r as f32 * self.k,
            (r * 0.25).max(0.8) as f32 * self.k,
            [1.0, 1.0, 1.0, hard],
        );
    }

    /// A scribble of paraffin from `a` toward `b`: a few loose back-and-forth strokes, as a hand rubs.
    pub fn scribble(&mut self, a: [f64; 2], b: [f64; 2], width: f64, r: f64, hard: f32) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let n = [-d[1] / len, d[0] / len];
        let turns = ((len / (r * 2.6)).ceil() as usize).clamp(1, 12);
        let mut last = a;
        for i in 1..=turns {
            let k = i as f64 / turns as f64;
            let side = if i % 2 == 0 { 0.5 } else { -0.5 } * width * (0.7 + 0.5 * self.rng.unit());
            let p = [a[0] + d[0] * k + n[0] * side, a[1] + d[1] * k + n[1] * side];
            self.rub(last, p, r, hard);
            last = p;
        }
    }
}
