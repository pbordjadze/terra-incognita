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

/// The greys.
pub const TABLE: f32 = 0.6;
const PAPER: f32 = 0.88;
const WASH: f32 = 0.7;
const INK: f32 = 0.08;

fn grey(v: f32, a: f32) -> [f32; 4] {
    [v, v, v, a]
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

/// The board: paper, the dark squares hatched, the lines between, the interlace round it.
pub fn board(b: &mut Brush) {
    b.wash([-0.5, -0.5], [8.5, 8.5], grey(PAPER, 1.0));
    for f in 0..8 {
        for r in 0..8 {
            if (f + r) % 2 == 1 {
                continue;
            }
            let (x, y) = (f as f64, r as f64);
            b.wash([x, y], [x + 1.0, y + 1.0], grey(WASH, 1.0));
            // the pen's hatching, corner to corner, eight strokes a square
            let k = (f * 8 + r) as u32;
            for i in 0..8 {
                let t = (i as f64 + 0.5) / 8.0 * 2.0;
                let (a, c) = if t < 1.0 {
                    ([x, y + t], [x + t, y])
                } else {
                    ([x + t - 1.0, y + 1.0], [x + 1.0, y + t - 1.0])
                };
                let j = wob(k, i) as f64 * 0.02;
                b.line(
                    [a[0] + 0.03, a[1] - 0.03 + j],
                    [c[0] - 0.03 + j, c[1] + 0.03],
                    0.022,
                    grey(INK, 0.75),
                );
            }
        }
    }
    for i in 0..=8 {
        let v = i as f64;
        b.wavy([v, 0.0], [v, 8.0], 0.02, grey(INK, 0.9), 100 + i, 8);
        b.wavy([0.0, v], [8.0, v], 0.02, grey(INK, 0.9), 200 + i, 8);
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
    b.line([-0.5, -0.5], [8.5, -0.5], 0.03, grey(INK, 1.0));
    b.line([8.5, -0.5], [8.5, 8.5], 0.03, grey(INK, 1.0));
    b.line([8.5, 8.5], [-0.5, 8.5], 0.03, grey(INK, 1.0));
    b.line([-0.5, 8.5], [-0.5, -0.5], 0.03, grey(INK, 1.0));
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
                b.line(a, c, 0.1, grey(INK, 1.0));
                b.line(a, c, 0.06, grey(PAPER, 1.0));
            }
        }
    }
}

/// Uig, the right way up for side `side`'s player, between their edge and their candle.
pub fn bay(b: &mut Brush, side: u8) {
    let m = b.l.margin();
    let reach = m - 2.0;
    if reach < 0.9 {
        return;
    }
    let half = b.l.width() * 0.5;
    // a place in the player's own view: x across from the board's middle, v up from their edge
    let at = |x: f64, v: f64| -> [f64; 2] {
        let q = [4.0 + x, -m + v];
        if side == 0 {
            q
        } else {
            [8.0 - q[0], 8.0 - q[1]]
        }
    };
    let hz = reach * 0.78;
    hills(b, &at, half, hz, reach);
    sea(b, &at, half, hz, reach);
    dunes(b, &at, half, reach, side);
}

/// The hills over the bay, hatched on their shaded sides.
fn hills(b: &mut Brush, at: &dyn Fn(f64, f64) -> [f64; 2], half: f64, hz: f64, reach: f64) {
    let hills: [(f64, f64); 7] = [
        (-half, 0.0),
        (-2.6, 0.32),
        (-1.4, 0.18),
        (0.2, 0.44),
        (1.6, 0.2),
        (3.1, 0.36),
        (half, 0.05),
    ];
    for w in hills.windows(2) {
        let (a, c) = (w[0], w[1]);
        b.line(
            at(a.0, hz + a.1 * reach * 0.3),
            at(c.0, hz + c.1 * reach * 0.3),
            0.02,
            grey(INK, 0.85),
        );
        if c.1 > a.1 {
            let n = ((c.0 - a.0) * 5.0) as u32;
            for k in 0..n {
                let x = a.0 + (k as f64 + 0.5) / n as f64 * (c.0 - a.0);
                let top = a.1 + (c.1 - a.1) * (x - a.0) / (c.0 - a.0);
                b.line(
                    at(x, hz + top * reach * 0.3 - 0.03),
                    at(x - 0.05, hz + 0.02),
                    0.012,
                    grey(INK, 0.5),
                );
            }
        }
    }
}

/// The sea under the hills: short strokes of the swell.
fn sea(b: &mut Brush, at: &dyn Fn(f64, f64) -> [f64; 2], half: f64, hz: f64, reach: f64) {
    for row in 0..4u32 {
        let v = hz - 0.08 - row as f64 * 0.12 * reach / 2.5;
        let mut x = -half + 0.2 + wob(row, 0).abs() as f64 * 0.4;
        let mut i = 0;
        while x < half - 0.2 {
            let len = 0.25 + 0.2 * wob(row, i).abs() as f64;
            b.line(at(x, v), at(x + len, v + 0.01), 0.012, grey(INK, 0.6));
            x += len + 0.25 + 0.3 * wob(row + 9, i).abs() as f64;
            i += 1;
        }
    }
}

/// The sands' edge, and the dunes of the machair with their marram grass.
fn dunes(b: &mut Brush, at: &dyn Fn(f64, f64) -> [f64; 2], half: f64, reach: f64, side: u8) {
    let sand = reach * 0.3;
    b.wavy(
        at(-half, sand + 0.05),
        at(half, sand - 0.05),
        0.015,
        grey(INK, 0.6),
        300 + side as u32,
        14,
    );
    let dunes: [(f64, f64); 7] = [
        (-half, 0.1),
        (-2.9, 0.26),
        (-1.6, 0.12),
        (-0.2, 0.3),
        (1.2, 0.14),
        (2.7, 0.28),
        (half, 0.12),
    ];
    // the crest: rounded, eased from one height to the next (sand blown smooth, never peaked)
    let crest = |x: f64| -> f64 {
        let i = dunes
            .windows(2)
            .position(|w| x <= w[1].0)
            .unwrap_or(dunes.len() - 2);
        let (a, c) = (dunes[i], dunes[i + 1]);
        let t = ((x - a.0) / (c.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
        let e = 0.5 - 0.5 * (t * std::f64::consts::PI).cos();
        (a.1 + (c.1 - a.1) * e) * reach
    };
    let steps = (half * 2.0 * 8.0) as u32;
    let x_at = |k: u32| -half + 2.0 * half * k as f64 / steps.max(1) as f64;
    for k in 0..steps {
        let (x0, x1) = (x_at(k), x_at(k + 1));
        b.line(at(x0, crest(x0)), at(x1, crest(x1)), 0.022, grey(INK, 0.9));
    }
    // the marram grass in tufts along the crest
    let mut x = -half + 0.3;
    let mut j = 0u32;
    while x < half - 0.2 {
        let v = crest(x) - 0.01;
        for k in 0..3u32 {
            let lean = (k as f64 - 1.0) * 0.05 + wob(j, k + side as u32 * 7) as f64 * 0.03;
            let tall = 0.11 + 0.05 * wob(j + 40, k).abs() as f64;
            b.line(
                at(x + k as f64 * 0.02, v),
                at(x + lean + k as f64 * 0.02, v + tall),
                0.009,
                grey(INK, 0.8),
            );
        }
        x += 0.35 + 0.45 * wob(j + 80, 1).abs() as f64;
        j += 1;
    }
}

/// The marks of a lifted piece: a disc of card on each square it may go to, a ring round each it may
/// take, its own square ringed.
pub fn marks(b: &mut Brush, from: [f64; 2], to: &[([f64; 2], bool)]) {
    b.ring(from, 0.44, 0.05, grey(INK, 0.55));
    for &(c, take) in to {
        if take {
            b.ring([c[0] + 0.03, c[1] - 0.03], 0.42, 0.08, grey(0.0, 0.3));
            b.ring(c, 0.42, 0.08, grey(PAPER, 1.0));
            b.ring(c, 0.42, 0.012, grey(INK, 1.0));
        } else {
            b.disc([c[0] + 0.025, c[1] - 0.025], 0.15, grey(0.0, 0.3));
            b.disc(c, 0.15, grey(PAPER, 1.0));
            b.ring(c, 0.15, 0.025, grey(INK, 1.0));
        }
    }
}

/// The last move's two squares, washed a little darker in pencil.
pub fn last(b: &mut Brush, from: [f64; 2], to: [f64; 2]) {
    for c in [from, to] {
        b.wash(
            [c[0] - 0.47, c[1] - 0.47],
            [c[0] + 0.47, c[1] + 0.47],
            grey(0.25, 0.16),
        );
    }
}

/// The games a side has won, as tally strokes by its candle: four upright, the fifth across.
pub fn tally(b: &mut Brush, side: u8, wins: u32) {
    let wins = wins.min(40);
    for i in 0..wins {
        let gate = i / 5;
        let k = i % 5;
        let base = [5.3 + gate as f64 * 0.42, -1.6];
        let (a, c) = if k < 4 {
            let x = base[0] + k as f64 * 0.08;
            ([x, base[1]], [x + 0.01, base[1] + 0.3])
        } else {
            (
                [base[0] - 0.05, base[1] + 0.05],
                [base[0] + 0.3, base[1] + 0.25],
            )
        };
        let m = |q: [f64; 2]| {
            if side == 0 {
                q
            } else {
                [8.0 - q[0], 8.0 - q[1]]
            }
        };
        b.line(m(a), m(c), 0.028, grey(INK, 0.95));
    }
}
