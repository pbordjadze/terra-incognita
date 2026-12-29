//! The pen on the film strip, and the brush on the paper. A line drawn straight onto 35 mm film is drawn
//! on a frame smaller than a stamp, so every one is bold, and drawn again on the next frame it never lands
//! in quite the same place: the lines jitter, thick and thin as the nib turns. A piece drawn once on paper
//! and photographed (a still) keeps the same line in every frame. `Pen` draws either way: `seed` fixed for
//! a still, new each drawing for ink on the strip.

use toy_kit::paint::{pm, Painter};

/// A small deterministic generator (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn uniform(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / 16_777_216.0
    }
    /// -1..1.
    pub fn signed(&mut self) -> f32 {
        self.uniform() * 2.0 - 1.0
    }
}

pub struct Pen<'a> {
    pub p: &'a mut Painter,
    pub rng: Rng,
    /// How far a line wanders from where it was meant (px).
    pub wobble: f32,
    /// Pixels a point.
    pub k: f32,
}

pub fn ink(c: [f32; 3], a: f32) -> [f32; 4] {
    pm([c[0], c[1], c[2], a])
}

/// The pen's black, a little brown as Indian ink on celluloid is.
pub const BLACK: [f32; 3] = [0.07, 0.05, 0.04];

impl<'a> Pen<'a> {
    pub fn new(p: &'a mut Painter, seed: u64, wobble: f32, k: f32) -> Pen<'a> {
        Pen {
            p,
            rng: Rng::new(seed),
            wobble,
            k,
        }
    }

    fn j(&mut self, q: [f32; 2]) -> [f32; 2] {
        [
            q[0] + self.rng.signed() * self.wobble,
            q[1] + self.rng.signed() * self.wobble,
        ]
    }

    /// A pen line through `pts`, `w` px wide (half-width), thick and thin along its run.
    pub fn line(&mut self, pts: &[[f32; 2]], w: f32, c: [f32; 3]) {
        if pts.len() < 2 {
            return;
        }
        let mut a = self.j(pts[0]);
        for (n, q) in pts.iter().enumerate().skip(1) {
            let b = self.j(*q);
            let t = n as f32 / pts.len() as f32;
            let swell = 0.75 + 0.5 * (t * 3.1 + self.rng.uniform()).sin().abs();
            self.p.line(a, b, w * swell, 0.8 * self.k, ink(c, 1.0));
            a = b;
        }
    }

    /// A straight pen stroke from `a` to `b`, broken into `n` pieces so it wanders.
    pub fn stroke(&mut self, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 3]) {
        let len = ((b[0] - a[0]).hypot(b[1] - a[1]) / (14.0 * self.k)).clamp(1.0, 12.0) as usize;
        let mut pts = [[0.0f32; 2]; 13];
        for (i, p) in pts.iter_mut().enumerate().take(len + 1) {
            let t = i as f32 / len as f32;
            *p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        }
        self.line(&pts[..=len], w, c);
    }

    /// A filled blot (gouache or a dye), with a soft brushed edge.
    pub fn blot(&mut self, at: [f32; 2], r: f32, c: [f32; 3], a: f32) {
        let q = self.j(at);
        self.p.disc(q, r, 0.9 * self.k, ink(c, a));
    }

    /// A filled band from `a` to `b`, `r` px thick (a hull, a limb's flesh).
    pub fn band(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 3], alpha: f32) {
        let (a, b) = (self.j(a), self.j(b));
        self.p.line(a, b, r, 0.9 * self.k, ink(c, alpha));
    }

    /// A ring in pen (a splash, an eye's rim).
    pub fn ring(&mut self, at: [f32; 2], r: f32, w: f32, c: [f32; 3], alpha: f32) {
        let q = self.j(at);
        self.p.ring(q, r, w, 0.8 * self.k, ink(c, alpha));
    }
}
