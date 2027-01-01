//! Chalk on a blackboard, as Harry Julius drew his *Cartoons of the Moment* for the Australasian Gazette:
//! the setting is drawn once, by hand, and stays on the board while the cut-outs move over it a frame at a
//! time. A chalk line is not a line but the chalk's crumbs caught on the board's grain: here every mark is a
//! run of small dabs laid with the kit's painter, each pressed a little differently, some missed where the
//! stick skipped, the hand wandering a little off true. The camera's shader puts the board's grain under
//! them (`camera.wgsl`).
//!
//! Chalk is stored as yellow (red and green, no blue) so the camera can tell it from the white card and the
//! cotton, which lie on top of the board and don't catch its grain.

use crate::wind::Rng;
use toy_kit::paint::{pm, Painter};

/// The world (board units, y up, the screen's middle at 0) on the screen (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Board {
    /// pixels a unit, and where the world's origin is
    pub s: f64,
    pub origin: [f64; 2],
    /// pixels a point
    pub ppp: f64,
    pub size: [f64; 2],
}

impl Board {
    /// The board for a screen of `size` pixels: ten units across a phone held upright, and at least
    /// seventeen and a half tall on a wide one.
    pub fn new(size: [u32; 2], ppp: f64) -> Board {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        Board {
            s: (w / 10.0).min(h / 17.5),
            origin: [w * 0.5, h * 0.5],
            ppp,
            size: [w, h],
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.s,
            (self.origin[1] - px[1]) / self.s,
        ]
    }
    /// The world's half width and half height on this screen.
    pub fn half(&self) -> [f64; 2] {
        [self.size[0] * 0.5 / self.s, self.size[1] * 0.5 / self.s]
    }
}

/// The hand with the chalk.
pub struct Chalk<'a> {
    pub painter: &'a mut Painter,
    pub board: Board,
    pub rng: Rng,
    /// how hard it presses (1 full)
    pub press: f64,
}

impl<'a> Chalk<'a> {
    pub fn new(painter: &'a mut Painter, board: Board, seed: u64) -> Chalk<'a> {
        Chalk {
            painter,
            board,
            rng: Rng::new(seed),
            press: 1.0,
        }
    }

    /// One crumb-run of chalk from `a` to `b` (pixels), `r` its half width.
    fn dab(&mut self, a: [f64; 2], b: [f64; 2], r: f64, alpha: f64) {
        self.painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            r as f32,
            0.8,
            pm([1.0, 1.0, 0.0, alpha.clamp(0.0, 1.0) as f32]),
        );
    }

    /// A chalk line through world points, `w` its width in points.
    pub fn stroke(&mut self, pts: &[[f64; 2]], w: f64) {
        if pts.len() < 2 {
            return;
        }
        let ppp = self.board.ppp;
        let r = (w * ppp * 0.62).max(0.6);
        let step = (r * 1.1).max(1.2);
        // the hand's wander: a slow drift sideways along the stroke
        let mut drift = self.rng.signed() * 0.5;
        let mut prev: Option<[f64; 2]> = None;
        for seg in pts.windows(2) {
            let (a, b) = (self.board.px(seg[0]), self.board.px(seg[1]));
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if !len.is_finite() || len < 1e-3 {
                continue;
            }
            let (ux, uy) = (d[0] / len, d[1] / len);
            let n = (len / step).ceil().max(1.0) as usize;
            for k in 0..=n {
                let t = k as f64 / n as f64;
                drift = (drift + self.rng.signed() * 0.25).clamp(-1.0, 1.0);
                let off = drift * 0.6 * ppp;
                let p = [a[0] + d[0] * t - uy * off, a[1] + d[1] * t + ux * off];
                if let Some(q) = prev {
                    // the stick skips where the board's grain is low
                    if self.rng.unit() > 0.09 {
                        let alpha = (self.press * 1.15).min(1.0) * (0.5 + 0.5 * self.rng.unit());
                        let rr = r * (0.7 + 0.4 * self.rng.unit());
                        self.dab(q, p, rr, alpha);
                    }
                }
                prev = Some(p);
            }
        }
    }

    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        self.stroke(&[a, b], w);
    }

    /// A closed outline.
    pub fn outline(&mut self, poly: &[[f64; 2]], w: f64) {
        let mut pts = poly.to_vec();
        if let Some(&f) = poly.first() {
            // a hand closes a shape a little past where it started
            pts.push(f);
            if let Some(&g) = poly.get(1) {
                pts.push([f[0] + (g[0] - f[0]) * 0.15, f[1] + (g[1] - f[1]) * 0.15]);
            }
        }
        self.stroke(&pts, w);
    }

    /// A circle (world centre and radius), drawn in one go round.
    pub fn circle(&mut self, c: [f64; 2], r: f64, w: f64) {
        let a0 = self.rng.unit() * std::f64::consts::TAU;
        let pts: Vec<[f64; 2]> = (0..=40)
            .map(|k| {
                let a = a0 + k as f64 / 38.0 * std::f64::consts::TAU;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            })
            .collect();
        self.stroke(&pts, w);
    }

    /// Hatching inside a polygon: parallel strokes at `angle` (rad), `gap` world units apart.
    pub fn hatch(&mut self, poly: &[[f64; 2]], angle: f64, gap: f64, w: f64) {
        let (c, s) = (angle.cos(), angle.sin());
        // into the hatching's frame: u along the strokes, v across them
        let fr: Vec<[f64; 2]> = poly
            .iter()
            .map(|p| [p[0] * c + p[1] * s, -p[0] * s + p[1] * c])
            .collect();
        let (lo, hi) = fr.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(p[1]), hi.max(p[1]))
        });
        if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) || gap <= 0.0 {
            return;
        }
        let mut v = lo + gap * (0.3 + 0.4 * self.rng.unit());
        let mut xs: Vec<f64> = Vec::new();
        while v < hi {
            xs.clear();
            for k in 0..fr.len() {
                let (a, b) = (fr[k], fr[(k + 1) % fr.len()]);
                if (a[1] <= v) != (b[1] <= v) {
                    xs.push(a[0] + (v - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for pair in xs.chunks(2) {
                if let [u0, u1] = *pair {
                    // a hand's hatching stops short or runs over a little
                    let (u0, u1) = (
                        u0 + gap * 0.3 * self.rng.signed(),
                        u1 + gap * 0.3 * self.rng.signed(),
                    );
                    let tilt = self.rng.signed() * gap * 0.15;
                    let back = |u: f64, vv: f64| [u * c - vv * s, u * s + vv * c];
                    self.line(back(u0, v - tilt), back(u1, v + tilt), w);
                }
            }
            v += gap * (0.8 + 0.4 * self.rng.unit());
        }
    }
}
