//! What grows in a subak's terraces, cut plot by plot: last year's stubble, the flood, the rice in its rows
//! (seedlings, tufts, the heads bowing as they ripen), the sheaves after the harvest; the planthoppers at
//! the stems and the brown, burnt-down patches they leave (hopperburn), the cracks of a field gone dry,
//! and the rats running the bunds to a neighbour's rice.

use crate::knife::{Knife, Rng, P};
use crate::layout::Leaf;
use crate::sim::{Field, Stage, Year, GOOD};

/// One plot: its run along the leaf, and the terrace (contour band) it lies in.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub u: [f64; 2],
    pub band: usize,
    /// the leaf's contours' phase (each leaf its own hill)
    pub phase: f64,
}

/// The runs of the leaf between its cord holes that hold fields.
const RUNS: [[f64; 2]; 2] = [[0.15, 0.51], [0.575, 0.85]];
/// The terraces' lips across the leaf (v), three terraces between four contours.
const LIPS: [f64; 4] = [0.31, 0.5, 0.7, 0.9];

/// Where contour `k` of a leaf with `phase` crosses `u`: the terraces bend with the hill.
pub fn lip(k: usize, u: f64, phase: f64) -> f64 {
    let amp = match k {
        0 => 0.025,
        3 => 0.012,
        _ => 0.045,
    };
    LIPS[k.min(3)]
        + amp * (u * 17.0 + phase + k as f64 * 0.9).sin()
        + amp * 0.5 * (u * 41.0 + phase * 1.7).sin()
}

impl Plot {
    /// A point `a` along the plot and `b` down it (0 its upper lip, 1 its lower).
    pub fn at(&self, l: &Leaf, a: f64, b: f64) -> P {
        let u = self.u[0] + (self.u[1] - self.u[0]) * a;
        let v0 = lip(self.band, u, self.phase);
        let v1 = lip(self.band + 1, u, self.phase);
        l.at(u, v0 + (v1 - v0) * b)
    }
}

/// The plots of leaf `i`: each terrace cut by bunds into fields of uneven widths.
pub fn plots(i: usize) -> Vec<Plot> {
    let phase = i as f64 * 2.3;
    let mut out = Vec::with_capacity(36);
    for (ri, r) in RUNS.iter().enumerate() {
        for band in 0..3 {
            let mut rng = Rng::new((i * 31 + ri * 7 + band) as u64 + 5);
            let mut u0 = r[0];
            while u0 < r[1] - 0.02 {
                let w = 0.045 + 0.04 * rng.unit();
                let u1 = if r[1] - (u0 + w) < 0.03 { r[1] } else { u0 + w };
                out.push(Plot {
                    u: [u0, u1],
                    band,
                    phase,
                });
                u0 = u1;
            }
        }
    }
    out
}

/// The terraces' lips, cut once along each run.
pub fn edges(k: &mut Knife, l: &Leaf, i: usize) {
    let phase = i as f64 * 2.3;
    for r in RUNS {
        for c in 0..4 {
            k.curve(22, if c == 3 { 0.7 } else { 0.85 }, |u| {
                let x = r[0] + (r[1] - r[0]) * u;
                l.at(x, lip(c, x, phase))
            });
            // the terrace's wall below its lip: the step down to the next, hatched
            if c < 3 {
                let n = ((r[1] - r[0]) / 0.0085) as usize;
                for j in 0..n {
                    let x = r[0] + (r[1] - r[0]) * (j as f64 + 0.5) / n as f64;
                    let v = lip(c, x, phase);
                    let a = l.at(x, v + 0.012);
                    let b = l.at(x - 0.002, v + 0.05);
                    k.cut(a, b, 0.4);
                }
            }
        }
    }
}

/// A coconut palm: a leaning trunk and its crown of fronds.
pub fn palm(k: &mut Knife, l: &Leaf, u: f64, lean: f64, sway: f64) {
    let foot = l.at(u, 0.9);
    let h = l.h * 0.6;
    let top = [foot[0] + lean * h * 0.25, foot[1] - h];
    k.curve(6, 0.8, |s| {
        [foot[0] + lean * h * 0.25 * s * s, foot[1] - h * s]
    });
    for j in 0..4 {
        let y = foot[1] - h * (0.2 + 0.18 * j as f64);
        let x = foot[0] + lean * h * 0.25 * ((0.2 + 0.18 * j as f64).powi(2));
        k.cut([x - h * 0.03, y], [x + h * 0.03, y], 0.4);
    }
    for f in 0..7 {
        let a = -2.9 + 0.48 * f as f64 + sway * 0.08;
        let len = h * (0.32 + 0.06 * (f % 2) as f64);
        k.curve(5, 0.6, |s| {
            let droop = s * s * 0.5;
            [
                top[0] + len * s * a.cos(),
                top[1] + len * (s * a.sin() + droop),
            ]
        });
        for q in 1..4 {
            let s = q as f64 / 4.0;
            let p = [
                top[0] + len * s * a.cos(),
                top[1] + len * (s * a.sin() + s * s * 0.5),
            ];
            k.cut(p, [p[0] + h * 0.03, p[1] + h * 0.06], 0.35);
        }
    }
}

/// A farmer in a conical hat, bent to the field (planting) or upright with a sheaf (after the harvest).
pub fn farmer(k: &mut Knife, at: P, h: f64, bent: bool, step: f64) {
    let s = h * 0.1;
    let hip = [at[0], at[1] - s * 1.0];
    let shoulder = if bent {
        [at[0] + s * 0.7, at[1] - s * 1.45]
    } else {
        [at[0] + s * 0.1, at[1] - s * 2.0]
    };
    let head = [shoulder[0] + s * 0.25, shoulder[1] - s * 0.3];
    k.ring(head, s * 0.18, 0.6);
    // the hat
    k.path(
        &[
            [head[0] - s * 0.55, head[1] - s * 0.05],
            [head[0], head[1] - s * 0.45],
            [head[0] + s * 0.55, head[1] - s * 0.05],
            [head[0] - s * 0.55, head[1] - s * 0.05],
        ],
        0.7,
    );
    k.cut(hip, shoulder, 0.8);
    let sw = (step * 6.0).sin() * 0.15;
    k.cut(hip, [at[0] - s * (0.25 + sw), at[1]], 0.7);
    k.cut(hip, [at[0] + s * (0.25 + sw), at[1]], 0.7);
    if bent {
        let hand = [
            shoulder[0] + s * 0.25,
            at[1] - s * (0.15 + 0.1 * (step * 4.0).sin().abs()),
        ];
        k.cut(shoulder, hand, 0.6);
    } else {
        let hand = [shoulder[0] + s * 0.4, shoulder[1] + s * 0.4];
        k.cut(shoulder, hand, 0.6);
        sheaf(k, [hand[0] + s * 0.1, hand[1] + s * 0.5], s * 1.1);
    }
}

fn hash(n: usize, salt: u64) -> f64 {
    Rng::new(n as u64 * 7919 + salt).unit()
}

/// A field in rice: standing water while it's wet, then tufts, wilting, stunted or burnt.
fn growing(
    k: &mut Knife,
    at: &dyn Fn(f64, f64) -> P,
    f: &Field,
    stage: Stage,
    // how far into its stage, the rice's height, and the clock the water moves by
    [into, h, clock]: [f64; 3],
    n: usize,
    burned: bool,
) {
    let grown = if stage == Stage::Grow {
        0.3 + 0.7 * into
    } else {
        1.0
    };
    let dry = f.dry > 0.25;
    if f.wet > 0.35 && !dry {
        water(k, at, 0.35, h, clock, n);
    }
    let wilt = ((f.dry - 0.15) * 2.0).clamp(0.0, 0.7);
    let head = if stage == Stage::Ripe {
        0.5 + 0.5 * into
    } else {
        0.0
    };
    if burned {
        burnt(k, at, h, n);
    } else if dry {
        // a field gone dry: a few stunted hills in the cracked mud, or none
        if f.dry < 0.55 {
            tufts(k, at, h, grown * 0.45, head * 0.5, true, true);
        }
    } else {
        tufts(
            k,
            at,
            h,
            grown * (1.0 - 0.4 * wilt),
            head,
            wilt > 0.2,
            false,
        );
    }
}

/// Cuts one plot as it is now.
pub fn plot(
    k: &mut Knife,
    l: &Leaf,
    p: &Plot,
    f: &Field,
    n: usize,
    // the year's time and the clock the water and the pests move by
    [t, clock]: [f64; 2],
    burned: bool,
) {
    let at = &|a: f64, b: f64| p.at(l, a, b);
    let h = l.h * 0.19;
    // the bund on its right side
    k.cut(at(1.0, 0.05), at(1.0, 0.98), 0.6);
    let stage = f.stage(t);
    let into = f.into(t);
    let cracks = ((f.dry - 0.1) * 6.0).clamp(0.0, 3.0).ceil() as usize;
    match stage {
        Stage::Fallow => {
            for j in 0..3 {
                let b = at(0.2 + 0.3 * j as f64, 0.85);
                k.cut(b, [b[0] - h * 0.12, b[1] - h * 0.25], 0.55);
                k.cut(b, [b[0] + h * 0.1, b[1] - h * 0.22], 0.55);
            }
            pests(k, at, f.pests, h, n, clock);
        }
        Stage::Flood => {
            water(k, at, f.wet * (0.4 + 0.6 * into), h, clock, n);
            // the nursery's seedlings set out as the flood ends
            if into > 0.6 {
                tufts(k, at, h, 0.15 + 0.2 * (into - 0.6), 0.0, false, false);
            }
        }
        Stage::Grow | Stage::Ripe => {
            growing(k, at, f, stage, [into, h, clock], n, burned);
            pests(k, at, f.pests, h, n, clock);
        }
        Stage::Cut => {
            let good = f.harvest() >= GOOD;
            let sheaves = if good {
                3
            } else {
                usize::from(f.harvest() > 0.2)
            };
            for j in 0..sheaves {
                sheaf(
                    k,
                    at(0.2 + 0.3 * j as f64, 0.92),
                    h * if good { 0.85 } else { 0.5 },
                );
            }
            for j in 0..4 {
                let b = at(0.12 + 0.25 * j as f64, 0.95);
                k.cut(b, [b[0] + h * 0.04, b[1] - h * 0.14], 0.5);
            }
            if !good && f.harm > f.dry && hash(n, 5) < 0.7 {
                burnt(k, at, h, n);
            }
        }
    }
    if cracks > 0 && stage != Stage::Fallow {
        crack(k, at, cracks, n);
    }
}

fn water(k: &mut Knife, at: &dyn Fn(f64, f64) -> P, wet: f64, h: f64, clock: f64, n: usize) {
    let rows = (wet * 4.0).round() as usize;
    for r in 0..rows.min(4) {
        let v = 0.9 - 0.2 * r as f64;
        let drift = ((clock * 0.25 + hash(n, r as u64)) % 1.0) * 0.2;
        for j in 0..2 {
            let a = at(0.1 + 0.45 * j as f64 + drift, v);
            k.cut(a, [a[0] + h * 0.35, a[1]], 0.5);
        }
    }
}

/// The rice: two rows of hills, each a tuft of blades; as it ripens the blades thin and the heads bow,
/// heavy with grain, so a ripe field is mostly the leaf's own gold between fine lines.
fn tufts(
    k: &mut Knife,
    at: &dyn Fn(f64, f64) -> P,
    h: f64,
    grown: f64,
    head: f64,
    wilt: bool,
    sparse: bool,
) {
    let tall = h * 0.62 * grown;
    let blades: &[f64] = if head > 0.3 {
        &[-0.6, 0.6]
    } else {
        &[-1.0, 0.0, 1.0]
    };
    for row in 0..2 {
        for j in 0..3 {
            if sparse && (row + j) % 2 == 1 {
                continue;
            }
            let b = at(
                0.18 + 0.3 * j as f64 + 0.1 * row as f64,
                0.6 + 0.32 * row as f64,
            );
            let lean = if wilt { 0.5 } else { 0.0 };
            for &s in blades {
                let tip = [
                    b[0] + (s * 0.28 + lean) * tall * 0.6,
                    b[1] - tall * (1.0 - 0.15 * s * s),
                ];
                k.cut(b, tip, 0.5);
            }
            if head > 0.0 {
                // the panicle, heavy with grain, bowing over
                let top = [b[0], b[1] - tall];
                k.cut(b, top, 0.45);
                let bend = [top[0] + tall * 0.4 * head, top[1] + tall * 0.35 * head];
                k.curve(3, 0.5, |u| {
                    [
                        top[0] + (bend[0] - top[0]) * u,
                        top[1] + (bend[1] - top[1]) * u * u,
                    ]
                });
                for g in 1..4 {
                    let u = g as f64 / 4.0;
                    let p = [
                        top[0] + (bend[0] - top[0]) * u,
                        top[1] + (bend[1] - top[1]) * u * u,
                    ];
                    k.nick([p[0] + h * 0.02, p[1] + h * 0.02], h * 0.05 * head, 1.1);
                }
            }
        }
    }
}

/// A plot the planthoppers have burnt down: the stems collapsed into a tangle.
fn burnt(k: &mut Knife, at: &dyn Fn(f64, f64) -> P, h: f64, n: usize) {
    let mut r = Rng::new(n as u64 * 31 + 7);
    for _ in 0..7 {
        let a = at(0.1 + 0.8 * r.unit(), 0.55 + 0.4 * r.unit());
        let ang = r.signed() * 0.6;
        let len = h * (0.25 + 0.2 * r.unit());
        k.cut(
            a,
            [a[0] + len * ang.cos(), a[1] + len * ang.sin() * 0.4],
            0.75,
        );
    }
}

fn pests(k: &mut Knife, at: &dyn Fn(f64, f64) -> P, p: f64, h: f64, n: usize, clock: f64) {
    let count = (p * 14.0).round() as usize;
    for j in 0..count {
        // they move about the stems
        let jig = (
            (clock * 3.0 + j as f64 * 0.7).sin() * 0.04,
            (clock * 2.3 + j as f64).cos() * 0.04,
        );
        let a = at(
            0.08 + 0.84 * hash(n * 13 + j, 9) + jig.0,
            0.55 + 0.4 * hash(n * 17 + j, 11) + jig.1,
        );
        k.nick(a, h * 0.1, 0.4 + hash(n + j, 2) * 2.0);
    }
}

fn sheaf(k: &mut Knife, base: P, h: f64) {
    let tie = [base[0], base[1] - h * 0.45];
    for s in [-1.0, -0.4, 0.4, 1.0] {
        k.cut([base[0] + s * h * 0.15, base[1]], tie, 0.6);
        k.cut(tie, [tie[0] + s * h * 0.22, tie[1] - h * 0.4], 0.6);
    }
    k.cut(
        [tie[0] - h * 0.08, tie[1]],
        [tie[0] + h * 0.08, tie[1]],
        0.8,
    );
}

fn crack(k: &mut Knife, at: &dyn Fn(f64, f64) -> P, count: usize, n: usize) {
    let mut r = Rng::new(n as u64 * 101 + 3);
    for _ in 0..count {
        // a crack runs across the plot and forks
        let mut u = 0.05 + 0.2 * r.unit();
        let mut v = 0.2 + 0.6 * r.unit();
        let mut last = at(u, v);
        for s in 0..4 {
            u = (u + 0.22 + 0.08 * r.unit()).min(0.97);
            v = (v + r.signed() * 0.3).clamp(0.1, 0.95);
            let p = at(u, v);
            k.cut(last, p, 1.0);
            if s == 1 {
                let q = at(u + 0.1, (v + 0.35).min(0.97));
                k.cut(p, q, 0.8);
            }
            last = p;
        }
    }
}

/// Rats on a leaf with pests: running its bund, or out across the leaf's edge to the next one's rice.
pub fn rats(k: &mut Knife, l: &Leaf, f: &Field, y: &Year, clock: f64, i: usize) {
    let host = matches!(f.stage(y.t), Stage::Grow | Stage::Ripe);
    let leaving = f.moved[0] + f.moved[1];
    let mut n = 0;
    if host && f.pests > 0.3 {
        n = 1 + usize::from(f.pests > 0.5) + usize::from(f.pests > 0.75);
    }
    for j in 0..n {
        let ph = (clock * 0.07 + j as f64 * 0.5 + i as f64 * 0.23) % 1.0;
        let u = 0.16 + 0.68 * ph;
        rat(k, l, l.at(u, 0.6), 1.0, l.h);
    }
    if leaving > 0.003 {
        let up = f.moved[0] > f.moved[1];
        let count = 1 + (leaving * 40.0).min(2.0) as usize;
        for j in 0..count {
            let ph = (clock * 0.8 + j as f64 * 0.37) % 1.0;
            let u = 0.3 + 0.15 * j as f64;
            let v = if up { 0.6 - 0.65 * ph } else { 0.6 + 0.6 * ph };
            rat(k, l, l.at(u, v), if up { -1.0 } else { 1.0 }, l.h);
        }
    }
}

/// A rat, in profile: a long body, a pointed head, an ear, a tail; `dir` which way it faces (1 right,
/// −1 left... and across the leaf when it is leaving: it runs up or down).
fn rat(k: &mut Knife, _l: &Leaf, c: P, dir: f64, h: f64) {
    let s = h * 0.075;
    let d = dir.signum();
    k.curve(9, 0.7, |u| {
        let a = std::f64::consts::TAU * u;
        [c[0] + s * a.cos(), c[1] + s * 0.42 * a.sin()]
    });
    let nose = [c[0] + d * s * 1.6, c[1] + s * 0.1];
    k.cut([c[0] + d * s * 0.9, c[1] - s * 0.3], nose, 0.7);
    k.cut([c[0] + d * s * 0.9, c[1] + s * 0.3], nose, 0.7);
    k.ring([c[0] + d * s * 0.75, c[1] - s * 0.45], s * 0.18, 0.5);
    k.curve(5, 0.55, |u| {
        [
            c[0] - d * s * (1.0 + 1.3 * u),
            c[1] + s * 0.2 - s * 0.5 * (u * 3.0).sin(),
        ]
    });
    for x in [-0.5, 0.5] {
        k.nick([c[0] + x * s, c[1] + s * 0.5], s * 0.4, 1.4);
    }
}

/// Hopperburn's patches on leaf `i` at this much harm: centre (u, v) and half-sizes (u, v), growing as the
/// harm grows until they run together across the terraces.
pub fn patches(i: usize, harm: f64) -> [[f64; 4]; 5] {
    let harm = harm.clamp(0.0, 1.2);
    let mut r = Rng::new(i as u64 * 977 + 13);
    let mut out = [[0.0; 4]; 5];
    for (p, o) in out.iter_mut().enumerate() {
        let cu = [0.24, 0.42, 0.66, 0.79, 0.33][p] + 0.05 * r.signed();
        let cv = 0.6 + 0.1 * r.signed();
        // nothing shows while the harvest would still be good; the patches open as it is lost
        let grow = if harm < 0.3 {
            0.0
        } else {
            (harm * 1.6 - 0.45 - 0.12 * p as f64).clamp(0.0, 1.0)
        };
        *o = [cu, cv, 0.11 * grow, 0.3 * grow.sqrt()];
    }
    out
}

/// Whether (u, v) on the leaf lies in a patch.
pub fn burnt_at(p: &[[f64; 4]; 5], u: f64, v: f64) -> bool {
    p.iter().any(|e| {
        e[2] > 0.0 && {
            let x = (u - e[0]) / e[2];
            let y = (v - e[1]) / e[3];
            x * x + y * y < 1.0
        }
    })
}

/// Hopperburn: the patches cut dark with close cross-hatching, the rice in them fallen.
pub fn burn(k: &mut Knife, l: &Leaf, harm: f64, i: usize) {
    let len = l.len();
    for e in patches(i, harm) {
        if e[2] <= 0.0 {
            continue;
        }
        let rx = len * e[2];
        let ry = l.h * e[3];
        let c = l.at(e[0], e[1]);
        for (dir, step) in [(0.5f64, 0.11), (-0.6f64, 0.13)] {
            let (s, co) = dir.sin_cos();
            let n = (1.0 / step) as i64;
            for j in -n..=n {
                let d = j as f64 * step;
                if d.abs() >= 1.0 {
                    continue;
                }
                // a chord a little short of the edge, so the patch's rim frays
                let half = (1.0 - d * d).sqrt() * (0.85 + 0.15 * ((j * 7) % 3) as f64 / 2.0);
                let a = [-co * half - s * d, -s * half + co * d];
                let b = [co * half - s * d, s * half + co * d];
                k.cut(
                    [c[0] + a[0] * rx, c[1] + a[1] * ry],
                    [c[0] + b[0] * rx, c[1] + b[1] * ry],
                    0.8,
                );
            }
        }
    }
}
