//! The things a stone is as big as, torn from paper at the stone's own scale: TORRO's hailstone sizes
//! (the Tornado and Storm Research Organisation's scale, SOURCES.md), from a pea to a grapefruit, things
//! anyone knows on sight. Each is a few torn pieces laid one on another, as the stones are.

use crate::paper::{self, Lumps, Piece};
use toy_kit::paint::Painter;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Pea,
    Grape,
    Walnut,
    Golf,
    Egg,
    Tennis,
    Orange,
    Grapefruit,
}

/// Each thing, the smallest stone (diameter, cm) TORRO sizes by it, and how big it is drawn (cm across).
pub const THINGS: [(Thing, f64, f64); 8] = [
    (Thing::Pea, 0.5, 0.75),
    (Thing::Grape, 1.6, 1.8),
    (Thing::Walnut, 2.1, 2.6),
    (Thing::Golf, 4.1, 4.3),
    (Thing::Egg, 5.1, 4.6),
    (Thing::Tennis, 6.1, 6.6),
    (Thing::Orange, 7.6, 8.0),
    (Thing::Grapefruit, 9.1, 9.8),
];

/// Which step of the chart a stone of diameter `d` (cm) has reached (0, a pea, for less).
pub fn step(d: f64) -> usize {
    THINGS.iter().rposition(|t| t.1 <= d + 1e-6).unwrap_or(0)
}

/// The thing of a step, and its drawn diameter (cm).
pub fn of(step: usize) -> (Thing, f64) {
    let t = THINGS[step.min(THINGS.len() - 1)];
    (t.0, t.2)
}

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// `thing` torn from paper, centred at `c` (pixels), `r` its radius (pixels), `lift` (pixels) how far it
/// is held off the cloth, `a` its opacity.
pub fn draw(p: &mut Painter, thing: Thing, c: [f32; 2], r: f32, lift: f32, a: f32) {
    let r = r.max(2.5);
    let lumps = Lumps::of(thing as u32 * 17 + 3);
    let sh = 1.2 + lift;
    let c = [c[0] - lift * 0.5, c[1] - lift * 0.7];
    match thing {
        Thing::Pea => {
            let pc = Piece::round(c, r, 0.04, 0);
            paper::lay(p, &lumps, &pc, rgba([0.40, 0.62, 0.20], a), sh);
            dot(p, c, r, [-0.35, -0.35], 0.28, [0.80, 0.92, 0.55], a);
        }
        Thing::Grape => {
            let mut pc = Piece::round(c, r, 0.03, 0);
            pc.squash = [0.86, 1.0];
            paper::lay(p, &lumps, &pc, rgba([0.42, 0.18, 0.40], a), sh);
            // its bloom, and its stem
            dot(p, c, r, [-0.3, -0.35], 0.3, [0.70, 0.56, 0.74], a);
            p.line(
                [c[0], c[1] - r * 0.95],
                [c[0] + r * 0.18, c[1] - r * 1.35],
                (r * 0.08).max(0.7),
                0.6,
                rgba([0.40, 0.30, 0.16], a),
            );
        }
        Thing::Walnut => {
            let mut pc = Piece::round(c, r, 0.12, 0);
            pc.squash = [0.92, 1.0];
            paper::lay(p, &lumps, &pc, rgba([0.66, 0.48, 0.28], a), sh);
            // its seam down the middle and the shell's wrinkles, torn darker strips
            let dark = rgba([0.42, 0.28, 0.14], a);
            p.line(
                [c[0], c[1] - r * 0.92],
                [c[0], c[1] + r * 0.92],
                (r * 0.06).max(0.6),
                0.6,
                dark,
            );
            for i in 0..6 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let y = c[1] + r * (-0.6 + 0.24 * (i / 2) as f32 * 2.2);
                let x0 = c[0] + side * r * 0.2;
                p.line(
                    [x0, y],
                    [x0 + side * r * 0.45, y + r * 0.12],
                    (r * 0.045).max(0.5),
                    0.6,
                    dark,
                );
            }
        }
        Thing::Golf => {
            let pc = Piece::round(c, r, 0.0, 0);
            paper::lay(p, &lumps, &pc, rgba([0.97, 0.97, 0.95], a), sh);
            for i in 0..19 {
                let t = i as f32 * 2.399;
                let d = r * 0.75 * ((i as f32 + 0.5) / 19.0).sqrt();
                p.disc(
                    [c[0] + t.cos() * d, c[1] + t.sin() * d],
                    r * 0.075,
                    0.8,
                    rgba([0.76, 0.76, 0.74], a),
                );
            }
        }
        Thing::Egg => {
            // taller than it is wide, and broader below
            let mut pc = Piece::round([c[0], c[1] + r * 0.12], r, 0.0, 0);
            pc.squash = [0.82, 1.08];
            paper::lay(p, &lumps, &pc, rgba([0.88, 0.72, 0.52], a), sh);
            let mut top = Piece::round([c[0], c[1] - r * 0.25], r * 0.72, 0.0, 1);
            top.squash = [0.94, 1.1];
            paper::tear(p, &lumps, &top, rgba([0.88, 0.72, 0.52], a));
            dot(p, c, r, [-0.3, -0.45], 0.2, [0.98, 0.92, 0.80], a);
        }
        Thing::Tennis => {
            let pc = Piece::round(c, r, 0.02, 0);
            paper::lay(p, &lumps, &pc, rgba([0.82, 0.88, 0.26], a), sh);
            seam(p, c, r, rgba([0.98, 0.98, 0.94], a));
        }
        Thing::Orange => {
            let pc = Piece::round(c, r, 0.03, 0);
            paper::lay(p, &lumps, &pc, rgba([0.94, 0.54, 0.12], a), sh);
            pits(p, c, r, [0.82, 0.42, 0.08], a);
            leaf(p, c, r, a);
        }
        Thing::Grapefruit => {
            let pc = Piece::round(c, r, 0.03, 0);
            paper::lay(p, &lumps, &pc, rgba([0.96, 0.80, 0.42], a), sh);
            pits(p, c, r, [0.88, 0.64, 0.30], a);
            dot(p, c, r, [0.3, 0.3], 0.35, [0.94, 0.62, 0.46], a * 0.5);
        }
    }
}

/// A round patch of `col` at `o` (shares of `r` from the centre), `k` of `r` across.
fn dot(p: &mut Painter, c: [f32; 2], r: f32, o: [f32; 2], k: f32, col: [f32; 3], a: f32) {
    p.disc(
        [c[0] + o[0] * r, c[1] + o[1] * r],
        r * k,
        r * k * 0.6,
        rgba(col, 0.6 * a),
    );
}

/// A tennis ball's seam: two white curves, each bowing in from a side.
fn seam(p: &mut Painter, c: [f32; 2], r: f32, col: [f32; 4]) {
    for side in [-1.0f32, 1.0] {
        let mut prev = None;
        for i in 0..13 {
            let t = (i as f32 / 12.0 - 0.5) * 2.4;
            let o = [
                c[0] + side * r * (1.05 - 0.55 * t.cos()),
                c[1] + r * 0.80 * t.sin(),
            ];
            if let Some(q) = prev {
                p.line(q, o, (r * 0.06).max(0.6), 0.6, col);
            }
            prev = Some(o);
        }
    }
}

/// A citrus peel's pores.
fn pits(p: &mut Painter, c: [f32; 2], r: f32, col: [f32; 3], a: f32) {
    for i in 0..26 {
        let t = i as f32 * 2.399;
        let d = r * 0.82 * ((i as f32 + 0.5) / 26.0).sqrt();
        p.disc(
            [c[0] + t.cos() * d, c[1] + t.sin() * d],
            (r * 0.03).max(0.5),
            0.6,
            rgba(col, a),
        );
    }
}

/// An orange's stalk and leaf.
fn leaf(p: &mut Painter, c: [f32; 2], r: f32, a: f32) {
    let top = [c[0] + r * 0.05, c[1] - r * 0.96];
    p.disc(top, r * 0.07, 0.6, rgba([0.36, 0.30, 0.12], a));
    let mut l = Piece::round([top[0] + r * 0.28, top[1] - r * 0.12], r * 0.22, 0.0, 2);
    l.squash = [1.4, 0.55];
    paper::tear(p, &Lumps::of(5), &l, rgba([0.20, 0.46, 0.18], a));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stone_is_sized_by_the_biggest_thing_it_reaches() {
        assert_eq!(of(step(0.3)).0, Thing::Pea);
        assert_eq!(of(step(1.7)).0, Thing::Grape);
        assert_eq!(of(step(4.5)).0, Thing::Golf);
        assert_eq!(of(step(12.0)).0, Thing::Grapefruit);
    }
}
