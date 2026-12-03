//! The background, traced anew on every sheet as McCay's assistant traced his (`Pen` wanders a little
//! differently each time, so it boils): the morning sun over the lake, the Ssese islands low on the
//! horizon, the water ruled in lines that close up toward the horizon, a fishing boat, the shore at
//! Bukakata with its papyrus, the harvester in the shallows with her basket on its pole, the kungu cakes
//! drying on a mat; and the sheet's registration crosses and its number in the corner.

use crate::ink::{Pen, Sheet};
use std::f64::consts::{PI, TAU};

/// How near the shore's edge is (m) and where the harvester stands (m across, m out).
pub const SHORE: f64 = 4.2;
pub const HARVESTER: [f64; 2] = [-0.9, 5.2];

/// What moves in the background on this drawing.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    pub boat: [f64; 3],
    /// the basket's mouth (px), or none when it rests
    pub basket: Option<[f64; 2]>,
    pub cakes: u32,
    /// the drawing's number
    pub number: i64,
    pub t: f64,
}

pub fn draw(pen: &mut Pen, pose: &Pose) {
    let s = pen.sheet;
    sun(pen, &s);
    islands(pen, &s);
    water(pen, &s, pose.t);
    boat(pen, &s, pose.boat, pose.t);
    shore(pen, &s);
    papyrus(pen, &s);
    mat(pen, &s, pose.cakes);
    hearth(pen, &s, pose.t);
    harvester(pen, &s, pose);
    registration(pen, &s, pose.number);
}

/// The sun low over the water to the east, ringed with short rays.
fn sun(pen: &mut Pen, s: &Sheet) {
    let c = [s.size[0] * 0.3, s.horizon - s.size[1] * 0.3];
    let r = s.size[0] * 0.045;
    pen.ellipse(c, r, r, 0.9);
    for k in 0..14 {
        let a = k as f64 / 14.0 * TAU + pen.rng.signed() * 0.04;
        let (r0, r1) = (r * 1.35, r * (1.7 + 0.25 * (k % 2) as f64));
        pen.stroke_px(
            [c[0] + r0 * a.cos(), c[1] + r0 * a.sin()],
            [c[0] + r1 * a.cos(), c[1] + r1 * a.sin()],
            0.6,
        );
    }
    // its road on the water: short strokes breaking up toward the shore
    let mut y = s.horizon + 3.0 * s.ppp;
    while y < s.px([0.0, 0.0, SHORE * 1.6])[1] {
        let z = s.water_z(y);
        let half = (r * 0.8 + (y - s.horizon) * 0.06) * (0.5 + pen.rng.unit());
        let x = c[0] + pen.rng.signed() * half * 0.4;
        pen.stroke_px([x - half, y], [x + half, y], 0.6);
        y += (3.0 + 900.0 / z.max(1.0)).min(40.0) * s.ppp * 0.6;
    }
}

/// The islands across the water: low, wooded humps, hatched dark.
fn islands(pen: &mut Pen, s: &Sheet) {
    let w = s.size[0];
    let y0 = s.horizon;
    for &(x0, x1, hgt) in &[
        (-0.05, 0.38, 0.016),
        (0.52, 0.66, 0.009),
        (0.82, 1.05, 0.013),
    ] {
        let (a, b) = (x0 * w, x1 * w);
        let peak = hgt * s.size[1];
        let n = ((b - a) / (5.0 * s.ppp)).max(4.0) as usize;
        let top = |x: f64| {
            let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
            y0 - peak * (PI * u).sin().powf(0.6) * (0.85 + 0.15 * (x * 0.08).sin())
        };
        // the tree line along the top: small scallops
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let x = a + (b - a) * k as f64 / n as f64;
                let bump = (k % 2) as f64 * 1.2 * s.ppp;
                [x, top(x) - bump]
            })
            .collect();
        pen.path_px(&pts, 0.7);
        pen.hatch([a, y0 - peak - 2.0], [b, y0], 0.0, 1.7, &|p| {
            p[1] > top(p[0])
        });
    }
    pen.stroke_px([0.0, y0], [w, y0], 0.8);
}

/// The water: ruled lines that close up toward the horizon, broken where the light lies on it, with a
/// few small waves' ticks nearer in.
fn water(pen: &mut Pen, s: &Sheet, t: f64) {
    let w = s.size[0];
    let shore_y = s.px([0.0, 0.0, SHORE])[1];
    let mut z = 2000.0;
    let mut k = 0;
    while z > SHORE {
        let y = s.px([0.0, 0.0, z])[1];
        if y > shore_y {
            break;
        }
        let mut x = -pen.rng.unit() * 30.0 * s.ppp;
        let dash = (30.0 + 160.0 / z.sqrt()) * s.ppp;
        let near = z < 30.0;
        while x < w {
            let lift = (t * 1.3 + x * 0.004 + k as f64).sin() * 0.8 * s.ppp * (30.0 / z).min(2.0);
            if near {
                // close in, the lake's small waves: a crest drawn as a shallow arch, not a ruled line
                let half = (6.0 + 50.0 / z) * s.ppp * (0.6 + 0.6 * pen.rng.unit());
                let c = [x + half, y + lift + pen.rng.signed() * 3.0 * s.ppp];
                let up = half * 0.22;
                pen.path_px(
                    &[[c[0] - half, c[1]], [c[0], c[1] - up], [c[0] + half, c[1]]],
                    0.5,
                );
                x += half * 2.0 + dash * (0.5 + 1.0 * pen.rng.unit());
            } else {
                let len = dash * (0.4 + 0.9 * pen.rng.unit());
                pen.stroke_px([x, y + lift], [x + len, y + lift], 0.45);
                x += len + dash * (0.6 + 1.2 * pen.rng.unit());
            }
        }
        z *= 0.8;
        k += 1;
    }
}

/// The boat: a long wooden fishing boat with two men and an outboard at its stern.
fn boat(pen: &mut Pen, s: &Sheet, b: [f64; 3], t: f64) {
    let (x, z, dir) = (b[0], b[1], b[2]);
    let k = s.scale(z);
    let c = s.px([x, 0.0, z]);
    let half = 4.5 * k;
    let deep = 0.55 * k;
    let bob = (t * 1.7).sin() * 0.06 * k;
    let y = c[1] + bob;
    // the hull: a sheer line rising to the bow and stern, a flat bottom, hatched dark below the gunwale
    let bow = [c[0] + dir * half, y - deep * 1.2];
    let stern = [c[0] - dir * half, y - deep * 0.8];
    pen.path_px(&[stern, [c[0], y - deep * 0.7], bow], 0.8);
    pen.path_px(
        &[
            stern,
            [c[0] - dir * half * 0.8, y],
            [c[0] + dir * half * 0.8, y],
            bow,
        ],
        0.8,
    );
    let (lo, hi) = (c[0] - half, c[0] + half);
    pen.hatch([lo, y - deep], [hi, y], 0.0, 1.2, &|p| {
        (p[0] - c[0]).abs() < half * 0.8 && p[1] > y - deep * 0.68
    });
    // two men: one standing at the bow with a net, one sitting at the motor
    for (u, tall) in [(0.45, 1.75), (-0.62, 1.0)] {
        let fx = c[0] + dir * half * u;
        let foot = y - deep * 0.75;
        let head = foot - tall * k;
        pen.stroke_px([fx, foot], [fx, head + 0.25 * k], 1.4);
        pen.dot([fx, head + 0.12 * k], 0.15 * k);
    }
    let m = [c[0] - dir * half * 0.95, y - deep];
    pen.stroke_px(m, [m[0] - dir * 0.1 * k, m[1] + 0.9 * k], 1.0);
}

/// The shore: the waterline and its foam, the sand stippled, a few stones.
fn shore(pen: &mut Pen, s: &Sheet) {
    let w = s.size[0];
    let y = s.px([0.0, 0.0, SHORE])[1];
    let n = 18;
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|k| {
            let x = w * k as f64 / n as f64;
            [x, y + (x * 0.011).sin() * 4.0 * s.ppp]
        })
        .collect();
    pen.path_px(&pts, 1.0);
    // the foam: a broken second line just in front
    for k in 0..n {
        if pen.rng.unit() < 0.35 {
            continue;
        }
        let (a, b) = (pts[k], pts[k + 1]);
        let dy = 6.0 * s.ppp;
        pen.stroke_px([a[0], a[1] + dy], [b[0], b[1] + dy], 0.5);
    }
    // the sand: stipple, thicker toward the bottom of the sheet
    let rows = ((s.size[1] - y) / (9.0 * s.ppp)) as usize;
    for r in 0..rows {
        let yy = y + 12.0 * s.ppp + r as f64 * 9.0 * s.ppp;
        let dots = 6 + r * 2;
        for _ in 0..dots {
            let x = pen.rng.unit() * w;
            let j = pen.rng.signed() * 4.0 * s.ppp;
            pen.dot([x, yy + j], 0.55 * s.ppp);
        }
    }
}

/// Papyrus at the shore's left: stems, and the heads like burst umbrellas.
fn papyrus(pen: &mut Pen, s: &Sheet) {
    let base_y = s.px([0.0, 0.0, SHORE])[1] + 10.0 * s.ppp;
    for k in 0..5 {
        let x = s.size[0] * (0.01 + 0.022 * k as f64) + pen.rng.signed() * 3.0 * s.ppp;
        let tall = s.size[1] * (0.09 + 0.04 * ((k * 7) % 5) as f64 / 5.0);
        let lean = (k as f64 - 2.0) * 0.05;
        let head = [x + lean * tall, base_y - tall];
        pen.stroke_px([x, base_y], head, 0.9);
        let r = 12.0 * s.ppp;
        for m in 0..11 {
            let a = -PI * (0.08 + 0.84 * m as f64 / 10.0) + pen.rng.signed() * 0.05;
            let tip = [
                head[0] + r * a.cos(),
                head[1] + r * a.sin() * 0.8 + r * 0.25,
            ];
            pen.stroke_px(head, tip, 0.5);
        }
    }
}

/// The mat on the sand, bottom right, with the cakes pressed so far, each a dark round hatched across.
fn mat(pen: &mut Pen, s: &Sheet, cakes: u32) {
    let c = [s.size[0] * 0.7, s.size[1] * 0.925];
    let (rx, ry) = (s.size[0] * 0.17, s.size[0] * 0.045);
    pen.ellipse(c, rx, ry, 0.8);
    // the mat's weave: short diagonal strokes
    for k in -6..=6 {
        let x = c[0] + k as f64 * rx / 7.0;
        let h = ry * (1.0 - (k as f64 / 7.0).powi(2)).sqrt() * 0.8;
        pen.stroke_px(
            [x - 3.0 * s.ppp, c[1] - h],
            [x + 3.0 * s.ppp, c[1] + h],
            0.4,
        );
    }
    for i in 0..cakes {
        let u = (i as f64 - (MAT_SLOTS - 1) as f64 * 0.5) / MAT_SLOTS as f64;
        let cc = [
            c[0] + u * rx * 1.55,
            c[1] + ((i % 2) as f64 - 0.5) * ry * 0.5,
        ];
        let r = s.size[0] * 0.022;
        pen.ellipse(cc, r, r * 0.55, 1.0);
        pen.hatch(
            [cc[0] - r, cc[1] - r],
            [cc[0] + r, cc[1] + r],
            -0.6,
            1.0,
            &|p| ((p[0] - cc[0]) / r).powi(2) + ((p[1] - cc[1]) / (r * 0.55)).powi(2) < 0.9,
        );
    }
}

const MAT_SLOTS: u32 = 6;

/// The hearth on the sand, bottom left: three stones, a pot where the flies are boiled before they are
/// pressed, the fire under it and its smoke, a real smoke beside the lake's.
fn hearth(pen: &mut Pen, s: &Sheet, t: f64) {
    let u = s.size[0] / 100.0;
    let base = [s.size[0] * 0.22, s.size[1] * 0.93];
    for dx in [-6.5, 0.0, 6.5] {
        let c = [
            base[0] + dx * u,
            base[1] + if dx == 0.0 { -1.0 } else { 0.8 } * u,
        ];
        pen.ellipse(c, 2.6 * u, 1.7 * u, 1.2);
        pen.hatch(
            [c[0], c[1]],
            [c[0] + 2.6 * u, c[1] + 1.7 * u],
            0.9,
            1.2,
            &|p| ((p[0] - c[0]) / (2.6 * u)).powi(2) + ((p[1] - c[1]) / (1.7 * u)).powi(2) < 0.9,
        );
    }
    // the pot: a round belly, its rim, dark on its shadow side
    let pot = [base[0], base[1] - 8.0 * u];
    pen.ellipse(pot, 7.0 * u, 5.5 * u, 1.6);
    pen.ellipse([pot[0], pot[1] - 5.0 * u], 4.2 * u, 1.1 * u, 1.2);
    pen.hatch(
        [pot[0], pot[1] - 5.5 * u],
        [pot[0] + 7.0 * u, pot[1] + 5.5 * u],
        1.2,
        2.0,
        &|p| {
            ((p[0] - pot[0]) / (7.0 * u)).powi(2) + ((p[1] - pot[1]) / (5.5 * u)).powi(2) < 0.92
                && p[0] > pot[0] + 3.0 * u
        },
    );
    // the fire's tongues, new on every sheet
    for k in 0..5 {
        let x = base[0] + (k as f64 - 2.0) * 2.0 * u;
        let h = (2.5 + 2.0 * pen.rng.unit()) * u;
        let tip = [x + pen.rng.signed() * 1.2 * u, base[1] - 1.5 * u - h];
        pen.path_px(&[[x - 0.8 * u, base[1]], tip, [x + 0.8 * u, base[1]]], 0.8);
    }
    // the smoke: a curling wisp, drifting off with the breeze, drawn as one wandering outline each side
    let mut l = Vec::with_capacity(16);
    let mut r = Vec::with_capacity(16);
    for k in 0..9 {
        let y = pot[1] - 7.0 * u - k as f64 * 2.4 * u;
        let x = pot[0] + 1.0 * u + k as f64 * 0.9 * u + (t * 1.3 - k as f64 * 0.7).sin() * 1.4 * u;
        let w = (0.6 + k as f64 * 0.3) * u;
        l.push([x - w, y]);
        r.push([x + w, y]);
    }
    pen.path_px(&l, 0.7);
    pen.path_px(&r, 0.7);
}

/// The harvester in her gomesi, ankle deep, holding a long-handled basket.
fn harvester(pen: &mut Pen, s: &Sheet, pose: &Pose) {
    let foot = s.px([HARVESTER[0], 0.0, HARVESTER[1]]);
    let k = s.scale(HARVESTER[1]);
    let tall = 1.6 * k;
    let head = [foot[0], foot[1] - tall + 0.11 * k];
    let shoulder = [foot[0], foot[1] - tall * 0.8];
    let waist = foot[1] - tall * 0.55;
    // the face, shaded with fine hatching, and the wrap over it
    pen.ellipse(head, 0.085 * k, 0.11 * k, 1.4);
    pen.hatch(
        [head[0] - 0.1 * k, head[1] - 0.12 * k],
        [head[0] + 0.1 * k, head[1] + 0.12 * k],
        1.2,
        1.1,
        &|p| ((p[0] - head[0]) / (0.08 * k)).powi(2) + ((p[1] - head[1]) / (0.1 * k)).powi(2) < 1.0,
    );
    let wrap = [head[0], head[1] - 0.09 * k];
    pen.ellipse(wrap, 0.11 * k, 0.065 * k, 1.6);
    pen.stroke_px(
        [wrap[0] - 0.05 * k, wrap[1] - 0.04 * k],
        [wrap[0] + 0.08 * k, wrap[1] + 0.02 * k],
        0.8,
    );
    // the gomesi: the square neck, the high pointed sleeves, the sash, the long skirt to the water
    let sh = 0.24 * k;
    let (nx, ny) = (shoulder[0], shoulder[1] - 0.01 * k);
    pen.path_px(
        &[
            [nx - sh * 0.95, ny + 0.22 * k],
            [nx - sh * 1.05, ny - 0.02 * k],
            [nx - sh * 0.75, ny - 0.14 * k],
            [nx - sh * 0.5, ny],
            [nx + sh * 0.5, ny],
            [nx + sh * 0.75, ny - 0.14 * k],
            [nx + sh * 1.05, ny - 0.02 * k],
            [nx + sh * 0.95, ny + 0.22 * k],
        ],
        1.6,
    );
    pen.path_px(
        &[
            [nx - 0.06 * k, ny],
            [nx - 0.05 * k, ny + 0.07 * k],
            [nx + 0.05 * k, ny + 0.07 * k],
            [nx + 0.06 * k, ny],
        ],
        1.0,
    );
    let skirt = |y: f64| 0.17 * k + (y - waist).max(0.0) / (foot[1] - waist) * 0.13 * k;
    for side in [-1.0, 1.0] {
        pen.path_px(
            &[
                [nx + side * sh * 0.8, ny + 0.2 * k],
                [foot[0] + side * 0.16 * k, waist],
                [foot[0] + side * skirt(foot[1]), foot[1] - 0.04 * k],
            ],
            1.6,
        );
    }
    // the sash, wide, its knot at the side
    for d in [-0.035, 0.035] {
        pen.stroke_px(
            [foot[0] - 0.17 * k, waist + d * k],
            [foot[0] + 0.17 * k, waist + d * k],
            1.3,
        );
    }
    pen.ellipse([foot[0] - 0.12 * k, waist], 0.04 * k, 0.03 * k, 1.0);
    // the skirt's folds, and its shaded side
    for f in [-0.6, -0.15, 0.3] {
        let x = foot[0] + f * 0.2 * k;
        pen.stroke_px(
            [x, waist + 0.08 * k],
            [x + f * 0.05 * k, foot[1] - 0.06 * k],
            0.6,
        );
    }
    pen.hatch(
        [foot[0] + 0.04 * k, waist + 0.04 * k],
        [foot[0] + 0.32 * k, foot[1]],
        1.15,
        1.2,
        &|p| (p[0] - foot[0]) < skirt(p[1]) * 0.95,
    );
    // the water round her ankles: a ripple ring drawn twice
    pen.ellipse(foot, 0.4 * k, 0.05 * k, 0.8);
    pen.ellipse(foot, 0.6 * k, 0.075 * k, 0.5);
    basket(pen, s, pose, shoulder, k);
}

/// The pole from her hands to the basket, and the basket's mouth: at the finger when one sweeps it, else
/// resting up beside her, swaying a little.
fn basket(pen: &mut Pen, s: &Sheet, pose: &Pose, shoulder: [f64; 2], k: f64) {
    let hands = [shoulder[0] + 0.12 * k, shoulder[1] + 0.25 * k];
    let mouth = pose.basket.unwrap_or_else(|| {
        let sway = (pose.t * 0.6).sin() * 0.05 * k;
        [shoulder[0] + 0.75 * k + sway, shoulder[1] - 0.75 * k]
    });
    // the arms reach toward the pole
    pen.stroke_px([shoulder[0] - 0.2 * k, shoulder[1] + 0.16 * k], hands, 2.6);
    pen.stroke_px([shoulder[0] + 0.2 * k, shoulder[1] + 0.16 * k], hands, 2.6);
    let d = [mouth[0] - hands[0], mouth[1] - hands[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
    let u = [d[0] / l, d[1] / l];
    let butt = [hands[0] - u[0] * 0.5 * k, hands[1] - u[1] * 0.5 * k];
    let r = (0.22 * k).min(34.0 * s.ppp);
    let neck = [mouth[0] - u[0] * r, mouth[1] - u[1] * r];
    pen.stroke_px(butt, neck, 2.0);
    // the basket: an open ring of weave, its rim drawn twice
    let n = [-u[1], u[0]];
    pen.ellipse(mouth, r, r * 0.8, 1.6);
    pen.ellipse(mouth, r * 0.92, r * 0.72, 0.6);
    for m in -3..=3 {
        let o = m as f64 / 3.5 * r * 0.8;
        let a = [mouth[0] + n[0] * o, mouth[1] + n[1] * o];
        pen.stroke_px(
            [a[0] - u[0] * r * 0.5, a[1] - u[1] * r * 0.5],
            [a[0] + u[0] * r * 0.5, a[1] + u[1] * r * 0.5],
            0.4,
        );
    }
}

/// Crosses in the sheet's corners for the camera's registration, and its number written by hand.
fn registration(pen: &mut Pen, s: &Sheet, number: i64) {
    let m = 18.0 * s.ppp;
    let arm = 7.0 * s.ppp;
    for (x, y) in [
        (m, m * 2.2),
        (s.size[0] - m, m * 2.2),
        (m, s.size[1] - m),
        (s.size[0] - m, s.size[1] - m),
    ] {
        pen.stroke_px([x - arm, y], [x + arm, y], 0.7);
        pen.stroke_px([x, y - arm], [x, y + arm], 0.7);
        pen.ellipse([x, y], arm * 0.45, arm * 0.45, 0.5);
    }
    let digits = number.rem_euclid(10_000).to_string();
    let h = 9.0 * s.ppp;
    let mut x = m * 2.2;
    let y = s.size[1] - m - h * 0.5;
    for ch in digits.chars() {
        digit(pen, [x, y], h, ch);
        x += h * 0.75;
    }
}

/// A digit drawn by hand as strokes on a 2×4 grid, `h` tall, from its top left.
fn digit(pen: &mut Pen, at: [f64; 2], h: f64, ch: char) {
    let w = h * 0.5;
    let p = |x: f64, y: f64| [at[0] + x * w, at[1] + y * h];
    let segs: &[[f64; 4]] = match ch {
        '0' => &[
            [0., 0., 1., 0.],
            [1., 0., 1., 1.],
            [1., 1., 0., 1.],
            [0., 1., 0., 0.],
        ],
        '1' => &[[0.5, 0., 0.5, 1.], [0.2, 0.2, 0.5, 0.]],
        '2' => &[
            [0., 0., 1., 0.],
            [1., 0., 1., 0.5],
            [1., 0.5, 0., 1.],
            [0., 1., 1., 1.],
        ],
        '3' => &[
            [0., 0., 1., 0.],
            [1., 0., 0.4, 0.5],
            [0.4, 0.5, 1., 0.75],
            [1., 0.75, 0., 1.],
        ],
        '4' => &[
            [0.8, 1., 0.8, 0.],
            [0.8, 0., 0., 0.65],
            [0., 0.65, 1., 0.65],
        ],
        '5' => &[
            [1., 0., 0., 0.],
            [0., 0., 0., 0.45],
            [0., 0.45, 1., 0.65],
            [1., 0.65, 0., 1.],
        ],
        '6' => &[
            [1., 0., 0., 0.6],
            [0., 0.6, 0., 1.],
            [0., 1., 1., 1.],
            [1., 1., 1., 0.55],
            [1., 0.55, 0., 0.6],
        ],
        '7' => &[[0., 0., 1., 0.], [1., 0., 0.3, 1.]],
        '8' => &[
            [0., 0., 1., 0.],
            [1., 0., 0., 1.],
            [0., 1., 1., 1.],
            [1., 1., 0., 0.],
        ],
        _ => &[
            [1., 0.45, 0., 0.45],
            [0., 0.45, 0., 0.],
            [0., 0., 1., 0.],
            [1., 0., 0.6, 1.],
        ],
    };
    for sg in segs {
        pen.stroke_px(p(sg[0], sg[1]), p(sg[2], sg[3]), 0.6);
    }
}
