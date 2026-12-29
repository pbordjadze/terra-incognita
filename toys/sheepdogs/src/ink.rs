//! A pen and a bottle of ink on a sheet of white paper: every mark of a drawing laid with the kit's painter
//! into the sheet's texture. The cartoon studios of the 1920s drew their figures in ink on paper, solid
//! black filled in with a brush and lines with a pen, and every drawing of a scene was a new sheet, so a
//! line never lands quite where it did on the last one and the outlines "boil" (`SOURCES.md` says what is
//! attested). Here a pen line wanders a little off true, swells and thins with the nib's pressure, and is
//! drawn again a little differently on the next sheet; a filled shape is brushed in black, or left the
//! white of the paper inside its outline.

use crate::flock::Rng;
use toy_kit::paint::{pm, Painter};

/// Ink: a dense black (the camera's print gives it its grey).
pub const INK: [f32; 3] = [0.02, 0.02, 0.025];
/// The paper, where a figure's inside is left white over what is drawn under it.
pub const PAPER: [f32; 3] = [1.0, 1.0, 1.0];

/// The field (metres: x across from the middle, y along toward the top player) on the sheet (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// where the field's middle is (px), and the field's x and y axes on the sheet (px a metre each)
    pub origin: [f64; 2],
    pub ax: [f64; 2],
    pub ay: [f64; 2],
    /// pixels a point (a line's weight follows the screen's density)
    pub ppp: f64,
    /// pixels a metre
    pub s: f64,
}

impl Sheet {
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + self.ax[0] * p[0] + self.ay[0] * p[1],
            self.origin[1] + self.ax[1] * p[0] + self.ay[1] * p[1],
        ]
    }
    /// A direction on the field as one on the sheet (px a metre).
    pub fn dir(&self, d: [f64; 2]) -> [f64; 2] {
        [
            self.ax[0] * d[0] + self.ay[0] * d[1],
            self.ax[1] * d[0] + self.ay[1] * d[1],
        ]
    }
}

/// The hand that draws one sheet.
pub struct Pen<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub sheet: Sheet,
    /// how unsteady the hand is (points of wander)
    pub wobble: f64,
}

/// A point `along` and `across` a figure's own axes (its heading `f`, unit, and its left), from `c`.
pub fn at(c: [f64; 2], f: [f64; 2], along: f64, across: f64) -> [f64; 2] {
    [
        c[0] + f[0] * along - f[1] * across,
        c[1] + f[1] * along + f[0] * across,
    ]
}

impl<'a> Pen<'a> {
    pub fn new(painter: &'a mut Painter, sheet: Sheet, seed: u64) -> Pen<'a> {
        Pen {
            painter,
            rng: Rng::new(seed),
            sheet,
            wobble: 1.1,
        }
    }

    fn ppp(&self) -> f64 {
        self.sheet.ppp
    }

    /// One pen stroke in pixels from `a` to `b`, `weight` points thick, of `tone` (0 ink .. 1 paper) and
    /// opacity `alpha`.
    pub fn stroke_px(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, tone: f32, alpha: f32) {
        self.stroke_poly_px(&[a, b], weight, tone, alpha);
    }

    /// One stroke of a dip pen through the pixel points `pts`, as a hand lays it: the nib touches down with a
    /// bead of ink and lifts thinning; a flexible steel nib spreads on a pull stroke (down the sheet toward
    /// the hand) and closes to a hairline pushing up or sideways; and the hand never lands the line quite
    /// where the last drawing had it, a slow wander along it and a tremor, new on every sheet.
    pub fn stroke_poly_px(&mut self, pts: &[[f64; 2]], weight: f64, tone: f32, alpha: f32) {
        let mut total = 0.0;
        for w in pts.windows(2) {
            total += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        }
        if !(total > 0.3 && total.is_finite()) {
            return;
        }
        let ppp = self.ppp();
        let w = self.wobble * ppp;
        let c = INK[0] + (PAPER[0] - INK[0]) * tone;
        let col = pm([c, c, c, alpha]);
        // the hand's wander: two slow waves along the stroke, their phases new each drawing
        let (p1, p2) = (
            self.rng.unit() * std::f64::consts::TAU,
            self.rng.unit() * std::f64::consts::TAU,
        );
        let (l1, l2) = (70.0 * ppp, 26.0 * ppp);
        let amp = (total / (30.0 * ppp)).clamp(0.35, 1.0);
        // where the whole stroke lands this time
        let land = [self.rng.signed() * w * 0.7, self.rng.signed() * w * 0.7];
        // the pull stroke's way on the sheet (down and a little left, a right hand's)
        let pull = [-0.33, 0.944];
        let piece = 6.0 * ppp;
        let mut walked = 0.0;
        let mut last: Option<[f64; 2]> = None;
        for seg in pts.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]);
            if !(len > 1e-6 && len.is_finite()) {
                continue;
            }
            let t = [d[0] / len, d[1] / len];
            let n = [-t[1], t[0]];
            let flex = 0.55 + 0.7 * (t[0] * pull[0] + t[1] * pull[1]).abs().powf(1.5);
            let steps = (len / piece).ceil().clamp(1.0, 40.0) as usize;
            for k in 0..=steps {
                if k == 0 && last.is_some() {
                    continue;
                }
                let s = walked + len * k as f64 / steps as f64;
                let off = w
                    * amp
                    * (0.9 * (s / l1 * std::f64::consts::TAU + p1).sin()
                        + 0.45 * (s / l2 * std::f64::consts::TAU + p2).sin())
                    + self.rng.signed() * w * 0.12;
                let u = k as f64 / steps as f64;
                let p = [
                    a[0] + d[0] * u + n[0] * off + land[0],
                    a[1] + d[1] * u + n[1] * off + land[1],
                ];
                if let Some(q) = last {
                    // pressure along the stroke: a bead at the touch, full in the body, thinning to the lift
                    let v = s / total;
                    let press = 1.0 + 0.35 * (1.0 - v / 0.08).max(0.0)
                        - 0.55 * ((v - 0.72) / 0.28).clamp(0.0, 1.0);
                    let r = (0.5 * weight * 1.12 * ppp * flex * press).max(0.45);
                    self.painter.line(
                        [q[0] as f32, q[1] as f32],
                        [p[0] as f32, p[1] as f32],
                        r as f32,
                        (0.6 * ppp.sqrt()) as f32,
                        col,
                    );
                }
                last = Some(p);
            }
            walked += len;
        }
    }

    /// An ink line on the field (metres), `weight` points.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], weight: f64) {
        let (pa, pb) = (self.sheet.px(a), self.sheet.px(b));
        self.stroke_px(pa, pb, weight, 0.0, 1.0);
    }

    /// A grey line (`tone` 0 ink .. 1 paper): the pen's thinner lines in the setting.
    pub fn faint(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, alpha: f32) {
        let (pa, pb) = (self.sheet.px(a), self.sheet.px(b));
        self.stroke_px(pa, pb, weight, 0.0, alpha);
    }

    /// A pen line through field points.
    pub fn path(&mut self, pts: &[[f64; 2]], weight: f64) {
        let mut px = [[0.0; 2]; 72];
        let n = pts.len().min(px.len());
        for (q, p) in px.iter_mut().zip(pts.iter()) {
            *q = self.sheet.px(*p);
        }
        self.stroke_poly_px(&px[..n], weight, 0.0, 1.0);
    }

    /// A filled ellipse on the field, centre `c`, its axis along unit `f`, half-lengths `a` (along) and `b`
    /// (across), brushed in `tone` (0 ink, 1 the paper's white): a row of round dabs, as a brush fills.
    pub fn fill(&mut self, c: [f64; 2], f: [f64; 2], a: f64, b: f64, tone: f32) {
        let s = self.sheet.s;
        let n = ((a / b.max(1e-3)) * 2.0).ceil().clamp(1.0, 9.0) as usize;
        let v = if tone > 0.5 { 1.0 } else { INK[0] };
        let col = pm([v, v, v, 1.0]);
        for i in 0..n {
            let u = if n == 1 {
                0.0
            } else {
                -1.0 + 2.0 * i as f64 / (n - 1) as f64
            };
            let along = u * (a - b).max(0.0);
            // a dab's radius: the ellipse's half-width where it sits, never less than its ends' round
            let frac = (along / a.max(1e-6)).clamp(-1.0, 1.0);
            let r = (b * (1.0 - frac * frac).sqrt()).max(b * 0.75);
            let p = self.sheet.px(at(c, f, along, 0.0));
            self.painter.disc(
                [p[0] as f32, p[1] as f32],
                (r * s) as f32,
                (0.7 * self.ppp()) as f32,
                col,
            );
        }
    }

    /// A broad stroke of the brush from `a` to `b` (field metres), `r` metres either side, in `tone` (0 ink,
    /// 1 the paper's white): a filled band with round ends.
    pub fn dab(&mut self, a: [f64; 2], b: [f64; 2], r: f64, tone: f32) {
        let (p, q) = (self.sheet.px(a), self.sheet.px(b));
        let v = if tone > 0.5 { 1.0 } else { INK[0] };
        self.painter.line(
            [p[0] as f32, p[1] as f32],
            [q[0] as f32, q[1] as f32],
            (r * self.sheet.s).max(0.5) as f32,
            (0.6 * self.ppp()) as f32,
            pm([v, v, v, 1.0]),
        );
    }

    /// The brush's ink along a wall: [`Pen::dab`] in ink.
    pub fn brush(&mut self, a: [f64; 2], b: [f64; 2], r: f64) {
        self.dab(a, b, r, 0.0);
    }

    /// A round dab of ink (or of the paper's white), radius `r` metres.
    pub fn dot(&mut self, c: [f64; 2], r: f64, tone: f32) {
        let p = self.sheet.px(c);
        let v = if tone > 0.5 { 1.0 } else { INK[0] };
        self.painter.disc(
            [p[0] as f32, p[1] as f32],
            (r * self.sheet.s).max(0.6 * self.ppp()) as f32,
            (0.6 * self.ppp()) as f32,
            pm([v, v, v, 1.0]),
        );
    }

    /// An ellipse's outline drawn freehand (`bumps` scallops round it for wool, 0 for a smooth line).
    #[allow(clippy::too_many_arguments)] // an outline is all of these at once, as a hand draws it
    pub fn outline(
        &mut self,
        c: [f64; 2],
        f: [f64; 2],
        a: f64,
        b: f64,
        weight: f64,
        bumps: usize,
        bump: f64,
    ) {
        let round = ((a.max(b) * self.sheet.s) / (2.5 * self.ppp())).clamp(16.0, 60.0) as usize;
        let n = if bumps > 0 { bumps * 6 } else { round }.min(60);
        let start = self.rng.unit() * std::f64::consts::TAU;
        // (no two drawings of a figure the same size and round: the outline boils)
        let a = a * (1.0 + 0.035 * self.rng.signed());
        let b = b * (1.0 + 0.035 * self.rng.signed());
        let mut pts = [[0.0; 2]; 65];
        for (k, q) in pts.iter_mut().enumerate().take(n + 2) {
            let th = start + k as f64 / n as f64 * std::f64::consts::TAU;
            let wool = if bumps > 0 {
                1.0 + bump * ((th - start) * bumps as f64 * 0.5).sin().abs()
            } else {
                1.0
            };
            *q = at(c, f, a * wool * th.cos(), b * wool * th.sin());
        }
        // a hand draws a round in two strokes, the second running a little past where the first began
        let half = n / 2 + 1;
        self.path(&pts[..=half], weight);
        self.path(&pts[half - 1..n + 2], weight);
    }

    /// A freehand circle (a ring of pen strokes), radius `r` metres.
    pub fn ring(&mut self, c: [f64; 2], r: f64, weight: f64) {
        self.outline(c, [1.0, 0.0], r, r, weight, 0, 0.0);
    }
}
