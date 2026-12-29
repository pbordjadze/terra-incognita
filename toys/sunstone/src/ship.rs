//! The knarr round the navigator, cut in paper: the inside of the hull (dark), its strakes and thwarts,
//! the gunwales in white running to the stem, the stem post's curl in three lines (Eggeling's harp of
//! curves), and behind, the mast and the striped sail. Ship-fixed, seen from where the navigator stands,
//! so turning to look round shows the rails swing past.

use crate::cut::{bar, Stand};
use crate::deck::{foil, grey, paper};
use crate::eye::{clip_near, Eye};

/// Half the ship's length and its beam, m (a knarr of about 16 m; SOURCES.md).
const HALF: f32 = 8.0;
const BEAM: f32 = 2.3;
const RIM: f32 = 1.6;
const N: usize = 18;

/// The rail's point `k` of `N` along one side (0 stern, N bow): (forward, half-beam, height).
fn rail(k: usize, inset: f32, drop: f32) -> [f32; 3] {
    let s = -1.0 + 2.0 * k as f32 / N as f32;
    let half = BEAM * (1.0 - s * s).max(0.0).powf(0.6) * inset;
    [HALF * s * 0.98, half, RIM + 0.7 * s.powi(4) - drop]
}

pub fn lay(stand: &mut Stand, eye: &Eye) {
    let mut poly: Vec<[f32; 3]> = Vec::with_capacity(2 * N + 2);
    let mut cut: Vec<[f32; 3]> = Vec::with_capacity(2 * N + 8);
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(2 * N + 8);
    // the hull's inside: everything within the rail is the ship
    for k in 0..=N {
        let p = rail(k, 1.0, 0.0);
        poly.push(eye.ship(p[0], p[1], p[2]));
    }
    for k in (1..N).rev() {
        let p = rail(k, 1.0, 0.0);
        poly.push(eye.ship(p[0], -p[1], p[2]));
    }
    clip_near(&poly, 0.3, &mut cut);
    if cut.len() >= 3 {
        pts.clear();
        pts.extend(cut.iter().map(|q| eye.px(*q)));
        stand.flat(&pts, pts[0], 0.0, grey(0.1, 200.0), 1.0);
    }
    // strakes on the inside and the thwarts across
    for (j, (inset, drop)) in [(0.93, 0.35), (0.84, 0.7)].into_iter().enumerate() {
        for side in [1.0, -1.0] {
            line(
                stand,
                eye,
                |k| {
                    let p = rail(k, inset, drop);
                    [p[0], p[1] * side, p[2]]
                },
                0.05,
                grey(0.3, 210.0 + j as f32),
            );
        }
    }
    for x in [-5.0f32, -2.0, 2.5, 4.4] {
        let s = x / HALF;
        let half = BEAM * (1.0 - s * s).max(0.0).powf(0.6) * 0.95;
        seg(
            stand,
            eye,
            [x, -half, RIM - 0.5],
            [x, half, RIM - 0.5],
            0.14,
            grey(0.42, 220.0),
        );
    }
    // the gunwales
    for side in [1.0, -1.0] {
        line(
            stand,
            eye,
            |k| {
                let p = rail(k, 1.0, 0.0);
                [p[0], p[1] * side, p[2]]
            },
            0.09,
            paper(230.0 + side),
        );
    }
    // the mast and the sail, behind the navigator
    seg(
        stand,
        eye,
        [0.0, 0.0, RIM - 0.6],
        [0.0, 0.0, 12.5],
        0.16,
        paper(240.0),
    );
    sail(stand, eye);
    // the stem and the stern post, each a curl in three lines
    for (end, sign) in [(HALF, 1.0f32), (-HALF, -1.0)] {
        for (j, r) in [0.0f32, 0.18, 0.36].into_iter().enumerate() {
            let curl: Vec<[f32; 3]> = (0..=10)
                .map(|i| {
                    let a = i as f32 / 10.0 * 4.2;
                    let rr = (0.55 - r * 0.4) * (1.0 - 0.1 * a);
                    [
                        end + sign * (0.15 + rr * a.sin()),
                        0.0,
                        RIM + 0.2 + 0.35 * (1.0 - (-a).exp()) + rr * (1.0 - a.cos()) * 0.6,
                    ]
                })
                .collect();
            let look = if j == 1 {
                foil(250.0)
            } else {
                paper(251.0 + j as f32)
            };
            poly_line(stand, eye, &curl, 0.08, look);
        }
    }
}

fn sail(stand: &mut Stand, eye: &Eye) {
    // a square sail on its yard, a stripe of grey for each stripe of white
    let mut poly = Vec::with_capacity(4);
    let mut cut = Vec::with_capacity(8);
    let stripes = 6;
    for i in 0..stripes {
        let (y0, y1) = (
            -4.2 + 8.4 * i as f32 / stripes as f32,
            -4.2 + 8.4 * (i + 1) as f32 / stripes as f32,
        );
        poly.clear();
        for (y, z) in [(y0, 11.5), (y1, 11.5), (y1 * 1.05, 3.2), (y0 * 1.05, 3.2)] {
            poly.push(eye.ship(-0.35, y, z));
        }
        clip_near(&poly, 0.3, &mut cut);
        if cut.len() >= 3 {
            let pts: Vec<[f32; 2]> = cut.iter().map(|q| eye.px(*q)).collect();
            let look = if i % 2 == 0 {
                paper(260.0 + i as f32)
            } else {
                grey(0.45, 260.0 + i as f32)
            };
            stand.piece(&pts, pts[0], 0.0, look);
        }
    }
}

fn line(
    stand: &mut Stand,
    eye: &Eye,
    at: impl Fn(usize) -> [f32; 3],
    w: f32,
    look: crate::cut::Look,
) {
    let pts: Vec<[f32; 3]> = (0..=N).map(at).collect();
    poly_line(stand, eye, &pts, w, look);
}

fn poly_line(stand: &mut Stand, eye: &Eye, pts: &[[f32; 3]], w: f32, look: crate::cut::Look) {
    for p in pts.windows(2) {
        seg(stand, eye, p[0], p[1], w, look);
    }
}

/// A strip of paper `w` m wide between two points of the ship, cut where it passes the eye.
fn seg(stand: &mut Stand, eye: &Eye, a: [f32; 3], b: [f32; 3], w: f32, look: crate::cut::Look) {
    let (mut qa, mut qb) = (eye.ship(a[0], a[1], a[2]), eye.ship(b[0], b[1], b[2]));
    let near = 0.3;
    if qa[0] < near && qb[0] < near {
        return;
    }
    let clip = |p: &mut [f32; 3], q: [f32; 3]| {
        if p[0] < near {
            let u = (near - p[0]) / (q[0] - p[0]);
            for i in 0..3 {
                p[i] += (q[i] - p[i]) * u;
            }
        }
    };
    clip(&mut qa, qb);
    clip(&mut qb, qa);
    let (pa, pb) = (eye.px(qa), eye.px(qb));
    let fw = qa[0].min(qb[0]).max(near);
    let width = (eye.f * w / fw).clamp(1.3 * eye.ppp, 60.0 * eye.ppp);
    if (pb[0] - pa[0]).hypot(pb[1] - pa[1]) < 0.5 || !(pa[0].is_finite() && pb[0].is_finite()) {
        return;
    }
    let far = 20.0 * eye.size[0];
    if pa[0]
        .abs()
        .max(pb[0].abs())
        .max(pa[1].abs())
        .max(pb[1].abs())
        > far
    {
        return;
    }
    stand.wobble = 0.4;
    stand.piece(&bar(pa, pb, width), pa, 0.0, look);
    stand.wobble = 1.0;
}
