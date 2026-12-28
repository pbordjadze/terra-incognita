//! The background painting: Appledore Island as a table-top, the sea all round the screen's edge, the
//! granite ledges of its shore with gulls on them, the low heath of bayberry, rose and grass, and on it the
//! swarm's mount in the middle and a nest box near the shore at each edge, each under its little shelter as
//! Seeley's were, and beside each the combs its colonies have filled. Painted once (again when a score
//! changes): drawn in wax crayon and paraffin first, then dark inks washed over the whole sheet.

use crate::brush::{crayon, ink, Brush};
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

fn on_shore(l: &Layout, a: f64, inset: f64, sd: f64) -> [f64; 2] {
    let r = shore(l, a, sd) - inset;
    [l.c[0] + a.cos() * r, l.c[1] + a.sin() * r]
}

pub fn paint(b: &mut Brush, l: &Layout, scores: &[u32], seed: u64) {
    let sd = (seed % 97) as f64 * 0.37;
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

/// The sea: indigo ink over the whole sheet, the swell in blue crayon, the surf in paraffin.
fn sea(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    b.wash([w * 0.5, h * 0.5], w.max(h), ink::SEA, 1.0);
    let n = ((w * h) / 700.0) as usize;
    b.crayon = crayon::SEA;
    for _ in 0..n {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) > -12.0 {
            continue;
        }
        let a = 0.15 + b.rng.signed() * 0.12;
        let len = 7.0 + b.rng.unit() * 12.0;
        let q = [p[0] + a.cos() * len, p[1] + a.sin() * len];
        let r = 0.8 + b.rng.unit() * 0.8;
        let hard = 0.45 + 0.3 * b.rng.unit() as f32;
        b.rub(p, q, r, hard);
    }
    b.crayon = crayon::PARAFFIN;
    for ring in 0..3 {
        let off = -3.0 - ring as f64 * 5.0;
        let n = 150;
        for i in 0..n {
            if b.rng.unit() < 0.3 {
                continue;
            }
            let a0 = i as f64 / n as f64 * TAU;
            let a1 = (i as f64 + 0.8) / n as f64 * TAU;
            let r = 1.1 - ring as f64 * 0.25;
            let hard = 0.95 - ring as f32 * 0.25;
            b.rub(on_shore(l, a0, off, sd), on_shore(l, a1, off, sd), r, hard);
        }
    }
}

/// The island: dark green ink, the granite ledges at its edge in grey crayon, the grass in greens rubbed
/// with the crayon's side, the thickets of bayberry and rose left darker.
fn land(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    let step = 15.0;
    let (nx, ny) = ((w / step) as i32 + 2, (h / step) as i32 + 2);
    let thicket = |p: [f64; 2], d: f64| {
        let a = (p[1] - l.c[1]).atan2(p[0] - l.c[0]);
        let band = (a * 5.0 + sd).sin() * 0.5 + (a * 11.0 + sd * 3.0).sin() * 0.5;
        d > 22.0 && d < 70.0 + 30.0 * band && band > -0.2
    };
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
                b.wash(p, 11.0, ink::ROCK, 1.0);
                b.crayon = crayon::ROCK;
                if b.rng.unit() < 0.7 {
                    // a ledge's face, rubbed along the shore
                    let a = (p[1] - l.c[1]).atan2(p[0] - l.c[0]) + std::f64::consts::FRAC_PI_2;
                    let len = 4.0 + b.rng.unit() * 8.0;
                    let dd = [a.cos() * len, a.sin() * len];
                    let r = 1.3 + b.rng.unit() * 2.0;
                    let hard = 0.4 + 0.35 * b.rng.unit() as f32;
                    b.rub(
                        [p[0] - dd[0], p[1] - dd[1]],
                        [p[0] + dd[0], p[1] + dd[1]],
                        r,
                        hard,
                    );
                }
            } else {
                let dark = thicket(p, d);
                b.wash(p, 13.0, if dark { ink::BAYBERRY } else { ink::GRASS }, 1.0);
                // the shade under the swarm's mount: hardly any crayon, so the bees stand out of the dark
                let dc = (p[0] - l.c[0]).hypot(p[1] - l.c[1]) / l.r;
                let shade = ((dc - 1.0) / 0.9).clamp(0.0, 1.0) as f32;
                let g = b.rng.below(4);
                b.crayon = if dark {
                    crayon::THICKET
                } else {
                    crayon::GREENS[g]
                };
                let r = 8.0 + b.rng.unit() * 6.0;
                let hard = if dark {
                    0.22
                } else {
                    0.3 + 0.2 * b.rng.unit() as f32
                };
                b.rub_patch(p, r, hard * (0.25 + 0.75 * shade));
            }
        }
    }
    // a few hollows of dry grass, rust-coloured
    for _ in 0..((w * h) / 40000.0) as usize + 2 {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 50.0 || near_nest(l, p) || near_swarm(l, p, 1.6) {
            continue;
        }
        b.crayon = crayon::RUST;
        for _ in 0..5 {
            let q = [p[0] + b.rng.signed() * 18.0, p[1] + b.rng.signed() * 18.0];
            let r = 8.0 + b.rng.unit() * 8.0;
            b.rub_patch(q, r, 0.5);
        }
    }
}

fn near_nest(l: &Layout, p: [f64; 2]) -> bool {
    l.nests
        .iter()
        .any(|n| (p[0] - n.at[0]).hypot(p[1] - n.at[1]) < n.w * 1.15)
}

fn near_swarm(l: &Layout, p: [f64; 2], k: f64) -> bool {
    (p[0] - l.c[0]).hypot(p[1] - l.c[1]) < l.r * k
}

/// The hand's loose hatching over the heath: bundles of three to five crayon strokes the same way, the
/// grass blown one way.
fn heath(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    let n = ((w * h) / 2400.0) as usize;
    for _ in 0..n {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 22.0 || near_swarm(l, p, 1.25) {
            continue;
        }
        let a = -1.1 + b.rng.signed() * 0.3;
        let len = 6.0 + b.rng.unit() * 9.0;
        let d = [a.cos() * len, a.sin() * len];
        let across = [-a.sin() * 2.6, a.cos() * 2.6];
        let k = 3 + b.rng.below(3);
        b.crayon = if b.rng.unit() < 0.7 {
            crayon::GREENS[1]
        } else {
            [0.85, 0.85, 0.45]
        };
        for j in 0..k {
            let o = j as f64 - k as f64 * 0.5;
            let q = [p[0] + across[0] * o, p[1] + across[1] * o];
            let r = 0.6 + b.rng.unit() * 0.3;
            b.rub(q, [q[0] + d[0], q[1] + d[1]], r, 0.8);
        }
    }
}

/// Gulls standing on the ledges (Appledore's herring gulls nest all over it).
fn gulls(b: &mut Brush, l: &Layout, sd: f64) {
    let s = l.bee * 1.25;
    let mut placed = 0;
    for _ in 0..60 {
        if placed >= 9 {
            break;
        }
        let a = b.rng.unit() * TAU;
        let p = on_shore(l, a, 8.0, sd);
        if near_nest(l, p) {
            continue;
        }
        placed += 1;
        let f = if b.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        // her grey back and wings, her white head and breast, the yellow bill
        b.crayon = crayon::GULL;
        b.rub(
            [p[0] - f * s * 0.45, p[1]],
            [p[0] + f * s * 0.15, p[1] - s * 0.05],
            s * 0.2,
            0.9,
        );
        b.crayon = crayon::PARAFFIN;
        b.rub_patch([p[0] + f * s * 0.3, p[1] - s * 0.14], s * 0.17, 1.0);
        b.rub(
            [p[0] - f * s * 0.1, p[1] + s * 0.12],
            [p[0] + f * s * 0.25, p[1] + s * 0.1],
            s * 0.12,
            1.0,
        );
        b.crayon = crayon::GOLD;
        b.rub(
            [p[0] + f * s * 0.44, p[1] - s * 0.13],
            [p[0] + f * s * 0.62, p[1] - s * 0.11],
            s * 0.05,
            1.0,
        );
    }
}

/// A nest box on its post under a shelter, its front crayoned in its colour, its entrance a hole low on it.
fn nest(b: &mut Brush, n: &Nest, site: usize) {
    let (w, h) = (n.w, n.h);
    b.wash(n.at(0.0, 0.0), w * 0.72, ink::BAYBERRY, 0.8);
    // the shelter's legs
    b.crayon = crayon::BROWN;
    for x in [-0.46, 0.46] {
        b.rub(
            n.at(w * x, -h * 0.52),
            n.at(w * x, h * 0.42),
            w * 0.025,
            0.9,
        );
    }
    // the box: planks across, raw wood
    b.crayon = crayon::WOOD;
    let planks = 6;
    for i in 0..planks {
        let y = -h * 0.42 + (i as f64 + 0.5) * h * 0.72 / planks as f64;
        let r = h * 0.72 / planks as f64 * 0.42;
        b.rub(n.at(-w * 0.4, y), n.at(w * 0.4, y), r, 0.8);
    }
    // the front's colour, rubbed hard in a loose scribble
    b.crayon = ink::SITE[site % 4];
    for i in 0..4 {
        let y = -h * 0.33 + i as f64 * h * 0.15;
        b.scribble(
            n.at(-w * 0.32, y),
            n.at(w * 0.32, y + h * 0.02),
            h * 0.12,
            1.6,
            0.85,
        );
    }
    // the entrance: a round hole low on the front (no wax: the ink fills it black)
    b.spot(n.door, w * 0.075, ink::BLACK, 1.0);
    b.crayon = crayon::WOOD;
    b.rub(
        n.at(-w * 0.16, -h * 0.42),
        n.at(w * 0.16, -h * 0.42),
        w * 0.035,
        0.95,
    );
    // the shelter's roof over it, toward the middle of the table
    b.crayon = crayon::BROWN;
    for i in 0..3 {
        let y = h * (0.44 + 0.06 * i as f64);
        let x = w * (0.62 - 0.07 * i as f64);
        b.rub(n.at(-x, y), n.at(x, y - h * 0.02), h * 0.03, 0.85);
    }
}

/// The combs the box's colonies have filled: a cell for each, beside the box to its player's right.
fn combs(b: &mut Brush, n: &Nest, filled: u32) {
    let r = n.w * 0.12;
    for k in 0..3u32 {
        let x = n.w * 0.7 + (k % 2) as f64 * r * 1.5;
        let y = -n.h * 0.3 + k as f64 * r * 1.73 * 0.98;
        let corner = |j: usize| {
            let a = j as f64 / 6.0 * TAU;
            n.at(x + a.cos() * r, y + a.sin() * r)
        };
        if k < filled {
            b.crayon = crayon::GOLD;
            b.rub_patch(n.at(x, y), r * 0.85, 0.95);
        }
        b.crayon = crayon::AMBER;
        for j in 0..6 {
            b.rub(corner(j), corner(j + 1), r * 0.14, 0.95);
        }
    }
}

/// The mount the swarm hangs on: a board on a post, only its ends showing past the bees.
fn mount(b: &mut Brush, l: &Layout) {
    let c = l.c;
    let r = l.r;
    b.wash([c[0], c[1]], r * 1.2, ink::BAYBERRY, 0.9);
    b.crayon = crayon::WOOD;
    for sgn in [-1.0, 1.0] {
        let a = [c[0] + sgn * r * 0.85, c[1] + r * 0.1];
        let e = [c[0] + sgn * r * 1.28, c[1] + r * 0.1];
        b.rub(a, e, r * 0.06, 0.75);
    }
}
