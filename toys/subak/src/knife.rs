//! The pangrupak, the prasi maker's knife, on a lontar leaf. Every mark is a cut: a narrow groove of one
//! width (the drawing knife is about half a centimetre wide and cuts a constant line), pressed a little
//! deeper in the middle of a stroke than where it enters and leaves. The leaf is then rubbed with burnt
//! candlenut ground in coconut oil and wiped with a cloth: the black stays in the grooves, and a little
//! lies in the leaf's grain beside them (the leaf shader, `leaf.wgsl`, does the rubbing and the wiping).
//!
//! What the knife writes into the sheet's texture, all added light (so cuts that cross only cut deeper):
//! red the groove, green the soot caught beside it. The leaves themselves go in first, as paper (blue),
//! with their three cord holes punched through.

use toy_kit::paint::Painter;

/// A small, fast, seeded random source (so a drawing is the same however often it is drawn).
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

pub type P = [f64; 2];

/// The hand that cuts one drawing.
pub struct Knife<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    /// pixels a point
    pub ppp: f64,
    /// how unsteady the hand is (pixels of wander); a knife wanders less than a pencil
    pub wobble: f64,
}

impl<'a> Knife<'a> {
    pub fn new(painter: &'a mut Painter, ppp: f64, seed: u64) -> Knife<'a> {
        Knife {
            painter,
            rng: Rng::new(seed),
            ppp,
            wobble: 0.35,
        }
    }

    /// The groove's half width for `weight` (1 an outline), in pixels.
    fn half(&self, weight: f64) -> f64 {
        (0.27 * self.ppp * weight).max(0.4)
    }

    /// One cut from `a` to `b`: a few pieces, each a little off true, deepest in the middle.
    pub fn cut(&mut self, a: P, b: P, weight: f64) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 0.2 || !len.is_finite() {
            return;
        }
        let n = [-d[1] / len, d[0] / len];
        let w = self.wobble * self.ppp;
        let pieces = (len / (18.0 * self.ppp)).ceil().clamp(1.0, 24.0) as usize;
        let bow = self.rng.signed() * w * (len / (50.0 * self.ppp)).min(2.0);
        let r = self.half(weight);
        let mut last = a;
        for k in 1..=pieces {
            let u = k as f64 / pieces as f64;
            let off = if k == pieces {
                0.0
            } else {
                bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.25
            };
            let p = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
            // the knife enters and leaves shallow
            let mid = u - 0.5 / pieces as f64;
            let depth = (0.55 + 0.45 * (std::f64::consts::PI * mid).sin()).min(1.0);
            self.groove(last, p, r * (0.7 + 0.3 * depth), depth);
            last = p;
        }
    }

    fn groove(&mut self, a: P, b: P, r: f64, depth: f64) {
        let (a, b) = ([a[0] as f32, a[1] as f32], [b[0] as f32, b[1] as f32]);
        self.painter
            .glow(a, b, r as f32, 0.6, [1.0, 0.0, 0.0, depth as f32]);
        // the soot the cloth leaves beside a cut
        self.painter.glow(
            a,
            b,
            (r * 2.2) as f32,
            (r * 1.8) as f32,
            [0.0, 1.0, 0.0, 0.12 * depth as f32],
        );
    }

    /// A line through `pts`, cut piece by piece.
    pub fn path(&mut self, pts: &[P], weight: f64) {
        for w in pts.windows(2) {
            self.cut(w[0], w[1], weight);
        }
    }

    /// A curve `f(u)` for u in 0..1, in `steps` cuts.
    pub fn curve(&mut self, steps: usize, weight: f64, f: impl Fn(f64) -> P) {
        let mut last = f(0.0);
        for k in 1..=steps.max(1) {
            let p = f(k as f64 / steps.max(1) as f64);
            self.cut(last, p, weight);
            last = p;
        }
    }

    /// A ring of radius `r` cut in `steps` pieces.
    pub fn ring(&mut self, c: P, r: f64, weight: f64) {
        let steps = ((r / (3.0 * self.ppp)).ceil() as usize).clamp(14, 36);
        self.curve(steps, weight, |u| {
            let a = u * std::f64::consts::TAU;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        });
    }

    /// A stab of the knife's point: a short deep nick (grain, an insect, a raindrop).
    pub fn nick(&mut self, at: P, len: f64, angle: f64) {
        let d = [angle.cos() * len * 0.5, angle.sin() * len * 0.5];
        let r = self.half(0.9);
        self.groove(
            [at[0] - d[0], at[1] - d[1]],
            [at[0] + d[0], at[1] + d[1]],
            r,
            1.0,
        );
    }

    /// A leaf of lontar: a long strip with squared, rounded ends, from `a` to `b` along its middle, `h` high,
    /// turned by the line between them; its cord holes at `holes` (0..1 along it).
    pub fn leaf(&mut self, a: P, b: P, h: f64, holes: &[f64]) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
        let t = [d[0] / len, d[1] / len];
        let n = [-t[1], t[0]];
        // a rounded rectangle: bands across its length, and an upright stroke at each end for the
        // rounded corners
        let bands = 26;
        let rb = h / (2.0 * bands as f64);
        let rc = h * 0.05;
        let paper = [0.0, 0.0, 1.0, 1.0];
        let pt = |c: P, along: f64, across: f64| {
            [
                (c[0] + t[0] * along + n[0] * across) as f32,
                (c[1] + t[1] * along + n[1] * across) as f32,
            ]
        };
        for k in 0..bands {
            let off = -h * 0.5 + rb * (2 * k + 1) as f64;
            self.painter.line(
                pt(a, rc, off),
                pt(b, -rc, off),
                (rb * 1.7) as f32,
                0.9,
                paper,
            );
        }
        for (c, s) in [(a, 1.0), (b, -1.0)] {
            self.painter.line(
                pt(c, s * rc, -h * 0.5 + rc),
                pt(c, s * rc, h * 0.5 - rc),
                rc as f32,
                0.9,
                paper,
            );
        }
        for &u in holes {
            let c = [a[0] + d[0] * u, a[1] + d[1] * u];
            self.painter.disc(
                [c[0] as f32, c[1] as f32],
                (h * 0.045) as f32,
                0.8,
                [0.0, 0.0, 0.0, 1.0],
            );
        }
    }
}
