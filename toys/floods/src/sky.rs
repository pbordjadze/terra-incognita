//! The sky over the river and the bank's grass. The sun is a disc of cut paper on the card; the season's
//! clouds are gouache pieces with pen round them, slid a little along the card each drawing as a still
//! layer is slid under the camera (so their line never changes); cattle egrets cross in pen, flapping on
//! the strip. Tufts of grass stand on the near bank.

use crate::pen::{Pen, BLACK};
use crate::river::month;
use crate::scene::Layout;
use std::f32::consts::TAU;

/// The sun and the season's clouds: big rain clouds in August and September, a few fair ones after,
/// the harmattan's dust and none in the dry months.
pub fn sky(pen: &mut Pen, at: &Layout, t: f64, river_t: f64) {
    let u = at.unit() / 390.0;
    let k = at.k;
    let m = month(river_t) as f32;
    // the sun, low over the town in the west
    let sun = [at.w * 0.2, at.far_top * 0.42];
    pen.blot(sun, 26.0 * u, [0.98, 0.80, 0.36], 1.0);
    pen.ring(sun, 26.0 * u, 0.5 * k, BLACK, 0.8);
    let wet = if m < 2.2 || m > 11.5 {
        1.0
    } else if m < 4.0 {
        0.45
    } else {
        0.0
    };
    if wet <= 0.0 {
        return;
    }
    let n = (1.0 + 2.0 * wet) as usize;
    for i in 0..n {
        let fi = i as f32;
        let speed = 0.004 + 0.002 * (fi * 1.7).sin().abs();
        let x = ((0.13 + fi * 0.29 + t as f32 * speed).fract() * 1.4 - 0.2) * at.w;
        let y = at.far_top * (0.18 + 0.17 * ((fi * 2.3).sin() * 0.5 + 0.5));
        let size = (16.0 + 10.0 * (fi * 3.1).cos().abs()) * u * (0.6 + 0.4 * wet);
        cumulus(pen, [x, y], size, k, wet);
    }
}

fn cumulus(pen: &mut Pen, c: [f32; 2], s: f32, k: f32, wet: f32) {
    let grey = [0.97 - 0.15 * wet, 0.96 - 0.15 * wet, 0.93 - 0.12 * wet];
    let lobes = [
        (-1.3, 0.25, 0.6),
        (-0.6, -0.2, 0.85),
        (0.2, -0.45, 1.0),
        (0.95, -0.1, 0.8),
        (1.5, 0.3, 0.55),
    ];
    for (x, y, r) in lobes {
        pen.blot([c[0] + x * s, c[1] + y * s], r * s, grey, 1.0);
    }
    pen.band(
        [c[0] - 1.6 * s, c[1] + 0.55 * s],
        [c[0] + 1.8 * s, c[1] + 0.55 * s],
        0.32 * s,
        grey,
        1.0,
    );
    // the pen round its top: the outline of all the lobes together, then the flat base ruled
    let mut pts = [[0.0f32; 2]; 17];
    for (j, p) in pts.iter_mut().enumerate() {
        let x = -1.9 + 3.9 * j as f32 / 16.0;
        let mut top = 0.55f32;
        for (lx, ly, r) in lobes {
            let d = x - lx;
            if d.abs() < r {
                top = top.min(ly - (r * r - d * d).sqrt());
            }
        }
        *p = [c[0] + x * s, c[1] + top * s];
    }
    pen.line(&pts, 0.45 * k, BLACK);
    pen.stroke(
        [c[0] - 1.9 * s, c[1] + 0.85 * s],
        [c[0] + 2.1 * s, c[1] + 0.85 * s],
        0.45 * k,
        BLACK,
    );
}

/// Cattle egrets crossing upriver in a loose line, wings flapping a drawing at a time.
pub fn egrets(pen: &mut Pen, at: &Layout, t: f64) {
    let u = at.unit() / 390.0;
    let k = at.k;
    let lap = 38.0;
    let p = (t / lap).fract() as f32;
    for i in 0..5 {
        let fi = i as f32;
        let x = (1.15 - p * 1.4 + fi * 0.045) * at.w;
        let y = at.far_top * (0.55 + 0.05 * fi + 0.02 * (t as f32 * 0.7 + fi).sin());
        let flap = ((t as f32 * 3.2 + fi * 1.3) * TAU / 2.0).sin();
        let s = 7.0 * u;
        let tip = flap * 0.9;
        pen.blot([x, y], 1.6 * u, [0.98, 0.97, 0.92], 1.0);
        pen.line(
            &[
                [x - s, y - tip * s],
                [x - s * 0.4, y - tip * s * 0.3 - 1.5 * u],
                [x, y],
            ],
            0.5 * k,
            BLACK,
        );
        pen.line(
            &[
                [x, y],
                [x + s * 0.4, y - tip * s * 0.3 - 1.5 * u],
                [x + s, y - tip * s],
            ],
            0.5 * k,
            BLACK,
        );
    }
}

/// Tufts of grass on the near bank, where the river leaves the ground damp.
pub fn grass(pen: &mut Pen, at: &Layout) {
    let u = at.unit() / 390.0;
    let k = at.k;
    let rows = [
        (0.08, 0.3),
        (0.33, 0.55),
        (0.62, 0.25),
        (0.9, 0.6),
        (0.48, 0.82),
        (0.2, 0.75),
        (0.78, 0.9),
    ];
    for (x, d) in rows {
        let foot = [x * at.w, at.h * (0.9 + 0.08 * d)];
        if foot[1] < at.near_shore + 10.0 * u {
            continue;
        }
        for b in 0..6 {
            let a = -1.9 + 0.16 * b as f32 + 0.15 * (x * 40.0 + b as f32).sin();
            let l = (9.0 + 5.0 * ((b * 7) % 5) as f32 / 5.0) * u;
            pen.line(
                &[
                    foot,
                    [
                        foot[0] + a.cos() * l * 0.5 + 1.0 * u,
                        foot[1] + a.sin() * l * 0.6,
                    ],
                    [foot[0] + a.cos() * l, foot[1] + a.sin() * l],
                ],
                0.5 * k,
                [0.25, 0.32, 0.12],
            );
        }
    }
}
