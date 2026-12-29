//! The marks a round leaves: the tally cut in a dead tree standing in the dam, the catch's star, the stroke that
//! flies from a catch to the tally, and the jaws' snap on nothing. A catch must be an event no one can miss
//! and a miss a different one, so each has its own mark, drawn in the same pen as everything else.

use crate::pen::{Pen, Sheet};
use std::f64::consts::TAU;

/// One gate of five: its width, a row's height, a stroke's height, and the trunk's margin round them (m).
const GATE_W: f64 = 0.32;
const ROW_H: f64 = 0.34;
const STROKE: f64 = 0.25;
const PAD: f64 = 0.06;
/// The fewest gates a trunk holds, and the most rows up it.
const GATES: usize = 6;
const ROWS: usize = 6;
/// Where the lowest row starts, above the water (m).
const FOOT: f64 = 0.32;

/// The tally: a dead leadwood standing drowned in the dam at the left, its bark long gone and the wood
/// silver, where the round's catches are cut as plain strokes in gates of five, from the waterline up, in
/// ink over the best round's in pencil, so the height to beat is always showing. Its bare limbs reach out
/// over the sky.
#[derive(Clone, Copy, Debug)]
pub struct Tally {
    /// the trunk's face, where the strokes go (m)
    pub lo: [f64; 2],
    pub hi: [f64; 2],
    rows: usize,
    cols: usize,
    /// the top of the panel, and half its width (m)
    top: f64,
    half: f64,
}

impl Tally {
    pub fn of(sh: &Sheet) -> Tally {
        let half = sh.inner();
        let top = sh.world([0.0, sh.margin()])[1];
        let rows = (((top - 0.75 - FOOT) / ROW_H).floor() as i64).clamp(1, ROWS as i64) as usize;
        let cols = GATES.div_ceil(rows).min(3);
        let w = cols as f64 * (GATE_W + PAD) + PAD;
        let x0 = -half + 0.12;
        Tally {
            lo: [x0, FOOT - PAD],
            hi: [x0 + w, FOOT + rows as f64 * ROW_H],
            rows,
            cols,
            top,
            half,
        }
    }

    /// Where the iris closes: on the strokes cut so far (m), and how far out it must stay.
    pub fn ring(&self, score: u32) -> ([f64; 2], f64) {
        let used = (score.max(1).div_ceil(5) as usize)
            .div_ceil(self.cols)
            .clamp(1, self.rows);
        let h = used as f64 * ROW_H + PAD;
        let c = [(self.lo[0] + self.hi[0]) * 0.5, self.lo[1] + h * 0.5];
        (c, 0.62 * (self.hi[0] - self.lo[0]).hypot(h) + 0.12)
    }

    /// How many marks it holds.
    pub fn holds(&self) -> u32 {
        (self.rows * self.cols * 5) as u32
    }

    /// Mark `i`'s stroke, top to bottom (m): four uprights, the fifth across them; gates fill a row left to
    /// right, rows go up the trunk.
    pub fn slot(&self, i: u32) -> ([f64; 2], [f64; 2]) {
        let g = (i / 5) as usize;
        let j = i % 5;
        let (row, col) = (g / self.cols, g % self.cols);
        let gx = self.lo[0] + PAD + col as f64 * (GATE_W + PAD);
        let bottom = FOOT + row as f64 * ROW_H;
        let top = bottom + STROKE;
        // (a knife's cut leans a little, and no two the same)
        let lean = 0.012 * ((i as f64 * 2.3).sin());
        if j < 4 {
            let x = gx + 0.04 + j as f64 * 0.075;
            ([x + lean, top], [x - lean + 0.01, bottom])
        } else {
            (
                [gx - 0.01, bottom + STROKE * 0.25],
                [gx + 0.3, top - STROKE * 0.25],
            )
        }
    }

    /// Where mark `i` sits, for the stroke flying to it.
    pub fn spot(&self, i: u32) -> [f64; 2] {
        let (a, b) = self.slot(i.min(self.holds().saturating_sub(1)));
        [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
    }

    /// The trunk's edge at height `y`: left and right (m), a little swollen at the foot and out of true.
    fn edges(&self, y: f64) -> [f64; 2] {
        let (lo, hi) = (self.lo, self.hi);
        let u = (y / hi[1].max(0.5)).clamp(0.0, 1.3);
        // swollen at the foot, a burl a third of the way up on the left, narrowing to the fork
        let swell = 0.09 * (1.0 - u).max(0.0).powi(3);
        let burl = 0.05 * (-((u - 0.38) / 0.08).powi(2)).exp();
        let narrow = 0.06 * u.powi(2);
        let lean = 0.06 * u;
        [
            lo[0] - 0.03 - swell - burl + lean + narrow + 0.018 * (y * 6.0).sin(),
            hi[0] + 0.03 + swell + lean - narrow + 0.02 * (y * 4.3 + 1.0).sin(),
        ]
    }

    /// `ghost`: between rounds, the last round's marks, washed out so they don't read as a score being made.
    pub fn draw(&self, pen: &mut Pen, score: u32, best: u32, ghost: bool) {
        let crown = self.hi[1] + 0.12;
        self.limbs(pen, crown);
        // the trunk: paper over what lies behind it, both edges inked, from the water up to the fork
        let n = 14;
        let ys: Vec<f64> = (0..=n).map(|k| crown * k as f64 / n as f64).collect();
        let left: Vec<[f64; 2]> = ys.iter().map(|&y| [self.edges(y)[0], y]).collect();
        let right: Vec<[f64; 2]> = ys.iter().map(|&y| [self.edges(y)[1], y]).collect();
        let mut body = left.clone();
        body.extend(right.iter().rev());
        pen.paper(&body);
        pen.nib(&left, 1.4);
        pen.nib(&right, 1.6);
        // the shade on the side away from the sun, and the dead wood's long splits
        let e = *self;
        pen.hatch(
            [self.lo[0] - 0.2, 0.0],
            [self.hi[0] + 0.25, crown],
            1.3,
            3.2,
            0.5,
            &move |p| {
                let [_, r] = e.edges(p[1]);
                p[0] > r - 0.06 && p[0] < r
            },
        );
        for (k, (x, y0, y1)) in [
            (0.05, 0.05, 0.55),
            (0.84, 0.12, 0.7),
            (0.5, 0.9, 1.0),
            (0.1, 0.62, 0.95),
        ]
        .iter()
        .enumerate()
        {
            let pts: Vec<[f64; 2]> = (0..=5)
                .map(|i| {
                    let y = crown * (y0 + (y1 - y0) * i as f64 / 5.0);
                    let [l, r] = self.edges(y);
                    [l + (r - l) * x + 0.01 * (y * 13.0 + k as f64).sin(), y]
                })
                .collect();
            pen.nib(&pts, 0.45);
        }
        // a knot where a limb broke off long ago, on the burl
        let ky = crown * 0.38;
        let kx = self.edges(ky)[0] + 0.05;
        pen.arc([kx, ky], [0.025, 0.045], 0.0, 1.0, 0.8);
        pen.arc([kx + 0.005, ky], [0.01, 0.02], 0.0, 1.0, 0.5);
        let n = self.holds();
        // the best round's marks in soft pencil, grey and thinner, to beat; this round's cut over them
        if best > 0 {
            pen.tone = 0.42;
            for i in 0..best.min(n) {
                let (a, b) = self.slot(i);
                pen.plain(a, b, 1.6);
            }
            pen.tone = 0.97;
        }
        let (tone, w) = if ghost { (0.6, 2.0) } else { (0.97, 3.0) };
        pen.tone = tone;
        for i in 0..score.min(n) {
            let (a, b) = self.slot(i);
            pen.plain(a, b, w);
        }
        pen.tone = 0.97;
    }

    /// The dead limbs: two thick boughs from the fork, one up and over the sky, one out to the left, each
    /// forking twice into bare twigs.
    fn limbs(&self, pen: &mut Pen, crown: f64) {
        let [l, r] = self.edges(crown);
        let reach = (self.top - crown - 0.12).max(0.2);
        let right = self.half - 0.1;
        for (from, to, w) in [
            (
                [l + (r - l) * 0.65, crown],
                [right.min(r + 1.6), crown + reach * 0.85],
                0.07,
            ),
            (
                [l + (r - l) * 0.25, crown],
                [l + 0.15, self.top - 0.08],
                0.05,
            ),
        ] {
            self.bough(pen, from, to, w, 0);
        }
    }

    fn bough(&self, pen: &mut Pen, from: [f64; 2], to: [f64; 2], w: f64, depth: u32) {
        let d = [to[0] - from[0], to[1] - from[1]];
        let len = d[0].hypot(d[1]);
        if len < 0.05 {
            return;
        }
        let n = [-d[1] / len, d[0] / len];
        let bow = 0.08 * len;
        let mid = [
            from[0] + d[0] * 0.5 + n[0] * bow,
            from[1] + d[1] * 0.5 + n[1] * bow,
        ];
        if w > 0.02 {
            // a bough with two edges, left as paper between
            let side = |s: f64| -> Vec<[f64; 2]> {
                (0..=6)
                    .map(|k| {
                        let u = k as f64 / 6.0;
                        let a = 2.0 * (1.0 - u) * u;
                        let c = [
                            (1.0 - u).powi(2) * from[0] + a * mid[0] + u * u * to[0],
                            (1.0 - u).powi(2) * from[1] + a * mid[1] + u * u * to[1],
                        ];
                        let ww = w * (1.0 - 0.7 * u) * s;
                        [c[0] + n[0] * ww, c[1] + n[1] * ww]
                    })
                    .collect()
            };
            let (a, b) = (side(1.0), side(-1.0));
            let mut poly = a.clone();
            poly.extend(b.iter().rev());
            pen.paper(&poly);
            pen.nib(&a, 1.0);
            pen.nib(&b, 1.2);
        } else {
            pen.nib(&[from, mid, to], 0.9 + 6.0 * w);
        }
        if depth >= 2 {
            return;
        }
        // forks: two thinner limbs from two-thirds along, one each way
        for (at, turn, k) in [(0.6, 0.55, 0.55), (0.85, -0.5, 0.45)] {
            let p = [
                from[0] + d[0] * at + n[0] * bow * 0.6,
                from[1] + d[1] * at + n[1] * bow * 0.6,
            ];
            let a = d[1].atan2(d[0]) + turn;
            let l = len * k;
            let q = [
                p[0] + a.cos() * l,
                (p[1] + a.sin() * l).min(self.top - 0.06),
            ];
            let q = [q[0].clamp(-self.half + 0.05, self.half - 0.05), q[1]];
            self.bough(pen, p, q, w * 0.45, depth + 1);
        }
    }
}

/// A catch's star: a big jagged star of ink round the bird, popped open at once and held while the fish
/// hangs with it, then burst into strokes flying outward. Larger on a streak.
pub fn star(pen: &mut Pen, at: [f64; 2], age: f64, hold: f64, streak: u32) {
    let big = 0.34 + 0.05 * streak.min(5) as f64;
    if age < hold {
        let pop = (age / 0.06).min(1.0);
        let r = big * (0.6 + 0.4 * pop);
        let n = 11 + streak.min(5) as usize;
        let pts: Vec<[f64; 2]> = (0..=2 * n)
            .map(|k| {
                let a = k as f64 / (2 * n) as f64 * TAU + 0.2;
                let rr = if k % 2 == 0 { r } else { r * 0.56 };
                [at[0] + a.cos() * rr, at[1] + a.sin() * rr]
            })
            .collect();
        // paper inside it: the star is a white burst the fish and its bird are drawn over, not lines
        // across them
        pen.paper(&pts);
        pen.nib(&pts, 1.9);
        // a second, inner star, a hand's echo of the first
        let inner: Vec<[f64; 2]> = pts
            .iter()
            .map(|p| [at[0] + (p[0] - at[0]) * 0.72, at[1] + (p[1] - at[1]) * 0.72])
            .collect();
        pen.nib(&inner, 0.8);
        for k in 0..n {
            let a = (2 * k) as f64 / (2 * n) as f64 * TAU + 0.2;
            let (r0, r1) = (r * 1.12, r * 1.4);
            pen.line(
                [at[0] + a.cos() * r0, at[1] + a.sin() * r0],
                [at[0] + a.cos() * r1, at[1] + a.sin() * r1],
                1.1,
            );
        }
        return;
    }
    let k = (age - hold) / 0.3;
    if k > 1.0 {
        return;
    }
    let n = 11 + streak.min(5) as usize;
    let r0 = big * (0.9 + 1.1 * k);
    let r1 = r0 + 0.14 * (1.0 - k);
    for i in 0..n {
        let a = i as f64 / n as f64 * TAU + 0.2;
        pen.line(
            [at[0] + a.cos() * r0, at[1] + a.sin() * r0],
            [at[0] + a.cos() * r1, at[1] + a.sin() * r1],
            1.3,
        );
    }
}

/// The mark on its way from a catch to the tally: a fat upright stroke of ink, its speed lines behind it.
pub fn flier(pen: &mut Pen, from: [f64; 2], to: [f64; 2], u: f64) {
    let u = u.clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    // a lob, up and over
    let mid = [(from[0] + to[0]) * 0.5, from[1].max(to[1]) + 0.5];
    let at = |s: f64| {
        let a = (1.0 - s) * (1.0 - s);
        let b = 2.0 * s * (1.0 - s);
        let c = s * s;
        [
            a * from[0] + b * mid[0] + c * to[0],
            a * from[1] + b * mid[1] + c * to[1],
        ]
    };
    let p = at(e);
    let l = STROKE * (1.3 - 0.3 * e);
    pen.nib(
        &[[p[0], p[1] + l * 0.5], [p[0] + 0.005, p[1] - l * 0.5]],
        3.2,
    );
    let back = at((e - 0.12).max(0.0));
    let d = [p[0] - back[0], p[1] - back[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if len > 0.02 {
        let (ux, uy) = (d[0] / len, d[1] / len);
        for k in -1..=1 {
            let o = k as f64 * 0.05;
            let s = [p[0] - ux * 0.08 - uy * o, p[1] - uy * 0.08 + ux * o];
            pen.line(s, [s[0] - ux * 0.16, s[1] - uy * 0.16], 0.6);
        }
    }
}

/// The jaws shutting on air: a "click" either side of the mouth and a puff of nothing ahead of it.
pub fn snap(pen: &mut Pen, at: [f64; 2], age: f64, face: f64) {
    if age > 0.4 {
        return;
    }
    let k = age / 0.4;
    let r = 0.09 + 0.06 * k;
    for s in [-1.0, 1.0] {
        let c = [at[0], at[1] + s * r];
        pen.arc(c, [0.05, 0.03], if s > 0.0 { 0.2 } else { 3.3 }, 0.3, 1.0);
    }
    for j in 0..3 {
        let a = (j as f64 - 1.0) * 0.5;
        let r0 = 0.1 + 0.1 * k;
        let d = [face * a.cos(), a.sin()];
        pen.line(
            [at[0] + d[0] * r0, at[1] + d[1] * r0],
            [at[0] + d[0] * (r0 + 0.08), at[1] + d[1] * (r0 + 0.08)],
            0.9,
        );
    }
}
