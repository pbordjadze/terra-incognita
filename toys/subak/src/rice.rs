//! What grows in a subak's terraces, cut plot by plot: last year's stubble, the flood, the rice in its rows
//! (seedlings, tufts, the heads bowing as they ripen), the sheaves after the harvest; the planthoppers at
//! the stems and the brown, burnt-down patches they leave (hopperburn), the cracks of a field gone dry,
//! and the planthoppers crossing to a neighbour's rice.

use crate::figures::{hopper, sheaf};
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
    // each leaf its own hill: how often its terraces bend and how deeply
    let freq = 11.0 + 12.0 * (phase * 0.37).fract();
    let amp = amp * (0.55 + 0.7 * (phase * 0.61).fract());
    LIPS[k.min(3)]
        + amp * (u * freq + phase + k as f64 * 0.9).sin()
        + amp * 0.5 * (u * freq * 2.4 + phase * 1.7).sin()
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
        }
        Stage::Cut => {
            let good = f.harvest() >= GOOD;
            let sheaves = if good {
                2
            } else {
                usize::from(f.harvest() > 0.2)
            };
            for j in 0..sheaves {
                sheaf(
                    k,
                    at(0.28 + 0.44 * j as f64, 0.92),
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
        &[-0.7]
    } else {
        &[-1.0, 0.0, 1.0]
    };
    // ripe, a field is one row of heavy heads, so it reads as gold at a glance, not as hatching
    let rows = if head > 0.3 { 1 } else { 2 };
    for row in 0..rows {
        for j in 0..3 {
            if sparse && (row + j) % 2 == 1 {
                continue;
            }
            let b = at(
                0.18 + 0.3 * j as f64 + 0.1 * row as f64,
                if rows == 1 {
                    0.85
                } else {
                    0.6 + 0.32 * row as f64
                },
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
                for g in [1, 3] {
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

/// Mud gone dry: the cracks open into a net of small polygons, more of its sides as it dries.
fn crack(k: &mut Knife, at: &dyn Fn(f64, f64) -> P, count: usize, n: usize) {
    let mut r = Rng::new(n as u64 * 101 + 3);
    // a jittered grid of corners, four across and three down
    let mut c = [[[0.0; 2]; 4]; 3];
    for (y, row) in c.iter_mut().enumerate() {
        for (x, p) in row.iter_mut().enumerate() {
            let a = (x as f64 + 0.5 + 0.45 * r.signed()) / 4.0;
            let b = (y as f64 + 0.5 + 0.45 * r.signed()) / 3.0;
            *p = [a.clamp(0.04, 0.96), (0.35 + 0.6 * b).clamp(0.38, 0.97)];
        }
    }
    let keep = [0.35, 0.65, 1.0][count.clamp(1, 3) - 1];
    for y in 0..3 {
        for x in 0..4 {
            let p = c[y][x];
            if x < 3 && r.unit() < keep {
                k.cut(at(p[0], p[1]), at(c[y][x + 1][0], c[y][x + 1][1]), 0.45);
            }
            if y < 2 && r.unit() < keep {
                k.cut(at(p[0], p[1]), at(c[y + 1][x][0], c[y + 1][x][1]), 0.45);
            }
        }
    }
}

/// The planthoppers on a leaf: a few figures, each sitting a while at the stems, then hopping on.
pub fn hoppers(k: &mut Knife, l: &Leaf, f: &Field, y: &Year, clock: f64, i: usize) {
    let live = matches!(f.stage(y.t), Stage::Grow | Stage::Ripe | Stage::Fallow);
    if !live {
        return;
    }
    let n = (f.pests * 10.0).round() as usize;
    let s = l.h * 0.12;
    for j in 0..n {
        let rate = 0.45 + 0.2 * hash(i * 7 + j, 3);
        let tt = clock * rate + hash(i * 11 + j, 4);
        let slot = tt.floor() as usize;
        let ph = tt.fract();
        let spot = |q: usize| {
            let mut u = 0.17 + 0.66 * hash(i * 131 + j * 17 + q, 5);
            if (u - 0.54).abs() < 0.05 {
                u += 0.1;
            }
            [u, 0.4 + 0.45 * hash(i * 137 + j * 19 + q, 6)]
        };
        let (a, b) = (spot(slot), spot(slot + 1));
        // sitting for most of the slot, then a hop in an arc
        let hop = ((ph - 0.8) / 0.2).clamp(0.0, 1.0);
        let u = a[0] + (b[0] - a[0]) * hop;
        let v = a[1] + (b[1] - a[1]) * hop - 0.25 * (std::f64::consts::PI * hop).sin();
        let dir = if b[0] >= a[0] { 1.0 } else { -1.0 };
        hopper(k, l.at(u, v), s, dir, (std::f64::consts::PI * hop).sin());
    }
}

/// The planthoppers crossing from leaf to leaf: they leave a leaf at its edge and come in at the
/// neighbour's facing edge, so a stream of them can be followed down (or up) the terraces.
pub fn crossings(
    k: &mut Knife,
    leaves: &[Leaf],
    y: &Year,
    clock: f64,
    keep: &dyn Fn(usize) -> bool,
) {
    let s = leaves.first().map_or(1.0, |l| l.h * 0.12);
    for (i, f) in y.fields.iter().enumerate() {
        for (dir, &m) in f.moved.iter().enumerate() {
            if m < 0.004 || !keep(i) {
                continue;
            }
            let Some(j) = (if dir == 0 {
                i.checked_sub(1)
            } else {
                Some(i + 1)
            }) else {
                continue;
            };
            let (Some(from), Some(to)) = (leaves.get(i), leaves.get(j)) else {
                continue;
            };
            let count = 1 + (m * 25.0).min(3.0) as usize;
            for q in 0..count {
                let ph = (clock * 0.6 + q as f64 / count as f64 + i as f64 * 0.13) % 1.0;
                let u = 0.2 + 0.6 * hash(i * 29 + q * 5 + dir, 8);
                let up = dir == 0;
                let side = if q % 2 == 0 { 1.0 } else { -1.0 };
                if ph < 0.5 {
                    let w = ph / 0.5;
                    let v = if up { 0.55 - 0.65 * w } else { 0.55 + 0.6 * w };
                    if (0.0..=1.0).contains(&v) {
                        hopper(k, from.at(u, v), s, side, 1.0);
                    }
                } else {
                    let w = (ph - 0.5) / 0.5;
                    let v = if up { 1.05 - 0.5 * w } else { -0.05 + 0.5 * w };
                    if (0.0..=1.0).contains(&v) {
                        hopper(k, to.at(u, v), s, side, 1.0 - w);
                    }
                }
            }
        }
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

/// Hopperburn: each patch shaded with one direction of broken strokes at the knife's own spacing (a
/// shade, not a scribble), the rice in it fallen.
pub fn burn(k: &mut Knife, l: &Leaf, harm: f64, i: usize) {
    let len = l.len();
    for (pi, e) in patches(i, harm).into_iter().enumerate() {
        if e[2] <= 0.0 {
            continue;
        }
        let rx = len * e[2];
        let ry = l.h * e[3];
        let c = l.at(e[0], e[1]);
        // strokes about 5 points apart, however big the patch
        let gap = (5.0 * k.ppp / rx.min(ry).max(1.0)).max(0.22);
        let (s, co) = 0.55f64.sin_cos();
        let n = (1.0 / gap) as i64;
        for j in -n..=n {
            let d = j as f64 * gap;
            if d.abs() >= 1.0 {
                continue;
            }
            let half = (1.0 - d * d).sqrt() * 0.85;
            // each stroke broken once, where the knife lifted
            let lift = 0.25 * hash(pi * 41 + (j + 50) as usize, 9) - 0.12;
            for (a0, a1) in [(-half, lift - 0.08), (lift + 0.08, half)] {
                if a1 - a0 < 0.1 {
                    continue;
                }
                let a = [co * a0 - s * d, s * a0 + co * d];
                let b = [co * a1 - s * d, s * a1 + co * d];
                k.cut(
                    [c[0] + a[0] * rx, c[1] + a[1] * ry],
                    [c[0] + b[0] * rx, c[1] + b[1] * ry],
                    0.75,
                );
            }
        }
    }
}
