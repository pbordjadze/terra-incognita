//! The background: painted once, on paper, in gouache, as Latini painted his (his forest was praised for its
//! detail): the sky, the dune field running off to the horizon with its lagoons between the dunes, and in
//! front the two dunes of our hollow cut through, the sand's bedding showing in the cut, the clay under the
//! sand and the rock under the clay. Everything that moves is drawn on cels laid over it (`cels.rs`).

use crate::brush::hash;
use crate::brush::Brush;
use crate::field::{nearness, ridge, HORIZON, ROWS};
use crate::stage::{clay_top, ground, Stage};

// The paints, chosen for the grey each prints on the stock (`camera.wgsl`): the sky a middle grey (its blue
// is deep), the dunes all but white, the lagoons all but black (a deep blue-green the stock barely sees).
pub const SKY_TOP: [f32; 3] = [0.26, 0.38, 0.62];
pub const SKY_LOW: [f32; 3] = [0.50, 0.60, 0.70];
pub const SAND: [f32; 3] = [1.0, 0.99, 0.96];
pub const SAND_SHADE: [f32; 3] = [0.74, 0.74, 0.80];
pub const SAND_CUT: [f32; 3] = [0.92, 0.88, 0.78];
pub const CLAY: [f32; 3] = [0.66, 0.50, 0.38];
pub const FAR_WATER: [f32; 3] = [0.03, 0.12, 0.20];
pub const SCRUB: [f32; 3] = [0.35, 0.45, 0.22];

fn mix(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The parts of the painting, in the order they are laid (one a warming slice).
pub const PARTS: usize = 3 + ROWS + 2;

/// Paints part `k` of the background.
pub fn paint(b: &mut Brush, k: usize) {
    match k {
        0 | 1 => sky(b, k),
        k if k < 2 + ROWS => far_dunes(b, k - 2),
        k if k == 2 + ROWS => near_dunes(b),
        k if k == 3 + ROWS => near_detail(b),
        _ => clay(b),
    }
}

fn sky(b: &mut Brush, half: usize) {
    let (x0, x1) = b.st.x_range();
    let (_, y1) = b.st.y_range();
    let top = y1 + 0.5;
    // in one sheet of strokes (a seam between two would show the flat body under them): the second part
    // lays nothing
    if half == 1 {
        return;
    }
    let (from, to) = (HORIZON - 0.6, top);
    // the sky in loaded strokes laid slanting across, wet into wet: darker toward the top, and in broad
    // patches darker or lighter where the brush was reloaded
    let poly = [
        [x0 - 0.5, from],
        [x1 + 0.5, from],
        [x1 + 0.5, to],
        [x0 - 0.5, to],
    ];
    let span = (top - HORIZON).max(1.0);
    b.wash(
        &poly,
        |p, nudge| {
            let t = ((p[1] - HORIZON) / span).clamp(0.0, 1.0);
            let patch = 0.5 * (p[0] * 0.7 + p[1] * 0.9).sin()
                + 0.5 * (p[0] * 0.31 - p[1] * 0.5 + 1.3).sin();
            mix(SKY_LOW, SKY_TOP, t.powf(0.7) + 0.05 * patch + 0.035 * nudge)
        },
        0.11,
        0x5C1 + half as u64,
    );
}

/// The dune field behind: rows of broad low dunes running off to the horizon, each smaller and paler (its
/// pools are cels, `field.rs`), and a line of green scrub far off.
fn far_dunes(b: &mut Brush, r: usize) {
    let (x0, x1) = b.st.x_range();
    let u = nearness(r);
    let far = 1.0 - u;
    // the row's sand down to below the row in front, lit on its windward backs, shaded on its lees
    let mut poly = Vec::with_capacity(160);
    let mut x = x0 - 0.5;
    while x <= x1 + 0.5 {
        poly.push([x, ridge(r, x)]);
        x += 0.06;
    }
    let crest: Vec<[f64; 2]> = poly.clone();
    let foot = if r == ROWS - 1 {
        -3.0
    } else {
        ridge(r + 1, 0.0).min(ridge(r, 0.0)) - 1.5
    };
    poly.push([x1 + 0.5, foot]);
    poly.push([x0 - 0.5, foot]);
    let lit = mix(SAND, SKY_LOW, 0.2 + far * 0.4);
    b.wash(
        &poly,
        |_, nudge| mix(lit, SAND_SHADE, 0.05 + 0.015 * nudge),
        0.1 + 0.12 * u,
        0xF4 + r as u64,
    );
    // the lee of each dune shaded, in strokes down its slope
    let shade = mix(SAND_SHADE, SKY_LOW, 0.25 + far * 0.4);
    for w in crest.windows(2) {
        let (p, q) = (w[0], w[1]);
        let fall = p[1] - q[1];
        let k = (fall / 0.06 * 2.5).min(1.0);
        if k > 0.15 {
            b.daub(
                [p[0], p[1] - 0.02],
                [q[0], q[1] - 0.03 - 0.25 * u * k],
                2.0 + 6.0 * u * k,
                mix(mix(lit, SAND_SHADE, 0.05), shade, k),
                0.03,
            );
        }
    }
    // its crest's fine brown line is a cel, inked anew each drawing (`field.rs`)
    if r == 0 {
        // a line of green scrub on the horizon (the restinga behind the dunes)
        let mut x = x0;
        while x < x1 {
            let h = 0.04 + 0.05 * b.rng.unit();
            b.daub(
                [x, HORIZON - 0.04],
                [x + 0.2, HORIZON + h],
                3.0,
                mix(SCRUB, SKY_LOW, 0.45),
                0.08,
            );
            x += 0.12;
        }
    }
}

/// The near dunes, cut through: their sand from the surface down to the clay, the slip faces shaded, the
/// sand's bedding in the cut, wind ripples on the surface and a few tufts on the saddle.
fn near_dunes(b: &mut Brush) {
    let (x0, x1) = b.st.x_range();
    let mut top: Vec<[f64; 2]> = Vec::with_capacity(160);
    let mut x = x0 - 0.3;
    while x <= x1 + 0.3 {
        top.push([x, ground(x)]);
        x += 0.08;
    }
    let (y0, _) = b.st.y_range();
    let mut poly = top.clone();
    poly.push([x1 + 0.3, y0 - 0.5]);
    poly.push([x0 - 0.3, y0 - 0.5]);
    b.wash(
        &poly,
        |p, nudge| {
            // the cut's sand a shade warmer the deeper it lies, each stroke barely lighter or darker
            let deep = ((ground(p[0]) - p[1]) / 3.0).clamp(0.0, 1.0);
            mix(SAND, SAND_CUT, 0.25 + 0.5 * deep + 0.04 * nudge)
        },
        0.16,
        0xC07,
    );
    // the dune's own face above the cut: a band of lit sand along its surface, shaded where it faces away
    for w in top.windows(2) {
        let (a, c) = (w[0], w[1]);
        let slope = (c[1] - a[1]) / (c[0] - a[0]);
        let col = if slope > 0.5 {
            mix(SAND, SAND_SHADE, ((slope - 0.5) * 0.4).min(0.6))
        } else {
            SAND
        };
        b.daub([a[0], a[1] - 0.1], [c[0], c[1] - 0.1], 9.0, col, 0.015);
    }
}

/// The near dunes' detail: the bedding in the cut, the ripples, the surface's line and the tufts.
fn near_detail(b: &mut Brush) {
    let (x0, x1) = b.st.x_range();
    let mut top: Vec<[f64; 2]> = Vec::with_capacity(160);
    let mut x = x0 - 0.3;
    while x <= x1 + 0.3 {
        top.push([x, ground(x)]);
        x += 0.08;
    }
    // the bedding: long, shallow curving laminae in the cut, as wind-laid sand shows
    for k in 0..12 {
        let y = -0.2 + k as f64 * 0.42 + b.rng.signed() * 0.15;
        // sets of laminae laid by the wind, each set at its own slant
        let tilt = (0.15 + 0.3 * b.rng.unit()) * if b.rng.unit() < 0.3 { -1.0 } else { 1.0 };
        let mut x = x0 - 0.5 + b.rng.unit();
        while x < x1 {
            let len = 0.8 + 1.4 * b.rng.unit();
            let pts: Vec<[f64; 2]> = (0..=8)
                .map(|i| {
                    let u = i as f64 / 8.0;
                    let xx = x + u * len;
                    [
                        xx,
                        y + tilt * u * len - 0.25 * (u * std::f64::consts::PI).sin(),
                    ]
                })
                .filter(|p| p[1] < ground(p[0]) - 0.35 && p[1] > clay_top(p[0]) + 0.15)
                .collect();
            if pts.len() > 2 {
                b.ink_col(&pts, 0.55, [0.80, 0.73, 0.60], 0.45);
            }
            x += len + 0.4 + b.rng.unit();
        }
    }
    // wind ripples on the dunes' backs
    for w in top.windows(2).step_by(2) {
        let (a, c) = (w[0], w[1]);
        if (c[1] - a[1]).abs() / (c[0] - a[0]) < 0.9 && a[1] > 1.0 {
            let m = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5 - 0.06];
            b.ink_col(
                &[[m[0] - 0.05, m[1]], [m[0] + 0.05, m[1] - 0.04]],
                0.6,
                [0.7, 0.66, 0.6],
                0.7,
            );
        }
    }
    // the surface itself, inked
    b.ink(&top, 1.8);
    // low tufts on the saddle and the right dune's flank
    for i in 0..6 {
        let x = if i < 4 {
            2.95 + i as f64 * 0.22
        } else {
            -3.55 + (i - 4) as f64 * 0.35
        } + b.rng.signed() * 0.06;
        let g = ground(x);
        for k in 0..5 {
            let a = -0.9 + k as f64 * 0.45 + b.rng.signed() * 0.15;
            let len = 0.18 + 0.12 * b.rng.unit();
            let tip = [x + a.sin() * len * 0.6, g + a.cos().abs() * len];
            b.ink_col(&[[x, g - 0.02], tip], 1.1, SCRUB, 1.0);
        }
    }
}

/// Under the sand: the clay that holds the water up, a bed under the dunes that dips under the hollow, laid
/// in brown washes along its own layers, with the layers' lines and a pebble here and there.
fn clay(b: &mut Brush) {
    let (x0, x1) = b.st.x_range();
    let (y0, _) = b.st.y_range();
    let mut poly: Vec<[f64; 2]> = Vec::with_capacity(140);
    let mut x = x0 - 0.3;
    while x <= x1 + 0.3 {
        poly.push([x, clay_top(x)]);
        x += 0.08;
    }
    let top = poly.clone();
    poly.push([x1 + 0.3, y0 - 0.5]);
    poly.push([x0 - 0.3, y0 - 0.5]);
    b.wash(
        &poly,
        |p, nudge| {
            let depth = (clay_top(p[0]) - p[1]).max(0.0);
            mix(CLAY, [0.52, 0.38, 0.28], 0.3 * depth + 0.05 * nudge)
        },
        0.09,
        0xC1A,
    );
    // its layers, following the bed's dip
    for k in 1..9 {
        let d = k as f64 * 0.27 + 0.05 * hash(0xC1A, k, 0);
        let mut x = x0 - 0.3 + 0.6 * hash(0xC1A, k, 1).abs();
        while x < x1 + 0.3 {
            let len = 0.9 + 1.4 * b.rng.unit();
            let pts: Vec<[f64; 2]> = (0..=6)
                .map(|i| {
                    let xx = x + len * i as f64 / 6.0;
                    [xx, clay_top(xx) - d]
                })
                .filter(|p| p[1] > y0 - 0.2)
                .collect();
            if pts.len() > 2 {
                b.ink_col(&pts, 0.6, [0.36, 0.25, 0.18], 0.6);
            }
            x += len + 0.25 + 0.5 * b.rng.unit();
        }
    }
    // pebbles and grit
    for _ in 0..40 {
        let x = x0 + (x1 - x0) * b.rng.unit();
        let y = clay_top(x) - 0.15 - (clay_top(x) - y0) * b.rng.unit();
        let r = 0.8 + 1.2 * b.rng.unit();
        b.dot([x, y], r, [0.62, 0.48, 0.36], 0.9);
    }
    b.ink(&top, 1.5);
}

/// The clay's top laid again over the cels' wet sand, so the sand's strokes, which overhang a little, end on
/// the clay's own clean edge: the top of its wash in its paint, and its line inked anew.
pub fn clay_lip(b: &mut Brush) {
    let (x0, x1) = span(&b.st);
    let mut top: Vec<[f64; 2]> = Vec::with_capacity(260);
    let mut x = x0;
    while x <= x1 {
        // a hair above the painted edge, so the background's own line under it is covered
        top.push([x, clay_top(x) + 0.02]);
        x += 0.04;
    }
    let mut poly = top.clone();
    poly.extend(top.iter().rev().map(|p| [p[0], p[1] - 0.12]));
    b.fill(&poly, mix(CLAY, [0.52, 0.38, 0.28], 0.015));
    b.wobble = 0.5;
    b.ink(&top, 1.5);
    b.wobble = 1.0;
}

/// Where the painted ground meets the hollow, for the cels: the screen's x range in the world.
pub fn span(st: &Stage) -> (f64, f64) {
    let (a, c) = st.x_range();
    (a - 0.3, c + 0.3)
}
