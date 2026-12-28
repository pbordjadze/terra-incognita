//! The background painting: Appledore Island as a table-top, the sea all round the screen's edge, the
//! granite ledges of its shore, the low heath of bayberry, rose and grass, and on it the swarm's mount in
//! the middle and a nest box near the shore at each edge, each under its little shelter as Seeley's were,
//! and beside each the combs its colonies have filled. Painted once (again when a score changes): paraffin
//! first, then the inks over it.

use crate::brush::{ink, Brush};
use crate::layout::{Layout, Nest};
use std::f64::consts::TAU;

/// How far in from the screen's edge the shore runs, at the angle `a` from the middle (points).
fn shore(l: &Layout, a: f64, seed: f64) -> f64 {
    let [w, h] = l.size;
    // a rounded rectangle (a superellipse) inset from the edges, with a coast's wander
    let (c, s) = (a.cos(), a.sin());
    let rx = w * 0.5 - 7.0;
    let ry = h * 0.5 - 7.0;
    let n = 5.0;
    let base = 1.0 / ((c.abs() / rx).powf(n) + (s.abs() / ry).powf(n)).powf(1.0 / n);
    let wander = 0.035 * (3.0 * a + seed).sin()
        + 0.02 * (7.0 * a + seed * 2.3).sin()
        + 0.012 * (13.0 * a + seed * 0.7).sin()
        - 0.04;
    base * (1.0 + wander)
}

fn inside(l: &Layout, p: [f64; 2], seed: f64) -> f64 {
    let d = [p[0] - l.c[0], p[1] - l.c[1]];
    let r = d[0].hypot(d[1]);
    let a = d[1].atan2(d[0]);
    shore(l, a, seed) - r
}

pub fn paint(b: &mut Brush, l: &Layout, scores: &[u32], seed: u64) {
    let sd = (seed % 97) as f64 * 0.37;
    let [w, h] = l.size;
    // the sea, the whole sheet first
    b.wash([w * 0.5, h * 0.5], w.max(h), ink::SEA, 0.95);
    // the surf: paraffin along the shore, a few lines out
    for ring in 0..3 {
        let off = 4.0 + ring as f64 * 5.5;
        let n = 140;
        for i in 0..n {
            if b.rng.unit() < 0.25 {
                continue;
            }
            let a0 = i as f64 / n as f64 * TAU;
            let a1 = (i as f64 + 0.8) / n as f64 * TAU;
            let p = |a: f64| {
                let r = shore(l, a, sd) + off;
                [l.c[0] + a.cos() * r, l.c[1] + a.sin() * r]
            };
            b.rub(
                p(a0),
                p(a1),
                0.9 - ring as f64 * 0.2,
                0.9 - ring as f32 * 0.25,
            );
        }
    }
    sea(b, l, sd);
    land(b, l, sd);
    heath(b, l, sd);
    gulls(b, l, sd);
    for (i, n) in l.nests.iter().enumerate() {
        nest(b, n, i);
        combs(b, n, scores.get(i).copied().unwrap_or(0));
    }
    mount(b, l);
}

/// The island's ground: washes of green over the whole of it, the granite at its edge.
fn land(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    let step = 15.0;
    let (nx, ny) = ((w / step) as i32 + 2, (h / step) as i32 + 2);
    for j in 0..ny {
        for i in 0..nx {
            let p = [
                i as f64 * step + b.rng.signed() * 4.0,
                j as f64 * step + b.rng.signed() * 4.0,
            ];
            let d = inside(l, p, sd);
            if d < -4.0 {
                continue;
            }
            if d < 16.0 {
                // the granite ledges along the shore
                b.wash(p, 11.0, ink::ROCK, 0.9);
                if b.rng.unit() < 0.45 {
                    // a ledge's face, rubbed along the shore
                    let a = (p[1] - l.c[1]).atan2(p[0] - l.c[0]) + std::f64::consts::FRAC_PI_2;
                    let len = 5.0 + b.rng.unit() * 9.0;
                    let d = [a.cos() * len, a.sin() * len];
                    let r = 1.2 + b.rng.unit() * 1.6;
                    b.rub(
                        [p[0] - d[0], p[1] - d[1]],
                        [p[0] + d[0], p[1] + d[1]],
                        r,
                        0.5,
                    );
                }
            } else {
                b.wash(p, 13.0, ink::GRASS, 0.92);
            }
        }
    }
    // the thickets of bayberry and rose in a dark band inside the shore, in clumps that run along it;
    // a few rust-coloured hollows of dry grass
    let near = |p: [f64; 2]| {
        l.nests
            .iter()
            .any(|n| (p[0] - n.at[0]).hypot(p[1] - n.at[1]) < n.w * 1.1)
    };
    let clumps = ((w + h) / 26.0) as usize;
    for _ in 0..clumps {
        let a0 = b.rng.unit() * TAU;
        let inset = 26.0 + b.rng.unit() * 60.0;
        let len = 3 + b.rng.below(6);
        for k in 0..len {
            let a = a0 + k as f64 * 0.035 * (1.0 + b.rng.unit());
            let r = shore(l, a, sd) - inset - b.rng.signed() * 8.0;
            let p = [l.c[0] + a.cos() * r, l.c[1] + a.sin() * r];
            if near(p) {
                continue;
            }
            let rr = 10.0 + b.rng.unit() * 12.0;
            b.wash(p, rr, ink::BAYBERRY, 0.7);
        }
    }
    for _ in 0..((w * h) / 30000.0) as usize + 2 {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 50.0 || near(p) || (p[0] - l.c[0]).hypot(p[1] - l.c[1]) < l.r * 1.6 {
            continue;
        }
        for _ in 0..4 {
            let q = [p[0] + b.rng.signed() * 18.0, p[1] + b.rng.signed() * 18.0];
            let rr = 12.0 + b.rng.unit() * 10.0;
            b.wash(q, rr, ink::RUST, 0.4);
        }
    }
}

/// The heath in paraffin: the open meadow round the swarm rubbed light, and the hand's loose hatching.
fn heath(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    // the meadow: a broad light rubbing, so the grass shows through speckled with light
    let m = w.min(h);
    for _ in 0..16 {
        let a = b.rng.unit() * TAU;
        let rr = b.rng.unit().sqrt() * m * 0.42;
        let p = [
            l.c[0] + a.cos() * rr,
            l.c[1] + a.sin() * rr * (h / w).max(1.0),
        ];
        if inside(l, p, sd) < 40.0 {
            continue;
        }
        let r = 20.0 + b.rng.unit() * 30.0;
        let hard = 0.1 + 0.08 * b.rng.unit() as f32;
        b.rub_patch(p, r, hard);
    }
    // the hand's hatching: bundles of three to five strokes the same way, the grass blown one way
    let n = ((w * h) / 5200.0) as usize;
    for _ in 0..n {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 22.0 {
            continue;
        }
        let dc = (p[0] - l.c[0]).hypot(p[1] - l.c[1]);
        if dc < l.r * 1.3 {
            continue;
        }
        let a = -1.1 + b.rng.signed() * 0.3;
        let len = 6.0 + b.rng.unit() * 8.0;
        let d = [a.cos() * len, a.sin() * len];
        let across = [-a.sin() * 2.4, a.cos() * 2.4];
        let k = 3 + b.rng.below(3);
        for j in 0..k {
            let o = j as f64 - k as f64 * 0.5;
            let q = [p[0] + across[0] * o, p[1] + across[1] * o];
            let r = 0.5 + b.rng.unit() * 0.3;
            b.rub(q, [q[0] + d[0], q[1] + d[1]], r, 0.75);
        }
    }
}

/// The swell on the sea: rows of loose strokes of paraffin, the wind's way.
fn sea(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    let n = ((w * h) / 900.0) as usize;
    for _ in 0..n {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) > -10.0 {
            continue;
        }
        let a = 0.15 + b.rng.signed() * 0.15;
        let len = 6.0 + b.rng.unit() * 10.0;
        let q = [p[0] + a.cos() * len, p[1] + a.sin() * len];
        let r = 0.6 + b.rng.unit() * 0.5;
        b.rub(p, q, r, 0.55);
    }
}

/// Gulls standing on the ledges (Appledore's herring gulls nest all over it).
fn gulls(b: &mut Brush, l: &Layout, sd: f64) {
    let near = |p: [f64; 2]| {
        l.nests
            .iter()
            .any(|n| (p[0] - n.at[0]).hypot(p[1] - n.at[1]) < n.w * 1.2)
    };
    let s = l.bee * 1.1;
    let mut placed = 0;
    for _ in 0..40 {
        if placed >= 9 {
            break;
        }
        let a = b.rng.unit() * TAU;
        let r = shore(l, a, sd) - 8.0;
        let p = [l.c[0] + a.cos() * r, l.c[1] + a.sin() * r];
        if near(p) {
            continue;
        }
        placed += 1;
        let face = if b.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        // her shadow, her grey back, her white head and breast, the yellow bill
        b.wash([p[0] + 2.0, p[1] + 2.0], s * 0.5, ink::SEPIA, 0.5);
        b.stroke(
            [p[0] - face * s * 0.45, p[1]],
            [p[0] + face * s * 0.2, p[1] - s * 0.05],
            s * 0.22,
            [0.55, 0.58, 0.62],
            0.95,
        );
        b.rub_patch([p[0] + face * s * 0.3, p[1] - s * 0.12], s * 0.2, 0.95);
        b.rub(
            [p[0] - face * s * 0.1, p[1] + s * 0.12],
            [p[0] + face * s * 0.25, p[1] + s * 0.1],
            s * 0.12,
            0.9,
        );
        b.stroke(
            [p[0] - face * s * 0.5, p[1]],
            [p[0] - face * s * 0.72, p[1] + s * 0.03],
            s * 0.08,
            ink::BLACK,
            0.95,
        );
        b.stroke(
            [p[0] + face * s * 0.45, p[1] - s * 0.12],
            [p[0] + face * s * 0.62, p[1] - s * 0.1],
            s * 0.05,
            ink::HONEY,
            1.0,
        );
    }
}

/// A nest box on its post under a shelter, its front painted in its colour, its entrance a hole low on it.
fn nest(b: &mut Brush, n: &Nest, site: usize) {
    let (w, h) = (n.w, n.h);
    // its shadow on the heath
    b.wash(n.at(w * 0.12, -h * 0.05), w * 0.62, ink::BAYBERRY, 0.55);
    // the post below it and the shelter's two legs
    for x in [-0.42, 0.42] {
        b.stroke(
            n.at(w * x, -h * 0.5),
            n.at(w * x, -h * 0.72),
            w * 0.03,
            ink::SEPIA,
            0.95,
        );
    }
    // the box: planks across, raw wood
    let planks = 6;
    for i in 0..planks {
        let y = -h * 0.42 + (i as f64 + 0.5) * h * 0.72 / planks as f64;
        let r = h * 0.72 / planks as f64 * 0.55;
        b.stroke(n.at(-w * 0.4, y), n.at(w * 0.4, y), r, ink::WOOD, 0.95);
        b.rub(
            n.at(-w * 0.38, y + r * 0.5),
            n.at(w * 0.36, y + r * 0.4),
            0.6,
            0.6,
        );
    }
    // the front's paint: its colour, rubbed with paraffin first in a loose scribble so it shows its grain
    let col = ink::SITE[site % 4];
    for i in 0..3 {
        let y = -h * 0.28 + i as f64 * h * 0.18;
        b.scribble(
            n.at(-w * 0.3, y),
            n.at(w * 0.3, y + h * 0.02),
            h * 0.1,
            0.9,
            0.55,
        );
    }
    for i in 0..4 {
        let y = -h * 0.36 + i as f64 * h * 0.17;
        b.stroke(n.at(-w * 0.34, y), n.at(w * 0.34, y), h * 0.075, col, 0.8);
    }
    // the entrance: a round hole low on the front
    b.spot(n.door, w * 0.075, ink::BLACK, 1.0);
    b.rub(
        n.at(-w * 0.14, -h * 0.4),
        n.at(w * 0.14, -h * 0.4),
        w * 0.035,
        0.9,
    );
    // the shelter's roof over it, toward the middle of the table
    for i in 0..3 {
        let y = h * (0.42 + 0.07 * i as f64);
        let x = w * (0.6 - 0.06 * i as f64);
        b.stroke(
            n.at(-x, y - h * 0.04),
            n.at(x, y - h * 0.04),
            h * 0.035,
            ink::SEPIA,
            0.95,
        );
        b.rub(n.at(-x, y), n.at(x, y - h * 0.02), 0.7, 0.8);
    }
}

/// The combs the box's colonies have filled: a cell for each, beside the box to its player's right.
fn combs(b: &mut Brush, n: &Nest, filled: u32) {
    let r = n.w * 0.11;
    for k in 0..3u32 {
        let x = n.w * 0.66 + (k % 2) as f64 * r * 1.5;
        let y = -n.h * 0.3 + k as f64 * r * 1.73 * 0.98;
        let c = n.at(x, y);
        let corner = |j: usize| {
            let a = j as f64 / 6.0 * TAU;
            n.at(x + a.cos() * r, y + a.sin() * r)
        };
        if k < filled {
            b.spot(c, r * 0.95, ink::HONEY, 0.95);
            b.rub_patch(n.at(x - r * 0.25, y + r * 0.25), r * 0.3, 0.7);
        } else {
            b.spot(c, r * 0.85, ink::SEPIA, 0.5);
        }
        for j in 0..6 {
            b.rub(corner(j), corner(j + 1), r * 0.16, 0.95);
        }
    }
}

/// The mount the swarm hangs on: a board on a post, most of it hidden by the bees.
fn mount(b: &mut Brush, l: &Layout) {
    let c = l.c;
    let r = l.r;
    b.wash(
        [c[0] + r * 0.15, c[1] + r * 0.2],
        r * 1.15,
        ink::BAYBERRY,
        0.7,
    );
    for sgn in [-1.0, 1.0] {
        let a = [c[0] + sgn * r * 0.85, c[1] + r * 0.1];
        let e = [c[0] + sgn * r * 1.3, c[1] + r * 0.1];
        b.stroke(a, e, r * 0.08, ink::WOOD, 0.95);
        b.rub([a[0], a[1] - r * 0.04], [e[0], e[1] - r * 0.04], 0.8, 0.8);
    }
}
