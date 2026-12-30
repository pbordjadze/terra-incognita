//! The soil's cels: the sand wet under the water table, the clay cracking when it is switched off, and the
//! lagoon's mud drying and cracking into plates in the dry season.

use crate::brush::Brush;
use crate::cels::{mix3, WET_SAND};
use crate::sim::Weather;
use crate::stage::{clay_top, ground, shores, SILL};

/// The sand under the water table, darker for its water: from the clay up to the table, or the ground.
/// Painted as a watercolourist lays a stain: one glaze, darkest where the sand is soaked by the lagoon and
/// fading out to the dry sand's own colour as the table sinks away from the shores, so it shows no edge.
pub fn wet_sand(b: &mut Brush, w: &Weather) {
    let (x0, x1) = crate::background::span(&b.st);
    let (l, r) = if w.level > 0.05 {
        shores(w.level.min(SILL - 0.01))
    } else {
        (-0.6, 0.6)
    };
    const REACH: f64 = 2.4;
    let mut top = Vec::with_capacity(160);
    let mut x = x0;
    while x <= x1 {
        // past the shores the table sinks gently toward the clay
        let out = ((l - x).max(x - r).max(0.0) / REACH).min(1.0);
        // under the water it reaches the floor (the water covers its strokes' ends), so no pale strip of
        // dry sand shows between them; on dry ground it stops a little under the surface
        let cap = ground(x) - 0.04 * (out / 0.05).min(1.0);
        let t = (w.table + 0.04 * (x * 1.3).sin()).min(cap) - out * 0.9;
        top.push([x, t.max(clay_top(x))]);
        x += 0.07;
    }
    if top.iter().all(|p| p[1] <= clay_top(p[0]) + 0.02) {
        return;
    }
    let mut poly = top.clone();
    for p in top.iter().rev() {
        poly.push([p[0], clay_top(p[0]) - 0.03]);
    }
    let soaked = mix3(WET_SAND, [0.74, 0.68, 0.56], 0.5);
    b.glaze(
        &poly,
        |p, nudge| {
            // darker nearer the lagoon and deeper under the table; fading to nothing toward its reach
            let out = ((l - p[0]).max(p[0] - r).max(0.0) / REACH).min(1.0);
            let near = (1.0 - out) * (1.0 - out);
            let under = ((w.table - p[1]) / 0.6).clamp(0.0, 1.0).sqrt();
            let k = (0.85 * near * under * (1.0 + 0.05 * nudge)) as f32;
            mix3(crate::background::SAND, soaked, k.clamp(0.0, 1.0))
        },
        0.05,
        0x7E7,
    );
}

/// With the clay switched off: it cracks, and the water runs down through it in streaks. Each crack is its
/// own: where it opens, how far down it runs, how it wanders and forks, thinning as it goes.
pub fn cracks(b: &mut Brush, t: f64) {
    let (x0, x1) = crate::background::span(&b.st);
    let mut x = x0 + 0.3;
    let mut k = 0i64;
    while x < x1 {
        let h = |j: i64| crate::brush::hash(0xC4AC, k, j);
        let top = clay_top(x);
        let depth = 0.5 + 0.5 * (0.5 + 0.5 * h(0));
        let mut pts = vec![[x, top + 0.02]];
        let mut p = [x, top];
        let steps = 7;
        for i in 1..=steps {
            let dy = depth / steps as f64;
            p = [p[0] + 0.07 * h(i), p[1] - dy];
            pts.push(p);
        }
        // the crack wide where it opens, a hair at its foot: drawn as three pen lines of falling weight
        let n = pts.len();
        b.ink(&pts[..n / 3 + 1], 1.5);
        b.ink(&pts[n / 3..2 * n / 3 + 1], 1.0);
        b.ink(&pts[2 * n / 3..], 0.6);
        // a fork off its upper part
        if h(20) > -0.3 {
            let at = pts[2 + (k as usize % 2)];
            let side = if h(21) > 0.0 { 1.0 } else { -1.0 };
            b.ink(
                &[
                    at,
                    [at[0] + side * 0.12, at[1] - 0.12],
                    [at[0] + side * 0.16, at[1] - 0.26],
                ],
                0.7,
            );
        }
        // the water seeping down it, darkening the clay beside it, and drips falling through
        let fall = (t * (1.2 + 0.5 * h(30).abs()) + k as f64 * 0.37).fract() * depth;
        b.dot(
            [pts[0][0] + 0.02, top - 0.1 - fall],
            1.4,
            [0.75, 0.85, 0.9],
            0.9,
        );
        x += 0.6 + 0.6 * (0.5 + 0.5 * h(40));
        k += 1;
    }
}

/// The lagoon's mud where the water has gone from it in the dry season: a skin of fine mud left on the sand,
/// drying, shrinking and cracking into plates whose edges curl up.
pub fn mud(b: &mut Brush, w: &Weather) {
    let m = w.year * 12.0;
    if w.high < 0.4 * crate::stage::DEPTH || m < 6.0 {
        return;
    }
    let dry = ((m - 6.3) / 2.2).clamp(0.0, 1.0);
    let (l, r) = shores(w.high.min(SILL - 0.01));
    let mut x = l + 0.1;
    let mut k = 0;
    while x < r - 0.1 {
        let step = 0.26 + 0.12 * crate::brush::hash(0x30D, k, 0).abs();
        let x2 = (x + step).min(r - 0.1);
        k += 1;
        // only where the water has left it
        let exposed = |q: f64| ground(q) > w.level + 0.04;
        if !(exposed(x) && exposed(x2)) {
            x = x2;
            continue;
        }
        let gap = 0.035 * dry;
        let (a, c) = (x + gap, x2 - gap);
        let lift = 0.07 * dry;
        let n = 6;
        let mut plate: Vec<[f64; 2]> = (0..=n)
            .map(|i| {
                let u = i as f64 / n as f64;
                let q = a + (c - a) * u;
                let curl = lift * (2.0 * u - 1.0).powi(4);
                [q, ground(q) + 0.015 + curl]
            })
            .collect();
        for i in (0..=n).rev() {
            let q = a + (c - a) * i as f64 / n as f64;
            plate.push([q, ground(q) - 0.1]);
        }
        let col = mix3([0.55, 0.48, 0.38], [0.80, 0.74, 0.62], dry as f32);
        b.fill(&plate, col);
        b.ink_loop(&plate, 0.8);
        if dry > 0.3 {
            // the crack between this plate and the next, down into the sand
            let mid = x2;
            let depth = 0.12 + 0.22 * dry;
            b.ink(
                &[
                    [mid - gap, ground(mid)],
                    [mid, ground(mid) - depth],
                    [mid + gap, ground(mid)],
                ],
                0.9,
            );
        }
        x = x2;
    }
}
