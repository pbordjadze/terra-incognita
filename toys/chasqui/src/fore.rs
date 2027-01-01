//! The near cuttings: the road's paving and the bank of grass in front of it. The Qhapaq Ñan was laid
//! with stones where it climbed and kept by walls; the chronicle's foregrounds are tufts and stones
//! drawn large, hatched with short strokes. Here the paving is laid along the road line, and a bank of
//! ichu grass is a cutting of its own at the bottom of the frame, slid faster than the road (nearer the
//! camera), so the bottom of the page is never bare.

use crate::ink::{Ink, Pen, INK, PAPER};
use crate::road::Rng;
use crate::scenery::Frame;

/// How much nearer than the road the bank is (it slides this much faster).
const NEAR: f32 = 1.35;

/// Paving stones along the road: a second line under the road's, and the stones' joints between.
pub fn paving(ink: &mut Ink, f: &Frame, road: &[[f32; 2]], seed: u64, pen: Pen) {
    let d = f.k * 0.075;
    let lower: Vec<[f32; 2]> = road.iter().map(|p| [p[0], p[1] + d]).collect();
    ink.line(&lower, f.pen * 1.1, INK, pen);
    for (i, p) in road.iter().enumerate() {
        let wx = f.world_x(p[0]);
        let cell = (wx * 7.0).floor() as i64;
        let prev = road
            .get(i.wrapping_sub(1))
            .map(|q| (f.world_x(q[0]) * 7.0).floor() as i64);
        if prev.is_some_and(|c| c != cell) {
            let mut g = Rng(seed ^ (cell as u64).wrapping_mul(0x2f6b));
            let lean = g.range(-0.3, 0.3) * d;
            ink.line(
                &[[p[0], p[1] + f.pen], [p[0] + lean, p[1] + d]],
                f.pen * 0.8,
                INK,
                pen,
            );
        }
    }
}

/// The bank of grass at the foot of the frame.
pub fn bank(ink: &mut Ink, f: &Frame, seed: u64) {
    let pen = Pen::hand(seed as f32 * 1e-5 + 3.0);
    let k = f.k;
    let step = (f.w / 60.0).max(4.0);
    let top = f.b - k * 0.5;
    let wave = |x: f32| {
        let wx = f.cam[0] * NEAR + (x - f.anchor[0]) / k;
        top - ((wx * 1.3).sin() * 0.5 + (wx * 0.47 + 1.0).sin() * 0.5) * k * 0.12
    };
    let mut line = Vec::with_capacity(80);
    let mut x = f.l - step;
    while x <= f.r + step {
        line.push([x, wave(x)]);
        x += step;
    }
    let bottom: Vec<[f32; 2]> = line.iter().map(|p| [p[0], f.b + 4.0]).collect();
    ink.band(&line, &bottom, PAPER);
    ink.line(&line, f.pen * 1.8, INK, pen);
    // tufts and stones, a cell at a time, the same cells as the bank slides
    let cell = k * 0.22;
    let shift = f.cam[0] * NEAR * k;
    let first = ((f.l - shift) / cell).floor() as i64 - 1;
    for c in first..first + ((f.r - f.l) / cell) as i64 + 3 {
        let mut g = Rng(seed ^ (c as u64).wrapping_mul(0x9e37_79b9));
        let x = c as f32 * cell + shift + g.range(0.0, cell);
        let y = wave(x);
        if g.f() < 0.7 {
            let h = k * g.range(0.2, 0.42);
            for b in 0..7 {
                let a = -0.9 + b as f32 * 0.3 + g.range(-0.08, 0.08);
                let tip = [x + a * h * 0.8, y - h * (1.0 - a.abs() * 0.35)];
                ink.line(
                    &[[x, y + f.pen], [x + a * h * 0.3, y - h * 0.5], tip],
                    f.pen * 0.9,
                    INK,
                    pen,
                );
            }
        } else {
            // a stone of many sides, fitted as the road's are, half sunk in the bank
            let r = k * g.range(0.07, 0.12);
            let n = 6;
            let mut rim: Vec<[f32; 2]> = (0..n)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / (n - 1) as f32);
                    let rr = r * g.range(0.8, 1.1);
                    [x + rr * a.cos() * 1.3, y + k * 0.05 + rr * a.sin() * 0.8]
                })
                .collect();
            ink.fill(&rim, PAPER);
            rim.push(rim[0]);
            ink.line(&rim, f.pen * 1.3, INK, pen);
        }
        // the bank's hatching, short strokes down its face
        for j in 0..3 {
            let hx = x + j as f32 * cell * 0.3;
            let hy = wave(hx) + k * 0.06;
            ink.line(
                &[[hx, hy], [hx - k * 0.03, hy + k * 0.12]],
                f.pen * 0.6,
                INK,
                pen,
            );
        }
    }
}
