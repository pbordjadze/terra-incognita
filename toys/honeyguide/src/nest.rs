//! The bees' nest in its tree, and the work there, in the stuff of the rest: a hole of black inner tube
//! in the trunk, its bark cut back to pale cork as the axe goes in; bees of painted seed on fine wire, as
//! a stop-motion swarm is held up between frames; the bundle of twigs and green tin hoisted on its pole,
//! its fire orange cellophane, its smoke cotton wool pulled out tuft by tuft; the combs cut sponge, their
//! honey resin.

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
    pub t: f64,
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
            Mat::Wood,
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
        Mat::Rubber,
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
                Mat::Sponge,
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
        let a = TAU * r0 + n.t * speed * (0.6 + r1);
        let r = reach * (0.35 + 0.65 * r1) * (1.0 + 0.15 * (n.t * 3.0 + r0 * 9.0).sin());
        let p = [h[0] + a.cos() * r * 1.3, h[1] + a.sin() * r * 0.8 + 0.1];
        // the fine wire that holds each one up from the trunk
        pen.rod(h, p, 0.004, Mat::Wire, 300 + i, [0.3, 0.3, 0.28, 0.55]);
        pen.put(
            p,
            [0.035, 0.022],
            a,
            Shape::Ellipse,
            Mat::Paint,
            400 + i,
            [0.62, 0.42, 0.12, 1.0],
            [0.0; 4],
        );
        pen.put(
            [p[0] - 0.012, p[1]],
            [0.01, 0.021],
            a,
            Shape::Box,
            Mat::Paint,
            500 + i,
            [0.12, 0.08, 0.05, 1.0],
            [0.0; 4],
        );
        let flick = if (n.t * 24.0) as u32 % 2 == 0 {
            0.5
        } else {
            -0.5
        };
        pen.put(
            [p[0], p[1] + 0.03],
            [0.03, 0.015],
            flick,
            Shape::Leaf,
            Mat::Cello,
            600 + i,
            [0.9, 0.95, 1.0, 0.5],
            [1.0, 1.0, 1.0, 1.0],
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
                Mat::Wire,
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
                Mat::Tin,
                710 + i,
                [0.3, 0.42, 0.18, 1.0],
                [0.5, 0.3, 0.15, 0.8],
            );
        }
        // the fire: orange cellophane, crumpled a new way each frame
        let frame = (n.t * 12.0) as u32;
        for i in 0..3 {
            let j = mix(frame.wrapping_add(i * 977)) as f64 / u32::MAX as f64;
            pen.put(
                [b[0] + (i as f64 - 1.0) * 0.07, b[1] + 0.12 + 0.05 * j],
                [0.15 + 0.06 * j, 0.06],
                std::f64::consts::FRAC_PI_2 + (j - 0.5) * 0.5,
                Shape::Leaf,
                Mat::Cello,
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
    let first = ((n.t - life) / born).floor() as i64;
    let last = (n.t / born).floor() as i64;
    for k in first..=last {
        let age = n.t - k as f64 * born;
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
        let w = 0.2 + 0.6 * u;
        let a = (0.35 + level).min(1.0) as f32 * (1.0 - u * u) as f32 * 0.95;
        pen.put(
            p,
            [w, w * 0.75],
            r * 3.0,
            Shape::Tuft,
            Mat::Cotton,
            800 + (k.rem_euclid(97)) as u32,
            [0.86, 0.85, 0.82, a],
            [0.0; 4],
        );
    }
}

/// The comb drawn out, then laid on the stub for the bird: honey dripping off it in beads of resin.
pub fn comb(pen: &mut Pen, n: &NestLook) {
    let Some(age) = n.open else {
        return;
    };
    // the wax, left for the bird on a stub of branch
    let w = n.wax;
    pen.put(
        w,
        [0.17, 0.09],
        -0.08,
        Shape::Box,
        Mat::Sponge,
        910,
        WAX,
        [0.9, 0.64, 0.2, (0.04 * pen.v.s) as f32],
    );
    pen.rod(
        [w[0] - 0.95, w[1] - 0.2],
        [w[0] + 0.25, w[1] - 0.1],
        0.035,
        Mat::Wire,
        911,
        [0.22, 0.2, 0.18, 1.0],
    );
    drips(pen, [w[0] + 0.05, w[1] - 0.09], age, 2);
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
            Mat::Honey,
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
        let s = mix((i as u32 * 7919).wrapping_add((n.chop_t * 10.0) as u32));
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
            Mat::Wood,
            1000 + i,
            CORK,
            [0.0; 4],
        );
    }
}
