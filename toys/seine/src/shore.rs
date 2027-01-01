//! What stays put, drawn once over the décor's fields (ground.wgsl) as the film's forests were: out of
//! elements drawn one by one and coloured by hand, after the Douanier Rousseau's jungles, every leaf its own
//! shape with its own line, the dark ones laid first and the lighter over them. The far coast's palms at
//! the horizon, and two coconut palms leaning in over the beach.

use crate::brush::Brush;
use crate::game::hash;
use crate::lay::{Lay, HORIZON};

const TRUNK: [f32; 4] = [0.56, 0.42, 0.28, 1.0];
const TRUNK_RING: [f32; 4] = [0.44, 0.32, 0.20, 1.0];
/// The greens, darkest first, as the leaves are laid.
const GREENS: [[f32; 4]; 4] = [
    [0.06, 0.26, 0.18, 1.0],
    [0.12, 0.40, 0.20, 1.0],
    [0.28, 0.56, 0.22, 1.0],
    [0.52, 0.70, 0.28, 1.0],
];
const NUT: [f32; 4] = [0.52, 0.40, 0.16, 1.0];

pub fn paint(b: &mut Brush, l: &Lay) {
    far_coast(b, l);
    palm(b, l, [l.w * 0.02, l.h * 0.60], l.w * 0.66, 0.24, 3);
    palm(b, l, [l.w * 1.03, l.h * 0.52], l.w * 0.44, -0.32, 7);
}

/// The coast running off to the east: a low drawn strip of sand and a band of palms on the horizon.
fn far_coast(b: &mut Brush, l: &Lay) {
    let y = l.h * HORIZON;
    let x1 = l.w * 0.34;
    let p = l.ppp;
    b.decor(
        [0.0, y + 1.2 * p],
        [x1, y + 0.1 * p],
        [1.4 * p, 0.4 * p],
        [0.93, 0.80, 0.56, 1.0],
        0.4 * p,
    );
    let mut x = 2.0 * p;
    let mut k = 0u32;
    while x < x1 * 0.92 {
        let h = (6.0 + 6.0 * hash(k, 1, 9)) * p * (1.0 - x / x1 * 0.6);
        let base = [x, y + 0.6 * p - x / x1 * 1.0 * p];
        let top = [x + (hash(k, 2, 9) - 0.5) * 2.0 * p, base[1] - h];
        b.line(base, top, 0.4 * p, GREENS[0]);
        for j in 0..6 {
            let a = -2.8 + j as f32 * 0.55;
            let r = h * 0.42;
            let tip = [top[0] + a.cos() * r, top[1] + a.sin() * r * 0.45 + r * 0.35];
            b.decor(top, tip, [0.7 * p, 0.25 * p], GREENS[j % 2], 0.25 * p);
        }
        x += (3.0 + 4.0 * hash(k, 3, 9)) * p;
        k += 1;
    }
}

/// A coconut palm: the trunk drawn ring by ring, then the fronds, each a midrib and its leaflets drawn one
/// by one, the far fronds dark and the near ones light, the nuts in the crown.
fn palm(b: &mut Brush, l: &Lay, foot: [f32; 2], tall: f32, lean: f32, seed: u32) {
    let n = 16;
    let mut prev = foot;
    let w0 = tall * 0.032;
    let ink = (0.5 * l.ppp).max(0.6);
    for i in 1..=n {
        let f = i as f32 / n as f32;
        let q = [foot[0] + lean * tall * f * f, foot[1] - tall * f];
        let w = w0 * (1.0 - 0.4 * f);
        b.decor(prev, q, [w * 1.04, w], TRUNK, ink);
        b.line(
            [prev[0] - w * 0.95, prev[1]],
            [prev[0] + w * 0.95, prev[1] - w * 0.25],
            ink * 0.8,
            TRUNK_RING,
        );
        prev = q;
    }
    let crown = prev;
    let r = tall * 0.5;
    // the fronds back to front: darkest first
    for layer in 0..3usize {
        for j in 0..7u32 {
            let jj = j + layer as u32 * 7;
            let a = -std::f32::consts::PI * (0.02 + 0.96 * (j as f32 + 0.5 * layer as f32) / 7.0)
                + (hash(seed, jj, 4) - 0.5) * 0.25;
            let reach = r * (0.75 + 0.25 * hash(seed, jj, 6)) * (1.0 - 0.12 * layer as f32);
            let droop = 0.25 + 0.45 * hash(seed, jj, 5);
            frond(b, crown, a, reach, droop, w0, ink, layer, seed + jj);
        }
        if layer == 1 {
            for k in 0..4 {
                let off = [
                    (k as f32 - 1.5) * w0 * 0.9,
                    w0 * (0.4 + 0.3 * (k % 2) as f32),
                ];
                let c = [crown[0] + off[0], crown[1] + off[1]];
                b.decor(c, [c[0], c[1] + w0 * 0.2], [w0 * 0.5, w0 * 0.5], NUT, ink);
            }
        }
    }
}

/// One frond: its midrib curving out and down, a leaflet drawn either side at every step, pointed at
/// both ends, in this layer's green.
#[allow(clippy::too_many_arguments)] // a frond is its place, its angle, its reach and droop, and how it is drawn
fn frond(
    b: &mut Brush,
    crown: [f32; 2],
    a: f32,
    reach: f32,
    droop: f32,
    w0: f32,
    ink: f32,
    layer: usize,
    seed: u32,
) {
    let green = GREENS[(layer + (seed as usize % 2)).min(3)];
    let point = |f: f32| {
        [
            crown[0] + a.cos() * reach * f,
            crown[1] + a.sin() * reach * f * 0.45 + reach * droop * f * f,
        ]
    };
    let steps = 11;
    let mut prev = crown;
    for k in 1..=steps {
        let f = k as f32 / steps as f32;
        let q = point(f);
        b.line(prev, q, w0 * 0.07 * (1.2 - f), GREENS[0]);
        let len = reach * 0.2 * (1.0 - 0.6 * f) * (0.85 + 0.3 * hash(seed, k, 8));
        let d = [q[0] - prev[0], q[1] - prev[1]];
        let dl = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let (tx, ty) = (d[0] / dl, d[1] / dl);
        for side in [-1.0f32, 1.0] {
            // a leaflet hangs from the midrib, swept back along it and down
            let nx = -ty * side;
            let ny = tx * side;
            let tip = [
                q[0] + (nx * 0.55 + tx * 0.5) * len,
                q[1] + (ny * 0.55 + ty * 0.5) * len + len * 0.45,
            ];
            let mid = [(q[0] + tip[0]) * 0.5, (q[1] + tip[1]) * 0.5];
            let wl = w0 * 0.3 * (1.0 - 0.5 * f);
            b.decor(q, mid, [wl * 0.4, wl], green, ink * 0.7);
            b.decor(mid, tip, [wl, wl * 0.15], green, ink * 0.7);
        }
        prev = q;
    }
}
