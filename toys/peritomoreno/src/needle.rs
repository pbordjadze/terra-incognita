//! A strip of fogged film and what Luis Bras did to it, frame by frame, in his basement in Rosario: he took
//! film already exposed to light and developed black, scratched through its emulsion with the needle of an
//! old record player, washed parts of it clear with household bleach, and coloured over the clear film with
//! transparent inks. Nothing on black film shows until the emulsion is taken off, so an ink only colours
//! where a scratch or the bleach has opened the black first.
//!
//! Each frame is made into one texture twice the width of the frame (`Film`): its left half holds how much
//! of the emulsion is gone (red: 1 clear film, 0 the black left as it was), its right half how much ink
//! lies on the film, as what each ink takes out of the lamp's red, green and blue (added together, as layers
//! of dye do). The projector (`projector.wgsl`) shines its lamp through both. Every mark is laid anew for
//! each frame, by a hand that can't put it in quite the same place twice.

use toy_kit::paint::Painter;

/// A small seeded random source: the same frame is the same marks however often it is drawn.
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

/// The design's frame: 390 by 844 points, laid in the middle of the film's frame at `s` texels a point;
/// what lies outside it on a wider or taller screen is drawn too, the scene going on.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub s: f64,
    pub origin: [f64; 2],
    /// one half's size in texels
    pub size: [f64; 2],
    /// texels a screen point (a needle's width follows the screen)
    pub tpp: f64,
}

pub const DESIGN: [f64; 2] = [390.0, 844.0];

/// Texels of nothing between the frame's two halves, so a soft stroke near one half's edge never spills
/// into the other.
pub const PAD: f64 = 48.0;

impl Frame {
    pub fn new(half: [u32; 2], tpp: f64) -> Frame {
        let size = [half[0] as f64, half[1] as f64];
        let s = (size[0] / DESIGN[0]).min(size[1] / DESIGN[1]);
        Frame {
            s,
            origin: [
                (size[0] - DESIGN[0] * s) * 0.5,
                (size[1] - DESIGN[1] * s) * 0.5,
            ],
            size,
            tpp,
        }
    }
    pub fn tx(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] + p[1] * self.s,
        ]
    }
    pub fn design(&self, t: [f64; 2]) -> [f64; 2] {
        [
            (t[0] - self.origin[0]) / self.s,
            (t[1] - self.origin[1]) / self.s,
        ]
    }
    /// The design's x range across the whole frame.
    pub fn span_x(&self) -> [f64; 2] {
        [
            self.design([0.0, 0.0])[0],
            self.design([self.size[0], 0.0])[0],
        ]
    }
    pub fn span_y(&self) -> [f64; 2] {
        [
            self.design([0.0, 0.0])[1],
            self.design([0.0, self.size[1]])[1],
        ]
    }
}

/// An ink: what it takes out of the lamp's red, green and blue at full strength.
pub type Ink = [f32; 3];
/// The inks on the table: a blue for the ice, the glacier water's milky turquoise, the lenga's autumn
/// red-orange, a straw yellow, and a violet for the shadows and the sky.
pub const ICE: Ink = [0.85, 0.32, 0.04];
pub const MILK: Ink = [0.9, 0.12, 0.3];
pub const LENGA: Ink = [0.04, 0.62, 0.95];
pub const STRAW: Ink = [0.03, 0.18, 0.85];
pub const VIOLET: Ink = [0.5, 0.85, 0.2];

/// What a brush lays along one stroke: the hand, the stroke's ends, its half-width and its load.
type Lay<'a, 'b> = dyn FnMut(&mut Hand<'a>, [f64; 2], [f64; 2], f64, f64) + 'b;

/// The hand at work on one frame.
pub struct Hand<'a> {
    pub p: &'a mut Painter,
    pub rng: Rng,
    pub f: Frame,
    /// the whole frame's slip under the hand (design points): nothing is registered on a film scratched
    /// by hand
    pub slip: [f64; 2],
}

impl<'a> Hand<'a> {
    pub fn new(p: &'a mut Painter, f: Frame, seed: u64, steady: bool) -> Hand<'a> {
        let mut rng = Rng::new(seed);
        let k = if steady { 0.0 } else { 1.0 };
        let slip = [rng.signed() * 0.9 * k, rng.signed() * 0.9 * k];
        Hand { p, rng, f, slip }
    }

    fn at(&self, d: [f64; 2]) -> [f32; 2] {
        let t = self.f.tx([d[0] + self.slip[0], d[1] + self.slip[1]]);
        [t[0] as f32, t[1] as f32]
    }

    fn at_ink(&self, d: [f64; 2]) -> [f32; 2] {
        let t = self.at(d);
        [t[0] + (self.f.size[0] + PAD) as f32, t[1]]
    }

    /// Opens the emulsion along a capsule (design points), `clear` 0..1.
    fn open(&mut self, a: [f64; 2], b: [f64; 2], r: f64, soft: f64, clear: f64) {
        let (a, b) = (self.at(a), self.at(b));
        let r = (r * self.f.s) as f32;
        self.p.glow(
            a,
            b,
            r.max(0.35),
            (soft * self.f.s) as f32 + 0.6,
            [1.0, 0.0, 0.0, clear.clamp(0.0, 1.0) as f32],
        );
    }

    /// Lays ink along a capsule.
    fn dye(&mut self, a: [f64; 2], b: [f64; 2], r: f64, ink: Ink, amount: f64) {
        let (a, b) = (self.at_ink(a), self.at_ink(b));
        let r = (r * self.f.s) as f32;
        self.p.glow(
            a,
            b,
            r.max(0.5),
            r * 0.5 + 0.8,
            [ink[0], ink[1], ink[2], amount.clamp(0.0, 1.0) as f32],
        );
    }

    /// One scratch of the needle along the points (design), `weight` 1 a firm line: the point skids, digs
    /// in deeper here and there, wanders off true and sometimes skips.
    pub fn scratch(&mut self, pts: &[[f64; 2]], weight: f64) {
        let wob = 0.55;
        let r = 0.62 * weight;
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if !len.is_finite() || len < 0.05 {
                continue;
            }
            let n = [-d[1] / len, d[0] / len];
            let pieces = (len / 7.0).ceil().clamp(1.0, 30.0) as usize;
            let mut last = [
                a[0] + n[0] * self.rng.signed() * wob,
                a[1] + n[1] * self.rng.signed() * wob,
            ];
            for k in 1..=pieces {
                let u = k as f64 / pieces as f64;
                let off = self.rng.signed() * wob;
                let q = [a[0] + d[0] * u + n[0] * off, a[1] + d[1] * u + n[1] * off];
                // a skip: the needle jumps off the film for a moment
                if self.rng.unit() > 0.06 {
                    let dig = 0.7 + 0.3 * self.rng.unit();
                    self.open(last, q, r * dig, 0.25, 0.75 + 0.25 * dig);
                }
                last = q;
            }
        }
    }

    /// A short scratch from `a` in direction `ang` (radians) of `len`.
    pub fn tick(&mut self, a: [f64; 2], ang: f64, len: f64, weight: f64) {
        let b = [a[0] + ang.cos() * len, a[1] + ang.sin() * len];
        self.scratch(&[a, b], weight);
    }

    /// A line of ink laid with a fine brush along the points (design), `r` its half-width: inks laid
    /// over each other darken what is clear under them, so heavy ones draw a dark line.
    pub fn line_ink(&mut self, pts: &[[f64; 2]], r: f64, ink: Ink, amount: f64) {
        for w in pts.windows(2) {
            self.dye(w[0], w[1], r, ink, amount);
        }
    }

    /// A pricked dot (the needle's point pushed in).
    pub fn prick(&mut self, c: [f64; 2], r: f64) {
        self.open(c, c, r, 0.3, 0.9);
    }

    /// Washes the emulsion off with bleach over the region `inside` (design points, within lo..hi): broad
    /// wet strokes along `ang`, `clear` how far they eat it, never evenly.
    #[allow(clippy::too_many_arguments)] // a wash is all of these at once, as a hand sets them
    pub fn bleach(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        ang: f64,
        gap: f64,
        clear: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
    ) {
        self.brush(lo, hi, ang, gap, inside, &mut |h, a, b, r, k| {
            h.open(a, b, r, r * 0.8, clear * k);
        });
    }

    /// Lays a transparent ink over the region with a brush.
    #[allow(clippy::too_many_arguments)] // a brush is all of these at once, as a hand sets them
    pub fn ink(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        ang: f64,
        gap: f64,
        ink: Ink,
        amount: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
    ) {
        self.brush(lo, hi, ang, gap, inside, &mut |h, a, b, r, k| {
            h.dye(a, b, r, ink, amount * k);
        });
    }

    /// A brush's strokes: parallel runs `gap` apart along `ang`, each run of the line inside the region
    /// one stroke as wide as the gap, its load varying.
    fn brush(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        ang: f64,
        gap: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
        lay: &mut Lay<'a, '_>,
    ) {
        let gap = gap.max(1.5);
        let dir = [ang.cos(), ang.sin()];
        let nrm = [-dir[1], dir[0]];
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
        let half = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2)).sqrt() * 0.5;
        let step = (gap * 0.8).max(2.0);
        let lines = ((2.0 * half) / gap).ceil().min(400.0) as i64;
        let start = self.rng.unit() * gap;
        for i in 0..lines {
            let o = -half + start + i as f64 * gap + self.rng.signed() * gap * 0.3;
            let base = [c[0] + nrm[0] * o, c[1] + nrm[1] * o];
            let mut run: Option<[f64; 2]> = None;
            let mut t = -half;
            while t <= half + step {
                let q = [base[0] + dir[0] * t, base[1] + dir[1] * t];
                let inbox = q[0] >= lo[0] && q[0] <= hi[0] && q[1] >= lo[1] && q[1] <= hi[1];
                let isin = inbox && t <= half && inside(q);
                match (run, isin) {
                    (None, true) => run = Some(q),
                    (Some(s), false) => {
                        // a hand's stroke: never quite the same width, load or angle as the last
                        let j = self.rng.signed() * step * 0.7;
                        let a = [s[0] + dir[0] * j, s[1] + dir[1] * j];
                        let tilt = self.rng.signed() * gap * 0.8;
                        let b = [q[0] + nrm[0] * tilt, q[1] + nrm[1] * tilt];
                        let k = 0.55 + 0.45 * self.rng.unit();
                        let r = gap * (0.45 + 0.5 * self.rng.unit());
                        lay(self, a, b, r, k);
                        run = None;
                    }
                    _ => {}
                }
                t += step;
            }
        }
    }
}
