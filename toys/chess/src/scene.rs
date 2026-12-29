//! The background the cards lie on, painted as Firmin painted Smallfilms' backgrounds: the board drawn in
//! pen on card, its dark squares hatched, a Norse interlace round its edge (the patterns on the chessmen's
//! thrones); beyond it, at each player's edge and the right way up for them, the bay at Uig: the machair's
//! dunes, the sands, the sea and the hills over it. Then the marks laid on the board for a lifted piece:
//! small discs of card on the squares it may go to, a ring of card round a piece it may take.
//!
//! Everything here is at fixed places with fixed wobbles (a background is drawn once and stays put under
//! the camera), in px.

use crate::layout::Layout;
use toy_kit::paint::Painter;

/// The colours: the board's card, the brown ink, the interlace's gilt.
const PAPER: [f32; 3] = [0.95, 0.91, 0.81];
const INK: [f32; 3] = [0.20, 0.13, 0.09];
const GILT: [f32; 3] = [0.84, 0.64, 0.30];

fn col(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// A fixed wobble for the `i`th mark of kind `k`, -1 to 1.
fn wob(k: u32, i: u32) -> f32 {
    let mut h =
        (k.wrapping_mul(0x9E37_79B9) ^ i.wrapping_mul(0x85EB_CA6B)).wrapping_add(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h % 20_000) as f32 / 10_000.0 - 1.0
}

/// The painter at the table's scale: places in squares, sizes in squares.
pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub l: &'a Layout,
    pub ppp: f32,
}

impl Brush<'_> {
    pub fn px(&self, b: [f64; 2]) -> [f32; 2] {
        let q = self.l.to_screen(b);
        [q[0] as f32 * self.ppp, q[1] as f32 * self.ppp]
    }

    fn s(&self) -> f32 {
        self.l.sq as f32 * self.ppp
    }

    /// A pen line between two places, `w` squares wide.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f32, c: [f32; 4]) {
        let (pa, pb, r) = (self.px(a), self.px(b), w * self.s() * 0.5);
        self.p.line(pa, pb, r.max(0.35), 0.8, c);
    }

    /// A pen line that wavers (`k` its wobble's seed), in `n` pieces.
    pub fn wavy(&mut self, a: [f64; 2], b: [f64; 2], w: f32, c: [f32; 4], k: u32, n: u32) {
        let mut last = a;
        for i in 1..=n {
            let t = i as f64 / n as f64;
            let j = if i == n {
                0.0
            } else {
                wob(k, i) as f64 * 0.012
            };
            let q = [a[0] + (b[0] - a[0]) * t + j, a[1] + (b[1] - a[1]) * t - j];
            self.line(last, q, w * (0.85 + 0.3 * wob(k + 7, i).abs()), c);
            last = q;
        }
    }

    pub fn disc(&mut self, c: [f64; 2], r: f32, col: [f32; 4]) {
        let (pc, rr) = (self.px(c), r * self.s());
        self.p.disc(pc, rr, 0.8, col);
    }

    pub fn ring(&mut self, c: [f64; 2], r: f32, w: f32, col: [f32; 4]) {
        let (pc, rr, ww) = (self.px(c), r * self.s(), w * self.s());
        self.p.ring(pc, rr, ww, 0.8, col);
    }

    /// A rectangle washed in with strokes, from `a` to `b` (squares).
    pub fn wash(&mut self, a: [f64; 2], b: [f64; 2], c: [f32; 4]) {
        let rows = (((b[1] - a[1]).abs() * 8.0).ceil() as u32).max(1);
        let h = (b[1] - a[1]) / rows as f64;
        let r = (h.abs() * 0.5) as f32;
        for i in 0..rows {
            let y = a[1] + h * (i as f64 + 0.5);
            let inset = r as f64;
            self.line([a[0] + inset, y], [b[0] - inset, y], r * 2.0 + 0.004, c);
        }
    }
}

/// The hand's unevenness at the board's grid point (i, j), squares: the same as `bay.wgsl`'s `grid`, so
/// the pen's lines meet the pasted squares' corners.
pub fn grid(i: f64, j: f64) -> [f64; 2] {
    [
        0.055 * (i * 2.71 + j * 5.13 + 0.3).sin() * (i * 1.37 - j * 3.91 + 0.8).cos(),
        0.055 * (i * 4.19 - j * 2.07 + 1.9).sin() * (i * 3.33 + j * 1.61 + 0.2).cos(),
    ]
}

/// A grid point where the pen put it.
fn vertex(i: u32, j: u32) -> [f64; 2] {
    let (x, y) = (i as f64, j as f64);
    let g = grid(x, y);
    [x + g[0], y + g[1]]
}

/// A place (`u`, `v` 0 to 1) inside square (f, r) as drawn: between its four uneven corners.
fn inside(f: u32, r: u32, u: f64, v: f64) -> [f64; 2] {
    let (a, b, c, d) = (
        vertex(f, r),
        vertex(f + 1, r),
        vertex(f + 1, r + 1),
        vertex(f, r + 1),
    );
    let mix =
        |p: [f64; 2], q: [f64; 2], t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    mix(mix(a, b, u), mix(d, c, u), v)
}

/// The board's pen work over its pasted squares (`bay.wgsl`): the dark squares hatched lightly, the
/// lines between them ruled by hand through uneven points, the interlace round it.
pub fn board(b: &mut Brush) {
    for f in 0..8u32 {
        for r in 0..8u32 {
            if (f + r) % 2 == 1 {
                continue;
            }
            // the pen's hatching, corner to corner, five strokes a square, a stroke now and then left out
            let k = f * 8 + r;
            for i in 0..5 {
                if wob(k + 500, i) > 0.7 {
                    continue;
                }
                let t = (i as f64 + 0.5) / 5.0 * 2.0;
                let (a, c) = if t < 1.0 {
                    ([0.0, t], [t, 0.0])
                } else {
                    ([t - 1.0, 1.0], [1.0, t - 1.0])
                };
                let j = wob(k, i) as f64 * 0.05;
                let short = 0.06 + 0.08 * wob(k + 900, i).abs() as f64;
                let p = inside(f, r, a[0] + short, a[1] - short + j);
                let q = inside(f, r, c[0] - 0.07 + j, c[1] + 0.07);
                b.line(p, q, 0.016 + 0.006 * wob(k + 300, i), col(INK, 0.35));
            }
        }
    }
    for i in 0..=8u32 {
        for j in 0..8u32 {
            let w = 0.022 * (0.85 + 0.3 * wob(100 + i, j).abs());
            b.wavy(
                vertex(i, j),
                vertex(i, j + 1),
                w,
                col(INK, 0.9),
                100 + i * 9 + j,
                2,
            );
            b.wavy(
                vertex(j, i),
                vertex(j + 1, i),
                w,
                col(INK, 0.9),
                200 + i * 9 + j,
                2,
            );
        }
    }
    interlace(b);
}

/// A place on the frame's middle line, `t` from 0 to 1 round it, and the way out from the board there.
fn round_frame(t: f64) -> ([f64; 2], [f64; 2]) {
    let (lo, hi) = (-0.25, 8.25);
    let side = hi - lo;
    let d = (t - t.floor()) * side * 4.0;
    let k = (d / side).floor() as u32;
    let u = d - k as f64 * side;
    match k {
        0 => ([lo + u, lo], [0.0, -1.0]),
        1 => ([hi, lo + u], [1.0, 0.0]),
        2 => ([hi - u, hi], [0.0, 1.0]),
        _ => ([lo, hi - u], [-1.0, 0.0]),
    }
}

/// Two ribbons running round the frame, over and under each other, inked at their edges.
fn interlace(b: &mut Brush) {
    b.line([-0.5, -0.5], [8.5, -0.5], 0.03, col(INK, 1.0));
    b.line([8.5, -0.5], [8.5, 8.5], 0.03, col(INK, 1.0));
    b.line([8.5, 8.5], [-0.5, 8.5], 0.03, col(INK, 1.0));
    b.line([-0.5, 8.5], [-0.5, -0.5], 0.03, col(INK, 1.0));
    const N: u32 = 288;
    let waves = 36.0;
    let path = |ribbon: u32, i: u32| {
        let t = i as f64 / N as f64;
        let (m, out) = round_frame(t);
        let phase = if ribbon == 0 {
            0.0
        } else {
            std::f64::consts::PI
        };
        let a = (t * waves * std::f64::consts::TAU + phase).sin() * 0.13;
        [m[0] + out[0] * a, m[1] + out[1] * a]
    };
    // each ribbon in two passes: the ink edge, then the card inside; the crossings alternate which is on
    // top because each ribbon is drawn in pieces, half its pieces after the other's
    for pass in 0..2u32 {
        for ribbon in 0..2u32 {
            for i in 0..N {
                let wave = ((i as f64 / N as f64) * waves * 2.0).floor() as u32;
                if (wave + ribbon) % 2 != pass {
                    continue;
                }
                let (a, c) = (path(ribbon, i), path(ribbon, i + 1));
                b.line(a, c, 0.1, col(INK, 1.0));
                b.line(a, c, 0.06, col(GILT, 1.0));
            }
        }
    }
}

/// The marks of a lifted piece: a disc of card on each square it may go to, a ring round each it may
/// take, its own square ringed.
pub fn marks(b: &mut Brush, from: [f64; 2], to: &[([f64; 2], bool)]) {
    b.ring(from, 0.44, 0.05, col(INK, 0.55));
    for &(c, take) in to {
        if take {
            b.ring(
                [c[0] + 0.03, c[1] - 0.03],
                0.42,
                0.08,
                [0.1, 0.06, 0.03, 0.3],
            );
            b.ring(c, 0.42, 0.08, col(PAPER, 1.0));
            b.ring(c, 0.42, 0.012, col(INK, 1.0));
        } else {
            b.disc([c[0] + 0.025, c[1] - 0.025], 0.15, [0.1, 0.06, 0.03, 0.3]);
            b.disc(c, 0.15, col(PAPER, 1.0));
            b.ring(c, 0.15, 0.025, col(INK, 1.0));
        }
    }
}

/// The last move: both its squares washed in ochre (the square it came to deeper), and a pencil line
/// from one to the other with its arrowhead, so the move reads after it is made.
pub fn last(b: &mut Brush, from: [f64; 2], to: [f64; 2]) {
    let ochre = [0.93, 0.66, 0.20];
    for (c, a) in [(from, 0.45), (to, 0.62)] {
        b.wash(
            [c[0] - 0.47, c[1] - 0.47],
            [c[0] + 0.47, c[1] + 0.47],
            col(ochre, a),
        );
    }
    let d = [to[0] - from[0], to[1] - from[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let u = [d[0] / l, d[1] / l];
    let a = [from[0] + u[0] * 0.2, from[1] + u[1] * 0.2];
    let tip = [to[0] - u[0] * 0.32, to[1] - u[1] * 0.32];
    let pencil = col([0.5, 0.22, 0.06], 0.9);
    b.wavy(a, tip, 0.085, pencil, 700 + (l * 10.0) as u32, 6);
    for s in [-1.0, 1.0] {
        let back = [
            tip[0] - u[0] * 0.3 + s * u[1] * 0.2,
            tip[1] - u[1] * 0.3 - s * u[0] * 0.2,
        ];
        b.line(tip, back, 0.085, pencil);
    }
}

/// The square of a king who has been mated: a cinnabar wash with an inked edge, the colour of the red
/// side's stain, laid on the board under his card.
pub fn fallen(b: &mut Brush, at: [f64; 2]) {
    let red = [0.72, 0.16, 0.08];
    b.wash(
        [at[0] - 0.48, at[1] - 0.48],
        [at[0] + 0.48, at[1] + 0.48],
        col(red, 0.6),
    );
    b.ring(at, 0.46, 0.04, col(red, 0.95));
}

/// A flame's light on the table round it: warm, soft, as strong as its lamp is up.
pub fn glow(b: &mut Brush, at: [f64; 2], size: f32, k: f32) {
    let (c, s) = (b.px(at), b.l.sq as f32 * b.ppp);
    b.p.glow(
        c,
        c,
        0.9 * size * s,
        0.8 * size * s,
        [1.0, 0.72, 0.3, 0.32 * k],
    );
    b.p.glow(
        c,
        c,
        0.3 * size * s,
        0.25 * size * s,
        [1.0, 0.85, 0.5, 0.4 * k],
    );
}

/// The games a side has won, as tally strokes in ink at `at` (White's place, squares, its middle): four
/// upright, the fifth across, gates of five side by side. The last stroke is drawn `fresh` of its length
/// (0 to 1), so a game just won is seen being inked in.
pub fn tally(b: &mut Brush, side: u8, at: [f64; 2], wins: u32, fresh: f64) {
    let wins = wins.min(40);
    let gates = wins.div_ceil(5).max(1) as f64;
    let m = |q: [f64; 2]| {
        if side == 0 {
            q
        } else {
            [8.0 - q[0], 8.0 - q[1]]
        }
    };
    for i in 0..wins {
        let gate = i / 5;
        let k = i % 5;
        let base = [at[0] - gates * 0.55 + 0.2 + gate as f64 * 1.1, at[1] - 0.37];
        let (a, mut c) = if k < 4 {
            let x = base[0] + k as f64 * 0.2;
            ([x, base[1]], [x + 0.03, base[1] + 0.75])
        } else {
            (
                [base[0] - 0.12, base[1] + 0.1],
                [base[0] + 0.74, base[1] + 0.6],
            )
        };
        if i + 1 == wins {
            let f = fresh.clamp(0.0, 1.0);
            if f <= 0.0 {
                continue;
            }
            c = [a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f];
        }
        b.line(m(a), m(c), 0.075, col(INK, 0.95));
    }
}
