//! The setting, kept light so the birds are the picture (Larkin left his walkers on blank white paper):
//! the Siracho escarpment across the lake as one grey-blue wash, the far flocks a rosy line along the far
//! water, the lake a pale green wash brushed across in bands with the paper left bare between, the shore
//! of sinter and sand, and the hot springs on it, simmering, steaming and spouting.
//!
//! The setting is held: drawn from the same seed on every sheet (an animator lays one background under
//! every drawing), so only what moves is drawn anew.

use crate::flock::Rng;
use crate::hand::{Hand, INK};
use crate::springs::{Springs, SPRINGS};
use crate::view::View;

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Where the water meets the shore (m out from the eye) across the view.
pub fn shore(x: f32) -> f32 {
    1.58 + 0.1 * (x * 1.1 + 0.4).sin() + 0.05 * (x * 2.9).sin()
}

const WATER: [f32; 3] = [0.075, 0.035, 0.07];
const HILL: [f32; 3] = [0.3, 0.24, 0.17];
const SAND: [f32; 3] = [0.025, 0.06, 0.14];
const POOL: [f32; 3] = [0.13, 0.05, 0.03];
const RUST: [f32; 3] = [0.02, 0.1, 0.2];
const STEAM: [f32; 3] = [0.1, 0.085, 0.06];
/// The spray and the column's water: a pale blue-grey.
const SPRAY: [f32; 3] = [0.38, 0.24, 0.13];

/// The escarpment's top above the horizon at a screen fraction across (px up, for the view's focal length).
fn ridge(u: f32, f: f32) -> f32 {
    // a fault scarp: its top a long, nearly level line, notched by gullies
    let gully = (u * 23.0 + 0.7).sin().max(0.0).powi(6) * 0.012;
    let h = 0.085 + 0.018 * (u * 3.1 + 1.0).sin() + 0.006 * (u * 11.0).sin() + 0.02 * u - gully;
    h * f * 1.05
}

pub fn setting(h: &mut Hand) {
    let v = h.view;
    let hz = v.horizon();
    let rng = std::mem::replace(&mut h.rng, Rng::new(41));
    // the escarpment: vertical strokes of one wash from the water up to its ridge
    let step = 5.0 * v.ppp;
    let mut x = -step;
    while x < v.w + step {
        let top = hz - ridge(x / v.w, v.f);
        h.pool(&[[x, hz], [x, top]], step * 0.8, HILL);
        x += step;
    }
    // a second, paler ridge further off
    let mut x = -step;
    while x < v.w + step {
        let top = hz - ridge(x / v.w + 0.37, v.f) * 1.25 - 0.02 * v.f;
        h.pool(
            &[[x, hz], [x, top]],
            step * 0.8,
            [HILL[0] * 0.45, HILL[1] * 0.45, HILL[2] * 0.45],
        );
        x += step;
    }
    // the lake: bands brushed across, a sliver of bare paper left between some
    let mut z = 2.4;
    while z < 90.0 {
        let dz = 0.16 * z;
        let left = v.px([-v.half_width(z) - 2.0, 0.0, z]);
        let right = v.px([v.half_width(z) + 2.0, 0.0, z]);
        let near = v.px([0.0, 0.0, z]).map(|p| p[1]);
        let far = v.px([0.0, 0.0, z + dz]).map(|p| p[1]);
        if let (Some(l), Some(r), Some(n), Some(f)) = (left, right, near, far) {
            let half = ((n - f) * 0.5).max(0.6 * v.ppp);
            // each band in a few strokes, the paper left bare where one stops short of the next
            let y = (n + f) * 0.5;
            let mut x = l[0] - h.rng.unit() * 0.1 * v.w;
            while x < r[0] {
                let len = (0.25 + 0.6 * h.rng.unit()) * v.w;
                let gap = if h.rng.unit() < 0.3 {
                    0.04 * v.w * h.rng.unit()
                } else {
                    0.0
                };
                let dy = h.rng.signed() * half * 0.3;
                let thick = half * (1.15 + 0.25 * h.rng.unit());
                h.pool(&[[x, y + dy], [x + len, y - dy]], thick, WATER);
                x += len + gap;
            }
        }
        z += dz;
    }
    // the far flocks: tens of thousands along the far water, a rosy line of dabs
    for i in 0..380 {
        let u = h.rng.unit();
        let z = 30.0 + 120.0 * u * u;
        let x = h.rng.signed() * v.half_width(z) * 1.1;
        let clump = (x * 0.3 + i as f32 * 0.0).sin() * 0.5 + 0.5;
        if h.rng.unit() > 0.1 + 0.45 * clump {
            continue;
        }
        if let Some(p) = v.px([x, 0.0, z]) {
            let k = v.scale([x, 0.0, z]);
            let len = (0.2 + 1.4 * h.rng.unit()) * k;
            let r = (0.12 * k).max(0.4 * v.ppp);
            h.pool(
                &[[p[0] - len, p[1] - 0.5 * k], [p[0] + len, p[1] - 0.5 * k]],
                r,
                [0.03, 0.4, 0.27],
            );
        }
    }
    shore_and_sand(h, v);
    h.rng = rng;
}

fn shore_and_sand(h: &mut Hand, v: View) {
    // the shore: sand washed in, from the shoreline down off the paper
    let step = 9.0 * v.ppp;
    let hw = v.half_width(shore(0.0)) + 0.8;
    let n = (v.w / step) as usize + 6;
    let mut line = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = -hw + 2.0 * hw * i as f32 / n as f32;
        if let Some(p) = v.px([x, 0.0, shore(x)]) {
            line.push(p);
            h.pool(
                &[[p[0], p[1] + 2.0 * v.ppp], [p[0], v.h + 10.0]],
                step * 0.75,
                SAND,
            );
        }
    }
    h.pen(&line, 0.5 * v.ppp, 0.55);
    // pebbles and the sinter's cracks, a few pen marks
    for _ in 0..40 {
        let x = h.rng.signed() * 2.0;
        let z = 0.8 + h.rng.unit() * (shore(x) - 0.85);
        if let Some(p) = v.px([x, 0.0, z]) {
            let k = v.scale([x, 0.0, z]);
            let l = (0.03 + 0.05 * h.rng.unit()) * k;
            let tilt = h.rng.signed() * 0.3 * l;
            h.pen(
                &[[p[0] - l, p[1]], [p[0] + l, p[1] + tilt]],
                0.4 * v.ppp,
                0.4,
            );
        }
    }
}

/// The springs: pools with a rust-stained rim, bubbles breaking, a spout's column and spray, and steam.
pub fn springs(h: &mut Hand, s: &Springs) {
    let v = h.view;
    for (i, &(c, _)) in SPRINGS.iter().enumerate() {
        let k = v.scale([c[0], 0.0, c[1]]);
        let ring: Vec<[f32; 2]> = (0..=20)
            .filter_map(|j| {
                let a = j as f32 / 20.0 * std::f32::consts::TAU;
                v.px([c[0] + 0.24 * a.cos(), 0.0, c[1] + 0.13 * a.sin()])
            })
            .collect();
        let Some(o) = v.px([c[0], 0.0, c[1]]) else {
            continue;
        };
        ellipse(h, c, 0.32, 0.18, RUST);
        ellipse(h, c, 0.24, 0.13, POOL);
        h.pen(&ring, 0.4 * v.ppp, 0.35);
        let sp = s.springs[i];
        // a bubble rising and breaking: a ring of ink that grows and opens
        let bx = o[0] + (sp.bubble * 7.0 + i as f32).sin() * 0.12 * k;
        h.pen(
            &(0..=8)
                .map(|j| {
                    let a = j as f32 / 8.0 * std::f32::consts::TAU;
                    let r = (0.01 + 0.04 * sp.bubble) * k;
                    [bx + r * a.cos(), o[1] + 0.5 * r * a.sin()]
                })
                .collect::<Vec<_>>(),
            0.4 * v.ppp,
            0.7 * (1.0 - sp.bubble),
        );
        if sp.column > 0.02 {
            column(h, c, sp.column);
        }
    }
    // the spray: pale drops of water, a little wash each
    for d in &s.drops {
        if let Some(p) = v.px(d.p) {
            let k = v.scale(d.p);
            h.pool(&[p], 0.02 * k, SPRAY);
        }
    }
    // the steam: each puff a few pale washes, broken, so the paper shows between
    for q in &s.puffs {
        let fade = (1.0 - q.age / q.life).clamp(0.0, 1.0) * (q.age / 0.4).min(1.0);
        if let Some(p) = v.px(q.p) {
            let k = v.scale(q.p);
            let ab = [STEAM[0] * fade, STEAM[1] * fade, STEAM[2] * fade];
            for _ in 0..3 {
                let o = [
                    h.rng.signed() * 0.6 * q.r * k,
                    h.rng.signed() * 0.4 * q.r * k,
                ];
                let r = (0.35 + 0.25 * h.rng.unit()) * q.r * k;
                h.pool(&[[p[0] + o[0], p[1] + o[1]]], r, ab);
            }
        }
    }
}

/// A pool of wash lying flat on the ground: an ellipse (m) filled with strokes across it.
fn ellipse(h: &mut Hand, c: [f32; 2], rx: f32, rz: f32, ab: [f32; 3]) {
    let v = h.view;
    let n = 22;
    for j in 0..=n {
        let u = j as f32 / n as f32 * 2.0 - 1.0;
        let z = c[1] + u * rz;
        let w = rx * (1.0 - u * u).max(0.0).sqrt();
        let (Some(a), Some(b)) = (v.px([c[0] - w, 0.0, z]), v.px([c[0] + w, 0.0, z])) else {
            continue;
        };
        let k = v.scale([c[0], 0.0, z]);
        h.pool(&[a, b], rz / n as f32 * k * 0.9, ab);
    }
}

/// A geyser's column: a pale wash shot up with a few quick strokes of blue-grey along it.
fn column(h: &mut Hand, c: [f32; 2], top: f32) {
    let v = h.view;
    let (Some(a), Some(b)) = (v.px([c[0], 0.0, c[1]]), v.px([c[0], top, c[1]])) else {
        return;
    };
    let k = v.scale([c[0], 0.0, c[1]]);
    let water = [0.3, 0.19, 0.11];
    h.pool(&[a, lerp(a, b, 0.7)], 0.06 * k, water);
    h.pool(&[lerp(a, b, 0.55), b], 0.11 * k, water);
    h.pool(&[b], 0.2 * k, STEAM);
    // the water's strands, rising and falling back outward at the top
    for j in 0..7 {
        let x = (j as f32 - 3.0) * 0.022 * k + h.rng.signed() * 0.008 * k;
        let len = 0.75 + 0.25 * h.rng.unit();
        let top = [a[0] + x * 1.6, a[1] + (b[1] - a[1]) * len];
        let out = if x < 0.0 { -1.0 } else { 1.0 };
        let fall = [
            top[0] + out * (0.12 + 0.1 * h.rng.unit()) * k,
            top[1] + 0.25 * (a[1] - b[1]).abs() * h.rng.unit(),
        ];
        h.brush(
            &[
                [a[0] + x * 0.6, a[1]],
                [a[0] + x * 1.1, a[1] + (b[1] - a[1]) * len * 0.55],
                top,
                [top[0] + out * 0.06 * k, top[1] - 0.02 * k],
                fall,
            ],
            0.012 * k,
            0.004 * k,
            [0.6, 0.7, 0.8, 0.75],
        );
    }
    let _ = INK;
}
