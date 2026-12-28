//! The tower's band, as much of them as you see looking up from the middle of the circle: each ringer's
//! two hands on the rope and their jumper's sleeves reaching in from the edge. A cut-out's hand is a
//! jointed piece: sleeve, hand and thumb cut separately and pinned at the wrist, a fist on the rope, opened
//! as the rope rises between strokes. When someone round the table takes the rope, the band's ringer lets
//! go and the hands slide away out of the picture.

use crate::cut::{ellipse, Look, Stand};
use crate::scene::{angle, BellPose, View, HAND_Z, RR};

/// Each ringer's jumper, and their hands.
const SLEEVES: [[f32; 3]; 8] = [
    [0.36, 0.52, 0.3],
    [0.78, 0.6, 0.2],
    [0.2, 0.26, 0.45],
    [0.62, 0.24, 0.18],
    [0.5, 0.5, 0.48],
    [0.48, 0.36, 0.24],
    [0.18, 0.46, 0.46],
    [0.45, 0.25, 0.4],
];
const SKIN: [[f32; 3]; 4] = [
    [0.93, 0.74, 0.62],
    [0.85, 0.64, 0.5],
    [0.62, 0.43, 0.32],
    [0.95, 0.8, 0.7],
];
/// Hands and sleeves drawn larger than life, as a cut-out's must be to read.
const BIG: f32 = 1.5;

pub fn hands(st: &mut Stand, v: &View, b: usize, bp: &BellPose) {
    let a = angle(b);
    let (ca, sa) = (a.cos(), a.sin());
    // the hands rise a little with the rope between strokes, and slide out as the ringer lets go
    let mid = (std::f32::consts::PI * bp.phi).sin();
    let z = HAND_Z + 0.28 * mid - 0.06 * bp.jerk;
    let away = (1.0 - bp.hand) * 0.9;
    let open = ((mid - 0.35) / 0.4).clamp(0.0, 1.0);
    let seed = 200.0 + b as f32 * 7.0;
    for side in [-1.0f32, 1.0] {
        // one hand a little higher on the rope than the other
        let zh = z + side * 0.05;
        let r = RR + 0.02 + away + 0.05 * open;
        let t = side * 0.045 + bp.sway * 0.6;
        let wrist = [
            r * ca - t * sa + 0.09 * ca,
            r * sa + t * ca + 0.09 * sa,
            zh - 0.04,
        ];
        let far = [
            (r + 0.75) * ca - t * 2.5 * sa,
            (r + 0.75) * sa + t * 2.5 * ca,
            zh - 0.3,
        ];
        let (p0, p1) = (v.at(far), v.at(wrist));
        let w0 = v.width(0.13 * BIG, far[2].max(0.4));
        let w1 = v.width(0.1 * BIG, wrist[2]);
        let (dx, dy) = (p1[0] - p0[0], p1[1] - p0[1]);
        let l = dx.hypot(dy).max(1e-3);
        let (nx, ny) = (-dy / l, dx / l);
        let sleeve = [
            [p0[0] + nx * w0 * 0.5, p0[1] + ny * w0 * 0.5],
            [p1[0] + nx * w1 * 0.5, p1[1] + ny * w1 * 0.5],
            [p1[0] - nx * w1 * 0.5, p1[1] - ny * w1 * 0.5],
            [p0[0] - nx * w0 * 0.5, p0[1] - ny * w0 * 0.5],
        ];
        let col = SLEEVES[b % SLEEVES.len()];
        st.piece(
            &sleeve,
            p1,
            0.0,
            Look::wash(col, seed + side).wet(0.55).ink(1.0),
        );
        // the cuff
        let cuff = ellipse(p1, [w1 * 0.55, w1 * 0.55], 10, 0.0);
        st.piece(
            &cuff,
            p1,
            0.0,
            Look::wash([col[0] * 0.8, col[1] * 0.8, col[2] * 0.8], seed + 3.0).ink(0.9),
        );
        // the hand: a fist round the rope, its fingers spread as it opens
        let hand_c = v.at([(r - 0.02) * ca - t * sa, (r - 0.02) * sa + t * ca, zh]);
        let hr = v.width(0.055 * BIG, zh);
        let ang = dy.atan2(dx);
        let skin = SKIN[b % SKIN.len()];
        let fist = knuckled(
            hand_c,
            [hr * (1.15 + 0.35 * open), hr * (0.95 + 0.25 * open)],
            ang,
            side,
        );
        st.piece(
            &fist,
            hand_c,
            ang,
            Look::wash(skin, seed + 5.0 + side).wet(0.35).ink(1.0),
        );
        // the thumb, pinned on
        let th_c = [
            hand_c[0] + nx * hr * 0.75 * side,
            hand_c[1] + ny * hr * 0.75 * side,
        ];
        let th = ellipse(
            th_c,
            [hr * 0.55, hr * 0.3],
            10,
            ang + side * (0.5 + 0.6 * open),
        );
        st.piece(
            &th,
            th_c,
            0.0,
            Look::wash(skin, seed + 6.0).wet(0.3).ink(0.9),
        );
        st.pin([0.5 * (p1[0] + hand_c[0]), 0.5 * (p1[1] + hand_c[1])], 1.3);
    }
}

/// A fist's outline round `c`, radii `r`, turned to `ang`: four knuckles along its far edge.
fn knuckled(c: [f32; 2], r: [f32; 2], ang: f32, side: f32) -> Vec<[f32; 2]> {
    let n = 32;
    (0..n)
        .map(|i| {
            let th = std::f32::consts::TAU * i as f32 / n as f32;
            // the half of the outline facing along the sleeve, scalloped into knuckles
            let front = th.cos();
            let k = if front > 0.0 {
                1.0 + 0.14 * (8.0 * th + side).cos().max(0.0) * front
            } else {
                1.0
            };
            let p = [c[0] + r[0] * k * th.cos(), c[1] + r[1] * k * th.sin()];
            rotate(p, c, ang)
        })
        .collect()
}

fn rotate(p: [f32; 2], c: [f32; 2], a: f32) -> [f32; 2] {
    let (s, co) = a.sin_cos();
    let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
    [c[0] + co * dx - s * dy, c[1] + s * dx + co * dy]
}
