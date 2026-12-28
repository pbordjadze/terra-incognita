//! The soil's cels: the sand wet under the water table, the clay cracking when it is switched off, and the
//! lagoon's mud drying and cracking into plates in the dry season.

use crate::brush::Brush;
use crate::cels::{mix3, WET_SAND};
use crate::sim::Weather;
use crate::stage::{clay_top, ground, shores, SILL};

/// The sand under the water table, darker for its water: from the clay up to the table, or the ground.
/// Painted as a watercolourist lays a stain, in glazes: the widest and palest first, each next one narrower
/// and darker over it, so the wet sand fades into the dry with no one edge.
pub fn wet_sand(b: &mut Brush, w: &Weather) {
    let (x0, x1) = crate::background::span(&b.st);
    let (l, r) = if w.level > 0.05 {
        shores(w.level.min(SILL - 0.01))
    } else {
        (-0.6, 0.6)
    };
    const GLAZES: [(f64, f32); 3] = [(2.2, 0.12), (1.0, 0.45), (0.45, 0.85)];
    for (g, &(reach, depth)) in GLAZES.iter().enumerate() {
        let mut top = Vec::with_capacity(120);
        let mut x = x0;
        while x <= x1 {
            // past the shores the table sinks toward the clay, the glaze's reach setting how far it goes
            let out = (l - x).max(x - r).max(0.0) / reach;
            let wob = 0.06 * (x * 2.3 + g as f64 * 1.7).sin() + 0.04 * (x * 5.1 - g as f64).sin();
            let t = (w.table + 0.045 * (x * 1.3).sin()).min(ground(x) - 0.04) - out * out * 1.6
                + wob * out.min(1.0);
            top.push([x, t.max(clay_top(x))]);
            x += 0.1;
        }
        if top.iter().all(|p| p[1] <= clay_top(p[0]) + 0.02) {
            return;
        }
        let mut poly = top.clone();
        for p in top.iter().rev() {
            poly.push([p[0], clay_top(p[0]) - 0.03]);
        }
        // in strokes that stay where they were laid as the table rises and falls
        b.wash(
            &poly,
            |p, nudge| {
                // darker the nearer the lagoon, where the sand is soaked
                let near = (1.0 - (p[0].abs() - 1.0).max(0.0) / 2.5).clamp(0.0, 1.0) as f32;
                let k = depth * (0.35 + 0.65 * near) + 0.08 * nudge as f32;
                mix3(
                    crate::background::SAND,
                    mix3(WET_SAND, [0.74, 0.68, 0.56], 0.5),
                    k.clamp(0.0, 1.0),
                )
            },
            0.1,
            0x7E7 + g as u64,
        );
    }
}

/// With the clay switched off: it cracks, and the water runs down through it in streaks.
pub fn cracks(b: &mut Brush, t: f64) {
    let (x0, x1) = crate::background::span(&b.st);
    let mut x = x0 + 0.4;
    let mut k = 0;
    while x < x1 {
        let pts: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let u = i as f64 / 4.0;
                let zig = if i % 2 == 0 { -0.08 } else { 0.08 };
                [x + zig, clay_top(x) - u * 1.1]
            })
            .collect();
        b.ink(&pts, 1.4);
        // drips falling through the crack into the rock
        let fall = ((t * 1.7 + k as f64 * 0.37).fract()) * 1.0;
        b.dot([x, clay_top(x) - 0.3 - fall], 1.6, [0.75, 0.85, 0.9], 1.0);
        x += 0.9;
        k += 1;
    }
}

/// The lagoon's mud where the water has gone from it in the dry season: a skin of fine mud left on the sand,
/// drying, shrinking and cracking into plates whose edges curl up.
pub fn mud(b: &mut Brush, w: &Weather) {
    let m = w.year * 12.0;
    if w.high < 0.4 || m < 6.0 {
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
