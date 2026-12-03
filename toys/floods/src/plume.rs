//! The two floods' water drawn on the strip in pen over the wash: the edge of each, red and dark, traced
//! as a contour wherever it stands this drawing (a front that can be watched coming down the river), and
//! the dark water hatched across in the pen's close strokes, as the film shades its black ground.

use crate::pen::Pen;
use crate::river::{River, NX, NY};
use crate::scene::Layout;

const RED_EDGE: [f32; 3] = [0.40, 0.12, 0.05];
const DARK_EDGE: [f32; 3] = [0.03, 0.04, 0.06];
const DARK_HATCH: [f32; 3] = [0.02, 0.03, 0.05];

/// A cell corner's place on the screen (cells' centres, the grid's edges reaching the picture's).
fn place(at: &Layout, i: f32, j: f32) -> [f32; 2] {
    let x = (i + 0.5) / NX as f32;
    let v = (j + 0.5) / NY as f32;
    at.on_river(x, v)
}

/// Traces where `f` crosses `level` (marching squares over the grid), in pen.
fn contour(
    pen: &mut Pen,
    at: &Layout,
    f: &dyn Fn(usize, usize) -> f32,
    level: f32,
    w: f32,
    c: [f32; 3],
) {
    for j in 0..NY - 1 {
        for i in 0..NX - 1 {
            let corners = [
                (i, j, f(i, j)),
                (i + 1, j, f(i + 1, j)),
                (i + 1, j + 1, f(i + 1, j + 1)),
                (i, j + 1, f(i, j + 1)),
            ];
            let mut hits = [[0.0f32; 2]; 4];
            let mut n = 0;
            for e in 0..4 {
                let (ia, ja, a) = corners[e];
                let (ib, jb, b) = corners[(e + 1) % 4];
                if (a >= level) != (b >= level) {
                    let t = (level - a) / (b - a);
                    hits[n] = place(
                        at,
                        ia as f32 + (ib as f32 - ia as f32) * t,
                        ja as f32 + (jb as f32 - ja as f32) * t,
                    );
                    n += 1;
                }
            }
            if n >= 2 {
                pen.stroke(hits[0], hits[1], w, c);
            }
            if n == 4 {
                pen.stroke(hits[2], hits[3], w, c);
            }
        }
    }
}

pub fn draw(pen: &mut Pen, at: &Layout, river: &River) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let red = |i, j| river.dye(i, j).0;
    let dark = |i, j| river.dye(i, j).1;
    contour(pen, at, &red, 0.62, 0.55 * k, RED_EDGE);
    // the dark water hatched: close slanted strokes, crossed where it is thickest
    for j in 0..NY {
        let v = (j as f32 + 0.5) / NY as f32;
        let sc = at.scale(v);
        for i in 0..NX {
            let d = dark(i, j);
            if d < 0.45 {
                continue;
            }
            let p = place(at, i as f32, j as f32);
            let l = 7.0 * u * sc;
            let strokes = if d > 0.8 { 3 } else { 2 };
            for s in 0..strokes {
                let o = [
                    p[0] + pen.rng.signed() * 6.0 * u * sc,
                    p[1] + pen.rng.signed() * 2.0 * u * sc,
                ];
                let dir = if s == 2 { -0.5 } else { 0.5 };
                pen.stroke(
                    [o[0] - l, o[1] + dir * l * 0.5],
                    [o[0] + l, o[1] - dir * l * 0.5],
                    (0.25 + 0.2 * sc) * k,
                    DARK_HATCH,
                );
            }
        }
    }
    contour(pen, at, &dark, 0.4, 0.9 * k, DARK_EDGE);
}
