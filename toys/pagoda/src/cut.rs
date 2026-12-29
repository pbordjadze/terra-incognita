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

/// A numeral's strokes, as a sign-writer cuts a figure stencil by hand: round bowls and swept stems, each
/// stroke stopped short of the next so the paper between holds the stencil together (its bridges). Arcs
/// on the figure's cell (0..1 across, 0..1 down): centre, radii, from and to (degrees, 0 right, 90 down);
/// straight strokes are arcs of no turn between two points (`Cut::Line`).
#[derive(Clone, Copy)]
enum Cut {
    Arc([f32; 6]),
    Line([f32; 4]),
}
use Cut::{Arc, Line};

fn figure(d: u32) -> &'static [Cut] {
    match d {
        0 => &[
            Arc([0.5, 0.5, 0.5, 0.5, -74.0, 74.0]),
            Arc([0.5, 0.5, 0.5, 0.5, 106.0, 254.0]),
        ],
        1 => &[
            Line([0.62, 0.06, 0.62, 0.97]),
            Line([0.05, 0.3, 0.46, 0.05]),
        ],
        2 => &[
            Arc([0.5, 0.3, 0.46, 0.27, 196.0, 380.0]),
            Line([0.86, 0.46, 0.1, 0.92]),
            Line([0.2, 0.97, 1.0, 0.97]),
        ],
        3 => &[
            Arc([0.48, 0.27, 0.42, 0.24, 205.0, 430.0]),
            Arc([0.48, 0.73, 0.5, 0.26, -72.0, 160.0]),
        ],
        4 => &[
            Line([0.66, 0.03, 0.04, 0.66]),
            Line([0.12, 0.7, 1.0, 0.7]),
            Line([0.74, 0.28, 0.74, 0.98]),
        ],
        5 => &[
            Line([0.3, 0.03, 0.96, 0.03]),
            Line([0.18, 0.1, 0.12, 0.44]),
            Arc([0.48, 0.68, 0.48, 0.3, -140.0, 150.0]),
        ],
        6 => &[
            Arc([0.66, 0.62, 0.6, 0.58, 255.0, 172.0]),
            Arc([0.52, 0.7, 0.45, 0.27, 196.0, 524.0]),
        ],
        7 => &[Line([0.02, 0.03, 0.9, 0.03]), Line([0.98, 0.1, 0.34, 0.97])],
        8 => &[
            Arc([0.5, 0.25, 0.38, 0.22, 112.0, 428.0]),
            Arc([0.5, 0.73, 0.48, 0.26, -68.0, 248.0]),
        ],
        _ => &[
            Arc([0.48, 0.3, 0.45, 0.27, 16.0, 344.0]),
            Arc([0.34, 0.38, 0.6, 0.58, 75.0, -8.0]),
        ],
    }
}

/// A number stencilled at `at` (px, its left top), `h` tall; "8.6", "1707". Returns its width.
pub fn number(k: &mut Knife, at: [f32; 2], h: f32, text: &str, ink: [f32; 4]) -> f32 {
    let w = h * 0.5;
    let r = h * 0.085;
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
        let cw = if d == 1 { w * 0.6 } else { w };
        let p = |u: f32, v: f32| [x + u * cw, at[1] + v * h];
        for c in figure(d) {
            match *c {
                Line([u0, v0, u1, v1]) => k.line(p(u0, v0), p(u1, v1), r, ink),
                Arc([cu, cv, ru, rv, a0, a1]) => {
                    let n = (((a1 - a0).abs() / 22.0).ceil() as usize).max(2);
                    let at = |i: usize| {
                        let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                        p(cu + ru * a.cos(), cv + rv * a.sin())
                    };
                    for i in 0..n {
                        k.line(at(i), at(i + 1), r, ink);
                    }
                }
            }
        }
        x += cw + h * 0.22;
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
