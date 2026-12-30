//! Each player's own mark, the same on every phone: a bright clay colour for each seat, worn by that
//! seat's figure (a hunter's sash and bead, the bird's bead collar and leg ring) and left in what they do
//! (a call's strand, the peg where a hunter was sent, the beads that fall when a friend's bird goes).
//! The colour is the player's for as long as they play: a friend who leaves and hunts on alone keeps it.

use crate::hunt::Hunter;
use crate::pieces::{Mat, Shape};
use crate::play::Anim;
use crate::view::Pen;

/// Each seat's mark: clays bright enough to read against the shirts, the bark and the sky.
const MARKS: [[f32; 4]; 8] = [
    [0.98, 0.76, 0.1, 1.0],
    [0.06, 0.76, 0.82, 1.0],
    [0.96, 0.36, 0.62, 1.0],
    [0.62, 0.88, 0.2, 1.0],
    [0.62, 0.42, 0.94, 1.0],
    [0.97, 0.95, 0.9, 1.0],
    [1.0, 0.5, 0.1, 1.0],
    [0.42, 0.7, 1.0, 1.0],
];
/// The pale clay a mark is pressed onto, so it reads on a ground of its own colour.
const PALE: [f32; 4] = [0.97, 0.94, 0.84, 1.0];

pub fn seat_colour(seat: u8) -> [f32; 4] {
    MARKS[(seat as usize) % MARKS.len()]
}

fn alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// A bead of the seat's clay on a pale rim, rolled round between finger and thumb.
pub fn bead(pen: &mut Pen, at: [f64; 2], r: f64, seat: u8, a: f32, n: u32) {
    pen.put(
        at,
        [r * 1.3, r * 1.3],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        140 + n,
        alpha(PALE, a),
        [0.0; 4],
    );
    pen.put(
        at,
        [r, r],
        0.3 * n as f64,
        Shape::Ellipse,
        Mat::Sleek,
        150 + n,
        alpha(seat_colour(seat), a),
        [0.0; 4],
    );
}

/// A hunter's mark: a sash of his clay over a pale one, shoulder to hip, and a big bead on a cord.
pub fn hunter(pen: &mut Pen, x: f64, f: f64, bob: f64, seat: u8, a: f32) {
    let sh = [x - f * 0.14, 1.43 + bob];
    let hip = [x + f * 0.17, 0.9 + bob];
    pen.rod(sh, hip, 0.06, Mat::Rolled, 160, alpha(PALE, a));
    pen.rod(
        sh,
        hip,
        0.042,
        Mat::Rolled,
        161,
        alpha(seat_colour(seat), a),
    );
    let neck = [x + f * 0.04, 1.47 + bob];
    let at = [x + f * 0.1, 1.24 + bob];
    pen.rod(
        neck,
        at,
        0.01,
        Mat::Coil,
        162,
        alpha([0.2, 0.14, 0.1, 1.0], a),
    );
    bead(pen, at, 0.075, seat, a, 0);
}

/// A friend's bird: a collar of four beads of their clay on a pale band at its throat, and, perched, a ring
/// of their clay round its leg, as a ringer bands a bird: worn on the bird, nothing hanging from it.
pub fn bird(
    pen: &mut Pen,
    tf: &dyn Fn(f64, f64) -> [f64; 2],
    rot: f64,
    leg: Option<[f64; 2]>,
    seat: u8,
) {
    let col = seat_colour(seat);
    if let Some(leg) = leg {
        let lo = [leg[0], leg[1] - 0.025];
        let hi = [leg[0], leg[1] + 0.025];
        pen.rod(lo, hi, 0.034, Mat::Rolled, 95, PALE);
        pen.rod(lo, hi, 0.026, Mat::Rolled, 96, col);
    }
    pen.put(
        tf(0.125, 0.03),
        [0.04, 0.095],
        rot,
        Shape::Ellipse,
        Mat::Rolled,
        97,
        PALE,
        [0.0; 4],
    );
    for (i, (lx, ly)) in [(0.14, 0.09), (0.13, 0.045), (0.125, 0.0), (0.13, -0.045)]
        .into_iter()
        .enumerate()
    {
        bead(pen, tf(lx, ly), 0.03, seat, 1.0, 2 + i as u32);
    }
}

/// A call rolls out of his mouth as a strand of clay in his colour, a zigzag for the trill and a loop
/// for the grunt, and is drawn back in.
pub fn call_mark(pen: &mut Pen, h: &Hunter, anim: &Anim, seat: u8, face: f64, t: f64) {
    let age = t - anim.call_t;
    if !(0.0..1.1).contains(&age) {
        return;
    }
    let out = (age / 0.35).min(1.0) * (1.0 - ((age - 0.7) / 0.4).clamp(0.0, 1.0));
    let mouth = [h.x + face * 0.22, 1.6];
    let len = 1.4 * out;
    let turns = 9;
    let col = seat_colour(seat);
    let mut prev = mouth;
    for i in 1..=turns * 2 {
        let u = i as f64 / (turns * 2) as f64;
        // the trill's coil, then the grunt's one wide loop at the end
        let amp = if u > 0.8 { 0.2 } else { 0.07 + 0.04 * u };
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let p = [
            mouth[0] + face * len * u,
            mouth[1] + 0.05 * u + side * amp * out,
        ];
        pen.rod(prev, p, 0.03, Mat::Coil, 60 + i as u32, col);
        prev = p;
    }
}

/// A friend's bird has gone: its collar's beads and leg ring, their clay, fall from where it was, bounce
/// once on the floor, roll away downhill and sink into the leaf litter, gone by `THREAD` seconds.
pub fn thread(pen: &mut Pen, at: [f64; 2], age: f64, seat: u8) {
    let h = at[1].max(0.0);
    for i in 0..5u32 {
        let fi = i as f64;
        let t = (age - 0.08 * fi).max(0.0);
        let drop = (t * t * 3.4).min(h);
        // a bounce as each bead meets the floor, then it rolls off, slowing
        let since = t - (h / 3.4).sqrt();
        let hop = if (0.0..0.4).contains(&since) {
            0.3 * (since / 0.4 * std::f64::consts::PI).sin()
        } else {
            0.0
        };
        let roll = if since > 0.0 {
            let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
            dir * (0.5 + 0.2 * fi) * (1.0 - (-since / 0.8).exp())
        } else {
            0.0
        };
        // it sinks into the litter over its last second and a half
        let sink = ((age - (THREAD - 1.5)) / 1.5).clamp(0.0, 1.0);
        if sink >= 1.0 {
            continue;
        }
        let a = (1.0 - sink * sink) as f32;
        let r = if i == 4 { 0.06 } else { 0.07 } * (1.0 - 0.6 * sink);
        let p = [
            at[0] - 0.3 + 0.15 * fi + roll,
            (at[1] - drop).max(0.0) + r + hop,
        ];
        bead(pen, p, r, seat, a, 5 + i);
    }
}

/// How long a gone bird's beads are seen (s).
pub const THREAD: f64 = 3.6;

/// Where a hunter was sent: a peg of his colour pushed into the ground there, rising and sinking back in a
/// second (the same on every phone: it marks where his figure walks to).
pub fn peg(pen: &mut Pen, anim: &Anim, seat: u8, t: f64) {
    let age = t - anim.to_t;
    if !(0.0..1.2).contains(&age) {
        return;
    }
    let up = (age / 0.15).min(1.0) * (1.0 - ((age - 0.8) / 0.4).clamp(0.0, 1.0));
    let x = anim.to_x;
    let col = seat_colour(seat);
    let tall = 0.42 * up;
    pen.rod([x, 0.0], [x, tall], 0.035, Mat::Rolled, 130, col);
    pen.put(
        [x, tall + 0.04],
        [0.07, 0.07],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        131,
        col,
        [0.0; 4],
    );
    pen.put(
        [x, 0.01],
        [0.12 * up.max(0.3), 0.03],
        0.0,
        Shape::Ellipse,
        Mat::Shadow,
        132,
        [0.0, 0.0, 0.0, 0.3],
        [0.0, 0.0, 0.0, 3.0],
    );
}
