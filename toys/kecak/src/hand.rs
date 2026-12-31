//! The hand that makes one drawing, as Dwi Koendoro and I Santosa made theirs in 1974 (`SOURCES.md`): a
//! sheet of kertas buram (cheap grey newsprint) laid on a light box, the last drawing under it to trace
//! from, everything that moves drawn again in pen and ink; and here and there a piece of plastic
//! tablecloth instead of a cel, laid over the paper by hand. What the hand keeps of that:
//!
//! - every line is drawn anew on every sheet, so it never sits exactly where it sat (the line boils);
//! - the ink is the only dark: wherever the pen didn't go, the lamp under the box shines through the paper;
//! - a tone is ink let down with water, brushed on, laid before the line it shades;
//! - the plastic is coloured, cut with scissors and laid on by hand, a little off where it lay last.
//!
//! Every place is in points (the screen's, as the fingers are); the hand turns them into pixels. What it
//! paints is a filter on the lamp's light (`lightbox.wgsl`): ink stops it, tone dims it, plastic colours it.

use toy_kit::paint::Painter;

/// India ink, and a soft pencil's grey (the drawing under the ink).
pub const INK: [f32; 3] = [0.05, 0.045, 0.045];
pub const PENCIL: [f32; 3] = [0.42, 0.41, 0.4];
/// The plastic of each seat's piece of tablecloth, as the lamp's light comes through it.
pub const SEAT: [[f32; 3]; 6] = [
    [1.0, 0.32, 0.36],
    [0.38, 0.9, 0.34],
    [0.42, 0.62, 1.0],
    [1.0, 0.86, 0.2],
    [0.86, 0.42, 1.0],
    [0.25, 0.92, 0.88],
];
/// The fire's plastic: orange, and a yellow for its heart.
pub const FLAME: [f32; 3] = [1.0, 0.48, 0.1];
pub const HEART: [f32; 3] = [1.0, 0.9, 0.45];

/// A small seeded random source: a drawing is the same however often it's drawn.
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

/// A figure's place: where its feet are, its "up" (toward the fire, a unit vector) and its height (points).
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub at: [f64; 2],
    pub up: [f64; 2],
    pub size: f64,
}

impl Figure {
    /// A point of the figure's own frame: `u` across (its right as you see its back), `v` toward the
    /// fire, both in its height.
    pub fn p(&self, u: f64, v: f64) -> [f64; 2] {
        let right = [-self.up[1], self.up[0]];
        [
            self.at[0] + (right[0] * u + self.up[0] * v) * self.size,
            self.at[1] + (right[1] * u + self.up[1] * v) * self.size,
        ]
    }
    /// A length in its height, in points.
    pub fn l(&self, x: f64) -> f64 {
        x * self.size
    }
}

pub struct Hand<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    /// pixels a point
    pub ppp: f64,
    /// how far the hand strays from where the line was last time (points)
    pub stray: f64,
    /// where the piece of plastic being worked on lies now, off where it lay (points)
    off: [f64; 2],
}

impl<'a> Hand<'a> {
    pub fn new(painter: &'a mut Painter, ppp: f64, seed: u64) -> Hand<'a> {
        Hand {
            painter,
            rng: Rng::new(seed),
            ppp,
            stray: 0.6,
            off: [0.0, 0.0],
        }
    }

    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [(p[0] * self.ppp) as f32, (p[1] * self.ppp) as f32]
    }

    fn w(&self, w: f64) -> f32 {
        (w * self.ppp) as f32
    }

    /// A hand's point: where it meant to put the pen, a little off.
    fn stray(&mut self, p: [f64; 2]) -> [f64; 2] {
        let s = self.stray;
        [p[0] + s * self.rng.signed(), p[1] + s * self.rng.signed()]
    }

    /// A pen stroke of half-width `w` points, its pressure a little uneven.
    pub fn ink(&mut self, a: [f64; 2], b: [f64; 2], w: f64, dark: f32) {
        let (a, b) = (self.stray(a), self.stray(b));
        let press = 0.85 + 0.15 * self.rng.unit() as f32;
        let (pa, pb, pw) = (self.px(a), self.px(b), self.w(w * press as f64));
        self.painter.line(
            pa,
            pb,
            pw,
            0.6,
            [INK[0], INK[1], INK[2], dark.clamp(0.0, 1.0)],
        );
    }

    /// An inked dot, filled.
    pub fn dot(&mut self, c: [f64; 2], r: f64, dark: f32) {
        self.ink(c, c, r, dark);
    }

    /// A pencil line: the drawing not yet inked.
    pub fn pencil(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        let (a, b) = (self.stray(a), self.stray(b));
        let (pa, pb, pw) = (self.px(a), self.px(b), self.w(w));
        self.painter
            .line(pa, pb, pw, 0.9, [PENCIL[0], PENCIL[1], PENCIL[2], 0.7]);
    }

    /// A tone: ink let down with water, `dark` its strength (0..1), brushed over `a`..`b`.
    pub fn tone(&mut self, a: [f64; 2], b: [f64; 2], w: f64, dark: f32) {
        let (pa, pb, pw) = (self.px(a), self.px(b), self.w(w));
        let soft = (w * 0.6 * self.ppp) as f32;
        self.painter.line(
            pa,
            pb,
            pw,
            soft,
            [INK[0], INK[1], INK[2], dark.clamp(0.0, 1.0)],
        );
    }

    /// A wide wet tone over a disc, its edge `soft` points.
    pub fn flood(&mut self, c: [f64; 2], r: f64, soft: f64, dark: f32) {
        let (pc, pr, ps) = (self.px(c), self.w(r), self.w(soft));
        self.painter
            .disc(pc, pr, ps, [INK[0], INK[1], INK[2], dark.clamp(0.0, 1.0)]);
    }

    /// A soft disc of warm light over what is under it (a lamp's glow on the floor), its edge `soft` points.
    pub fn glow(&mut self, c: [f64; 2], r: f64, soft: f64, colour: [f32; 3], alpha: f32) {
        let (pc, pr, ps) = (self.px(c), self.w(r), self.w(soft));
        self.painter.disc(
            pc,
            pr,
            ps,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// A fill in paper's own colour over what is under it, so lines under it are hidden: the inside of a
    /// figure drawn over another (on light paper, the paper is what shows).
    pub fn paper(&mut self, a: [f64; 2], b: [f64; 2], w: f64, colour: [f32; 3], alpha: f32) {
        let (pa, pb, pw) = (self.px(a), self.px(b), self.w(w));
        self.painter.line(
            pa,
            pb,
            pw,
            0.7,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// The piece of plastic about to be worked on is laid down again: a fresh small offset.
    pub fn lay(&mut self, reach: f64) {
        self.off = [reach * self.rng.signed(), reach * self.rng.signed()];
    }

    /// Coloured plastic over `a`..`b`, half-width `w`, where the piece lies now.
    pub fn plastic(&mut self, a: [f64; 2], b: [f64; 2], w: f64, colour: [f32; 3], alpha: f32) {
        let o = self.off;
        let (a, b) = ([a[0] + o[0], a[1] + o[1]], [b[0] + o[0], b[1] + o[1]]);
        let (pa, pb, pw) = (self.px(a), self.px(b), self.w(w));
        self.painter.line(
            pa,
            pb,
            pw,
            0.8,
            [colour[0], colour[1], colour[2], alpha.clamp(0.0, 1.0)],
        );
    }

    /// A line on the plastic where it lies now (its cut edge, or ink drawn on it).
    pub fn on_plastic(&mut self, a: [f64; 2], b: [f64; 2], w: f64, dark: f32) {
        let o = self.off;
        self.ink(
            [a[0] + o[0], a[1] + o[1]],
            [b[0] + o[0], b[1] + o[1]],
            w,
            dark,
        );
    }

    /// A ring in ink, drawn round in short strokes, each joined to the next (the hand strays once a point).
    pub fn ring(&mut self, c: [f64; 2], r: [f64; 2], w: f64, dark: f32, dashes: usize) {
        let n = 48usize;
        let stray = self.stray;
        let mut pts = [[0.0f64; 2]; 49];
        for (k, p) in pts.iter_mut().enumerate().take(n) {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            let e = 1.0 + 0.004 * self.rng.signed();
            *p = [
                c[0] + a.cos() * r[0] * e + 0.3 * stray * self.rng.signed(),
                c[1] + a.sin() * r[1] * e + 0.3 * stray * self.rng.signed(),
            ];
        }
        pts[n] = pts[0];
        self.stray = 0.0;
        for k in 0..n {
            if dashes > 0 && (k * dashes / n) % 2 == 1 {
                continue;
            }
            self.ink(pts[k], pts[k + 1], w, dark);
        }
        self.stray = stray;
    }
}
