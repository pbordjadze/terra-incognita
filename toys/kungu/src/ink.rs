//! A dip pen and black ink on a sheet of rice paper: every mark a stroke laid with the kit's painter into the
//! sheet's texture, its blackness the texture's alpha (the camera's shader puts the paper under it). Ink is
//! not graphite: it lies black wherever the nib touched, and a line's weight is the nib's spread, thin at
//! the start and end of a stroke and fuller in its middle, where the hand presses. Nothing is traced by a
//! machine: a line wanders a little off true and is drawn again a little differently on the next sheet (the
//! drawing "boils"), because each sheet of the film is a new drawing, its background traced anew.

use toy_kit::paint::{pm, Painter};

/// Black ink, a touch warm where it pools.
const INK: [f32; 3] = [0.035, 0.03, 0.028];

/// A small, fast, seeded random source (so a sheet is the same drawing however often it's drawn).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // a few turns first: xorshift's first draws from a small seed lean one way
        for _ in 0..8 {
            r.unit();
        }
        r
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

/// The lake seen from the shore: metres (x right, y up from the water, z away from the eye) to pixels.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// pixels a metre at a metre's distance
    pub f: f64,
    /// the horizon's height on the sheet and the sheet's middle (px)
    pub horizon: f64,
    pub mid: f64,
    /// the eye above the water (m)
    pub eye: f64,
    /// pixels a point
    pub ppp: f64,
    pub size: [f64; 2],
}

impl Sheet {
    pub fn new(size: [f64; 2], ppp: f64) -> Sheet {
        let (w, h) = (size[0], size[1]);
        // the lake fills the sheet's width; a tall screen gets more sky, a wide one keeps the shore
        let f = w.min(h * 0.62) * 1.25;
        Sheet {
            f,
            horizon: h * 0.56,
            mid: w * 0.5,
            eye: 1.7,
            ppp,
            size,
        }
    }
    /// A point of the lake on the sheet.
    pub fn px(&self, p: [f64; 3]) -> [f64; 2] {
        let z = p[2].max(0.5);
        [
            self.mid + p[0] * self.f / z,
            self.horizon - (p[1] - self.eye) * self.f / z,
        ]
    }
    /// Pixels a metre at distance `z`.
    pub fn scale(&self, z: f64) -> f64 {
        self.f / z.max(0.5)
    }
    /// The distance at which the water meets the sheet at height `y` (px), below the horizon.
    pub fn water_z(&self, y: f64) -> f64 {
        self.eye * self.f / (y - self.horizon).max(1.0)
    }
    /// A point on the sheet at distance `z`: back to metres (x, y).
    pub fn at_z(&self, px: [f64; 2], z: f64) -> [f64; 2] {
        let s = self.scale(z);
        [
            (px[0] - self.mid) / s,
            self.eye + (self.horizon - px[1]) / s,
        ]
    }
}

/// The hand that inks one sheet.
pub struct Pen<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub sheet: Sheet,
    /// how unsteady the hand is (pixels of wander, a point's worth at 1)
    pub wobble: f64,
    /// how much ink the nib carries (1 full black; less where the assistant traced quickly)
    pub ink: f64,
}

impl<'a> Pen<'a> {
    pub fn new(painter: &'a mut Painter, sheet: Sheet, seed: u64) -> Pen<'a> {
        Pen {
            painter,
            rng: Rng::new(seed),
            sheet,
            wobble: 0.5,
            ink: 1.0,
        }
    }

    /// One stroke in pixels from `a` to `b`: `weight` 1 is a firm outline (about two thirds of a point at
    /// its fullest). The nib opens as the hand presses into the stroke and lifts off at its end.
    pub fn stroke_px(&mut self, a: [f64; 2], b: [f64; 2], weight: f64) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 0.3 || !len.is_finite() {
            return;
        }
        let ppp = self.sheet.ppp;
        let n = [-d[1] / len, d[0] / len];
        let w = self.wobble * ppp * 0.5;
        let pieces = (len / (22.0 * ppp)).ceil().clamp(1.0, 32.0) as usize;
        let bow = self.rng.signed() * w * (len / (50.0 * ppp)).min(2.5);
        let full = (0.34 * ppp * weight).max(0.45);
        let alpha = self.ink.clamp(0.0, 1.0) as f32;
        let mut last = a;
        for k in 1..=pieces {
            let u = k as f64 / pieces as f64;
            let off = if k == pieces {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.3
            };
            let p = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
            // swell and taper: thinnest where the nib lands and lifts
            let mid = u - 0.5 / pieces as f64;
            let swell = 0.55 + 0.45 * (std::f64::consts::PI * mid).sin();
            self.painter.line(
                [last[0] as f32, last[1] as f32],
                [p[0] as f32, p[1] as f32],
                (full * swell) as f32,
                (0.35 * ppp.sqrt()) as f32,
                pm([INK[0], INK[1], INK[2], alpha]),
            );
            last = p;
        }
    }

    /// A line between two points of the lake.
    pub fn line(&mut self, a: [f64; 3], b: [f64; 3], weight: f64) {
        let (pa, pb) = (self.sheet.px(a), self.sheet.px(b));
        self.stroke_px(pa, pb, weight);
    }

    /// A polyline through sheet points (px).
    pub fn path_px(&mut self, pts: &[[f64; 2]], weight: f64) {
        for w in pts.windows(2) {
            self.stroke_px(w[0], w[1], weight);
        }
    }

    /// A dot of ink (a fly, a speck), radius in pixels.
    pub fn dot(&mut self, c: [f64; 2], r: f64) {
        let a = self.ink.clamp(0.0, 1.0) as f32;
        self.painter.disc(
            [c[0] as f32, c[1] as f32],
            r.max(0.4) as f32,
            (0.3 * self.sheet.ppp.sqrt()) as f32,
            pm([INK[0], INK[1], INK[2], a]),
        );
    }

    /// A flat spot of ink filled solid (a boat's shadow side, a cake), radius in pixels.
    pub fn blot(&mut self, c: [f64; 2], r: f64) {
        self.painter.disc(
            [c[0] as f32, c[1] as f32],
            r.max(0.4) as f32,
            (0.6 * self.sheet.ppp.sqrt()) as f32,
            pm([INK[0], INK[1], INK[2], 1.0]),
        );
    }

    /// Hatching inside a box (px) where `inside` holds: parallel strokes at `angle` (radians, sheet's
    /// x axis, y down), `gap` points apart, each run inside one stroke.
    pub fn hatch(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        angle: f64,
        gap: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
    ) {
        let gap = (gap * self.sheet.ppp).max(1.5);
        let dir = [angle.cos(), angle.sin()];
        let nrm = [-dir[1], dir[0]];
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
        let half = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2)).sqrt() * 0.5;
        let step = (2.0 * self.sheet.ppp).max(2.0);
        let lines = ((2.0 * half) / gap).ceil().min(400.0) as i64;
        let start = self.rng.unit() * gap;
        for i in 0..lines {
            let o = -half + start + i as f64 * gap + self.rng.signed() * gap * 0.1;
            let base = [c[0] + nrm[0] * o, c[1] + nrm[1] * o];
            let mut run: Option<[f64; 2]> = None;
            let mut t = -half;
            while t <= half + step {
                let p = [base[0] + dir[0] * t, base[1] + dir[1] * t];
                let inb = p[0] >= lo[0] && p[0] <= hi[0] && p[1] >= lo[1] && p[1] <= hi[1];
                let isin = inb && t <= half && inside(p);
                match (run, isin) {
                    (None, true) => run = Some(p),
                    (Some(s), false) => {
                        self.stroke_px(s, p, 0.7);
                        run = None;
                    }
                    _ => {}
                }
                t += step;
            }
        }
    }

    /// A freehand ellipse (px centre and radii), as short strokes.
    pub fn ellipse(&mut self, c: [f64; 2], rx: f64, ry: f64, weight: f64) {
        let n = ((rx.max(ry)) / (2.5 * self.sheet.ppp)).clamp(10.0, 40.0) as usize;
        let start = self.rng.unit() * std::f64::consts::TAU;
        let mut last = [c[0] + rx * start.cos(), c[1] + ry * start.sin()];
        for k in 1..=n {
            let a = start + k as f64 / n as f64 * std::f64::consts::TAU * 1.04;
            let p = [c[0] + rx * a.cos(), c[1] + ry * a.sin()];
            self.stroke_px(last, p, weight);
            last = p;
        }
    }
}
