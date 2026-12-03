//! The hand's tools, laid with the kit's painter into the sheet: a dip pen's ink line (thicker on the down
//! strokes, thinning at the ends, wandering a little off true, a new line on every drawing, as a cel inker's
//! does), a flat body of opaque paint on the back of a cel (laid in close strokes that cover, so its edge is
//! the brush's), and the background painter's brush (short loaded strokes of gouache on paper, each a
//! little lighter or darker than the last, so a large area shows the hand that painted it).
//!
//! Colours are the drawings' own: the film never saw them (`camera.wgsl` photographs them on black-and-white
//! stock), but it is the paint's colour that sets each grey it records.

use crate::sim::Rng;
use crate::stage::Stage;
use toy_kit::paint::{pm, Painter};

/// India ink: never quite black.
pub const INK: [f32; 3] = [0.07, 0.06, 0.07];

pub struct Brush<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub st: Stage,
    /// how unsteady the hand is (1 a careful inker)
    pub wobble: f64,
}

impl<'a> Brush<'a> {
    pub fn new(painter: &'a mut Painter, st: Stage, seed: u64) -> Brush<'a> {
        Brush {
            painter,
            rng: Rng::new(seed),
            st,
            wobble: 1.0,
        }
    }

    fn pxw(&self, w: f64) -> f32 {
        (w * self.st.ppp).max(0.6) as f32
    }

    /// An ink line through world points: `weight` in points at its fullest, swelling in its middle and
    /// thinning to its ends as a pen's line does.
    pub fn ink(&mut self, pts: &[[f64; 2]], weight: f64) {
        self.ink_col(pts, weight, INK, 1.0);
    }

    /// An ink line of another colour (a coloured line, as Disney's ink and paint used for soft edges).
    pub fn ink_col(&mut self, pts: &[[f64; 2]], weight: f64, col: [f32; 3], alpha: f32) {
        if pts.len() < 2 {
            return;
        }
        let n = pts.len() - 1;
        let w = self.wobble * 0.35 * self.st.ppp;
        let bow = self.rng.signed() * w;
        let mut last = self.st.px(pts[0]);
        for (k, p) in pts.iter().enumerate().skip(1) {
            let u = k as f64 / n as f64;
            let q = self.st.px(*p);
            let off = if k == n {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.3
            };
            let q = [q[0] + off, q[1] - off * 0.5];
            let swell = (std::f64::consts::PI * (u - 0.5 / n as f64))
                .sin()
                .max(0.25);
            let r = self.pxw(weight * 0.5 * (0.45 + 0.55 * swell));
            self.painter.line(
                [last[0] as f32, last[1] as f32],
                [q[0] as f32, q[1] as f32],
                r,
                0.6,
                pm([col[0], col[1], col[2], alpha]),
            );
            last = q;
        }
    }

    /// A closed ink outline.
    pub fn ink_loop(&mut self, pts: &[[f64; 2]], weight: f64) {
        let mut v = pts.to_vec();
        if let Some(&f) = pts.first() {
            v.push(f);
        }
        self.ink(&v, weight);
    }

    /// Flat opaque paint inside a polygon (world points), laid as close horizontal strokes that cover.
    pub fn fill(&mut self, poly: &[[f64; 2]], col: [f32; 3]) {
        let px: Vec<[f64; 2]> = poly.iter().map(|p| self.st.px(*p)).collect();
        fill_px(self.painter, &px, col, self.st.ppp);
    }

    /// The background painter's brush: a loaded stroke of gouache from `a` to `b` (world), `width` in
    /// points, its colour nudged lighter or darker by `vary`.
    pub fn daub(&mut self, a: [f64; 2], b: [f64; 2], width: f64, col: [f32; 3], vary: f64) {
        let k = 1.0 + self.rng.signed() * vary;
        let c = [
            (col[0] as f64 * k).min(1.0) as f32,
            (col[1] as f64 * k).min(1.0) as f32,
            (col[2] as f64 * k).min(1.0) as f32,
        ];
        let (pa, pb) = (self.st.px(a), self.st.px(b));
        let r = self.pxw(width * 0.5);
        self.painter.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            r,
            (0.35 * r).max(0.8),
            pm([c[0], c[1], c[2], 0.92]),
        );
    }

    /// A round dab of paint (an egg, an eye, a drop), radius in points.
    pub fn dot(&mut self, c: [f64; 2], r: f64, col: [f32; 3], alpha: f32) {
        let p = self.st.px(c);
        self.painter.disc(
            [p[0] as f32, p[1] as f32],
            self.pxw(r),
            0.7,
            pm([col[0], col[1], col[2], alpha]),
        );
    }
}

/// Fills a polygon in pixels with flat colour: close horizontal strokes, each the polygon's runs on its row.
pub fn fill_px(painter: &mut Painter, px: &[[f64; 2]], col: [f32; 3], ppp: f64) {
    if px.len() < 3 {
        return;
    }
    let (mut y0, mut y1) = (f64::MAX, f64::MIN);
    for p in px {
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    if !(y0.is_finite() && y1.is_finite()) {
        return;
    }
    let step = (1.6 * ppp).max(2.0);
    let r = (step * 0.62) as f32;
    let colour = pm([col[0], col[1], col[2], 1.0]);
    let mut xs: Vec<f64> = Vec::with_capacity(16);
    let mut y = y0 + step * 0.5;
    while y < y1 {
        xs.clear();
        for i in 0..px.len() {
            let (a, b) = (px[i], px[(i + 1) % px.len()]);
            if (a[1] <= y) != (b[1] <= y) {
                let t = (y - a[1]) / (b[1] - a[1]);
                xs.push(a[0] + t * (b[0] - a[0]));
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.chunks(2) {
            if let [a, b] = pair {
                painter.line([*a as f32, y as f32], [*b as f32, y as f32], r, 0.5, colour);
            }
        }
        y += step;
    }
}
