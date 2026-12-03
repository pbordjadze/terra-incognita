//! The hand that makes one drawing: its pen and brush (ink and colour laid over the paper, the kit's
//! painter) and its wash brush (pigment pooled into the paper, `wash.rs`), and its unsteadiness, seeded by
//! the drawing's number, so each drawing is made anew, a little differently, as each sheet of a film drawn
//! on paper is.

use crate::flock::Rng;
use crate::view::View;
use crate::wash::Wash;
use toy_kit::paint::{pm, Painter};

/// Ink: a warm black (Larkin's was India ink thinned with water for the line).
pub const INK: [f32; 3] = [0.07, 0.055, 0.06];

pub struct Hand<'a> {
    pub ink: &'a mut Painter,
    pub wash: &'a mut Wash,
    pub rng: Rng,
    pub view: View,
    /// how much the steam hides what is drawn now (0..1)
    pub veil: f32,
}

impl<'a> Hand<'a> {
    /// The thinnest line the pen leaves (px).
    pub fn hair(&self) -> f32 {
        0.42 * self.view.ppp
    }

    /// A pen line through points (px), of half-width `r`, wandering a little off true.
    pub fn pen(&mut self, pts: &[[f32; 2]], r: f32, dark: f32) {
        let a = (dark * (1.0 - 0.4 * self.veil)).clamp(0.0, 1.0);
        if a <= 0.01 || pts.len() < 2 {
            return;
        }
        let r = r.max(self.hair());
        let w = 0.5 * self.view.ppp;
        let mut last = pts[0];
        for (k, p) in pts.iter().enumerate().skip(1) {
            let j = if k + 1 == pts.len() { 0.3 } else { 1.0 };
            let q = [
                p[0] + self.rng.signed() * w * j,
                p[1] + self.rng.signed() * w * j,
            ];
            let press = 0.8 + 0.2 * self.rng.unit();
            self.ink.line(
                last,
                q,
                r * press,
                0.6 * self.view.ppp.sqrt(),
                [INK[0], INK[1], INK[2], a * press],
            );
            last = q;
        }
    }

    /// A brush stroke through points (px): it swells from `r0` to `r1` along its length, in `col`.
    pub fn brush(&mut self, pts: &[[f32; 2]], r0: f32, r1: f32, col: [f32; 4]) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let a = col[3] * (1.0 - 0.4 * self.veil);
        let dry = self.rng.unit();
        for k in 1..n {
            let u = k as f32 / (n - 1) as f32;
            let r = (r0 + (r1 - r0) * u).max(self.hair());
            // a dry brush skips a little toward its end
            let skip = if u > 0.7 && dry > 0.6 { 0.75 } else { 1.0 };
            self.ink.shapes_over.push(toy_kit::paint::Shape {
                a: pts[k - 1],
                b: pts[k],
                r,
                ring: 0.0,
                soft: 0.7 * self.view.ppp.sqrt(),
                _pad: 0.0,
                color: pm([col[0], col[1], col[2], a * skip]),
            });
        }
    }

    /// A body of colour laid flat over what is behind it (a pen figure's paper, kept clear of the washes
    /// behind it, as a painter reserves the paper's white), along points (px), half-width `r`.
    pub fn fill(&mut self, pts: &[[f32; 2]], r: f32, col: [f32; 3]) {
        let a = 0.96 * (1.0 - 0.4 * self.veil);
        let soft = 0.8 * self.view.ppp.sqrt();
        for w in pts.windows(2) {
            self.ink
                .line(w[0], w[1], r, soft, [col[0], col[1], col[2], a]);
        }
        if pts.len() == 1 {
            self.ink.disc(pts[0], r, soft, [col[0], col[1], col[2], a]);
        }
    }

    /// A dot of ink.
    pub fn dot(&mut self, c: [f32; 2], r: f32, dark: f32) {
        let a = (dark * (1.0 - 0.4 * self.veil)).clamp(0.0, 1.0);
        self.ink.disc(
            c,
            r.max(self.hair()),
            0.6 * self.view.ppp.sqrt(),
            [INK[0], INK[1], INK[2], a],
        );
    }

    /// A pool of wash along points (px), half-width `r`, of absorbance `ab`, its edge a little ragged.
    pub fn pool(&mut self, pts: &[[f32; 2]], r: f32, ab: [f32; 3]) {
        let soft = 0.9 * self.view.ppp;
        for w in pts.windows(2) {
            let rr = r * (0.94 + 0.12 * self.rng.unit());
            self.wash.line(w[0], w[1], rr, soft, ab);
        }
        if pts.len() == 1 {
            self.wash.disc(pts[0], r, soft, ab);
        }
    }
}

/// Points along a cubic Bézier (`n` + 1 of them).
pub fn bezier(p: [[f32; 2]; 4], n: usize) -> impl Iterator<Item = [f32; 2]> {
    (0..=n).map(move |k| {
        let t = k as f32 / n as f32;
        let s = 1.0 - t;
        let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        [
            w[0] * p[0][0] + w[1] * p[1][0] + w[2] * p[2][0] + w[3] * p[3][0],
            w[0] * p[0][1] + w[1] * p[1][1] + w[2] * p[2][1] + w[3] * p[3][1],
        ]
    })
}
