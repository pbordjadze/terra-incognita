//! The set itself: the miombo modelled in plasticine, clay on clay. Each tree's trunk is rolled clay over
//! a wire, its bark scored along it with a comb; its branches thinner strands; its crown leaves pressed out
//! one by one between finger and thumb (greens, and a few kneaded red, as the miombo's new leaves come in
//! red); the trees further back are flatter, simpler, hazed toward the sky's clay; Mecula's dome is a
//! smoothed lump; the clouds are white clay pinched off and pressed onto the sky; the sun a disc pressed
//! flat with the thumb. The floor's fallen leaves are pressed clay, the grass at the front rolled strands.

use crate::hunt::{tree, tree_at, unit, Tree};
use crate::pieces::{Mat, Shape};
use crate::view::{turn, Pen};

pub const TRUNK: [f32; 4] = [0.36, 0.25, 0.18, 1.0];
pub const WIRE: [f32; 4] = [0.3, 0.21, 0.15, 1.0];
const LEAVES: [[f32; 4]; 5] = [
    [0.36, 0.55, 0.2, 1.0],
    [0.24, 0.46, 0.2, 1.0],
    [0.52, 0.62, 0.24, 1.0],
    [0.3, 0.5, 0.28, 1.0],
    [0.46, 0.5, 0.18, 1.0],
];
/// a second clay kneaded in (a streak's colour)
const RUST: [f32; 4] = [0.62, 0.34, 0.16, 0.9];
const NEW_RED: [f32; 4] = [0.78, 0.2, 0.14, 1.0];

/// The sky board's clay: the sun's disc on its arc and the clouds, at the back of the set.
pub fn sky(pen: &mut Pen, sun: [f64; 2], hour: f64) {
    let v = pen.v;
    let px = v.size[0] / v.s;
    let keep = (pen.k, pen.shadow.take());
    pen.k = 1.0;
    // the sun: a disc of clay pressed onto the sky
    let at = [v.x_of(sun[0]), (v.ground - sun[1]) / v.s];
    let r = px * 0.075;
    pen.put(
        at,
        [r, r],
        hour * 0.4,
        Shape::Cap,
        Mat::Disc,
        7,
        [0.95, 0.74, 0.3, 1.0],
        [0.86, 0.32, 0.16, 0.8],
    );
    // clouds: white clay pinched off in lumps and pressed onto the sky, moved a hair now and then
    for i in 0..4 {
        let fi = i as f64;
        let cx = v.x_of(v.size[0] * (0.1 + 0.27 * fi + 0.04 * (hour * 0.05 + fi).sin()));
        let cy = (v.ground - v.size[1] * (0.17 + 0.07 * ((fi * 1.7).sin()))) / v.s;
        for j in 0..5 {
            let fj = j as f64;
            let w = px * (0.06 + 0.025 * ((fi * 3.1 + fj * 1.3).sin().abs()));
            pen.put(
                [
                    cx + (fj - 2.0) * w * 0.8,
                    cy + 0.25 * w * ((fj * 2.3 + fi).sin()),
                ],
                [w, w * 0.55],
                0.0,
                Shape::Tuft,
                Mat::Puff,
                (i * 7 + j) as u32,
                [0.97, 0.95, 0.9, 1.0],
                [0.0; 4],
            );
        }
    }
    pen.k = keep.0;
    pen.shadow = keep.1;
}

/// Mecula, the reserve's mountain, a smoothed lump of blue-grey clay far back.
pub fn mountain(pen: &mut Pen) {
    pen.k = 0.16;
    let (lo, hi) = pen.v.span(pen.k);
    let step = 150.0;
    let first = (lo / step).floor() as i64 - 1;
    for i in first..=((hi / step).ceil() as i64 + 1) {
        let x = i as f64 * step + 40.0 * unit(3, i, 1);
        let w = 22.0 + 12.0 * unit(3, i, 2);
        let tall = 8.0 + 3.0 * unit(3, i, 3);
        let col = [0.5, 0.56, 0.66, 1.0];
        pen.put(
            [x, 0.0],
            [w, tall],
            0.0,
            Shape::Ellipse,
            Mat::Sleek,
            i as u32,
            col,
            RUST,
        );
        pen.put(
            [x + w * 0.55, -2.0],
            [w * 0.5, tall * 0.55],
            0.0,
            Shape::Ellipse,
            Mat::Sleek,
            i as u32 + 17,
            [0.45, 0.5, 0.6, 1.0],
            RUST,
        );
    }
    // the back of the floor: clay laid up to the sky board, over the mountain's foot
    let mid = 0.5 * (lo + hi);
    pen.put(
        [mid, -30.0],
        [(hi - lo) * 0.6 + 10.0, 30.0],
        0.0,
        Shape::Box,
        Mat::Combed,
        5,
        [0.66, 0.56, 0.4, 1.0],
        [0.0; 4],
    );
}

/// A row of far trees at depth `k`, simpler, hazed toward the sky.
pub fn far_trees(pen: &mut Pen, k: f64, seed: u32, haze: [f32; 4]) {
    pen.k = k;
    let (lo, hi) = pen.v.span(k);
    let a = tree_at(seed, lo) - 1;
    let b = tree_at(seed, hi) + 1;
    for i in a..=b {
        let t = tree(seed, i);
        let x = t.x + 2.0 * unit(seed, i, 21);
        let trunk = blend(TRUNK, haze, 0.35);
        pen.rod(
            [x, 0.0],
            [x + t.lean, t.fork],
            0.2,
            Mat::Clay,
            t.seed,
            trunk,
        );
        for j in 0..3 {
            let s = j as f64 - 1.0;
            let tip = [x + t.lean + s * t.half * 0.7, t.top - 0.8];
            pen.rod(
                [x + t.lean, t.fork],
                tip,
                0.07,
                Mat::Clay,
                t.seed.wrapping_add(j),
                trunk,
            );
        }
        for j in 0..22 {
            let u = unit(seed, i, 30 + j) - 0.5;
            let c = [
                x + t.lean + u * 2.0 * t.half,
                t.top - 0.6 - 0.9 * u * u + 0.6 * unit(seed, i, 60 + j),
            ];
            let col = blend(LEAVES[(j as usize + i as usize) % 5], haze, 0.45);
            pen.put(
                c,
                [0.5, 0.2],
                (unit(seed, i, 40 + j) - 0.5) * 1.2,
                Shape::Leaf,
                Mat::Clay,
                t.seed.wrapping_add(j),
                col,
                [0.0; 4],
            );
        }
    }
}

fn blend(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
        a[3],
    ]
}

/// The trail's own trees, each modelled over its wire.
pub fn trees(pen: &mut Pen, seed: u32, mut each: impl FnMut(&mut Pen, &Tree)) {
    pen.k = 1.0;
    let (lo, hi) = pen.v.span(1.0);
    let a = tree_at(seed, lo - 5.0);
    let b = tree_at(seed, hi + 5.0);
    for i in a..=b {
        let t = tree(seed, i);
        trunk(pen, &t);
        each(pen, &t);
        crown(pen, &t);
    }
}

fn trunk(pen: &mut Pen, t: &Tree) {
    // clay rolled onto the wire in lengths, each a little thicker or thinner than the last, scored along
    let n = 3;
    for j in 0..n {
        let u0 = j as f64 / n as f64;
        let u1 = ((j + 1) as f64 / n as f64 + 0.08).min(1.0);
        let r = 0.27 - 0.07 * u0 + 0.03 * (unit(t.seed, j, 1) - 0.5);
        let a = [t.x + t.lean * u0, t.fork * u0];
        let b = [t.x + t.lean * u1, t.fork * u1 + 0.05];
        let shade = 0.9 + 0.2 * unit(t.seed, j, 2) as f32;
        let col = [TRUNK[0] * shade, TRUNK[1] * shade, TRUNK[2] * shade, 1.0];
        pen.rod(a, b, r, Mat::Combed, t.seed.wrapping_add(j as u32), col);
    }
    // the foot: clay pushed out over the floor
    pen.put(
        [t.x, 0.12],
        [0.34, 0.16],
        0.0,
        Shape::Ellipse,
        Mat::Rolled,
        t.seed,
        TRUNK,
        [0.0; 4],
    );
}

/// The branches and the flat umbrella of leaves.
fn crown(pen: &mut Pen, t: &Tree) {
    let fork = [t.x + t.lean, t.fork];
    let limbs = 3 + (unit(t.seed, 0, 70) * 2.99) as i64;
    for j in 0..limbs {
        let s = (j as f64 + 0.5) / limbs as f64 * 2.0 - 1.0;
        let mid = [
            fork[0]
                + s * t.half * (0.3 + 0.35 * unit(t.seed, j, 71))
                + 0.35 * (unit(t.seed, j, 72) - 0.5),
            t.fork + (t.top - t.fork) * (0.35 + 0.3 * unit(t.seed, j, 3)),
        ];
        let tip = [fork[0] + s * t.half * 0.85, t.top - 0.6];
        pen.rod(
            fork,
            mid,
            0.085,
            Mat::Coil,
            t.seed.wrapping_add(j as u32),
            WIRE,
        );
        pen.rod(
            mid,
            tip,
            0.05,
            Mat::Coil,
            t.seed.wrapping_add(9 + j as u32),
            WIRE,
        );
        let twig = [tip[0] + s * 0.7, tip[1] + 0.35];
        pen.rod(
            mid,
            twig,
            0.03,
            Mat::Coil,
            t.seed.wrapping_add(19 + j as u32),
            WIRE,
        );
    }
    // a bare branch out of each side of the crown, where a bird sits to be seen
    for side in [-1.0, 1.0] {
        let p = crate::hunt::perch(t.seed_trail, t.i, side);
        let root = [p[0] - side * 1.1, p[1] + 0.55];
        pen.rod(
            root,
            [p[0] + side * 0.3, p[1] - 0.04],
            0.032,
            Mat::Coil,
            t.seed.wrapping_add(31),
            WIRE,
        );
    }
    // leaves in clumps along the top, flat-topped as the miombo's are
    let clumps = 7;
    for c in 0..clumps {
        let u = c as f64 / (clumps - 1) as f64 * 2.0 - 1.0;
        let cx = fork[0] + u * t.half * 0.95;
        let cy = t.top - 0.55 - 0.35 * u * u;
        for l in 0..8 {
            let key = c * 16 + l;
            let r0 = unit(t.seed, key, 50);
            let r1 = unit(t.seed, key, 51);
            let r2 = unit(t.seed, key, 52);
            let p = [cx + (r0 - 0.5) * 1.5, cy + (r1 - 0.5) * 0.9];
            let red = unit(t.seed, key, 53) < 0.025;
            let flush = !red && unit(t.seed, key, 54) < 0.14;
            let (mat, col, col2) = if red {
                (Mat::Marbled, NEW_RED, [0.92, 0.5, 0.3, 0.8])
            } else if flush {
                (Mat::Marbled, [0.62, 0.3, 0.18, 1.0], RUST)
            } else {
                (Mat::Clay, LEAVES[(key as usize) % 5], RUST)
            };
            pen.put(
                p,
                [0.36, 0.12],
                (r2 - 0.5) * 1.4,
                Shape::Leaf,
                mat,
                t.seed.wrapping_add(key as u32),
                col,
                col2,
            );
        }
    }
}

/// The crowns' shadows on the floor, thrown by the lamp: soft, broken where the leaves part.
pub fn floor_shade(pen: &mut Pen, seed: u32, dx: f64, a: f32) {
    let keep = pen.shadow.take();
    let (lo, hi) = pen.v.span(1.0);
    let blur = (14.0 * pen.v.ppp) as f32;
    for i in tree_at(seed, lo - 6.0)..=tree_at(seed, hi + 6.0) {
        let t = tree(seed, i);
        for j in 0..5 {
            pen.k = 1.0 + 0.12 * unit(t.seed, j, 80);
            let u = (j as f64 - 2.0) / 2.0;
            pen.put(
                [t.x + t.lean + dx + u * t.half * 0.8, 0.02],
                [t.half * (0.35 + 0.2 * unit(t.seed, j, 81)), 0.12],
                0.0,
                Shape::Ellipse,
                Mat::Shadow,
                j as u32,
                [0.0, 0.0, 0.0, a],
                [0.0, 0.0, 0.0, blur],
            );
        }
    }
    pen.k = 1.0;
    pen.shadow = keep;
}

/// Pressed clay on the floor: fallen leaves.
pub fn litter(pen: &mut Pen, seed: u32) {
    pen.k = 1.0;
    let (lo, hi) = pen.v.span(1.0);
    let step = 0.55;
    let a = (lo / step).floor() as i64;
    let b = (hi / step).ceil() as i64;
    for i in a..=b {
        let x = i as f64 * step + 0.4 * unit(seed ^ 77, i, 1);
        let col = blend(
            LEAVES[(i.rem_euclid(5)) as usize],
            [0.62, 0.48, 0.3, 1.0],
            0.45 + 0.3 * unit(seed ^ 77, i, 2) as f32,
        );
        pen.k = 1.0 + 0.22 * unit(seed ^ 77, i, 5);
        pen.put(
            [x, 0.03],
            [0.16 + 0.08 * unit(seed ^ 77, i, 6), 0.05],
            (unit(seed ^ 77, i, 4) - 0.5) * 0.6,
            Shape::Leaf,
            Mat::Clay,
            i as u32,
            col,
            RUST,
        );
    }
}

/// The front of the set: tufts of rolled clay grass, nearer than the trail, sliding past fastest.
pub fn grass(pen: &mut Pen, seed: u32) {
    tufts(pen, seed, 1.28, 0.6, 1.0);
}

/// Tufts of grass, strands of clay stuck in the floor at depth `k`, `step` apart on the whole, `size`
/// times as tall.
pub fn tufts(pen: &mut Pen, seed: u32, k: f64, step: f64, size: f64) {
    pen.k = k;
    let (lo, hi) = pen.v.span(pen.k);
    let seed = seed ^ (k * 1000.0) as u32;
    let a = (lo / step).floor() as i64 - 1;
    let b = (hi / step).ceil() as i64 + 1;
    for i in a..=b {
        if unit(seed ^ 91, i, 3) < 0.35 {
            continue;
        }
        let x = i as f64 * step + 0.9 * unit(seed ^ 91, i, 1);
        let base = if k > 1.0 {
            -0.25 - 0.55 * unit(seed ^ 91, i, 2)
        } else {
            0.0
        };
        let tall = (0.6 + 0.8 * unit(seed ^ 91, i, 4)) * size;
        for j in 0..7 {
            let s = (j as f64 - 3.0) / 3.0;
            let len = tall * (0.55 + 0.45 * unit(seed ^ 91, i, 10 + j));
            let lean = s * 0.35 + 0.1 * (unit(seed ^ 91, i, 20 + j) - 0.5);
            let tip = [x + lean * len, base + len];
            let mid = [(x + tip[0]) * 0.5, (base + tip[1]) * 0.5];
            let shade = 0.85 + 0.25 * unit(seed ^ 91, i, 30 + j) as f32;
            pen.put(
                mid,
                [len * 0.5, 0.035 * size.max(0.6)],
                turn([tip[0] - x, tip[1] - base]),
                Shape::Leaf,
                Mat::Coil,
                (i * 8 + j as i64) as u32,
                [0.8 * shade, 0.66 * shade, 0.32 * shade, 1.0],
                [0.0; 4],
            );
        }
    }
}
