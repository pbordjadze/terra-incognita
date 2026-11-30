//! The pen. Len Lye drew *Tusalava* one drawing at a time, sixteen to a second of film, on "cartoon paper"
//! (his word), and turned the camera's crank once for each (SOURCES.md). So nothing here is drawn once and
//! moved: every drawing is made again, mark by mark, onto a fresh sheet: each line pulled by a hand that
//! never quite follows the last drawing's line, its width swelling with the pen's pressure and a blot where
//! the nib went down, each dotted fill dotted again dot by dot, each ring drawn round again. The sheet sits
//! on the registration pegs a hair differently each time. That difference between drawings is the boil.
//!
//! Marks are named (`mark`), so within one drawing a mark's wobble is fixed (two strokes that share an end
//! still meet), and the drawing's number (`d`) makes the next drawing's wobble another.

use crate::world::{h, mix};
use toy_kit::paint::Painter;

/// Indian ink on the paper (the camera's negative turns it to light: camera.wgsl).
const INK: [f32; 3] = [0.035, 0.03, 0.028];
/// The paper itself (camera.rs lays the same sheet).
const PAPER: [f32; 4] = [0.9, 0.885, 0.84, 1.0];

pub struct Pen<'a> {
    pub p: &'a mut Painter,
    /// the drawing's number (each drawing is drawn anew)
    pub d: u32,
    /// pixels a micrometre, pixels a point
    pub k: f32,
    pub ppp: f32,
    /// where this sheet sits on the pegs (px)
    pub shift: [f32; 2],
    /// the screen (px), so marks wholly off it are not drawn
    pub size: [f32; 2],
    /// how unsteady the hand is (1 the animator's; less where Reduce Motion asks for a still drawing)
    pub hand: f32,
}

impl Pen<'_> {
    /// Paper laid back over what a body hides, `r` µm either side of `a`..`b`: an animator doesn't draw the
    /// moss through a bear, and leaving it out is the same as painting it out.
    pub fn blank(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        let (pa, pb) = (self.px(a), self.px(b));
        self.p.line(pa, pb, r * self.k, 0.8 * self.ppp, PAPER);
    }

    /// A random number for `mark`'s `i`th choice in this drawing.
    pub fn r(&self, mark: u32, i: u32) -> f32 {
        h(mix(mix(mark, i.wrapping_mul(0x51ED)), self.d))
    }

    /// The point (µm) on the sheet (px).
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [p[0] * self.k + self.shift[0], p[1] * self.k + self.shift[1]]
    }

    /// Whether a mark at `p` (µm) reaching `r` µm can touch the screen.
    pub fn seen(&self, p: [f32; 2], r: f32) -> bool {
        let q = self.px(p);
        let m = r * self.k + 6.0 * self.ppp;
        q[0] > -m && q[1] > -m && q[0] < self.size[0] + m && q[1] < self.size[1] + m
    }

    /// The hand's wobble for a point of `mark` (px): a slow drift across the stroke and a tremor.
    fn wobble(&self, mark: u32, i: u32, u: f32) -> [f32; 2] {
        let a = self.ppp * self.hand;
        let drift = (u * 4.0 + self.r(mark, 1) * std::f32::consts::TAU).sin() * 0.9 * a;
        let jx = (self.r(mark, 100 + i) - 0.5) * 0.9 * a + drift * (self.r(mark, 2) - 0.5) * 2.0;
        let jy = (self.r(mark, 300 + i) - 0.5) * 0.9 * a + drift * (self.r(mark, 3) - 0.5) * 2.0;
        // and the whole stroke lands a little off where it did last time
        let ox = (self.r(mark, 4) - 0.5) * 1.6 * a;
        let oy = (self.r(mark, 5) - 0.5) * 1.6 * a;
        [jx + ox, jy + oy]
    }

    /// A stroke of the pen through `pts` (µm), `w` points wide at full pressure.
    pub fn line(&mut self, pts: &[[f32; 2]], w: f32, mark: u32) {
        self.stroke(pts, w, mark, false);
    }

    /// The same, closed back to its start.
    pub fn closed(&mut self, pts: &[[f32; 2]], w: f32, mark: u32) {
        self.stroke(pts, w, mark, true);
    }

    fn stroke(&mut self, pts: &[[f32; 2]], w: f32, mark: u32, closed: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let m = if closed { n + 1 } else { n };
        // a stroke drawn with a pen running dry, now and then: greyer, with skips
        let dry = self.r(mark, 7) < 0.06;
        let ink = if dry { 0.62 } else { 0.92 };
        let r0 = 0.5 * w * self.ppp;
        let mut prev: Option<[f32; 2]> = None;
        for i in 0..m {
            let q = pts[i % n];
            let u = i as f32 / (m - 1) as f32;
            let wb = self.wobble(mark, (i % n) as u32, u);
            let p = self.px(q);
            let p = [p[0] + wb[0], p[1] + wb[1]];
            if let Some(a) = prev {
                if !(dry && self.r(mark, 500 + i as u32) < 0.25) {
                    // pressure: swells through the stroke, lifts at the end
                    let press = (0.45 + 0.55 * (std::f32::consts::PI * u).sin())
                        * (0.7 + 0.6 * self.r(mark, 700 + i as u32));
                    self.p.line(
                        a,
                        p,
                        (r0 * press).max(0.3 * self.ppp),
                        0.45 * self.ppp,
                        [INK[0], INK[1], INK[2], ink],
                    );
                }
            } else if !closed {
                // the blot where the nib went down
                self.p
                    .disc(p, r0 * 1.35, 0.5 * self.ppp, [INK[0], INK[1], INK[2], ink]);
            }
            prev = Some(p);
        }
    }

    /// A straight piece of an even line between two points the caller has already wobbled (µm): the water's
    /// edge, drawn piece by piece so neighbouring pieces meet.
    pub fn plain(&mut self, a: [f32; 2], b: [f32; 2], w: f32) {
        let (pa, pb) = (self.px(a), self.px(b));
        self.p.line(
            pa,
            pb,
            0.5 * w * self.ppp,
            0.45 * self.ppp,
            [INK[0], INK[1], INK[2], 0.9],
        );
    }

    /// One dot of a dotted fill: the nib touched down (`r` points), sometimes dragged a little into a tick.
    pub fn dot(&mut self, c: [f32; 2], r: f32, mark: u32) {
        let a = self.ppp * self.hand;
        let p = self.px(c);
        let p = [
            p[0] + (self.r(mark, 11) - 0.5) * 2.4 * a,
            p[1] + (self.r(mark, 12) - 0.5) * 2.4 * a,
        ];
        let rr = r * self.ppp * (0.7 + 0.6 * self.r(mark, 13));
        let col = [INK[0], INK[1], INK[2], 0.93];
        if self.r(mark, 14) < 0.22 {
            let ang = self.r(mark, 15) * std::f32::consts::TAU;
            let l = rr * 1.2;
            self.p.line(
                p,
                [p[0] + ang.cos() * l, p[1] + ang.sin() * l],
                rr * 0.8,
                0.4 * self.ppp,
                col,
            );
        } else {
            self.p.disc(p, rr, 0.45 * self.ppp, col);
        }
    }

    /// A small ring (a cell's wall, a storage cell): drawn round in one go, `r` µm, `w` points.
    pub fn ring(&mut self, c: [f32; 2], r: f32, w: f32, mark: u32) {
        let a = self.ppp * self.hand;
        let p = self.px(c);
        let p = [
            p[0] + (self.r(mark, 21) - 0.5) * 2.0 * a,
            p[1] + (self.r(mark, 22) - 0.5) * 2.0 * a,
        ];
        let rr = (r * self.k * (0.88 + 0.24 * self.r(mark, 23))).max(0.8 * self.ppp);
        self.p.ring(
            p,
            rr,
            w * self.ppp * (0.8 + 0.4 * self.r(mark, 24)),
            0.45 * self.ppp,
            [INK[0], INK[1], INK[2], 0.9],
        );
    }

    /// A loop drawn freehand round `c` (µm), `rx` by `ry`, turned `ang`, its end overshooting its start.
    pub fn loop_(&mut self, c: [f32; 2], rx: f32, ry: f32, ang: f32, w: f32, mark: u32) {
        let n = ((rx.max(ry) * self.k / (3.0 * self.ppp)) as usize).clamp(14, 62);
        let (s, co) = ang.sin_cos();
        let start = self.r(mark, 31) * std::f32::consts::TAU;
        let over = 0.08 + 0.12 * self.r(mark, 32);
        let mut pts = [[0.0f32; 2]; 64];
        for (i, q) in pts.iter_mut().enumerate().take(n + 1) {
            let a = start + (i as f32 / n as f32) * (std::f32::consts::TAU * (1.0 + over));
            // the hand's loop bulges and flattens slowly round it, never in kinks
            let tau = std::f32::consts::TAU;
            let k = 1.0
                + 0.035 * (2.0 * a + self.r(mark, 41) * tau).sin()
                + 0.02 * (3.0 * a + self.r(mark, 42) * tau).sin();
            let (x, y) = (a.cos() * rx * k, a.sin() * ry * k);
            *q = [c[0] + x * co - y * s, c[1] + x * s + y * co];
        }
        self.line(&pts[..=n], w, mark);
    }
}

/// Splits `pts` into runs where `keep` holds for both ends of each step, and draws each.
pub fn runs(pen: &mut Pen, pts: &[[f32; 2]], w: f32, mark: u32, keep: impl Fn([f32; 2]) -> bool) {
    let mut start = 0;
    let mut k = 0u32;
    for i in 0..=pts.len() {
        let ok = i < pts.len() && keep(pts[i]);
        if !ok {
            if i > start + 1 {
                pen.line(&pts[start..i], w, mix(mark, k));
            }
            start = i + 1;
            k += 1;
        }
    }
}
