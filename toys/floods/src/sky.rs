//! The sky over the river and the bank's grass. The sun is a disc of cut paper on the card; the season's
//! clouds are gouache pieces with pen round them and under them, slid a little along the card each drawing as a still
//! layer is slid under the camera (so their line never changes); cattle egrets cross in pen, flapping on
//! the strip. Tufts of grass stand on the near bank.

use crate::pen::{Pen, BLACK};
use crate::river::{month, River};
use crate::scene::Layout;
use std::f32::consts::TAU;

/// The sun and the season's clouds: big rain clouds in August and September, a few fair ones after,
/// the harmattan's dust laid across the card in the dry months, and a kite turning over the town. The
/// sun goes behind a near storm's cloud.
pub fn sky(pen: &mut Pen, at: &Layout, t: f64, river: &River) {
    let u = at.unit() / 390.0;
    let k = at.k;
    let m = month(river.t) as f32;
    let over = river
        .storms
        .iter()
        .filter(|s| s.near)
        .map(|s| s.rain(river.t))
        .fold(0.0f32, f32::max);
    // the sun, low over the town in the west, behind the storm's cloud while it rains
    let sun = [at.w * 0.2, at.far_top * 0.42];
    // the sun is one cut-paper cel: taken off the card whole while a near storm stands over the river
    if over < 0.05 {
        pen.blot(sun, 26.0 * u, [0.98, 0.80, 0.36], 1.0);
        pen.ring(sun, 26.0 * u, 0.5 * k, BLACK, 0.8);
    }
    kite(pen, at, t);
    // the rains' clouds come in one by one, each sliding in from the upstream edge to its place, drift
    // through the season and slide out downstream when it ends
    const ENTER: f32 = 11.8;
    const SEASON: f32 = 4.2;
    for i in 0..5 {
        let fi = i as f32;
        let since = (m - (ENTER + 0.13 * fi)).rem_euclid(12.0) * 8.0;
        let stay = (SEASON - 0.13 * (5.0 - fi)) * 8.0;
        if since > stay + 4.0 {
            continue;
        }
        let home = [0.02, 0.58, 0.28, 0.84, 0.44][i];
        let ease = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let drift = since.min(stay) * 0.0025;
        let mut x = -0.35 + (home + 0.35) * ease(since / 2.5) + drift;
        if since > stay {
            x += 1.5 * ease((since - stay) / 3.0);
        }
        let wet = if m < 2.2 || m > 11.5 { 1.0 } else { 0.45 };
        let y = at.far_top * (0.14 + 0.3 * ((fi * 2.3).sin() * 0.5 + 0.5));
        let size = (13.0 + 12.0 * (fi * 3.1).cos().abs()) * u * (0.6 + 0.4 * wet);
        cumulus(pen, [x * at.w, y], size, k, wet, i as u32);
    }
    if (4.0..11.8).contains(&m) {
        // the dry months: the harmattan's dust, long pale strokes across the card
        for i in 0..5 {
            let fi = i as f32;
            let y = at.far_top * (0.2 + 0.14 * fi);
            let x = ((fi * 0.31 + t as f32 * 0.006).fract() * 1.5 - 0.3) * at.w;
            pen.stroke(
                [x, y],
                [x + at.w * (0.3 + 0.1 * (fi * 1.9).sin()), y - 2.0 * u],
                0.9 * k,
                [0.93, 0.80, 0.62],
            );
        }
    }
}

/// A black kite turning in slow circles over the far bank.
fn kite(pen: &mut Pen, at: &Layout, t: f64) {
    let u = at.unit() / 390.0;
    let a = (t * 0.35) as f32;
    let c = [
        at.w * 0.7 + a.cos() * 38.0 * u,
        at.far_top * 0.3 + a.sin() * 12.0 * u,
    ];
    let s = 9.0 * u;
    let tip = 0.25 * (t as f32 * 1.3).sin();
    pen.line(
        &[
            [c[0] - s, c[1] - tip * s],
            [c[0] - s * 0.4, c[1] - 2.0 * u],
            c,
        ],
        0.7 * at.k,
        BLACK,
    );
    pen.line(
        &[
            c,
            [c[0] + s * 0.4, c[1] - 2.0 * u],
            [c[0] + s, c[1] - tip * s],
        ],
        0.7 * at.k,
        BLACK,
    );
    pen.stroke(c, [c[0] + 0.5 * u, c[1] + 4.0 * u], 0.6 * at.k, BLACK);
}

fn cumulus(pen: &mut Pen, c: [f32; 2], s: f32, k: f32, wet: f32, n: u32) {
    let grey = [0.97 - 0.15 * wet, 0.96 - 0.15 * wet, 0.93 - 0.12 * wet];
    // each cloud cut to its own shape: the lobes' sizes and places shifted by its number
    let h = |j: u32| ((n * 7 + j * 13) as f32 * 1.618).fract();
    let mut lobes = [
        (-1.3, 0.25, 0.6),
        (-0.6, -0.2, 0.85),
        (0.2, -0.45, 1.0),
        (0.95, -0.1, 0.8),
        (1.5, 0.3, 0.55),
    ];
    for (j, l) in lobes.iter_mut().enumerate() {
        l.0 += (h(j as u32) - 0.5) * 0.5;
        l.1 += (h(j as u32 + 5) - 0.5) * 0.4;
        l.2 *= 0.75 + 0.5 * h(j as u32 + 9);
    }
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
    // a few strokes of shade along the base, more in a rain cloud
    let strokes = (3.0 + 5.0 * wet) as usize;
    for i in 0..strokes {
        let x = c[0] + (-1.5 + 3.2 * (i as f32 + 0.5) / strokes as f32) * s;
        pen.stroke(
            [x, c[1] + 0.8 * s],
            [x + 0.25 * s, c[1] + 0.35 * s],
            0.3 * k,
            BLACK,
        );
    }
}

/// Cattle egrets crossing upriver in a loose line, wings flapping a drawing at a time.
pub fn egrets(pen: &mut Pen, at: &Layout, t: f64) {
    let u = at.unit() / 390.0;
    let k = at.k;
    // they cross from right to left a little over a screen-width in every lap, and are already on
    // their way in as the toy opens
    let lap = 24.0;
    let p = (t / lap) as f32;
    for i in 0..5 {
        let fi = i as f32;
        let x = ((0.95 - p * 1.6 + fi * 0.045).rem_euclid(1.6) - 0.3) * at.w;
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
