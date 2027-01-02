//! A soft pencil on a sheet of white paper: every mark a stroke of graphite laid with the kit's painter into
//! the sheet's texture, its darkness the texture's alpha (the camera's shader puts the paper's tooth under
//! it). Nothing is traced by a machine: a line wanders a little off true, presses unevenly, runs a touch
//! past its corners as a hand's does, and is drawn again a little differently on the next sheet (the
//! drawing "boils"), because each frame of the film is a new drawing. Dark masses (hair, a shadow) are
//! filled the way a cartoonist fills them in pencil: close strokes laid side by side (`fill`).

use toy_kit::paint::{pm, Painter};

/// Graphite: never black under the lamps, a cool dark grey.
const LEAD: [f32; 3] = [0.09, 0.09, 0.1];
/// The sheet itself.
pub const PAPER: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// A small, fast, seeded random source (so a sheet is the same drawing however often it's drawn).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// The world (metres: x right from the façade's middle, y up from the courtyard) on the sheet (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// pixels a metre, and where the façade's foot is
    pub s: f64,
    pub origin: [f64; 2],
    /// pixels a point (a line's weight follows the screen's density)
    pub ppp: f64,
    pub size: [f64; 2],
    /// how much the view foreshortens across (1: square on; less: seen a little from the side)
    pub k: f64,
}

impl Sheet {
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s * self.k,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / (self.s * self.k),
            (self.origin[1] - px[1]) / self.s,
        ]
    }
}

/// The hand that draws one sheet.
pub struct Pencil<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub sheet: Sheet,
    /// how unsteady the hand is (pixels of wander)
    pub wobble: f64,
    /// how hard it presses (1 full; lighter for what is only the setting)
    pub touch: f64,
    /// how far apart it lays its hatching (1 as asked; more, the more open)
    pub open: f64,
}

impl<'a> Pencil<'a> {
    pub fn new(painter: &'a mut Painter, sheet: Sheet, seed: u64) -> Pencil<'a> {
        Pencil {
            painter,
            rng: Rng::new(seed),
            sheet,
            wobble: 0.55,
            touch: 1.0,
            open: 1.0,
        }
    }

    /// The width of a line of `weight` (1 a firm outline) in pixels.
    fn width(&self, weight: f64) -> f64 {
        (0.8 * self.sheet.ppp * weight).max(0.7)
    }

    /// One stroke in pixels, from `a` to `b`, of `weight` and darkness `dark` (0..1): broken into short
    /// pieces that drift off the true line and press unevenly.
    pub fn stroke_px(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let dark = dark * self.touch;
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 0.3 || !len.is_finite() {
            return;
        }
        let n = [-d[1] / len, d[0] / len];
        let w = self.wobble * self.sheet.ppp * 0.6;
        let pieces = (len / (26.0 * self.sheet.ppp)).ceil().clamp(1.0, 40.0) as usize;
        // a drift that bends the whole stroke a little, and a tremor along it
        let bow = self.rng.signed() * w * (len / (60.0 * self.sheet.ppp)).min(2.5);
        let r = self.width(weight) * 0.5;
        let mut last = a;
        let mut press = 0.75 + 0.25 * self.rng.unit();
        for k in 1..=pieces {
            let u = k as f64 / pieces as f64;
            let off = if k == pieces {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.35
            };
            let p = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
            press = (press + self.rng.signed() * 0.12).clamp(0.55, 1.0);
            let alpha = (dark * press).clamp(0.0, 1.0) as f32;
            self.painter.line(
                [last[0] as f32, last[1] as f32],
                [p[0] as f32, p[1] as f32],
                r as f32,
                (0.55 * self.sheet.ppp.sqrt()) as f32,
                pm([LEAD[0], LEAD[1], LEAD[2], alpha]),
            );
            last = p;
        }
    }

    /// A line in the world, with a draughtsman's slight run past each end.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let (pa, pb) = (self.sheet.px(a), self.sheet.px(b));
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let over = self.sheet.ppp * (0.6 + 1.6 * self.rng.unit()) * weight.min(1.2);
        let e = [d[0] / len * over, d[1] / len * over];
        let a2 = [
            pa[0] - e[0] * self.rng.unit(),
            pa[1] - e[1] * self.rng.unit(),
        ];
        let b2 = [pb[0] + e[0], pb[1] + e[1]];
        self.stroke_px(a2, b2, weight, dark);
    }

    /// A polyline through world points.
    pub fn path(&mut self, pts: &[[f64; 2]], weight: f64, dark: f64) {
        for w in pts.windows(2) {
            self.stroke_px(self.sheet.px(w[0]), self.sheet.px(w[1]), weight, dark);
        }
    }

    /// Hatching over the world region `inside`, within the box `lo`..`hi`: parallel strokes at `angle`
    /// (radians from the horizontal on the sheet) `gap` pixels apart, each run of the line that lies inside
    /// one stroke, a little short or long at its ends as a hand's are. `dark` may vary over the region.
    #[allow(clippy::too_many_arguments)] // a hatch is all of these at once, as a draughtsman sets them
    pub fn hatch(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        angle: f64,
        gap: f64,
        weight: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
        dark: &dyn Fn([f64; 2]) -> f64,
    ) {
        let (a, b) = (self.sheet.px([lo[0], hi[1]]), self.sheet.px([hi[0], lo[1]]));
        let (x0, y0, x1, y1) = (
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[0].max(b[0]),
            a[1].max(b[1]),
        );
        let gap = gap * self.sheet.ppp * self.open;
        let dir = [angle.cos(), -angle.sin()];
        let nrm = [-dir[1], dir[0]];
        let c = [(x0 + x1) * 0.5, (y0 + y1) * 0.5];
        let half = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt() * 0.5;
        let step = (2.5 * self.sheet.ppp).max(2.0);
        let lines = ((2.0 * half) / gap).ceil() as i64;
        let start = self.rng.unit() * gap;
        for i in 0..lines {
            let o = -half + start + i as f64 * gap + self.rng.signed() * gap * 0.12;
            let base = [c[0] + nrm[0] * o, c[1] + nrm[1] * o];
            let mut run: Option<[f64; 2]> = None;
            let mut t = -half;
            while t <= half + step {
                let p = [base[0] + dir[0] * t, base[1] + dir[1] * t];
                let inside_box = p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1;
                let w = self.sheet.world(p);
                let isin = inside_box && t <= half && inside(w);
                match (run, isin) {
                    (None, true) => run = Some(p),
                    (Some(s), false) => {
                        let mid = self.sheet.world([(s[0] + p[0]) * 0.5, (s[1] + p[1]) * 0.5]);
                        let dk = dark(mid);
                        if dk > 0.01 {
                            let j = self.rng.signed() * step;
                            self.stroke_px([s[0] + dir[0] * j, s[1] + dir[1] * j], p, weight, dk);
                        }
                        run = None;
                    }
                    _ => {}
                }
                t += step;
            }
        }
    }

    /// A ring of short strokes (a circle drawn freehand), centre and radius in the world.
    pub fn circle(&mut self, c: [f64; 2], r: f64, weight: f64, dark: f64) {
        let n = ((r * self.sheet.s) / (2.0 * self.sheet.ppp)).clamp(14.0, 48.0) as usize;
        let start = self.rng.unit() * std::f64::consts::TAU;
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let a = start + k as f64 / n as f64 * std::f64::consts::TAU * 1.05;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            })
            .collect();
        self.path(&pts, weight, dark);
    }

    /// A scribble of short curling strokes filling a blob (pine needles, a crowd of leaves).
    pub fn scribble(&mut self, c: [f64; 2], rx: f64, ry: f64, n: usize, dark: f64) {
        for _ in 0..n {
            let a = self.rng.unit() * std::f64::consts::TAU;
            let r = self.rng.unit().sqrt();
            let p = [c[0] + rx * r * a.cos(), c[1] + ry * r * a.sin()];
            let len = (0.18 + 0.2 * self.rng.unit()) * rx.min(ry).max(0.3);
            let t = -0.5 + self.rng.signed() * 0.7;
            let q = [p[0] + len * t.cos(), p[1] + len * t.sin()];
            // darker at the clump's underside, as the lamp leaves it
            let shade = (0.55 - 0.45 * (p[1] - c[1]) / ry).clamp(0.25, 1.0);
            self.line(p, q, 1.1, dark * shade);
        }
    }

    /// An ellipse drawn freehand, centre and radii in the world.
    pub fn ellipse(&mut self, c: [f64; 2], rx: f64, ry: f64, weight: f64, dark: f64) {
        let n = ((rx.max(ry) * self.sheet.s) / (2.0 * self.sheet.ppp)).clamp(12.0, 40.0) as usize;
        let start = self.rng.unit() * std::f64::consts::TAU;
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let a = start + k as f64 / n as f64 * std::f64::consts::TAU * 1.04;
                [c[0] + rx * a.cos(), c[1] + ry * a.sin()]
            })
            .collect();
        self.path(&pts, weight, dark);
    }

    /// A curve from `a` through the pull of `m` to `b` (a quadratic), drawn as one stroke.
    pub fn curve(&mut self, a: [f64; 2], m: [f64; 2], b: [f64; 2], weight: f64, dark: f64) {
        let pts: Vec<[f64; 2]> = (0..=8)
            .map(|k| {
                let u = k as f64 / 8.0;
                let v = 1.0 - u;
                [
                    v * v * a[0] + 2.0 * u * v * m[0] + u * u * b[0],
                    v * v * a[1] + 2.0 * u * v * m[1] + u * u * b[1],
                ]
            })
            .collect();
        self.path(&pts, weight, dark);
    }

    /// A dark mass filled in close strokes, within the box `lo`..`hi`, where `inside` holds.
    pub fn fill(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        dark: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
    ) {
        let a = 0.9 + self.rng.signed() * 0.15;
        self.hatch(lo, hi, a, 1.7, 1.2, inside, &|_| dark);
    }

    /// Paper over what is behind: a disc of the sheet's own white (a nearer figure hides a farther one, as
    /// a hand leaves out the lines it can't see).
    pub fn paper(&mut self, c: [f64; 2], r: f64) {
        let q = self.sheet.px(c);
        let r = (r * self.sheet.s) as f32;
        self.painter.disc([q[0] as f32, q[1] as f32], r, 1.0, PAPER);
    }

    /// Paper along a band from `a` to `b`, `r` wide each side.
    pub fn paper_band(&mut self, a: [f64; 2], b: [f64; 2], r: f64) {
        let (qa, qb) = (self.sheet.px(a), self.sheet.px(b));
        let r = (r * self.sheet.s) as f32;
        self.painter.line(
            [qa[0] as f32, qa[1] as f32],
            [qb[0] as f32, qb[1] as f32],
            r,
            1.0,
            PAPER,
        );
    }

    /// Draws larger about the world point `b` by `k` from now (a cartoonist's hero a size up); gives
    /// back the sheet as it was, for `unzoom`.
    pub fn zoom(&mut self, b: [f64; 2], k: f64) -> Sheet {
        let old = self.sheet;
        self.sheet.origin = [
            old.origin[0] + b[0] * old.s * old.k * (1.0 - k),
            old.origin[1] - b[1] * old.s * (1.0 - k),
        ];
        self.sheet.s = old.s * k;
        old
    }

    pub fn unzoom(&mut self, old: Sheet) {
        self.sheet = old;
    }
}
