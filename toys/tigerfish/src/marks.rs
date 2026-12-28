//! The marks a round leaves: the tally board nailed to a post in the dam, the catch's star, the stroke that
//! flies from a catch to the board, and the jaws' snap on nothing. A catch must be an event no one can miss
//! and a miss a different one, so each has its own mark, drawn in the same pen as everything else.

use crate::pen::{Pen, Sheet};
use std::f64::consts::TAU;

/// One gate of five: its width, a row's height, a stroke's height, and the board's padding (m).
const GATE_W: f64 = 0.37;
const ROW_H: f64 = 0.34;
const STROKE: f64 = 0.25;
const PAD: f64 = 0.07;
/// The most gates a board holds.
const GATES: usize = 6;

/// The tally board: a painted plank on a post standing in the water at the left, up in the sky's corner,
/// where the round's catches are scored in ink over the best round's in pencil.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    pub lo: [f64; 2],
    pub hi: [f64; 2],
    rows: usize,
    cols: usize,
}

impl Board {
    pub fn of(sh: &Sheet) -> Board {
        let half = sh.inner();
        let top = sh.world([0.0, sh.margin()])[1] - 0.1;
        let rows = (((top - 1.95) / ROW_H).floor() as i64).clamp(1, 3) as usize;
        let room = ((2.0 * half * 0.9 - PAD) / (GATE_W + PAD)).floor().max(1.0) as usize;
        let cols = GATES.div_ceil(rows).min(room);
        let w = cols as f64 * (GATE_W + PAD) + PAD;
        let h = rows as f64 * ROW_H + PAD;
        let x0 = -half + 0.06;
        Board {
            lo: [x0, top - h],
            hi: [x0 + w, top],
            rows,
            cols,
        }
    }

    pub fn centre(&self) -> [f64; 2] {
        [
            (self.lo[0] + self.hi[0]) * 0.5,
            (self.lo[1] + self.hi[1]) * 0.5,
        ]
    }

    /// How many marks it holds.
    pub fn holds(&self) -> u32 {
        (self.rows * self.cols * 5) as u32
    }

    /// Mark `i`'s stroke, top to bottom (m): four uprights, the fifth across them.
    pub fn slot(&self, i: u32) -> ([f64; 2], [f64; 2]) {
        let g = (i / 5) as usize;
        let j = i % 5;
        let (row, col) = (g / self.cols, g % self.cols);
        let gx = self.lo[0] + PAD + col as f64 * (GATE_W + PAD);
        let top = self.hi[1] - PAD * 0.8 - row as f64 * ROW_H;
        let bottom = top - STROKE;
        if j < 4 {
            let x = gx + 0.04 + j as f64 * 0.09;
            ([x, top], [x + 0.008, bottom])
        } else {
            (
                [gx - 0.02, bottom + STROKE * 0.22],
                [gx + 0.36, top - STROKE * 0.25],
            )
        }
    }

    /// Where mark `i` sits, for the stroke flying to it.
    pub fn spot(&self, i: u32) -> [f64; 2] {
        let (a, b) = self.slot(i.min(self.holds().saturating_sub(1)));
        [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
    }

    pub fn draw(&self, pen: &mut Pen, score: u32, best: u32) {
        let (lo, hi) = (self.lo, self.hi);
        // the post, down into the water, its foot hidden by the lake
        let px = lo[0] + 0.14;
        pen.paper(&[
            [px - 0.03, lo[1]],
            [px + 0.03, lo[1]],
            [px + 0.03, 0.0],
            [px - 0.03, 0.0],
        ]);
        pen.nib(&[[px - 0.03, lo[1]], [px - 0.032, 0.0]], 0.9);
        pen.nib(&[[px + 0.03, lo[1]], [px + 0.028, 0.0]], 0.9);
        pen.hatch([px - 0.03, 0.0], [px + 0.03, lo[1]], 1.2, 4.0, 0.45, &|p| {
            p[0] > px + 0.005
        });
        // the plank: left clean of the sky's hatching, a little out of true, its grain and two nails
        let plank = [
            [lo[0], lo[1] + 0.01],
            [hi[0], lo[1]],
            [hi[0] + 0.01, hi[1] - 0.005],
            [lo[0] - 0.005, hi[1]],
        ];
        pen.paper(&plank);
        pen.nib(&[plank[3], plank[0], plank[1]], 1.3);
        pen.nib(&[plank[1], plank[2], plank[3]], 1.1);
        // the grain: long faint lines bending round a knot
        let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
        let knot = [lo[0] + w * 0.7, lo[1] + h * 0.12];
        for (k, y) in [0.05, 0.09, 0.95].iter().enumerate() {
            let y = lo[1] + h * y;
            let pts: Vec<[f64; 2]> = (0..=12)
                .map(|i| {
                    let x = lo[0] + 0.04 + (w - 0.08) * i as f64 / 12.0;
                    let bend = if k < 2 {
                        0.03 * (-((x - knot[0]) / 0.08).powi(2)).exp()
                    } else {
                        0.0
                    };
                    [
                        x,
                        y + bend * if k == 0 { -1.0 } else { 1.0 } + 0.004 * (x * 23.0).sin(),
                    ]
                })
                .collect();
            pen.nib(&pts, 0.35);
        }
        pen.arc(knot, [0.03, 0.012], 0.0, 1.0, 0.5);
        for x in [px - 0.01, hi[0] - 0.12] {
            pen.fill(&[
                [x, lo[1] + 0.05],
                [x + 0.02, lo[1] + 0.05],
                [x + 0.02, lo[1] + 0.07],
                [x, lo[1] + 0.07],
            ]);
        }
        let n = self.holds();
        // the best round's marks in soft pencil, grey and thinner, to beat; this round's inked over them
        if best > 0 {
            pen.tone = 0.42;
            for i in 0..best.min(n) {
                let (a, b) = self.slot(i);
                pen.nib(&[a, b], 2.0);
            }
            pen.tone = 0.97;
        }
        for i in 0..score.min(n) {
            let (a, b) = self.slot(i);
            pen.nib(&[a, b], 3.6);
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

/// The mark on its way from a catch to the board: a fat upright stroke of ink, its speed lines behind it.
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
