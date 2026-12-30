//! The bees' nest in its tree, and the work there, in clay like the rest: a hole pressed into the trunk,
//! its bark cut back to pale wood as the axe goes in; bees, pellets of yellow and brown clay held up on
//! rigs hidden behind them and moved a hair each frame; the bundle of twigs and leaves hoisted on its
//! pole, its fire a flame of kneaded orange and yellow, swapped for the next one each frame; its smoke
//! grey clay pinched off lump by lump, each lump swelling as it rises and shrinking away (clay's
//! metamorphosis, a lump becoming the next); the combs slabs with their cells pressed in, the honey glossed
//! wet.

use crate::hunt::mix;
use crate::pieces::{Mat, Shape};
use crate::view::Pen;
use std::f64::consts::TAU;

pub struct NestLook {
    pub hole: [f64; 2],
    pub wax: [f64; 2],
    /// the bird has led toward it: its bees are out
    pub known: bool,
    pub smoke: f64,
    /// how far cut open (0..1), and since when it is open (seconds, if it is)
    pub cut: f64,
    pub open: Option<f64>,
    pub angry: bool,
    /// the burning bundle's place, while a hunter holds it up
    pub bundle: Option<[f64; 2]>,
    /// when the last cut was made (this phone's clock)
    pub chop_t: f64,
    /// this phone's clock (for its own cuts) and the shared one (for the bees, the fire and the smoke,
    /// so every phone shows them alike)
    pub t: f64,
    pub clock: f64,
}

const DARK: [f32; 4] = [0.07, 0.06, 0.05, 1.0];
const CORK: [f32; 4] = [0.72, 0.56, 0.38, 1.0];
const WAX: [f32; 4] = [0.96, 0.86, 0.5, 1.0];
const HONEY: [f32; 4] = [0.86, 0.52, 0.1, 0.95];

pub fn hole(pen: &mut Pen, n: &NestLook) {
    let h = n.hole;
    let open = n.open.is_some();
    let size = 0.1 + 0.12 * n.cut + if open { 0.08 } else { 0.0 };
    if n.cut > 0.0 || open {
        pen.put(
            h,
            [size + 0.06, size * 1.45 + 0.07],
            0.12,
            Shape::Ellipse,
            Mat::Kneaded,
            200,
            CORK,
            [0.0; 4],
        );
    }
    pen.put(
        h,
        [size, size * 1.6],
        0.0,
        Shape::Ellipse,
        Mat::Rolled,
        201,
        DARK,
        [0.0; 4],
    );
    if n.cut > 0.3 || open {
        // the combs inside, hanging, catching the light as the hole opens
        for i in 0..3 {
            let fi = i as f64 - 1.0;
            pen.put(
                [h[0] + fi * size * 0.5, h[1] + 0.02 - 0.04 * fi.abs()],
                [size * 0.24, size * 1.2],
                0.0,
                Shape::Box,
                Mat::Cells,
                202 + i,
                [0.92, 0.74, 0.3, 1.0],
                [0.74, 0.44, 0.08, (size * 0.2 * pen.v.s) as f32],
            );
        }
    }
}

/// The bees: on wires out of the hole, more and faster when angry, fewer as the smoke rises.
pub fn bees(pen: &mut Pen, n: &NestLook) {
    if !n.known && n.open.is_none() {
        return;
    }
    let calm = n.smoke.clamp(0.0, 1.0);
    let count = if n.angry {
        26
    } else if n.open.is_some() {
        4
    } else {
        (11.0 * (1.0 - 0.7 * calm)) as u32 + 2
    };
    let reach = if n.angry { 1.4 } else { 0.55 };
    let speed = if n.angry {
        2.6
    } else {
        0.9 * (1.0 - 0.6 * calm)
    };
    let h = n.hole;
    for i in 0..count {
        let s = mix(i.wrapping_mul(0x27d4_eb2d) ^ 0x1b56_c4e9);
        let r0 = (s & 0xffff) as f64 / 65535.0;
        let r1 = ((s >> 16) & 0xffff) as f64 / 65535.0;
        let a = TAU * r0 + n.clock * speed * (0.6 + r1);
        let r = reach * (0.35 + 0.65 * r1) * (1.0 + 0.15 * (n.clock * 3.0 + r0 * 9.0).sin());
        let p = [h[0] + a.cos() * r * 1.3, h[1] + a.sin() * r * 0.8 + 0.1];
        pen.put(
            p,
            [0.035, 0.022],
            a,
            Shape::Ellipse,
            Mat::Clay,
            400 + i,
            [0.62, 0.42, 0.12, 1.0],
            [0.0; 4],
        );
        pen.put(
            [p[0] - 0.012, p[1]],
            [0.01, 0.021],
            a,
            Shape::Box,
            Mat::Clay,
            500 + i,
            [0.12, 0.08, 0.05, 1.0],
            [0.0; 4],
        );
        let flick = if ((n.clock * 24.0) as u32).is_multiple_of(2) {
            0.5
        } else {
            -0.5
        };
        pen.put(
            [p[0], p[1] + 0.03],
            [0.03, 0.015],
            flick,
            Shape::Leaf,
            Mat::Sleek,
            600 + i,
            [0.86, 0.88, 0.86, 1.0],
            [0.0; 4],
        );
    }
}

/// The burning bundle on its pole: twigs and green leaves, cellophane flame, cotton smoke rising.
pub fn smoke(pen: &mut Pen, n: &NestLook) {
    let src = n.bundle.unwrap_or([n.hole[0] - 0.25, n.hole[1] - 0.35]);
    if let Some(b) = n.bundle {
        for i in 0..6 {
            let a = -0.9 + 0.36 * i as f64;
            pen.rod(
                b,
                [b[0] + 0.28 * a.sin(), b[1] - 0.25 * a.cos().abs() + 0.1],
                0.014,
                Mat::Coil,
                700 + i,
                [0.3, 0.24, 0.16, 1.0],
            );
        }
        for i in 0..4 {
            let a = 0.7 * (i as f64 - 1.5);
            pen.put(
                [b[0] + 0.14 * a, b[1] - 0.08],
                [0.12, 0.045],
                a,
                Shape::Leaf,
                Mat::Sleek,
                710 + i,
                [0.3, 0.42, 0.18, 1.0],
                [0.5, 0.3, 0.15, 0.8],
            );
        }
        // the fire: orange cellophane, crumpled a new way each frame
        let frame = (n.clock * 12.0) as u32;
        for i in 0..3 {
            let j = mix(frame.wrapping_add(i * 977)) as f64 / u32::MAX as f64;
            pen.put(
                [b[0] + (i as f64 - 1.0) * 0.07, b[1] + 0.12 + 0.05 * j],
                [0.15 + 0.06 * j, 0.06],
                std::f64::consts::FRAC_PI_2 + (j - 0.5) * 0.5,
                Shape::Leaf,
                Mat::Flame,
                720 + i,
                [0.98, 0.42, 0.08, 0.85],
                [1.0, 0.86, 0.3, 1.0],
            );
        }
    }
    let level = n.smoke.max(if n.bundle.is_some() { 0.35 } else { 0.0 });
    if level <= 0.01 {
        return;
    }
    // tufts pulled out one after another, each carried up and widening
    let born = 0.22;
    let life = 2.6;
    let first = ((n.clock - life) / born).floor() as i64;
    let last = (n.clock / born).floor() as i64;
    for k in first..=last {
        let age = n.clock - k as f64 * born;
        if !(0.0..life).contains(&age) {
            continue;
        }
        let s = mix(k as u32 ^ 0x5bd1_e995);
        let r = (s & 0xffff) as f64 / 65535.0;
        let u = age / life;
        let p = [
            src[0] + 0.25 * (r - 0.5) + 0.6 * u * (r - 0.3) + 0.15 * (age * 2.0 + r * 6.0).sin(),
            src[1] + 0.25 + 1.6 * u + 0.4 * u * u,
        ];
        // a lump swells as it rises, then is pinched smaller frame by frame until it is gone
        let grow = (u / 0.6).min(1.0);
        let shrink = ((1.0 - u) / 0.4).min(1.0);
        let w = (0.14 + 0.5 * grow) * shrink.sqrt() * (0.6 + 0.4 * level.min(1.0));
        let grey = 0.74 + 0.12 * r as f32;
        let a = 1.0f32;
        pen.put(
            p,
            [w, w * 0.75],
            r * 3.0,
            Shape::Tuft,
            Mat::Puff,
            800 + (k.rem_euclid(97)) as u32,
            [grey, grey * 0.98, grey * 0.95, a],
            [0.0; 4],
        );
    }
}

/// How much of the wax the bird has eaten (0..1), from how long the nest has been open: it comes down
/// to the wax a moment after the cut and takes it bite by bite.
pub fn eaten(age: f64) -> (f64, f64) {
    let bites = ((age - 2.4) * 1.4).max(0.0);
    let n = bites.floor();
    ((n * 0.08).min(0.4), bites - n)
}

/// The comb drawn out, then laid for the bird on a leaf on the stub below the hole, just ahead of where it
/// perches: a big slab of wax, its
/// cells catching the lamps, honey dripping off it, bitten smaller and squashed at each bite.
pub fn comb(pen: &mut Pen, n: &NestLook) {
    let Some(age) = n.open else {
        return;
    };
    let w = n.wax;
    pen.rod(
        [w[0] - 0.95, w[1] - 0.26],
        [w[0] + 1.25, w[1] - 0.2],
        0.07,
        Mat::Combed,
        911,
        [0.36, 0.25, 0.18, 1.0],
    );
    // the leaf it is laid on, pressed flat and veined with a knife
    let lay = (age / 0.6).min(1.0);
    pen.put(
        [w[0] + 0.72, w[1] - 0.12],
        [0.62 * lay, 0.2 * lay],
        -0.06,
        Shape::Leaf,
        Mat::Sleek,
        912,
        [0.3, 0.5, 0.2, 1.0],
        [0.48, 0.62, 0.26, 0.8],
    );
    let (gone, bite) = eaten(age);
    let squash = if gone > 0.0 && bite < 0.25 {
        1.0 - 0.3 * (std::f64::consts::PI * bite / 0.25).sin()
    } else {
        1.0
    };
    let hw = 0.44 * (1.0 - gone);
    pen.put(
        [w[0] + 1.18 - hw, w[1] - 0.17 + 0.19 * squash],
        [hw / squash.sqrt(), 0.19 * squash],
        -0.05,
        Shape::Box,
        Mat::Cells,
        910,
        WAX,
        [0.9, 0.64, 0.2, (0.05 * pen.v.s) as f32],
    );
    drips(pen, [w[0] + 0.8, w[1] - 0.12], age, 3);
    // a crumb of wax flicked off at each bite
    if gone > 0.0 && bite < 0.5 {
        for i in 0..3u32 {
            let fi = i as f64;
            let p = [
                w[0] + 1.18 - 2.0 * hw + 0.6 * bite * (fi - 0.8),
                w[1] + 0.1 + 0.5 * bite - 2.0 * bite * bite * fi,
            ];
            pen.put(
                p,
                [0.04, 0.03],
                fi,
                Shape::Shard,
                Mat::Cells,
                913 + i,
                WAX,
                [0.0; 4],
            );
        }
    }
}

pub fn drips(pen: &mut Pen, from: [f64; 2], age: f64, n: u32) {
    for i in 0..n {
        let period = 0.9 + 0.3 * i as f64;
        let ph = (age + 0.37 * i as f64) % period / period;
        let y = from[1] - 0.6 * ph * ph;
        let x = from[0] + 0.07 * (i as f64 - 1.0);
        pen.put(
            [x, y],
            [0.022, 0.032 + 0.02 * ph],
            0.0,
            Shape::Ellipse,
            Mat::Gloss,
            920 + i,
            HONEY,
            [0.0; 4],
        );
    }
}

/// Chips of bark flying off a cut.
pub fn chips(pen: &mut Pen, n: &NestLook) {
    let age = n.t - n.chop_t;
    if !(0.0..0.7).contains(&age) {
        return;
    }
    for i in 0..7 {
        let s = mix((i * 7919u32).wrapping_add((n.chop_t * 10.0) as u32));
        let r0 = (s & 0xffff) as f64 / 65535.0;
        let r1 = ((s >> 16) & 0xffff) as f64 / 65535.0;
        let vx = -1.4 + 2.8 * r0;
        let vy = 1.0 + 1.5 * r1;
        let p = [n.hole[0] + vx * age, n.hole[1] + vy * age - 4.9 * age * age];
        pen.put(
            p,
            [0.05, 0.03],
            age * 9.0 * (r0 - 0.5),
            Shape::Shard,
            Mat::Kneaded,
            1000 + i,
            CORK,
            [0.0; 4],
        );
    }
}
