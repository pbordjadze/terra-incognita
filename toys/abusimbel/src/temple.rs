//! The background painting: the passage we stand in, its walls cut with reliefs, and the sanctuary beyond
//! it with its bench, painted once in gouache on a board the size of the screen, as a 1930s studio painted
//! a background to lie under its cels. The gods' thrones are painted on it (`gods.rs`); the gods are cels.

use crate::brush::Brush;
use crate::gods;
use crate::sun::{BACK, ROOMS};
use crate::view::{View, EYE};

/// The nearest the painting comes to the eye (m).
const NEAR: f64 = EYE[2] + 0.3;

/// The passage and the sanctuary.
const P: usize = 6;
const S: usize = 7;

/// Paints the whole background into `b`.
pub fn paint(b: &mut Brush, v: &View) {
    let sr = ROOMS[S];
    // the sanctuary first, the passage's walls over its edges
    let z1 = BACK;
    let quad = |pts: [[f64; 3]; 4]| pts.map(|p| v.at(p));
    // its ceiling, floor, side walls and back wall
    b.fill(
        &quad([
            [-sr.hw, sr.h, sr.z0],
            [sr.hw, sr.h, sr.z0],
            [sr.hw, sr.h, z1],
            [-sr.hw, sr.h, z1],
        ]),
        0.22,
        0.3,
        5.0,
    );
    b.fill(
        &quad([
            [-sr.hw, 0.0, z1],
            [sr.hw, 0.0, z1],
            [sr.hw, 0.0, sr.z0],
            [-sr.hw, 0.0, sr.z0],
        ]),
        0.36,
        0.42,
        5.0,
    );
    for s in [-1.0, 1.0] {
        b.fill(
            &quad([
                [s * sr.hw, 0.0, sr.z0],
                [s * sr.hw, sr.h, sr.z0],
                [s * sr.hw, sr.h, z1],
                [s * sr.hw, 0.0, z1],
            ]),
            0.34,
            0.4,
            4.0,
        );
    }
    b.fill(
        &quad([
            [-sr.hw, sr.h, z1],
            [sr.hw, sr.h, z1],
            [sr.hw, 0.0, z1],
            [-sr.hw, 0.0, z1],
        ]),
        0.38,
        0.5,
        4.0,
    );
    // the bench the gods sit on
    b.fill(
        &quad([
            [-2.05, 0.46, 59.0],
            [2.05, 0.46, 59.0],
            [2.05, 0.0, 59.0],
            [-2.05, 0.0, 59.0],
        ]),
        0.52,
        0.46,
        3.0,
    );
    let e = [v.at([-2.05, 0.46, 59.0]), v.at([2.05, 0.46, 59.0])];
    b.line(e[0], e[1], 1.6, 0.2);
    winged_disc(b, v);
    gods::thrones(b, v);

    passage(b, v);
}

/// Carved on the back wall over the gods: the sun's disc with a vulture's wings spread either side, feather
/// by feather, as Egyptian temples carve it over their doors (ours, here, in the cartoon's hand).
fn winged_disc(b: &mut Brush, v: &View) {
    let z = BACK - 0.01;
    let (cy, cx) = (3.4, 0.0);
    let k = v.scale(z) as f32;
    let c = v.at([cx, cy, z]);
    for s in [-1.0, 1.0] {
        // the wing: a long curved band, its feathers hanging from it
        let mut x = 0.2;
        while x < 1.95 {
            let droop = 0.06 * (x / 1.95) * (x / 1.95);
            let top = cy + 0.08 - droop;
            let len = 0.42 - 0.12 * (x / 1.95);
            let a = v.at([s * x, top, z]);
            let e = v.at([s * (x + 0.07), top - len, z]);
            b.p.line(a, e, 0.05 * k + 1.2 * b.ppp, 0.8, [0.2, 0.0, 0.0, 1.0]);
            b.p.line(a, e, 0.05 * k, 0.8, [0.5, 0.0, 0.0, 1.0]);
            x += 0.13;
        }
        let w0 = v.at([s * 0.2, cy + 0.1, z]);
        let w1 = v.at([s * 1.95, cy + 0.03, z]);
        b.p.line(w0, w1, 0.06 * k + 1.2 * b.ppp, 0.8, [0.2, 0.0, 0.0, 1.0]);
        b.p.line(w0, w1, 0.06 * k, 0.8, [0.56, 0.0, 0.0, 1.0]);
        // the cobras either side of the disc
        b.dot(v.at([s * 0.24, cy - 0.12, z]), 0.05 * k, 0.46);
    }
    b.dot(c, 0.2 * k + 1.5 * b.ppp, 0.2);
    b.dot(c, 0.2 * k, 0.6);
}

/// The passage we stand in: floor, ceiling, its walls and their reliefs.
fn passage(b: &mut Brush, v: &View) {
    let pr = ROOMS[P];
    let quad = |pts: [[f64; 3]; 4]| pts.map(|p| v.at(p));
    // the passage: floor, ceiling, then its walls
    b.fill(
        &quad([
            [-pr.hw, 0.0, pr.z1],
            [pr.hw, 0.0, pr.z1],
            [pr.hw, 0.0, NEAR],
            [-pr.hw, 0.0, NEAR],
        ]),
        0.34,
        0.28,
        7.0,
    );
    b.fill(
        &quad([
            [-pr.hw, pr.h, NEAR],
            [pr.hw, pr.h, NEAR],
            [pr.hw, pr.h, pr.z1],
            [-pr.hw, pr.h, pr.z1],
        ]),
        0.16,
        0.24,
        7.0,
    );
    for s in [-1.0, 1.0] {
        b.fill(
            &quad([
                [s * pr.hw, pr.h, NEAR],
                [s * pr.hw, pr.h, pr.z1],
                [s * pr.hw, 0.0, pr.z1],
                [s * pr.hw, 0.0, NEAR],
            ]),
            0.4,
            0.36,
            6.0,
        );
        reliefs(b, v, s * pr.hw);
    }
    ceiling(b, v);
    // the corners where wall meets floor and ceiling, and the portal's edge, in a darker paint
    for s in [-1.0, 1.0] {
        let x = s * pr.hw;
        b.line(v.at([x, 0.0, NEAR]), v.at([x, 0.0, pr.z1]), 2.0, 0.2);
        b.line(v.at([x, pr.h, NEAR]), v.at([x, pr.h, pr.z1]), 2.0, 0.08);
        b.line(v.at([x, 0.0, pr.z1]), v.at([x, pr.h, pr.z1]), 2.4, 0.14);
    }
    b.line(
        v.at([-pr.hw, pr.h, pr.z1]),
        v.at([pr.hw, pr.h, pr.z1]),
        2.4,
        0.1,
    );
}

/// The passage's walls cut in sunk relief: two registers of figures making offerings, a band of
/// hieroglyphs over them, all suggested in a few strokes of a darker paint, as a cartoon's background does.
fn reliefs(b: &mut Brush, v: &View, x: f64) {
    let pr = ROOMS[P];
    for y in [0.35, 1.3, 2.25] {
        b.line(v.at([x, y, NEAR]), v.at([x, y, pr.z1]), 1.3, 0.24);
    }
    // the figures: a step along the wall each
    let mut z = NEAR + 0.4;
    let mut k = 0;
    while z < pr.z1 - 0.3 {
        for (base, tall) in [(0.36, 0.86), (1.31, 0.86)] {
            figure(b, v, x, z, base, tall, k);
        }
        // a column of glyphs between figures
        for j in 0..3 {
            let y = 2.35 + j as f64 * 0.12;
            let a = v.at([x, y, z + 0.1]);
            let c = v.at([x, y + 0.06, z + 0.22]);
            b.line(a, c, 1.1, 0.26);
        }
        z += 0.62;
        k += 1;
    }
}

/// One figure in sunk relief standing on the line at `base`, facing into the temple.
fn figure(b: &mut Brush, v: &View, x: f64, z: f64, base: f64, tall: f64, k: i32) {
    let p = |dz: f64, dy: f64| v.at([x, base + dy * tall, z + dz * tall]);
    let tone = 0.27;
    // legs, a striding pair
    b.line(p(0.12, 0.02), p(0.16, 0.42), 1.4, tone);
    b.line(p(0.28, 0.02), p(0.2, 0.42), 1.4, tone);
    // the kilt and body
    b.line(p(0.17, 0.42), p(0.18, 0.78), 1.8, tone);
    // the head
    let h = p(0.19, 0.86);
    let r = (v.scale(z) * 0.05 * tall) as f32;
    b.dot(h, r, tone);
    // arms held out with an offering, or raised in praise
    if k % 2 == 0 {
        b.line(p(0.18, 0.72), p(0.38, 0.62), 1.2, tone);
        b.line(p(0.38, 0.62), p(0.42, 0.7), 1.2, tone);
    } else {
        b.line(p(0.18, 0.72), p(0.34, 0.92), 1.2, tone);
        b.line(p(0.18, 0.72), p(0.3, 0.95), 1.2, tone);
    }
}

/// The passage's ceiling: a band of stars down the axis, as Egyptian ceilings were painted.
fn ceiling(b: &mut Brush, v: &View) {
    let pr = ROOMS[P];
    let mut z = NEAR + 0.2;
    let mut row = 0;
    while z < pr.z1 {
        for i in 0..5 {
            let x = -0.8 + i as f64 * 0.4 + if row % 2 == 0 { 0.0 } else { 0.2 };
            let c = [x, pr.h, z];
            // a five-pointed star, painted pale on the dark ceiling as the temples' ceilings have them
            let s = 0.09;
            let pc = v.at(c);
            for a in 0..5 {
                let th = (a as f64 * 72.0).to_radians();
                let pe = v.at([c[0] + s * th.sin(), c[1], c[2] - s * th.cos()]);
                b.line(pc, pe, 2.0, 0.46);
            }
        }
        z += 0.45;
        row += 1;
    }
}
