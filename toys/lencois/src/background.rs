//! The background: painted once, on paper, in gouache, as Latini painted his (his forest was praised for its
//! detail): the sky, the dune field running off to the horizon with its lagoons between the dunes, and in
//! front the two dunes of our hollow cut through, the sand's bedding showing in the cut, the clay under the
//! sand and the rock under the clay. Everything that moves is drawn on cels laid over it (`cels.rs`).

use crate::brush::hash;
use crate::brush::Brush;
use crate::stage::{clay_top, ground, Stage, CREST};

// The paints, chosen for the grey each prints on the stock (`camera.wgsl`): the sky a middle grey (its blue
// is deep), the dunes all but white, the lagoons all but black (a deep blue-green the stock barely sees).
pub const SKY_TOP: [f32; 3] = [0.26, 0.38, 0.62];
pub const SKY_LOW: [f32; 3] = [0.50, 0.60, 0.70];
pub const SAND: [f32; 3] = [1.0, 0.99, 0.96];
pub const SAND_SHADE: [f32; 3] = [0.74, 0.74, 0.80];
pub const SAND_CUT: [f32; 3] = [0.92, 0.88, 0.78];
pub const CLAY: [f32; 3] = [0.50, 0.30, 0.20];
pub const FAR_WATER: [f32; 3] = [0.03, 0.12, 0.20];
pub const SCRUB: [f32; 3] = [0.35, 0.45, 0.22];
/// Where the far dune field meets the sky.
pub const HORIZON: f64 = 9.3;

fn mix(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The parts of the painting, in the order they are laid (one a warming slice).
pub const PARTS: usize = 12;

/// Paints part `k` of the background.
pub fn paint(b: &mut Brush, k: usize) {
    match k {
        0 | 1 => sky(b, k),
        2..=8 => far_dunes(b, k - 2),
        9 => near_dunes(b),
        10 => near_detail(b),
        _ => clay(b),
    }
}

fn sky(b: &mut Brush, half: usize) {
    let (x0, x1) = b.st.x_range();
    let (_, y1) = b.st.y_range();
    let top = y1 + 0.5;
    let mid = 0.5 * (HORIZON - 0.6 + top);
    let (from, to) = if half == 0 {
        (HORIZON - 0.6, mid)
    } else {
        (mid, top)
    };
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

/// The dune field behind: ridges running off to the horizon, each smaller and paler, lagoons lying in the
/// hollows between them, and a line of green scrub far off.
fn far_dunes(b: &mut Brush, r: usize) {
    let (x0, x1) = b.st.x_range();
    let rows = 7;
    {
        let u = r as f64 / (rows - 1) as f64;
        // far rows near the horizon, near rows lower and bigger
        let base = HORIZON - 0.25 - u * 2.6;
        let amp = 0.2 + 0.8 * u;
        let wave = 0.9 + 1.6 * u;
        let phase = r as f64 * 1.7;
        let far = 1.0 - u;
        let ridge = |x: f64| {
            base + amp
                * (0.6
                    + 0.4
                        * ((x / wave + phase).sin()
                            + 0.4 * (x / (wave * 0.37) + phase * 2.0).sin()))
        };
        // the ridge's sand down to below the row in front, lit on top and shaded on its lee
        let mut poly = Vec::with_capacity(64);
        let mut x = x0 - 0.5;
        while x <= x1 + 0.5 {
            poly.push([x, ridge(x)]);
            x += 0.15;
        }
        // the nearest row runs down behind the near dunes, so nothing of the sky shows under it
        let foot = if r == rows - 1 { -3.0 } else { base - 0.2 };
        poly.push([x1 + 0.5, foot]);
        poly.push([x0 - 0.5, foot]);
        let lit = mix(SAND, SKY_LOW, 0.3 + far * 0.35);
        b.wash(
            &poly,
            |p, nudge| {
                mix(
                    lit,
                    SAND_SHADE,
                    0.06 + 0.04 * nudge + 0.03 * (p[0] * 1.7).sin(),
                )
            },
            0.14 + 0.1 * u,
            0xF4 + r as u64,
        );
        let shade = mix(SAND_SHADE, SKY_LOW, 0.3 + far * 0.35);
        let mut x = x0 - 0.5;
        while x <= x1 + 0.5 {
            let y = ridge(x);
            let lee = ridge(x + 0.15) < y;
            if lee {
                b.daub(
                    [x, y - 0.03],
                    [x + 0.15, ridge(x + 0.15) - 0.06],
                    3.0 + 5.0 * u,
                    shade,
                    0.04,
                );
            }
            x += 0.15;
        }
        // its crest in a fine brown line, as a background painter edges a form
        let pts: Vec<[f64; 2]> = poly[..poly.len() - 2].to_vec();
        b.wobble = 0.5;
        b.ink_col(&pts, 0.5 + 0.6 * u, [0.55, 0.5, 0.45], 0.55);
        b.wobble = 1.0;
        // a lagoon in each trough of the ridge, its far shore on the ridge's foot
        let mut x = x0 - 0.5;
        while x <= x1 + 0.5 {
            let (l, m, r) = (ridge(x - 0.1), ridge(x), ridge(x + 0.1));
            if m < l && m <= r && b.rng.unit() < 0.85 {
                let w = wave * (0.9 + 0.6 * b.rng.unit());
                let h = 0.06 + 0.16 * u;
                let col = mix(FAR_WATER, SKY_LOW, far * 0.3);
                b.fill(&lens([x, m - h * 0.6], w, h), col);
                b.ink_col(
                    &lens([x, m - h * 0.6], w, h),
                    0.4 + 0.4 * u,
                    [0.3, 0.35, 0.4],
                    0.5,
                );
            }
            x += 0.1;
        }
        if r == 0 {
            // a line of green scrub on the horizon (the restinga behind the dunes)
            let mut x = x0;
            while x < x1 {
                let h = 0.05 + 0.06 * b.rng.unit();
                b.daub(
                    [x, HORIZON - 0.05],
                    [x + 0.2, HORIZON + h],
                    3.0,
                    mix(SCRUB, SKY_LOW, 0.45),
                    0.08,
                );
                x += 0.12;
            }
        }
    }
}

/// A flat lens of water seen from low down.
fn lens(c: [f64; 2], w: f64, h: f64) -> Vec<[f64; 2]> {
    (0..20)
        .map(|k| {
            let a = k as f64 / 20.0 * std::f64::consts::TAU;
            [c[0] + w * 0.5 * a.cos(), c[1] + h * a.sin()]
        })
        .collect()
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
            mix(
                SAND_CUT,
                SAND,
                0.6 + 0.15 * nudge + 0.15 * (p[1] * 2.1 + p[0] * 0.4).sin(),
            )
        },
        0.12,
        0xC07,
    );
    // the dune's own face above the cut: a band of lit sand along its surface, shaded where it faces away
    for w in top.windows(2) {
        let (a, c) = (w[0], w[1]);
        let slope = (c[1] - a[1]) / (c[0] - a[0]);
        let col = if slope > 0.5 {
            mix(SAND, SAND_SHADE, ((slope - 0.5) * 0.5).min(0.9))
        } else {
            SAND
        };
        b.daub([a[0], a[1] - 0.12], [c[0], c[1] - 0.12], 10.0, col, 0.03);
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
    for k in 0..26 {
        let y = -0.2 + k as f64 * 0.45 + b.rng.signed() * 0.15;
        let tilt = 0.12 + 0.2 * b.rng.unit();
        let mut x = x0 - 0.5 + b.rng.unit();
        while x < x1 {
            let len = 1.5 + 2.5 * b.rng.unit();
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
                b.ink_col(&pts, 0.7, [0.78, 0.70, 0.56], 0.6);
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
    for i in 0..7 {
        let x = if i < 3 {
            1.95 + i as f64 * 0.25
        } else {
            3.6 + (i - 3) as f64 * 0.22
        } + b.rng.signed() * 0.06;
        let g = ground(x);
        for k in 0..5 {
            let a = -0.9 + k as f64 * 0.45 + b.rng.signed() * 0.15;
            let len = 0.18 + 0.12 * b.rng.unit();
            let tip = [x + a.sin() * len * 0.6, g + a.cos().abs() * len];
            b.ink_col(&[[x, g - 0.02], tip], 1.1, SCRUB, 1.0);
        }
    }
    // the left crest's sharp brink
    b.ink(
        &[
            [CREST[0] - 0.25, CREST[1] - 0.06],
            [CREST[0] + 0.05, CREST[1] + 0.01],
        ],
        1.2,
    );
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
            mix(
                CLAY,
                [0.30, 0.18, 0.12],
                0.2 * depth + 0.08 * nudge + 0.06 * (depth * 7.0).sin(),
            )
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
                b.ink_col(&pts, 0.7, [0.24, 0.14, 0.09], 0.7);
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

/// Where the painted ground meets the hollow, for the cels: the screen's x range in the world.
pub fn span(st: &Stage) -> (f64, f64) {
    let (a, c) = st.x_range();
    (a - 0.3, c + 0.3)
}
