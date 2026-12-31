//! The drawing under the birds: the Kalahari's red dunes in pen line, the camelthorn that holds the nest,
//! the tufts of bushman grass its straws come from. Every stroke is made once, from fixed seeds, in the
//! order the pen inks a new sheet: the ground, the tree, the nest, the grass.

use crate::ink::{Rng, Stroke};
use crate::nest;

/// The horizon (m): the crest of the dune behind the tree.
pub fn horizon(x: f64) -> f64 {
    1.15 + 0.35 * (x * 0.45 + 1.0).sin() + 0.12 * (x * 1.3).sin()
}

/// The tufts of grass on the sand (m), nearest last: the birds fetch their straws from these.
pub fn tufts() -> Vec<[f64; 2]> {
    vec![
        [-2.9, 0.15],
        [-1.6, -0.1],
        [1.4, 0.05],
        [2.6, -0.25],
        [-0.6, -0.7],
        [2.0, -1.2],
        [-2.3, -1.6],
        [0.7, -2.0],
    ]
}

fn path(pts: Vec<[f64; 2]>, weight: f64, dark: f64, seed: &mut u64) -> Stroke {
    *seed += 1;
    Stroke::new(pts, weight, dark, *seed)
}

/// The ground: the dune's crest behind, the sand's ripples and stipple down to the screen's foot.
pub fn ground(bottom: f64, seed: &mut u64) -> Vec<Stroke> {
    let mut out = Vec::new();
    let mut r = Rng::new(3);
    // the far dune's crest in runs, as a hand lifts the pen
    let mut x = -4.2;
    while x < 4.2 {
        let run = 0.9 + 0.8 * r.unit();
        let pts: Vec<[f64; 2]> = (0..=10)
            .map(|k| {
                let xx = x + run * k as f64 / 10.0;
                [xx, horizon(xx)]
            })
            .collect();
        out.push(path(pts, 1.0, 0.9, seed));
        x += run + 0.06;
    }
    // a second, nearer dune's shoulder, lower
    let pts: Vec<[f64; 2]> = (0..=16)
        .map(|k| {
            let xx = -4.2 + 3.4 * k as f64 / 16.0;
            [xx, 0.55 + 0.25 * (xx * 0.9 + 2.2).sin()]
        })
        .collect();
    out.push(path(pts, 0.8, 0.8, seed));
    // the slip face's shading under the crest: short slanting strokes
    for _ in 0..70 {
        let xx = -4.0 + 8.0 * r.unit();
        let y = horizon(xx) - 0.05 - 0.3 * r.unit();
        out.push(path(vec![[xx, y], [xx + 0.1, y - 0.12]], 0.5, 0.55, seed));
    }
    // ripples in the near sand, wider apart nearer
    let mut y = 0.2;
    let mut gap = 0.16;
    while y > bottom {
        let n = 3 + (r.unit() * 3.0) as usize;
        for _ in 0..n {
            let x0 = -4.0 + 8.0 * r.unit();
            let w = 0.4 + 0.9 * r.unit();
            let pts: Vec<[f64; 2]> = (0..=6)
                .map(|k| {
                    let u = k as f64 / 6.0;
                    [x0 + w * u, y + 0.03 * (u * 6.0 + x0).sin()]
                })
                .collect();
            out.push(path(pts, 0.55 + 0.3 * (-y).max(0.0) / 3.0, 0.6, seed));
        }
        y -= gap;
        gap *= 1.18;
    }
    // stipple: the sand's grain, denser in the foreground
    for _ in 0..240 {
        let yy = bottom + (0.3 - bottom) * r.unit().powf(1.6);
        let xx = -3.8 + 7.6 * r.unit();
        out.push(path(
            vec![[xx, yy], [xx + 0.015, yy - 0.012]],
            0.7,
            0.75,
            seed,
        ));
    }
    out
}

/// Whether a point is hidden inside the colony's nest (the tree's limbs pass behind its thatch).
fn in_nest(p: [f64; 2]) -> bool {
    nest::outline(p[0]).is_some_and(|(lo, hi)| p[1] > lo + 0.02 && p[1] < hi - 0.02)
}

/// A line through points, broken where it passes behind the nest.
fn clipped(pts: &[[f64; 2]], weight: f64, dark: f64, seed: &mut u64, out: &mut Vec<Stroke>) {
    let mut run: Vec<[f64; 2]> = Vec::new();
    for &p in pts {
        if in_nest(p) {
            if run.len() > 1 {
                out.push(path(std::mem::take(&mut run), weight, dark, seed));
            }
            run.clear();
        } else {
            run.push(p);
        }
    }
    if run.len() > 1 {
        out.push(path(run, weight, dark, seed));
    }
}

/// A limb of the tree: two outlines from `a` (width `wa`) to `b` (`wb`), bending through `mid`, the bark's
/// deep fissures between them.
fn limb(
    a: [f64; 2],
    mid: [f64; 2],
    b: [f64; 2],
    wa: f64,
    wb: f64,
    seed: &mut u64,
) -> (Vec<Stroke>, Vec<[f64; 2]>) {
    let n = 16;
    let pt = |u: f64| {
        let v = 1.0 - u;
        [
            v * v * a[0] + 2.0 * v * u * mid[0] + u * u * b[0],
            v * v * a[1] + 2.0 * v * u * mid[1] + u * u * b[1],
        ]
    };
    let mut l = Vec::new();
    let mut rt = Vec::new();
    let mut r = Rng::new(*seed + 77);
    for k in 0..=n {
        let u = k as f64 / n as f64;
        let p = pt(u);
        let q = pt((u + 0.01).min(1.0));
        let p0 = pt((u - 0.01).max(0.0));
        let d = [q[0] - p0[0], q[1] - p0[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        // gnarled: the girth swells and pinches along it
        let w = (wa + (wb - wa) * u)
            * 0.5
            * (1.0 + 0.16 * (u * 17.0 + *seed as f64).sin() + 0.06 * r.signed());
        let nrm = [-d[1] / len * w, d[0] / len * w];
        l.push([p[0] + nrm[0], p[1] + nrm[1]]);
        rt.push([p[0] - nrm[0], p[1] - nrm[1]]);
    }
    let mut out = Vec::new();
    clipped(&l, 1.35, 0.95, seed, &mut out);
    clipped(&rt, 1.35, 0.95, seed, &mut out);
    let lines = ((wa / 0.06).round() as usize).clamp(1, 8);
    for i in 0..lines {
        let f = (i as f64 + 0.5 + 0.3 * r.signed()) / lines as f64;
        let mut run = Vec::new();
        for k in 0..=n {
            let p = [
                l[k][0] * f + rt[k][0] * (1.0 - f),
                l[k][1] * f + rt[k][1] * (1.0 - f),
            ];
            run.push([p[0] + 0.015 * r.signed(), p[1]]);
            if r.unit() < 0.22 && run.len() > 2 {
                clipped(&std::mem::take(&mut run), 0.6, 0.75, seed, &mut out);
            }
        }
        clipped(&run, 0.6, 0.75, seed, &mut out);
    }
    // its outline, round: what it hides
    let mut outline = l;
    outline.extend(rt.into_iter().rev());
    (out, outline)
}

/// Whether a point is inside a closed outline (even-odd).
fn inside(poly: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut odd = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1])
        {
            odd = !odd;
        }
    }
    odd
}

/// Lines drawn before the trunk, broken where the trunk stands in front of them: an inker draws the dune
/// up to the bark and lifts the pen, so the trunk is solid wood, not glass.
pub fn hidden_by(strokes: Vec<Stroke>, trunk: &[[f64; 2]]) -> Vec<Stroke> {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in trunk {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let near = |p: [f64; 2]| {
        p[0] > lo[0] - 0.3 && p[0] < hi[0] + 0.3 && p[1] > lo[1] - 0.3 && p[1] < hi[1] + 0.3
    };
    let mut out = Vec::new();
    for s in strokes {
        if !s.pts.iter().any(|&p| near(p)) {
            out.push(s);
            continue;
        }
        // walked finely, so the break comes at the bark
        let mut fine = Vec::new();
        for w in s.pts.windows(2) {
            let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            let n = (d / 0.02).ceil().max(1.0) as usize;
            for k in 0..n {
                let u = k as f64 / n as f64;
                fine.push([
                    w[0][0] + (w[1][0] - w[0][0]) * u,
                    w[0][1] + (w[1][1] - w[0][1]) * u,
                ]);
            }
        }
        fine.extend(s.pts.last().copied());
        let mut run: Vec<[f64; 2]> = Vec::new();
        let mut piece = 0u64;
        let mut flush = |run: &mut Vec<[f64; 2]>, out: &mut Vec<Stroke>| {
            if run.len() > 1 {
                let mut t = s.clone();
                t.pts = std::mem::take(run);
                t.seed = s.seed.wrapping_add(piece.wrapping_mul(0x9E37_79B9));
                piece += 1;
                out.push(t);
            }
            run.clear();
        };
        for p in fine {
            if inside(trunk, p) {
                flush(&mut run, &mut out);
            } else {
                run.push(p);
            }
        }
        flush(&mut run, &mut out);
    }
    out
}

/// The camelthorn: a stout crooked trunk with fissured bark, its limbs spreading under and through the
/// nest into a broad flat crown of small leaves, its grey half-moon pods hanging; and the trunk's outline.
pub fn tree(seed: &mut u64) -> (Vec<Stroke>, Vec<[f64; 2]>) {
    let (mut out, trunk) = limb([0.3, -0.05], [0.05, 1.5], [0.5, 2.95], 0.8, 0.55, seed);
    // the limbs, from the fork, up into the nest and out beyond it
    let fork = [0.5, 2.9];
    for (mid, end, w) in [
        ([-0.6, 3.1], [-1.9, 3.55], 0.3),
        ([0.1, 3.4], [-0.5, 4.2], 0.26),
        ([1.4, 3.15], [2.2, 3.6], 0.28),
        ([0.9, 3.6], [1.1, 4.4], 0.22),
    ] {
        out.extend(limb(fork, mid, end, w + 0.1, w * 0.55, seed).0);
    }
    // the outer branches climbing out past the nest into the crown, crooked
    for (a, mid, b) in [
        ([-1.9, 3.55], [-2.8, 3.75], [-3.3, 4.55]),
        ([2.2, 3.6], [3.0, 3.85], [3.4, 4.6]),
        ([-2.1, 4.4], [-2.4, 5.1], [-2.6, 5.8]),
        ([2.2, 4.5], [2.5, 5.2], [2.8, 5.8]),
        ([-0.6, 5.0], [-0.8, 5.6], [-1.15, 6.15]),
        ([0.9, 5.0], [1.2, 5.6], [1.45, 6.2]),
    ] {
        out.extend(limb(a, mid, b, 0.1, 0.04, seed).0);
    }
    // the crown: clumps of tiny leaves, a pen's close curling scribble, densest underneath where each clump
    // is in its own shade, with a lumpy line along its underside
    let mut r = Rng::new(*seed + 5);
    for c in crown() {
        let n = (c[2] * 520.0) as usize;
        for _ in 0..n {
            let a = r.unit() * std::f64::consts::TAU;
            let d = r.unit().powf(0.7);
            let p = [c[0] + c[2] * d * a.cos(), c[1] + c[2] * 0.4 * d * a.sin()];
            if in_nest(p) {
                continue;
            }
            let under = ((c[1] - p[1]) / (c[2] * 0.4)).clamp(-1.0, 1.0);
            if r.unit() > 0.55 + 0.45 * under {
                continue;
            }
            let ang = r.unit() * std::f64::consts::TAU;
            let l = 0.025 + 0.025 * r.unit();
            let bend = 0.6 + 0.6 * r.unit();
            let pts: Vec<[f64; 2]> = (0..4)
                .map(|i| {
                    let t = ang + bend * i as f64 / 3.0;
                    [
                        p[0] + l * t.cos() * (i as f64 / 3.0 + 0.2),
                        p[1] + l * 0.7 * t.sin() * (i as f64 / 3.0 + 0.2),
                    ]
                })
                .collect();
            out.push(path(
                pts,
                0.5 + 0.3 * under.max(0.0),
                0.7 + 0.25 * under.max(0.0),
                seed,
            ));
        }
        let n = 14;
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|i| {
                let a = std::f64::consts::PI + i as f64 / n as f64 * std::f64::consts::PI;
                let bump = 0.92 + 0.1 * (a * 11.0 + c[0]).sin().abs();
                [
                    c[0] + c[2] * bump * a.cos(),
                    c[1] + c[2] * 0.4 * bump * a.sin(),
                ]
            })
            .collect();
        clipped(&pts, 0.9, 0.85, seed, &mut out);
    }
    // pods
    for p in [
        [-2.95, 4.3],
        [3.2, 4.45],
        [-1.35, 6.0],
        [1.75, 5.95],
        [2.9, 5.6],
    ] {
        let pts: Vec<[f64; 2]> = (0..=6)
            .map(|k| {
                let u = k as f64 / 6.0;
                [p[0] + 0.1 * (u * 3.0).sin(), p[1] - 0.22 * u]
            })
            .collect();
        out.push(path(pts.clone(), 2.2, 0.55, seed));
        out.push(path(pts, 0.8, 0.9, seed));
    }
    (out, trunk)
}

/// The crown's clumps: centre and half-width (m).
pub fn crown() -> Vec<[f64; 3]> {
    vec![
        [-3.3, 4.6, 0.75],
        [-2.6, 5.55, 0.85],
        [-1.3, 6.0, 0.7],
        [0.35, 6.1, 0.65],
        [1.8, 5.95, 0.75],
        [2.9, 5.45, 0.85],
        [3.45, 4.5, 0.7],
    ]
}

/// The nest's own lines before its straws: the deep shade of its underside, the hanging straws there,
/// and the chambers' mouths opening down into it.
pub fn nest_lines(seed: &mut u64) -> Vec<Stroke> {
    let mut out = Vec::new();
    let mut r = Rng::new(*seed + 900);
    let mut x = -2.4;
    while x < 2.4 {
        if let Some((lo, hi)) = nest::outline(x) {
            // the shadow under the thatch: close strokes up from the floor
            let h = (0.32 + 0.1 * r.unit()).min(hi - lo - 0.05);
            let a = [x, lo + h];
            let b = [x + 0.02 * r.signed(), lo - 0.03 - 0.05 * r.unit()];
            out.push(path(vec![a, b], 0.6, 0.8, seed));
        }
        x += 0.03 + 0.015 * r.unit();
    }
    for (i, e) in nest::entrances().into_iter().enumerate() {
        let size = 0.85 + 0.45 * ((i as f64 * 2.7).sin() * 0.5 + 0.5);
        *seed += 40;
        out.extend(mouth(e, size, *seed));
    }
    out
}

/// A chamber's mouth on the nest's underside: a dark hole, irregular, filled in with round strokes and
/// darkest where it goes up into the thatch, under a ragged lip of straws hanging round it, so it reads
/// as a way in, not a dot. Its strokes' seeds from `seed`, so a mouth inked again is the same.
pub fn mouth(e: [f64; 2], size: f64, seed: u64) -> Vec<Stroke> {
    let mut out = Vec::new();
    let mut r = Rng::new(seed + 7);
    let wob: Vec<f64> = (0..5).map(|_| r.signed()).collect();
    let rim =
        |a: f64| 1.0 + 0.12 * (a * 2.0 + wob[0]).sin() * wob[1] + 0.08 * (a * 3.0 + wob[2]).sin();
    let c = [e[0], e[1] + 0.06 * size];
    let (rx, ry) = (0.075 * size, 0.06 * size);
    let mut n = seed * 16;
    // the hole: round strokes filled in, the inner ones set higher, up the tube
    for k in 0..6 {
        let u = k as f64 / 5.0;
        let cc = [c[0], c[1] + 0.02 * size * u];
        let pts: Vec<[f64; 2]> = (0..=14)
            .map(|i| {
                let a = i as f64 / 14.0 * std::f64::consts::TAU;
                let m = rim(a) * (1.0 - 0.75 * u);
                [cc[0] + rx * m * a.cos(), cc[1] + ry * m * a.sin()]
            })
            .collect();
        n += 1;
        out.push(Stroke::new(pts, 1.6, 0.97, n));
    }
    // the lip: a ragged line round its lower half, a little out from the dark
    let pts: Vec<[f64; 2]> = (0..=10)
        .map(|i| {
            let a = std::f64::consts::PI * (1.05 + 0.9 * i as f64 / 10.0);
            let m = rim(a) * 1.3;
            [c[0] + rx * m * a.cos(), c[1] + ry * m * a.sin()]
        })
        .collect();
    n += 1;
    out.push(Stroke::new(pts, 0.75, 0.85, n));
    // straws hanging from the lip, splayed
    for j in 0..5 {
        let a = std::f64::consts::PI * (1.12 + 0.76 * j as f64 / 4.0 + 0.04 * r.signed());
        let p = [c[0] + rx * 1.3 * a.cos(), c[1] + ry * 1.3 * a.sin()];
        let len = (0.04 + 0.04 * r.unit()) * size;
        let q = [p[0] + a.cos() * len * 0.6, p[1] + a.sin() * len];
        n += 1;
        out.push(Stroke::new(vec![p, q], 0.6, 0.8, n));
    }
    out
}

/// A grass tuft: blades curving up and out from one root.
pub fn tuft(at: [f64; 2], size: f64, seed: &mut u64) -> Vec<Stroke> {
    let mut out = Vec::new();
    let mut r = Rng::new(*seed + 101);
    for i in 0..14 {
        let lean = (i as f64 / 13.0 - 0.5) * 2.2 + 0.2 * r.signed();
        let h = size * (0.6 + 0.5 * r.unit());
        let pts: Vec<[f64; 2]> = (0..=5)
            .map(|k| {
                let u = k as f64 / 5.0;
                [
                    at[0] + lean * h * 0.45 * u * u,
                    at[1] + h * u * (1.0 - 0.25 * u * lean.abs()),
                ]
            })
            .collect();
        out.push(path(pts, 0.7, 0.9, seed));
        // the seed head's feathery tip
        if i % 4 == 1 {
            let tip = *out
                .last()
                .map(|s| s.pts.last().unwrap_or(&at))
                .unwrap_or(&at);
            out.push(path(
                vec![tip, [tip[0] + 0.05 * lean, tip[1] + 0.08]],
                0.5,
                0.7,
                seed,
            ));
        }
    }
    // its shadow on the sand
    out.push(path(
        vec![
            [at[0] - size * 0.4, at[1] - 0.02],
            [at[0] + size * 0.5, at[1] - 0.03],
        ],
        0.7,
        0.7,
        seed,
    ));
    out
}
