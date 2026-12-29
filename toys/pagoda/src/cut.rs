//! The stencils' knife: shapes cut from paper, laid on the film and the ink brushed through (`camera.wgsl`
//! prints them). Two stencils a frame, red and black (Katsudō Shashin's two inks), painted into one sheet:
//! the red channel holds where red ink goes through, the green where black does. The black is brushed on
//! after the red and buries it, as an overprinted colour buried the colour under it in kappazuri; a hole
//! cut clean through (`clear`) leaves the film bare. Every frame's stencil is cut anew, so its edges are
//! never twice the same (`Knife::jit`).

use toy_kit::paint::Painter;

pub const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
pub const BLACK: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
pub const CLEAR: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The knife for one frame: the sheet's pixels, how unsteady the hand (px), the frame's seed.
pub struct Knife<'a> {
    pub p: &'a mut Painter,
    pub wobble: f32,
    pub seed: u32,
    n: u32,
}

fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0xffff) as f32 / 65535.0
}

impl<'a> Knife<'a> {
    pub fn new(p: &'a mut Painter, wobble: f32, seed: u32) -> Knife<'a> {
        Knife {
            p,
            wobble,
            seed,
            n: 0,
        }
    }

    /// The hand's slip at the next cut (px, each axis).
    pub fn jit(&mut self) -> [f32; 2] {
        self.n = self.n.wrapping_add(1);
        let a = hash(
            self.seed
                .wrapping_mul(9781)
                .wrapping_add(self.n.wrapping_mul(6271)),
        );
        let b = hash(
            self.seed
                .wrapping_mul(7919)
                .wrapping_add(self.n.wrapping_mul(1013))
                ^ 0x5bd1,
        );
        [(a - 0.5) * self.wobble, (b - 0.5) * self.wobble]
    }

    fn cut(&mut self, p: [f32; 2]) -> [f32; 2] {
        let j = self.jit();
        [p[0] + j[0], p[1] + j[1]]
    }

    /// A stroke cut as a slot (px): round at its ends, as a punch leaves them.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, ink: [f32; 4]) {
        let (a, b) = (self.cut(a), self.cut(b));
        self.p.line(a, b, r.max(0.5), 0.7, ink);
    }

    pub fn disc(&mut self, c: [f32; 2], r: f32, ink: [f32; 4]) {
        let c = self.cut(c);
        self.p.disc(c, r.max(0.5), 0.7, ink);
    }

    pub fn ring(&mut self, c: [f32; 2], r: f32, w: f32, ink: [f32; 4]) {
        let c = self.cut(c);
        self.p.ring(c, r, w.max(0.5), 0.7, ink);
    }

    /// A shape cut out round its outline (px, either winding), brushed through in rows: each row of the
    /// fill one stroke, close enough that they lie as one.
    pub fn fill(&mut self, pts: &[[f32; 2]], ink: [f32; 4]) {
        if pts.len() < 3 {
            return;
        }
        let mut cut: [[f32; 2]; 48] = [[0.0; 2]; 48];
        let n = pts.len().min(48);
        for (c, &p) in cut.iter_mut().zip(pts.iter()).take(n) {
            *c = self.cut(p);
        }
        let cut = &cut[..n];
        let (lo, hi) = cut
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
        if !(hi - lo).is_finite() || hi - lo > 4000.0 {
            return;
        }
        let step = 1.6;
        let mut y = lo + step * 0.5;
        let mut xs: [f32; 48] = [0.0; 48];
        while y < hi {
            let mut k = 0;
            for i in 0..n {
                let a = cut[i];
                let b = cut[(i + 1) % n];
                if (a[1] <= y) != (b[1] <= y) {
                    let t = (y - a[1]) / (b[1] - a[1]);
                    xs[k] = a[0] + (b[0] - a[0]) * t;
                    k += 1;
                }
            }
            let row = &mut xs[..k];
            row.sort_by(|a, b| a.total_cmp(b));
            for &[a, b] in row.as_chunks::<2>().0 {
                let r = step * 0.62;
                self.p.line([a + r, y], [b - r, y], r, 0.6, ink);
            }
            y += step;
        }
    }
}

/// The segments of a stencilled numeral on its cell (0..1 across, 0..1 down): the seven bars, each cut
/// short of the next so the paper between holds the stencil together (its bridges).
const BARS: [[f32; 4]; 7] = [
    [0.0, 0.0, 1.0, 0.0], // top
    [1.0, 0.0, 1.0, 0.5], // top right
    [1.0, 0.5, 1.0, 1.0], // bottom right
    [0.0, 1.0, 1.0, 1.0], // bottom
    [0.0, 0.5, 0.0, 1.0], // bottom left
    [0.0, 0.0, 0.0, 0.5], // top left
    [0.0, 0.5, 1.0, 0.5], // middle
];
const DIGITS: [u8; 10] = [
    0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111,
    0b1111111, 0b1101111,
];

/// A number stencilled at `at` (px, its left top), `h` tall; "8.6", "1707". Returns its width.
pub fn number(k: &mut Knife, at: [f32; 2], h: f32, text: &str, ink: [f32; 4]) -> f32 {
    let w = h * 0.5;
    let r = h * 0.085;
    let gap = r * 1.5;
    // a small numeral's stencil is cut with a finer hand, or it would not read
    let hand = k.wobble;
    k.wobble = hand.min(h * 0.06);
    let mut x = at[0];
    for ch in text.chars() {
        if ch == '.' {
            k.disc([x + r * 1.4, at[1] + h - r], r * 1.25, ink);
            x += r * 4.0;
            continue;
        }
        let Some(d) = ch.to_digit(10) else {
            x += w * 0.6;
            continue;
        };
        if d == 1 {
            // a one: a single upright, a little flag at its top
            let cx = x + w * 0.3;
            k.line([cx, at[1] + gap], [cx, at[1] + h - gap * 0.5], r, ink);
            k.line(
                [cx - w * 0.25, at[1] + h * 0.18],
                [cx - r * 0.3, at[1] + r],
                r * 0.8,
                ink,
            );
            x += w * 0.6 + h * 0.22;
            continue;
        }
        let bits = DIGITS[d as usize];
        for (i, b) in BARS.iter().enumerate() {
            if bits & (1 << i) == 0 {
                continue;
            }
            let (x0, y0, x1, y1) = (
                x + b[0] * w,
                at[1] + b[1] * h,
                x + b[2] * w,
                at[1] + b[3] * h,
            );
            let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt().max(1e-3);
            let (dx, dy) = ((x1 - x0) / len * gap, (y1 - y0) / len * gap);
            k.line([x0 + dx, y0 + dy], [x1 - dx, y1 - dy], r, ink);
        }
        x += w + h * 0.22;
    }
    k.wobble = hand;
    x - at[0]
}

/// How wide `number` draws `text` at `h`.
pub fn number_width(h: f32, text: &str) -> f32 {
    let r = h * 0.085;
    text.chars()
        .map(|c| match c {
            '.' => r * 4.0,
            '1' => h * 0.52,
            '0'..='9' => h * 0.72,
            _ => h * 0.3,
        })
        .sum::<f32>()
        - h * 0.22
}

/// A player's mon (family crest) at `c`, radius `r`: a disc, a ring, a lozenge, three stars.
pub fn mon(k: &mut Knife, c: [f32; 2], r: f32, who: u8, ink: [f32; 4]) {
    match who % 4 {
        0 => k.disc(c, r, ink),
        1 => k.ring(c, r * 0.78, r * 0.42, ink),
        2 => {
            let d = r * 1.15;
            k.fill(
                &[
                    [c[0], c[1] - d],
                    [c[0] + d * 0.8, c[1]],
                    [c[0], c[1] + d],
                    [c[0] - d * 0.8, c[1]],
                ],
                ink,
            );
        }
        _ => {
            for a in 0..3 {
                let t = a as f32 * std::f32::consts::TAU / 3.0 - std::f32::consts::FRAC_PI_2;
                k.disc(
                    [c[0] + t.cos() * r * 0.55, c[1] + t.sin() * r * 0.55],
                    r * 0.42,
                    ink,
                );
            }
        }
    }
}
