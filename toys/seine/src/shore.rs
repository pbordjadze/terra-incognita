//! What stays put, painted once over the ground (ground.wgsl) with the same brush: the far coast's palms at
//! the horizon, and coconut palms leaning in over the beach.

use crate::brush::Brush;
use crate::game::hash;
use crate::lay::{Lay, HORIZON};

const TRUNK: [f32; 4] = [0.42, 0.30, 0.20, 1.0];
const FROND: [f32; 4] = [0.10, 0.34, 0.16, 1.0];
const FROND_LIGHT: [f32; 4] = [0.40, 0.62, 0.22, 1.0];
const INK: [f32; 4] = [0.06, 0.04, 0.03, 1.0];

pub fn paint(b: &mut Brush, l: &Lay) {
    far_coast(b, l);
    palm(b, l, [l.w * 0.03, l.h * 0.62], l.w * 0.7, 0.22, 3);
    palm(b, l, [l.w * 1.02, l.h * 0.55], l.w * 0.42, -0.3, 7);
}

/// The coast running off to the east, a low band of palms on the horizon.
fn far_coast(b: &mut Brush, l: &Lay) {
    let y = l.h * HORIZON;
    let x1 = l.w * 0.3;
    b.flat(
        [0.0, y + 1.5 * l.ppp],
        [x1, y + 0.2 * l.ppp],
        [2.2 * l.ppp, 0.6 * l.ppp],
        [0.12, 0.26, 0.18, 1.0],
        0.3,
    );
    b.flat(
        [0.0, y + 3.0 * l.ppp],
        [x1 * 0.8, y + 1.6 * l.ppp],
        [1.0 * l.ppp, 0.4 * l.ppp],
        [0.85, 0.72, 0.50, 1.0],
        0.2,
    );
    let mut x = 2.0 * l.ppp;
    let mut k = 0u32;
    while x < x1 * 0.9 {
        let h = (5.0 + 5.0 * hash(k, 1, 9)) * l.ppp * (1.0 - x / x1 * 0.6);
        let base = [x, y + 1.0 * l.ppp - x / x1 * 1.2 * l.ppp];
        let top = [x + (hash(k, 2, 9) - 0.5) * 2.0 * l.ppp, base[1] - h];
        b.line(base, top, 0.35 * l.ppp, [0.10, 0.18, 0.12, 1.0]);
        for j in 0..5 {
            let a = -2.6 + j as f32 * 0.55;
            let r = h * 0.35;
            b.line(
                top,
                [top[0] + a.cos() * r, top[1] + a.sin() * r * 0.5 + r * 0.3],
                0.4 * l.ppp,
                [0.08, 0.20, 0.12, 1.0],
            );
        }
        x += (3.0 + 5.0 * hash(k, 3, 9)) * l.ppp;
        k += 1;
    }
}

/// A coconut palm: the trunk's curve in segments, banded, then the fronds' strokes from the crown, dark
/// first and the light along them.
fn palm(b: &mut Brush, l: &Lay, foot: [f32; 2], tall: f32, lean: f32, seed: u32) {
    let n = 9;
    let mut prev = foot;
    let mut crown = foot;
    let w0 = tall * 0.035;
    for i in 1..=n {
        let f = i as f32 / n as f32;
        let p = [foot[0] + lean * tall * f * f, foot[1] - tall * f];
        let w = w0 * (1.0 - 0.45 * f);
        b.form(prev, p, [w * 1.05, w], TRUNK, (0.8 * l.ppp).max(0.8));
        b.flat(
            [prev[0] - w * 0.9, prev[1]],
            [prev[0] + w * 0.9, prev[1] - w * 0.2],
            [w * 0.12, w * 0.12],
            [0.25, 0.17, 0.10, 1.0],
            0.4,
        );
        prev = p;
        crown = p;
    }
    let r = tall * 0.36;
    for j in 0..11u32 {
        let a = -std::f32::consts::PI * (0.05 + 0.9 * (j as f32 / 10.0))
            + (hash(seed, j, 4) - 0.5) * 0.3;
        let droop = 0.35 + 0.4 * hash(seed, j, 5);
        let mid = [crown[0] + a.cos() * r * 0.55, crown[1] + a.sin() * r * 0.35];
        let tip = [
            crown[0] + a.cos() * r,
            crown[1] + a.sin() * r * 0.2 + r * droop,
        ];
        b.line_tapered(crown, mid, [w0 * 0.55, w0 * 0.45], INK);
        b.line_tapered(mid, tip, [w0 * 0.45, w0 * 0.1], INK);
        b.flat(crown, mid, [w0 * 0.45, w0 * 0.35], FROND, 0.0);
        b.flat(mid, tip, [w0 * 0.35, w0 * 0.08], FROND, 0.3);
        b.flat(crown, mid, [w0 * 0.12, w0 * 0.1], FROND_LIGHT, 0.4);
        // the leaflets, a comb of short strokes down each side
        for k in 1..8 {
            let f = k as f32 / 8.0;
            let q = [
                crown[0] + (tip[0] - crown[0]) * f,
                crown[1] + (tip[1] - crown[1]) * f + (f * 3.14).sin() * r * 0.1,
            ];
            let len = r * 0.16 * (1.0 - f * 0.6);
            b.flat(
                q,
                [q[0] - len * 0.3, q[1] + len],
                [w0 * 0.14, w0 * 0.03],
                FROND,
                0.5,
            );
            b.flat(
                q,
                [q[0] + len * 0.3, q[1] + len],
                [w0 * 0.14, w0 * 0.03],
                FROND,
                0.5,
            );
        }
    }
    b.dab(
        [crown[0] - w0 * 0.6, crown[1]],
        [crown[0] + w0 * 0.6, crown[1] + w0 * 0.3],
        w0 * 0.5,
        [0.35, 0.25, 0.12, 1.0],
    );
}
