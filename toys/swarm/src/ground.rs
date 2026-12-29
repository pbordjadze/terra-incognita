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

/// The background. `scores` are the combs each box has filled; `winner`, when a match is just won: the
/// winner's things rubbed as hard as ever, everyone else's lightly, so the ink darkens them; `idle`, the
/// seats nobody is playing, rubbed lightly too, so the table sees whose boxes are in play.
pub fn paint(
    b: &mut Brush,
    l: &Layout,
    scores: &[u32],
    winner: Option<usize>,
    idle: &[bool],
    seed: u64,
) {
    let sd = (seed % 97) as f64 * 0.37;
    sea(b, l, sd);
    land(b, l, sd);
    heath(b, l, sd);
    gulls(b, l, sd);
    for (i, n) in l.nests.iter().enumerate() {
        b.press = match winner {
            Some(w) if w != i => 0.3,
            _ if idle.get(i).copied().unwrap_or(false) => 0.4,
            _ => 1.0,
        };
        territory(b, l, n, i, sd);
        lane(b, l, i);
        board(b, n, i);
        nest(b, n, i);
        combs(b, n, i, scores.get(i).copied().unwrap_or(0));
    }
    b.press = 1.0;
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
    // the hand's strokes are the same on the paper whatever its size: smaller on a phone's island
    let z = (w.min(h) / 700.0).clamp(0.6, 1.3);
    let step = 15.0 * z.max(0.8);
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
                b.wash(p, 16.0, if dark { ink::BAYBERRY } else { ink::GRASS }, 1.0);
                // the shade under the swarm's mount: hardly any crayon, so the bees stand out of the dark
                let dc = (p[0] - l.c[0]).hypot(p[1] - l.c[1]) / l.r;
                let shade = ((dc - 1.0) / 0.9).clamp(0.0, 1.0) as f32;
                grass(b, p, dark, shade, sd, z);
            }
        }
    }
    // granite breaking through the heath: low grey outcrops, rubbed along their grain
    for _ in 0..((w * h) / 50000.0) as usize + 2 {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 50.0 || near_nest(l, p) || near_swarm(l, p, 1.6) {
            continue;
        }
        b.wash(p, 22.0, ink::ROCK, 0.9);
        b.crayon = crayon::ROCK;
        let a = b.rng.unit() * TAU;
        for _ in 0..6 {
            let q = [p[0] + b.rng.signed() * 12.0, p[1] + b.rng.signed() * 8.0];
            let len = 6.0 + b.rng.unit() * 10.0;
            let d = [a.cos() * len, a.sin() * len];
            let r = 2.0 + b.rng.unit() * 2.5;
            b.rub(
                [q[0] - d[0], q[1] - d[1]],
                [q[0] + d[0], q[1] + d[1]],
                r,
                0.55,
            );
        }
    }
}

/// One hand's worth of heath at `p`: the crayon pressed hard in strokes that lean with the wind's sweep
/// over the island, the paper bare between them for the ink; thickets a darker crayon in short scribbles.
fn grass(b: &mut Brush, p: [f64; 2], dark: bool, shade: f32, sd: f64, z: f64) {
    if b.rng.unit() < if dark { 0.45 } else { 0.15 } {
        return;
    }
    let lean = -1.15 + 0.35 * (p[0] * 0.006 + sd).sin() + 0.25 * (p[1] * 0.009 - sd).cos();
    let g = b.rng.below(4);
    b.crayon = if dark {
        crayon::THICKET
    } else {
        crayon::GREENS[g]
    };
    let k = if dark { 2 } else { 2 + b.rng.below(3) };
    let len = (if dark { 5.0 } else { 9.0 } + b.rng.unit() * 9.0) * z;
    let a = lean + b.rng.signed() * 0.18;
    let d = [a.cos() * len, a.sin() * len];
    let across = [-a.sin() * 3.2 * z, a.cos() * 3.2 * z];
    for j in 0..k {
        let o = j as f64 - k as f64 * 0.5;
        let q = [
            p[0] + across[0] * o + b.rng.signed() * 2.0,
            p[1] + across[1] * o,
        ];
        let r = (1.3 + b.rng.unit() * 1.1) * z;
        let hard = (0.86 + 0.14 * b.rng.unit() as f32) * (0.2 + 0.8 * shade);
        b.rub(q, [q[0] + d[0], q[1] + d[1]], r, hard);
    }
}

fn near_nest(l: &Layout, p: [f64; 2]) -> bool {
    let near = |q: [f64; 2], r: f64| (p[0] - q[0]).hypot(p[1] - q[1]) < r;
    l.nests.iter().any(|n| {
        near(n.at, n.w * 1.15)
            || n.slots.iter().any(|&q| near(q, n.slot * 1.2))
            || n.combs.iter().any(|&q| near(q, n.comb * 1.4))
    })
}

fn near_swarm(l: &Layout, p: [f64; 2], k: f64) -> bool {
    (p[0] - l.c[0]).hypot(p[1] - l.c[1]) < l.r * k
}

/// The hand's loose hatching over the heath: bundles of three to five crayon strokes the same way, the
/// grass blown one way.
fn heath(b: &mut Brush, l: &Layout, sd: f64) {
    let [w, h] = l.size;
    let n = ((w * h) / 3600.0) as usize;
    for _ in 0..n {
        let p = [b.rng.unit() * w, b.rng.unit() * h];
        if inside(l, p, sd) < 22.0 || near_swarm(l, p, 1.25) {
            continue;
        }
        let a = -1.1 + b.rng.signed() * 0.3;
        let len = 6.0 + b.rng.unit() * 9.0;
        let d = [a.cos() * len, a.sin() * len];
        let across = [-a.sin() * 3.6, a.cos() * 3.6];
        let k = 3 + b.rng.below(3);
        b.crayon = if b.rng.unit() < 0.7 {
            crayon::GREENS[1]
        } else {
            [0.85, 0.85, 0.45]
        };
        for j in 0..k {
            let o = j as f64 - k as f64 * 0.5;
            let q = [p[0] + across[0] * o, p[1] + across[1] * o];
            // pressed hard: a waxy line the ink runs off and pools beside
            let r = 1.1 + b.rng.unit() * 0.6;
            b.rub(q, [q[0] + d[0], q[1] + d[1]], r, 0.92);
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

/// A nest box on its post under a shelter, its front crayoned in its seat's colour, its entrance a hole low
/// on it, just over the landing board.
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
    // the front's colour, rubbed hard in a loose scribble over all of it
    b.crayon = ink::SITE[site % 4];
    for i in 0..5 {
        let y = -h * 0.36 + i as f64 * h * 0.14;
        b.scribble(
            n.at(-w * 0.36, y),
            n.at(w * 0.36, y + h * 0.02),
            h * 0.12,
            2.0,
            0.95,
        );
    }
    // the entrance: a round hole low on the front (no wax: the ink fills it black)
    b.spot(n.door, w * 0.085, ink::BLACK, 1.0);
    // the shelter's roof over it, toward the middle of the table
    b.crayon = crayon::BROWN;
    for i in 0..3 {
        let y = h * (0.44 + 0.06 * i as f64);
        let x = w * (0.62 - 0.07 * i as f64);
        b.rub(n.at(-x, y), n.at(x, y - h * 0.02), h * 0.03, 0.85);
    }
}

/// The landing board along the player's edge: a plank, and on it fifteen places in fives, each a ring of
/// the seat's colour, for the scouts standing at the box (the quorum is all fifteen filled).
fn board(b: &mut Brush, n: &Nest, site: usize) {
    let s = n.slot;
    let [a, e] = n.board;
    b.wash(
        [(a[0] + e[0]) * 0.5, (a[1] + e[1]) * 0.5],
        s * 4.0,
        ink::SEPIA,
        0.5,
    );
    b.crayon = crayon::WOOD;
    for k in [-0.3, 0.0, 0.3] {
        let o = [n.up[0] * s * k, n.up[1] * s * k];
        b.rub(
            [a[0] + o[0], a[1] + o[1]],
            [e[0] + o[0], e[1] + o[1]],
            s * 0.2,
            0.55,
        );
    }
    let col = ink::SITE[site % 4];
    for (k, &p) in n.slots.iter().enumerate() {
        // each place left bare in the middle, so the ink pools dark in it until a scout stands there
        b.crayon = [0.16, 0.1, 0.05];
        b.rub_patch(p, s * 0.34, 0.9);
        let turn = k as f64 * 0.7;
        b.crayon = col;
        for q in 0..9 {
            let a0 = q as f64 / 9.0 * TAU + turn;
            let a1 = a0 + TAU / 9.0 * 0.85;
            let r = s * 0.4;
            b.rub(
                [p[0] + a0.cos() * r, p[1] + a0.sin() * r],
                [p[0] + a1.cos() * r, p[1] + a1.sin() * r],
                s * 0.06,
                0.95,
            );
        }
    }
    // the fives' dividers: a peg between each group
    b.crayon = crayon::BROWN;
    for g in [4, 9] {
        let p = n.slots[g];
        let q = n.slots[g + 1];
        let m = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
        b.rub(
            [m[0] - n.up[0] * s * 0.4, m[1] - n.up[1] * s * 0.4],
            [m[0] + n.up[0] * s * 0.4, m[1] + n.up[1] * s * 0.4],
            s * 0.07,
            0.9,
        );
    }
}

/// One comb: seven hexagonal cells, a hand's honeycomb. Filled, its cells rubbed hard in gold (the ink left
/// in the walls between them), a rim of the seat's colour; empty, only its outline in that colour.
pub fn comb(b: &mut Brush, c: [f64; 2], r: f64, turn: f64, col: [f32; 3], filled: bool) {
    let cell = r / 2.6;
    let hex = |p: [f64; 2], rr: f64, j: usize| {
        let a = j as f64 / 6.0 * TAU + turn + TAU / 12.0;
        [p[0] + a.cos() * rr, p[1] + a.sin() * rr]
    };
    let mut cells = vec![c];
    for j in 0..6 {
        let a = j as f64 / 6.0 * TAU + turn;
        cells.push([c[0] + a.cos() * cell * 1.78, c[1] + a.sin() * cell * 1.78]);
    }
    if filled {
        b.wash(c, r * 1.3, ink::UMBER, 0.6);
        b.crayon = col;
        b.rub_patch(c, r * 1.12, 0.95);
        for (k, &p) in cells.iter().enumerate() {
            b.crayon = if k == 0 { crayon::HONEY } else { crayon::GOLD };
            // a six-sided cell: its middle, then its six sides rubbed in, the corners kept
            b.rub_patch(p, cell * 0.5, 1.0);
            for j in 0..6 {
                b.rub(
                    hex(p, cell * 0.6, j),
                    hex(p, cell * 0.6, j + 1),
                    cell * 0.2,
                    1.0,
                );
            }
        }
        // the honey's shine: a fleck of paraffin in each
        b.crayon = crayon::PARAFFIN;
        for &p in &cells {
            b.rub_patch([p[0] - cell * 0.25, p[1] - cell * 0.25], cell * 0.16, 0.9);
        }
    } else {
        b.crayon = col;
        for &p in &cells {
            for j in 0..6 {
                b.rub(hex(p, cell, j), hex(p, cell, j + 1), cell * 0.09, 0.8);
            }
        }
    }
}

/// The combs a match is played for, beside the box: three, filled one by one as the box wins swarms.
fn combs(b: &mut Brush, n: &Nest, site: usize, filled: u32) {
    let turn = n.up[1].atan2(n.up[0]);
    for (k, &c) in n.combs.iter().enumerate() {
        comb(b, c, n.comb, turn, ink::SITE[site % 4], (k as u32) < filled);
    }
}

/// The seat's own stretch of the shore: its surf rubbed in the seat's colour, so the table sees whose edge
/// is whose before a finger comes down.
fn territory(b: &mut Brush, l: &Layout, n: &Nest, site: usize, sd: f64) {
    let ang = |p: [f64; 2]| (p[1] - l.c[1]).atan2(p[0] - l.c[0]);
    let (a0, mut a1) = (ang(n.shore[0]), ang(n.shore[1]));
    // the short way round, from one end to the other
    while a1 - a0 > std::f64::consts::PI {
        a1 -= TAU;
    }
    while a0 - a1 > std::f64::consts::PI {
        a1 += TAU;
    }
    b.crayon = ink::SITE[site % 4];
    let steps = 90;
    for ring in 0..2 {
        let inset = 4.0 + ring as f64 * 6.0;
        for i in 0..steps {
            if b.rng.unit() < 0.15 {
                continue;
            }
            let k0 = (i as f64 + 0.08) / steps as f64;
            let k1 = (i as f64 + 0.92) / steps as f64;
            let p = on_shore(l, a0 + (a1 - a0) * k0, inset, sd);
            let q = on_shore(l, a0 + (a1 - a0) * k1, inset, sd);
            b.rub(p, q, 2.2 - ring as f64 * 0.7, 0.95 - ring as f32 * 0.25);
        }
    }
}

/// The scouts' way from the swarm to the seat's box: dashes of its colour across the heath.
fn lane(b: &mut Brush, l: &Layout, site: usize) {
    b.crayon = ink::SITE[site % 4];
    let n = 16;
    for i in 1..n - 1 {
        if i % 2 == 0 {
            continue;
        }
        let (p, _) = l.flight(site, i as f64 / n as f64, 0.0);
        let (q, _) = l.flight(site, (i as f64 + 0.7) / n as f64, 0.0);
        b.rub(p, q, 1.4, 0.55);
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
