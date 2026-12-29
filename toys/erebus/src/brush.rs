//! One pass under the camera. Stenhouse shot every frame of *The Frog, the Dog and the Devil* as many
//! exposures on the same 35 mm frame, "sometimes as many as 35 passes" through the camera, each piece of
//! artwork lit from behind or in front and shot through a background matte that held out what another pass
//! would fill (NZ On Screen). A `Brush` is one such pass: its artwork is painted as light added to the
//! film (`light`), and its matte as black card that holds out what earlier passes laid there (`matte`, drawn
//! first). The artwork sits on the camera's pegs a hair differently each pass (`shift`), as a cel does when
//! it is changed.

use crate::rng::Rng;
use toy_kit::paint::Painter;

/// Where the world (metres: x across from the middle, y up from the snow) sits on the frame.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// pixels a metre
    pub s: f64,
    /// the pixel of the world's origin
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub ppp: f64,
}

impl Sheet {
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, q: [f64; 2]) -> [f64; 2] {
        [
            (q[0] - self.origin[0]) / self.s,
            (self.origin[1] - q[1]) / self.s,
        ]
    }
    /// The world's edges on the frame: left, right, bottom, top (m), never more than the painted world
    /// (a window a point wide and a mile tall paints no more than a phone's).
    pub fn bounds(&self) -> [f64; 4] {
        let a = self.world([0.0, self.size[1]]);
        let b = self.world([self.size[0], 0.0]);
        let ok = |v: f64, lo: f64, hi: f64| if v.is_finite() { v.clamp(lo, hi) } else { lo };
        [
            ok(a[0], -45.0, 0.0),
            ok(b[0], 0.0, 45.0),
            ok(a[1], -16.0, 0.0),
            ok(b[1], 2.0, 40.0),
        ]
    }
}

pub struct Brush<'a> {
    pub painter: &'a mut Painter,
    pub sheet: Sheet,
    /// this pass's registration on the pegs (px)
    pub shift: [f64; 2],
    /// how much light this pass gives (the lamp and the stop)
    pub gain: f64,
    pub rng: Rng,
}

impl<'a> Brush<'a> {
    /// `shift` seeds where this pass sits on the pegs (a new one each frame), `art` the artwork's own
    /// brushwork (the same painting every frame).
    pub fn new(
        painter: &'a mut Painter,
        sheet: Sheet,
        shift: u64,
        art: u64,
        still: bool,
    ) -> Brush<'a> {
        let mut rng = Rng::new(shift);
        // a cel on the pegs moves a hair between passes: a few tenths of a pixel, never a doubled edge
        let k = if still { 0.0 } else { 0.12 * sheet.ppp };
        let shift = [rng.signed() * k, rng.signed() * k];
        Brush {
            painter,
            sheet,
            shift,
            gain: 1.0,
            rng: Rng::new(art),
        }
    }

    fn q(&self, p: [f64; 2]) -> [f32; 2] {
        let q = self.sheet.px(p);
        [(q[0] + self.shift[0]) as f32, (q[1] + self.shift[1]) as f32]
    }

    fn m(&self, r: f64) -> f32 {
        (r * self.sheet.s) as f32
    }

    /// The edge's softness: metres, but never under one point (the lens's own).
    fn soft(&self, s: f64) -> f32 {
        (s * self.sheet.s).max(self.sheet.ppp * 0.8) as f32
    }

    /// Black card from `a` to `b`, `r` m wide each side.
    pub fn matte(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64) {
        let (qa, qb, rr, ss) = (self.q(a), self.q(b), self.m(r), self.soft(soft));
        self.painter.line(qa, qb, rr, ss, [0.0, 0.0, 0.0, 1.0]);
    }

    /// Cut card: an opaque piece of painted artwork from `a` to `b`, `r` m wide each side, its edge
    /// cut clean with a blade (as sharp as the lens). It covers what this pass laid under it, and holds
    /// out the passes before it, as a cel's paint does.
    pub fn card(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f64; 3]) {
        let g = self.gain;
        let (qa, qb, rr) = (self.q(a), self.q(b), self.m(r));
        let ss = (self.sheet.ppp * 0.8) as f32;
        self.painter.line(
            qa,
            qb,
            rr,
            ss,
            [(c[0] * g) as f32, (c[1] * g) as f32, (c[2] * g) as f32, 1.0],
        );
    }

    /// A rim of light: a thin line along a cut edge where the light behind comes through, sharp.
    pub fn rim(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f64; 3]) {
        self.light(a, b, r, r * 0.6, c);
    }

    /// Cut card over everything between the curves `lo(x)` and `hi(x)` from `x0` to `x1`, coloured by
    /// `c(x, y)` down its columns, its upper edge cut smooth (a run of strokes along the curve).
    pub fn card_between(
        &mut self,
        lo: impl Fn(f64) -> f64,
        hi: impl Fn(f64) -> f64,
        x0: f64,
        x1: f64,
        c: impl Fn(f64) -> [f64; 3],
    ) {
        let step = 0.2;
        let edge = 0.08;
        let mut x = x0;
        while x < x1 {
            let col = c(x);
            let (a, b) = (lo(x), hi(x) - edge - step * 0.75);
            if b > a {
                self.card([x, a], [x, b], step * 0.75, col);
            }
            let xn = x + step;
            self.card([x, hi(x) - edge], [xn, hi(xn) - edge], edge, col);
            x = xn;
        }
    }

    /// Light through painted artwork: a stroke from `a` to `b`, `r` m wide each side, its edge `soft` m,
    /// in colour `c` (exposure: 1 is a full one).
    pub fn light(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64, c: [f64; 3]) {
        let g = self.gain;
        let (qa, qb, rr, ss) = (self.q(a), self.q(b), self.m(r), self.soft(soft));
        self.painter.glow(
            qa,
            qb,
            rr,
            ss,
            [(c[0] * g) as f32, (c[1] * g) as f32, (c[2] * g) as f32, 1.0],
        );
    }

    pub fn dab(&mut self, p: [f64; 2], r: f64, soft: f64, c: [f64; 3]) {
        self.light(p, p, r, soft, c);
    }

    /// A painted stroke: a soft body and a couple of bristle marks along part of it, each its own shade,
    /// so a brush's texture is on the paint and nothing is shaded smooth.
    pub fn paint(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f64; 3]) {
        self.light(a, b, r * 0.7, r * 0.6, scale(c, 0.75));
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let n = [-d[1] / len, d[0] / len];
        for _ in 0..2 {
            let o = self.rng.signed() * r * 0.6;
            let k = 0.12 + 0.2 * self.rng.unit();
            let u0 = self.rng.unit() * 0.5;
            let u1 = u0 + 0.25 + 0.25 * self.rng.unit();
            let a2 = [a[0] + d[0] * u0 + n[0] * o, a[1] + d[1] * u0 + n[1] * o];
            let b2 = [a[0] + d[0] * u1 + n[0] * o, a[1] + d[1] * u1 + n[1] * o];
            self.light(a2, b2, r * 0.28, r * 0.3, scale(c, k));
        }
    }

    /// A wash: a broad soft stroke with no bristle marks, for skies and deep ice.
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], r: f64, c: [f64; 3]) {
        self.light(a, b, r * 0.6, r * 0.8, c);
    }

    /// Black card over everything between the curves `lo(x)` and `hi(x)` from `x0` to `x1`, its upper edge
    /// cut smooth (a run of strokes along the curve), not stepped.
    pub fn matte_between(
        &mut self,
        lo: impl Fn(f64) -> f64,
        hi: impl Fn(f64) -> f64,
        x0: f64,
        x1: f64,
    ) {
        let step = 0.2;
        let edge = 0.12;
        let mut x = x0;
        while x < x1 {
            let (a, b) = (lo(x), hi(x) - edge - step * 0.75);
            if b > a {
                self.matte([x, a], [x, b], step * 0.75, 0.01);
            }
            let xn = x + step;
            self.matte([x, hi(x) - edge], [xn, hi(xn) - edge], edge, 0.015);
            x = xn;
        }
    }
}

pub fn scale(c: [f64; 3], k: f64) -> [f64; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

pub fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
