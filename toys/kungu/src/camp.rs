//! On the sand: the hearth where the flies are boiled before they are pressed, the mat the cakes dry on, and
//! a canoe pulled up out of the water. Inked as the rest of the background is, each contour one movement of
//! the pen, retraced on every sheet.

use crate::ink::{inside, Pen, Sheet};

/// Cakes the mat has room for.
const MAT_SLOTS: u32 = 6;

/// A lumpy round (a stone, a cake): `n` points round `c`, each pushed in or out a little, the same on every
/// sheet (`seed`), so it is the same stone traced again rather than a new one.
fn lump(c: [f64; 2], rx: f64, ry: f64, seed: u64) -> [[f64; 2]; 9] {
    let mut out = [[0.0; 2]; 9];
    for (i, p) in out.iter_mut().enumerate() {
        let a = i as f64 / 8.0 * std::f64::consts::TAU;
        let h = ((seed.wrapping_mul(31).wrapping_add(i as u64 % 8) * 2_654_435_761) % 1000) as f64
            / 1000.0;
        let r = 0.85 + 0.25 * h;
        *p = [c[0] + rx * r * a.cos(), c[1] + ry * r * a.sin()];
    }
    out
}

fn bounds(poly: &[[f64; 2]]) -> ([f64; 2], [f64; 2]) {
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    for p in poly {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    (lo, hi)
}

/// The mat, bottom right: a rectangle of woven papyrus lying on the sand, seen at a slant, with the cakes
/// pressed so far, each a dark lumpy round hatched across.
pub fn mat(pen: &mut Pen, s: &Sheet, cakes: u32) {
    let u = s.size[0] / 100.0;
    let c = [s.size[0] * 0.7, s.size[1] * 0.925];
    let quad = [
        [c[0] - 16.0 * u, c[1] - 3.0 * u],
        [c[0] + 13.0 * u, c[1] - 3.8 * u],
        [c[0] + 18.0 * u, c[1] + 4.0 * u],
        [c[0] - 13.0 * u, c[1] + 4.8 * u],
    ];
    pen.flow(&[quad[0], quad[1], quad[2]], 1.2);
    pen.flow(&[quad[2], quad[3], quad[0]], 1.2);
    // the weave: strands across, drawn short and alternating
    for k in 1..12 {
        let t = k as f64 / 12.0;
        let a = [
            quad[0][0] + (quad[1][0] - quad[0][0]) * t,
            quad[0][1] + (quad[1][1] - quad[0][1]) * t,
        ];
        let b = [
            quad[3][0] + (quad[2][0] - quad[3][0]) * t,
            quad[3][1] + (quad[2][1] - quad[3][1]) * t,
        ];
        pen.stroke_px(a, b, 0.4);
    }
    for i in 0..cakes.min(MAT_SLOTS) {
        let t = (i as f64 + 0.5) / MAT_SLOTS as f64;
        let cc = [
            c[0] - 13.0 * u + 28.0 * u * t,
            c[1] + ((i % 2) as f64 - 0.5) * 3.5 * u,
        ];
        let r = 2.2 * u;
        let poly = lump(cc, r, r * 0.6, i as u64 + 3);
        let mut ring = poly.to_vec();
        ring.push(poly[0]);
        pen.flow(&ring, 1.3);
        let (lo, hi) = bounds(&poly);
        pen.hatch(lo, hi, -0.5, 0.9, &|p| inside(&poly, p));
    }
}

/// The hearth, bottom left: three stones, a pot where the flies are boiled before they are pressed, the fire
/// under it and its smoke, a real smoke beside the lake's.
pub fn hearth(pen: &mut Pen, s: &Sheet, t: f64) {
    let u = s.size[0] / 100.0;
    let base = [s.size[0] * 0.22, s.size[1] * 0.93];
    for (i, dx) in [-6.5f64, 0.0, 6.5].iter().enumerate() {
        let c = [
            base[0] + dx * u,
            base[1] + if *dx == 0.0 { -0.8 } else { 1.0 } * u,
        ];
        let poly = lump(c, 2.8 * u, 1.8 * u, i as u64 + 11);
        let mut ring = poly.to_vec();
        ring.push(poly[0]);
        pen.flow(&ring, 1.4);
        let (lo, hi) = bounds(&poly);
        let half = [c[0] + 0.5 * u, lo[1]];
        pen.hatch(half, hi, 0.9, 1.1, &|p| inside(&poly, p));
    }
    // the pot: a round belly narrowing to its neck, a lip, dark down its shadow side
    let pot = [base[0], base[1] - 8.0 * u];
    let (rx, ry) = (7.2 * u, 5.6 * u);
    let neck = 3.8 * u;
    let left = [
        [pot[0] - neck, pot[1] - ry * 0.95],
        [pot[0] - rx, pot[1] - ry * 0.2],
        [pot[0] - rx * 0.8, pot[1] + ry * 0.6],
        [pot[0], pot[1] + ry],
    ];
    let right = [
        [pot[0] + neck, pot[1] - ry * 0.95],
        [pot[0] + rx, pot[1] - ry * 0.2],
        [pot[0] + rx * 0.8, pot[1] + ry * 0.6],
        [pot[0], pot[1] + ry],
    ];
    pen.flow(&left, 1.8);
    pen.flow(&right, 1.8);
    pen.ellipse([pot[0], pot[1] - ry * 0.98], neck * 1.15, 1.1 * u, 1.3);
    let body = [
        right[0],
        right[1],
        right[2],
        right[3],
        [pot[0] + 2.5 * u, pot[1]],
    ];
    let (lo, hi) = bounds(&body);
    pen.hatch(lo, hi, 1.3, 1.3, &|p| inside(&body, p));
    // the fire's tongues, new on every sheet
    for k in 0..5 {
        let x = base[0] + (k as f64 - 2.0) * 2.0 * u;
        let h = (2.5 + 2.0 * pen.rng.unit()) * u;
        let tip = [x + pen.rng.signed() * 1.2 * u, base[1] - 1.5 * u - h];
        pen.flow(
            &[
                [x - 0.8 * u, base[1]],
                [x - 0.2 * u, base[1] - h * 0.5],
                tip,
            ],
            0.9,
        );
        pen.flow(
            &[
                tip,
                [x + 0.3 * u, base[1] - h * 0.4],
                [x + 0.8 * u, base[1]],
            ],
            0.9,
        );
    }
    // the smoke: a curling wisp drifting off with the breeze, one wandering outline each side
    let mut l = [[0.0; 2]; 8];
    let mut r = [[0.0; 2]; 8];
    for k in 0..8 {
        let y = pot[1] - 7.5 * u - k as f64 * 2.3 * u;
        let x = pot[0] + 1.0 * u + k as f64 * 0.9 * u + (t * 1.3 - k as f64 * 0.7).sin() * 1.3 * u;
        let w = (0.6 + k as f64 * 0.3) * u;
        l[k] = [x - w, y];
        r[k] = [x + w, y];
    }
    pen.flow(&l, 0.8);
    pen.flow(&r, 0.8);
}

/// A canoe pulled up on the sand at the right, its bow toward the water, a paddle laid across it.
pub fn canoe(pen: &mut Pen, s: &Sheet) {
    let u = s.size[0] / 100.0;
    let c = [s.size[0] * 0.74, s.size[1] * 0.835];
    let (bow, stern) = (
        [c[0] - 22.0 * u, c[1] - 6.0 * u],
        [c[0] + 20.0 * u, c[1] + 3.0 * u],
    );
    let top_near = [bow, [c[0] - 4.0 * u, c[1] + 0.5 * u], stern];
    let top_far = [bow, [c[0] - 2.0 * u, c[1] - 4.5 * u], stern];
    let keel = [
        bow,
        [c[0] - 6.0 * u, c[1] + 4.5 * u],
        [c[0] + 12.0 * u, c[1] + 5.5 * u],
        stern,
    ];
    pen.flow(&top_near, 1.6);
    pen.flow(&top_far, 1.1);
    pen.flow(&keel, 1.6);
    // the hull's side in shadow
    let side = [
        bow,
        [c[0] - 4.0 * u, c[1] + 0.5 * u],
        stern,
        [c[0] + 12.0 * u, c[1] + 5.5 * u],
        [c[0] - 6.0 * u, c[1] + 4.5 * u],
    ];
    let (lo, hi) = bounds(&side);
    pen.hatch(lo, hi, 0.15, 1.2, &|p| inside(&side, p));
    // the ribs inside, and the paddle across the gunwales
    for k in 1..5 {
        let t = k as f64 / 5.0;
        let x = bow[0] + (stern[0] - bow[0]) * t;
        let y = bow[1] + (stern[1] - bow[1]) * t;
        pen.stroke_px(
            [x, y - 2.5 * u * (1.0 - (2.0 * t - 1.0).powi(2))],
            [x + 0.5 * u, y + 1.5 * u * (1.0 - (2.0 * t - 1.0).powi(2))],
            0.6,
        );
    }
    pen.flow(
        &[
            [c[0] - 8.0 * u, c[1] - 7.0 * u],
            [c[0] + 2.0 * u, c[1] - 1.0 * u],
            [c[0] + 9.0 * u, c[1] + 3.5 * u],
        ],
        1.1,
    );
    pen.ellipse([c[0] + 10.5 * u, c[1] + 4.2 * u], 2.0 * u, 0.9 * u, 1.2);
}
