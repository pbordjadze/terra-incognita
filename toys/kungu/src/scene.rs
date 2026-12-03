//! The background, traced anew on every sheet as McCay's assistant traced his (`Pen` wanders a little
//! differently each time, so it boils): the morning sun over the lake, the Ssese islands low on the
//! horizon, the water ruled in lines that close up toward the horizon, a fishing boat, the shore at
//! Bukakata with its papyrus, the harvester in the shallows with her basket on its pole, the kungu cakes
//! drying on a mat; and the sheet's registration crosses and its number in the corner.

use crate::camp;
use crate::figure;
use crate::ink::{Pen, Sheet};
use std::f64::consts::PI;

/// How near the shore's edge is (m) and where the harvester stands (m across, m out).
pub const SHORE: f64 = 4.2;

/// What moves in the background on this drawing.
#[derive(Clone, Copy, Default, Debug)]
pub struct Pose {
    pub boat: [f64; 3],
    /// the harvester's body and basket
    pub body: figure::Body,
    /// the near column's foot on the water (m across, m out) and its width (m), for its reflection
    pub near: Option<[f64; 3]>,
    pub cakes: u32,
    /// the drawing's number
    pub number: i64,
    pub t: f64,
}

pub fn draw(pen: &mut Pen, pose: &Pose) {
    let s = pen.sheet;
    sky(pen, &s);
    islands(pen, &s);
    water(pen, &s, pose.t);
    if let Some(n) = pose.near {
        reflection(pen, &s, n);
    }
    boat(pen, &s, pose.boat, pose.t);
    shore(pen, &s);
    papyrus(pen, &s);
    camp::canoe(pen, &s);
    camp::mat(pen, &s, pose.cakes);
    camp::hearth(pen, &s, pose.t);
    figure::draw(pen, &s, &pose.body);
    registration(pen, &s, pose.number);
}

/// The evening sky: the sun is down behind the shore and the sky over the lake darkens from the top, so it
/// is ruled from the sheet's top edge in broken lines that open out and stop well above the columns' heads,
/// as McCay darkened a sky by ruling it.
fn sky(pen: &mut Pen, s: &Sheet) {
    let w = s.size[0];
    let end = s.horizon * 0.3;
    let mut y = 4.0 * s.ppp;
    let mut gap = 2.6 * s.ppp;
    while y < end {
        let fade = y / end;
        let mut x = -pen.rng.unit() * 40.0 * s.ppp;
        while x < w {
            let len = (50.0 + 160.0 * (1.0 - fade)) * s.ppp * (0.5 + pen.rng.unit());
            if pen.rng.unit() > fade * 0.8 {
                let dy = pen.rng.signed() * 0.8 * s.ppp;
                pen.stroke_px([x, y], [x + len, y + dy], 0.42);
            }
            x += len + (6.0 + 50.0 * fade) * s.ppp * (0.5 + pen.rng.unit());
        }
        y += gap;
        gap *= 1.09;
    }
}

/// The near column's reflection on the water under it: dark broken strokes, shorter as they come nearer.
fn reflection(pen: &mut Pen, s: &Sheet, n: [f64; 3]) {
    let foot = s.px([n[0], 0.0, n[1]]);
    let half = n[2] * 0.6 * s.scale(n[1]);
    let shore = s.px([0.0, 0.0, SHORE])[1];
    let mut y = foot[1] + 2.0 * s.ppp;
    let mut i = 0;
    while y < shore && i < 14 {
        let fade = 1.0 - i as f64 / 14.0;
        let w = half * (0.4 + 0.6 * fade) * (0.6 + 0.6 * pen.rng.unit());
        let x = foot[0] + pen.rng.signed() * half * 0.3;
        pen.stroke_px([x - w, y], [x + w, y], 0.5 + 0.6 * fade);
        y += (2.5 + i as f64 * 1.2) * s.ppp;
        i += 1;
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

/// Crosses in the sheet's corners for the camera's registration, and its number written by hand.
fn registration(pen: &mut Pen, s: &Sheet, number: i64) {
    // drawn lightly, as a guide is: they are for the camera, not the audience
    pen.ink = 0.45;
    let m = 16.0 * s.ppp;
    let arm = 5.0 * s.ppp;
    for (x, y) in [
        (m, m * 2.2),
        (s.size[0] - m, m * 2.2),
        (m, s.size[1] - m),
        (s.size[0] - m, s.size[1] - m),
    ] {
        pen.stroke_px([x - arm, y], [x + arm, y], 0.45);
        pen.stroke_px([x, y - arm], [x, y + arm], 0.45);
    }
    let digits = number.rem_euclid(10_000).to_string();
    let h = 6.5 * s.ppp;
    let mut x = m * 2.2;
    let y = s.size[1] - m - h * 0.5;
    for ch in digits.chars() {
        digit(pen, [x, y], h, ch);
        x += h * 0.75;
    }
    pen.ink = 1.0;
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
        pen.stroke_px(p(sg[0], sg[1]), p(sg[2], sg[3]), 0.45);
    }
}
