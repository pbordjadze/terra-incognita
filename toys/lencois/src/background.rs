//! The background: painted once, on paper, in gouache, as Latini painted his (his forest was praised for its
//! detail): the sky, the dune field running off to the horizon with its lagoons between the dunes, and in
//! front the two dunes of our hollow cut through, the sand's bedding showing in the cut, the clay under the
//! sand and the rock under the clay. Everything that moves is drawn on cels laid over it (`cels.rs`).

use crate::brush::Brush;
use crate::stage::{ground, Stage, CLAY_BOTTOM, CLAY_TOP, CREST};

pub const SKY_TOP: [f32; 3] = [0.22, 0.40, 0.76];
pub const SKY_LOW: [f32; 3] = [0.86, 0.91, 0.94];
pub const SAND: [f32; 3] = [0.98, 0.96, 0.89];
pub const SAND_SHADE: [f32; 3] = [0.64, 0.64, 0.74];
pub const SAND_CUT: [f32; 3] = [0.93, 0.89, 0.78];
pub const CLAY: [f32; 3] = [0.58, 0.30, 0.18];
pub const ROCK: [f32; 3] = [0.47, 0.44, 0.40];
pub const FAR_WATER: [f32; 3] = [0.06, 0.36, 0.56];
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
        _ => under(b),
    }
}

fn sky(b: &mut Brush, half: usize) {
    let (x0, x1) = b.st.x_range();
    let (_, y1) = b.st.y_range();
    let top = y1 + 0.5;
    // washes laid across in long strokes, darker toward the top; the lower half of the sky, then the upper
    let mid = HORIZON - 0.6 + ((top - HORIZON + 0.6) * 0.5 / 0.17).floor() * 0.17;
    let (from, to) = if half == 0 {
        (HORIZON - 0.6, mid)
    } else {
        (mid, top)
    };
    let mut y = from;
    while y < to {
        let t = ((y - HORIZON) / (top - HORIZON).max(1.0)).clamp(0.0, 1.0);
        let col = mix(SKY_LOW, SKY_TOP, t.powf(0.8));
        let mut x = x0 - 0.5;
        while x < x1 + 0.5 {
            let len = 1.2 + b.rng.unit() * 1.4;
            let tilt = b.rng.signed() * 0.05;
            b.daub([x, y], [x + len, y + tilt], 14.0, col, 0.025);
            x += len * 0.7;
        }
        y += 0.17;
    }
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
        poly.push([x1 + 0.5, base - 0.2]);
        poly.push([x0 - 0.5, base - 0.2]);
        let lit = mix(SAND, SKY_LOW, far * 0.5);
        b.fill(&poly, lit);
        let shade = mix(SAND_SHADE, SKY_LOW, far * 0.5);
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
                let col = mix(FAR_WATER, SKY_LOW, far * 0.35);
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
    let mut poly = top.clone();
    poly.push([x1 + 0.3, CLAY_TOP]);
    poly.push([x0 - 0.3, CLAY_TOP]);
    b.fill(&poly, SAND_CUT);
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
        let y = CLAY_TOP + 0.4 + k as f64 * 0.45 + b.rng.signed() * 0.15;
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
                .filter(|p| p[1] < ground(p[0]) - 0.35 && p[1] > CLAY_TOP + 0.15)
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
    // the cut's edge at the clay
    b.ink(&[[x0 - 0.3, CLAY_TOP], [x1 + 0.3, CLAY_TOP]], 1.0);
    // low tufts on the saddle and the right dune's back
    for i in 0..7 {
        let x = 3.0 + i as f64 * 0.42 + b.rng.signed() * 0.1;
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

/// Under the sand: the clay that holds the water up, and the rock.
fn under(b: &mut Brush) {
    let (x0, x1) = b.st.x_range();
    let (y0, _) = b.st.y_range();
    b.fill(
        &[
            [x0 - 0.3, CLAY_TOP],
            [x1 + 0.3, CLAY_TOP],
            [x1 + 0.3, CLAY_BOTTOM],
            [x0 - 0.3, CLAY_BOTTOM],
        ],
        CLAY,
    );
    // its layers, smeared
    let mut y = CLAY_TOP - 0.15;
    while y > CLAY_BOTTOM + 0.1 {
        let mut x = x0 - 0.3;
        while x < x1 {
            let len = 0.8 + b.rng.unit() * 1.5;
            let dy = b.rng.signed() * 0.04;
            b.daub([x, y], [x + len, y + dy], 4.0, CLAY, 0.12);
            x += len;
        }
        y -= 0.2;
    }
    b.fill(
        &[
            [x0 - 0.3, CLAY_BOTTOM],
            [x1 + 0.3, CLAY_BOTTOM],
            [x1 + 0.3, y0 - 0.5],
            [x0 - 0.3, y0 - 0.5],
        ],
        ROCK,
    );
    // the rock: sandstone in long, uneven beds, a crack here and there
    let mut y = CLAY_BOTTOM - 0.45;
    while y > y0 - 0.5 {
        let mut x = x0 - 0.3;
        while x < x1 + 0.3 {
            let len = 1.4 + b.rng.unit() * 2.2;
            let (dy, dk) = (b.rng.signed() * 0.06, b.rng.signed() * 0.05);
            b.ink_col(
                &[
                    [x, y + dy],
                    [x + len * 0.5, y + dk],
                    [x + len, y + dy * 0.5],
                ],
                0.7,
                [0.32, 0.3, 0.28],
                0.7,
            );
            if b.rng.unit() < 0.4 {
                let cx = x + len * b.rng.unit();
                b.ink_col(
                    &[[cx, y], [cx + 0.05, y - 0.25]],
                    0.6,
                    [0.32, 0.3, 0.28],
                    0.6,
                );
            }
            x += len + 0.3 * b.rng.unit();
        }
        y -= 0.5 + 0.2 * b.rng.unit();
    }
    b.ink(&[[x0 - 0.3, CLAY_BOTTOM], [x1 + 0.3, CLAY_BOTTOM]], 1.2);
}

/// Where the painted ground meets the hollow, for the cels: the screen's x range in the world.
pub fn span(st: &Stage) -> (f64, f64) {
    let (a, c) = st.x_range();
    (a - 0.3, c + 0.3)
}
