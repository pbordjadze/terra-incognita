//! A wax crayon on a sheet of paper: every mark the toy makes is crayon strokes, laid with the painter onto
//! one of the two sheets (`Sheet::Water`, the background; `Sheet::Women`, the figures), wobbling a little
//! differently on each new drawing as a hand redrawing it would. The paper's tooth, which a crayon catches
//! only on its tops, and the ink washed over the wax, are the camera's (camera.wgsl): here the marks are only
//! where the crayon went and how hard.

use toy_kit::paint::Painter;

/// A small seeded random stream (each drawing its own seed).
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// Which sheet: the water (shot first) or the women (shot over it, the second exposure).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    Water,
    Women,
}

pub struct Crayon<'a> {
    pub painter: &'a mut Painter,
    /// sheet pixels a point, and where the women's sheet starts (px down the layer)
    pub k: f64,
    pub women_y: f64,
    pub rng: Rng,
    pub sheet: Sheet,
    /// how much the hand wobbles (points); 0 for a still drawing
    pub wobble: f64,
}

pub type Rgb = [f32; 3];

impl Crayon<'_> {
    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        let y = if self.sheet == Sheet::Women {
            self.women_y
        } else {
            0.0
        };
        [(p[0] * self.k) as f32, (p[1] * self.k + y) as f32]
    }

    fn jit(&mut self, p: [f64; 2]) -> [f64; 2] {
        let w = self.wobble;
        [p[0] + self.rng.signed() * w, p[1] + self.rng.signed() * w]
    }

    /// One line of crayon, `w` points wide, `press` how hard (0 to 1).
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: Rgb, press: f64) {
        let (a, b) = (self.jit(a), self.jit(b));
        let r = (w * 0.5 * self.k).max(0.6) as f32;
        let pa = self.px(a);
        let pb = self.px(b);
        self.painter.line(
            pa,
            pb,
            r,
            (0.6 * self.k) as f32,
            [c[0], c[1], c[2], press.clamp(0.0, 1.0) as f32],
        );
    }

    /// A stroke along points, each segment wobbling on its own.
    pub fn path(&mut self, pts: &[[f64; 2]], w: f64, c: Rgb, press: f64) {
        for p in pts.windows(2) {
            self.line(p[0], p[1], w, c, press);
        }
    }

    /// A ring of crayon, broken where the crayon skipped (`gaps` 0 to 1 of it), in `n` strokes.
    pub fn ring(&mut self, c0: [f64; 2], r: f64, w: f64, col: Rgb, press: f64, gaps: f64) {
        if !(r.is_finite() && r > 0.2) {
            return;
        }
        let n = ((r * 0.5) as usize).clamp(8, 48);
        let start = self.rng.unit() * std::f64::consts::TAU;
        for i in 0..n {
            if self.rng.unit() < gaps {
                continue;
            }
            let a0 = start + i as f64 / n as f64 * std::f64::consts::TAU;
            let a1 = a0 + std::f64::consts::TAU / n as f64 * 1.08;
            let rr = r * (1.0 + 0.03 * self.rng.signed());
            let p0 = [c0[0] + rr * a0.cos(), c0[1] + rr * a0.sin()];
            let p1 = [c0[0] + rr * a1.cos(), c0[1] + rr * a1.sin()];
            self.line(p0, p1, w, col, press);
        }
    }

    /// A blob coloured in with the crayon's side: short parallel strokes over a disc of radius `r`.
    pub fn fill(&mut self, c0: [f64; 2], r: f64, col: Rgb, press: f64, slant: f64) {
        if !(r.is_finite() && r > 0.3) {
            return;
        }
        let step = (r * 0.28).clamp(0.9, 3.2);
        let (s, co) = slant.sin_cos();
        let mut y = -r;
        while y <= r {
            let half = (r * r - y * y).max(0.0).sqrt();
            let a = [c0[0] - half * co - y * s, c0[1] - half * s + y * co];
            let b = [c0[0] + half * co - y * s, c0[1] + half * s + y * co];
            self.line(a, b, step * 1.4, col, press);
            y += step;
        }
    }

    /// The paper of the women's sheet under a figure (the sheet is black oil paint elsewhere).
    pub fn paper(&mut self, c0: [f64; 2], r: f64, tint: Rgb) {
        let c0 = self.jit(c0);
        let p = self.px(c0);
        self.painter.disc(
            p,
            (r * self.k) as f32,
            (2.2 * self.k) as f32,
            [tint[0], tint[1], tint[2], 1.0],
        );
    }

    /// A stroke of paper (the women's sheet): an arm, the shoulders.
    pub fn paper_line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, tint: Rgb) {
        let (a, b) = (self.jit(a), self.jit(b));
        let (pa, pb) = (self.px(a), self.px(b));
        self.painter.line(
            pa,
            pb,
            (r * self.k) as f32,
            (2.2 * self.k) as f32,
            [tint[0], tint[1], tint[2], 1.0],
        );
    }
}
