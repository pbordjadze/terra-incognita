//! The puppets, modelled in plasticine over wire armatures as a clay studio builds them: the hunters'
//! limbs rolled over the wire, their heads big, ears, noses and eyes pressed on, the mouth a replacement
//! piece (closed, or round for the call); a shirt and cap of each hunter's own colours, dots and rings of
//! one clay pressed into another (the same on every phone); an axe of grooved clay. The bird is smoothed
//! brown and white clay, its bill pink, the white in its tail flashing when it fans. A friend's bird wears
//! their colour, a collar and a streamer. What they do leaves a mark where they did it: a call rolls out
//! of his mouth as a strand of clay in his colour; the bird's chatter flies off as pellets.

use crate::hunt::{Bird, Hunter, WALK};
use crate::pieces::{Mat, Shape};
use crate::play::Anim;
use crate::view::{turn, Pen};
use std::f64::consts::PI;

/// Each seat's own rag (its ground, its print) and colour.
pub const SEATS: [([f32; 4], [f32; 4]); 8] = [
    ([0.78, 0.3, 0.15, 1.0], [0.96, 0.86, 0.58, 1.0]),
    ([0.16, 0.6, 0.64, 1.0], [0.95, 0.92, 0.82, 1.0]),
    ([0.2, 0.26, 0.58, 1.0], [0.96, 0.8, 0.26, 1.0]),
    ([0.22, 0.52, 0.28, 1.0], [0.96, 0.6, 0.2, 1.0]),
    ([0.52, 0.22, 0.5, 1.0], [0.95, 0.85, 0.7, 1.0]),
    ([0.82, 0.6, 0.16, 1.0], [0.3, 0.18, 0.12, 1.0]),
    ([0.16, 0.16, 0.18, 1.0], [0.9, 0.3, 0.2, 1.0]),
    ([0.62, 0.66, 0.7, 1.0], [0.2, 0.3, 0.6, 1.0]),
];

pub fn seat_colour(seat: u8) -> [f32; 4] {
    SEATS[(seat as usize) % SEATS.len()].0
}

const SKIN: [f32; 4] = [0.45, 0.28, 0.19, 1.0];
const SKIN_DARK: [f32; 4] = [0.32, 0.19, 0.13, 1.0];
const EYE: [f32; 4] = [0.95, 0.93, 0.88, 1.0];
const PUPIL: [f32; 4] = [0.08, 0.06, 0.05, 1.0];
const SACK: [f32; 4] = [0.62, 0.56, 0.38, 1.0];
/// the limbs: clay rolled over the armature's wire
const LIMB: [f32; 4] = [0.4, 0.25, 0.17, 1.0];
const HANDLE: [f32; 4] = [0.6, 0.42, 0.24, 1.0];
const BLADE: [f32; 4] = [0.6, 0.62, 0.64, 1.0];
const RUST: [f32; 4] = [0.55, 0.3, 0.15, 0.8];

fn alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * a]
}

/// A hunter, as drawn this frame.
pub struct Look<'a> {
    pub h: &'a Hunter,
    pub anim: &'a Anim,
    pub seat: u8,
    pub fade: f32,
    /// combs in the honey pot he carries (the party's first hunter carries it)
    pub combs: Option<u8>,
    /// the nest's hole, while he holds the smoke up to it
    pub smoke_to: Option<[f64; 2]>,
    /// how long since he drew the comb out, while he holds it up
    pub comb: Option<f64>,
    pub face: f64,
    pub t: f64,
}

/// The arm's three points: shoulder, elbow, hand.
fn arm(sh: [f64; 2], hand: [f64; 2], f: f64, out: f64) -> [[f64; 2]; 3] {
    let m = [(sh[0] + hand[0]) * 0.5, (sh[1] + hand[1]) * 0.5];
    let d = [hand[0] - sh[0], hand[1] - sh[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let bend = (0.62f64 - len).max(0.0) * 0.6 + 0.02;
    let n = [-d[1] / len, d[0] / len];
    let s = -f * out;
    [sh, [m[0] + n[0] * bend * s, m[1] + n[1] * bend * s], hand]
}

pub fn hunter(pen: &mut Pen, l: &Look) {
    let h = l.h;
    let f = l.face;
    let x = h.x;
    let a = l.fade;
    let walking = h.walking();
    let phase = l.anim.stride / 1.1 * PI;
    let step = if walking { phase.sin() } else { 0.0 };
    let lift = if walking {
        phase.cos().max(0.0) * 0.1
    } else {
        0.0
    };
    let bob = if walking {
        0.025 * (2.0 * phase).cos()
    } else {
        0.0
    };
    pen.foot_shadow(x, 0.38, 0.32 * a);
    let hip = [x, 0.9 + bob];
    let sh = [x + f * 0.04, 1.42 + bob];
    let head = [x + f * 0.06, 1.7 + bob];
    // legs: rolled clay, one forward as the other goes back
    for (k, s) in [(0u32, step), (1, -step)] {
        let foot = [x + f * s * 0.26, if s > 0.0 { lift } else { 0.0 }];
        let knee = [(hip[0] + foot[0]) * 0.5 + f * 0.06, 0.46 + bob * 0.5];
        pen.rod(hip, knee, 0.052, Mat::Coil, 10 + k, alpha(LIMB, a));
        pen.rod(knee, foot, 0.046, Mat::Coil, 12 + k, alpha(LIMB, a));
        pen.rod(
            foot,
            [foot[0] + f * 0.12, foot[1]],
            0.03,
            Mat::Rolled,
            14 + k,
            alpha([0.12, 0.11, 0.1, 1.0], a),
        );
    }
    let chop = ((l.t - l.anim.chop_t) / 0.5).clamp(0.0, 1.0);
    let chopping = chop < 1.0;
    let (back, front) = hands(l, sh, head, chop, step, bob);
    // the back arm, behind the body
    let ba = arm(sh, back, f, -1.0);
    pen.rod(ba[0], ba[1], 0.044, Mat::Coil, 20, alpha(LIMB, a));
    pen.rod(ba[1], ba[2], 0.04, Mat::Coil, 21, alpha(LIMB, a));
    if let Some(n) = l.combs {
        honey_pot(pen, back, f, n, a);
    }
    torso(pen, l, [x, f, bob], head, a);
    // the front arm and what it holds
    let fa = arm(sh, front, f, 1.0);
    if !chopping && l.smoke_to.is_none() {
        // the axe over his shoulder, its head behind him
        axe(
            pen,
            [x + f * 0.2, 1.0 + bob],
            [x - f * 0.3, 1.58 + bob],
            -f,
            a,
        );
    }
    pen.rod(fa[0], fa[1], 0.044, Mat::Coil, 22, alpha(LIMB, a));
    pen.rod(fa[1], fa[2], 0.04, Mat::Coil, 23, alpha(LIMB, a));
    if chopping {
        let up = [front[0] - f * 0.15, front[1] + 0.5];
        let swing = (1.0 - chop).powi(2);
        let tip = [
            front[0] + f * (0.5 - 0.3 * swing),
            front[1] + 0.25 + 0.6 * swing,
        ];
        axe(
            pen,
            [front[0] - f * 0.05 * swing, front[1]],
            if chop < 0.35 { up } else { tip },
            f,
            a,
        );
    }
    if let Some(to) = l.smoke_to {
        pen.rod(front, to, 0.03, Mat::Kneaded, 30, alpha(HANDLE, a));
    }
    if let Some(age) = l.comb {
        // the comb held up, honey running off it
        let c = [front[0] + f * 0.04, front[1] + 0.16];
        pen.put(
            c,
            [0.15, 0.2],
            f * 0.15,
            Shape::Box,
            Mat::Cells,
            31,
            alpha([0.95, 0.72, 0.22, 1.0], a),
            [0.8, 0.42, 0.06, (0.05 * pen.v.s) as f32],
        );
        crate::nest::drips(pen, [c[0], c[1] - 0.2], age, 3);
    }
}

/// Where his hands are: walking they swing; calling, one is cupped at his mouth; with the smoke both hold
/// its pole up; chopping, the axe comes over and down.
/// Shorts and shirt, neck and head.
/// The head, its ear, nose, eye and mouth.
fn face(pen: &mut Pen, l: &Look, f: f64, head: [f64; 2], a: f32) {
    // the head, big as clay figures' heads are, its ear, nose and eye pressed on
    pen.put(
        head,
        [0.165, 0.18],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        5,
        alpha(SKIN, a),
        [0.0; 4],
    );
    let ear = [head[0] - f * 0.06, head[1] - 0.01];
    pen.put(
        ear,
        [0.04, 0.05],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        9,
        alpha(SKIN_DARK, a),
        [0.0; 4],
    );
    let nose = [head[0] + f * 0.165, head[1] - 0.03];
    pen.put(
        nose,
        [0.045, 0.035],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        6,
        alpha(SKIN, a),
        [0.0; 4],
    );
    let eye = [head[0] + f * 0.08, head[1] + 0.04];
    pen.put(
        eye,
        [0.04, 0.035],
        0.0,
        Shape::Ellipse,
        Mat::Sleek,
        10,
        alpha(EYE, a),
        [0.0; 4],
    );
    let pupil = [eye[0] + f * 0.012, eye[1] - 0.004];
    pen.put(
        pupil,
        [0.018, 0.02],
        0.0,
        Shape::Ellipse,
        Mat::Sleek,
        7,
        alpha(PUPIL, a),
        [0.0; 4],
    );
    // the mouth is a replacement piece: a closed line, or the round one for the call
    let calling = l.h.calling || l.t - l.anim.call_t < 1.0;
    let mouth = [head[0] + f * 0.12, head[1] - 0.09];
    if calling {
        pen.put(
            mouth,
            [0.035, 0.04],
            0.0,
            Shape::Ellipse,
            Mat::Sleek,
            11,
            alpha(PUPIL, a),
            [0.0; 4],
        );
    } else {
        pen.rod(
            [mouth[0] - f * 0.03, mouth[1]],
            [mouth[0] + f * 0.025, mouth[1] + 0.008],
            0.01,
            Mat::Coil,
            11,
            alpha(SKIN_DARK, a),
        );
    }
}

fn torso(pen: &mut Pen, l: &Look, xfb: [f64; 3], head: [f64; 2], a: f32) {
    let [x, f, bob] = xfb;
    // shorts of khaki clay, the shirt a cloth of his seat's colours pressed in clay
    let (ground, print) = SEATS[(l.seat as usize) % SEATS.len()];
    pen.put(
        [x, 0.86 + bob],
        [0.19, 0.13],
        0.0,
        Shape::Box,
        Mat::Clay,
        3,
        alpha(SACK, a),
        [0.0, 0.0, 0.0, 0.05 * pen.v.s as f32],
    );
    pen.put(
        [x + f * 0.02, 1.17 + bob],
        [0.2, 0.29],
        f * 0.05,
        Shape::Box,
        Mat::Inlaid,
        l.seat as u32 * 7 + 1,
        alpha(ground, a),
        [print[0], print[1], print[2], 0.09 * pen.v.s as f32],
    );
    pen.rod(
        [x + f * 0.03, 1.42 + bob],
        [head[0], head[1] - 0.1],
        0.05,
        Mat::Rolled,
        4,
        alpha(SKIN, a),
    );
    face(pen, l, f, head, a);
    // a cap of the shirt's colours
    pen.put(
        [head[0] - f * 0.01, head[1] + 0.15],
        [0.17, 0.06],
        f * 0.06,
        Shape::Box,
        Mat::Inlaid,
        8,
        alpha(ground, a),
        [print[0], print[1], print[2], 0.05 * pen.v.s as f32],
    );
}

fn hands(
    l: &Look,
    sh: [f64; 2],
    head: [f64; 2],
    chop: f64,
    step: f64,
    bob: f64,
) -> ([f64; 2], [f64; 2]) {
    let f = l.face;
    let x = l.h.x;
    let swing_b = [x - f * 0.18 * step, 0.92 + bob];
    let swing_f = [x + f * 0.18 * step + f * 0.05, 0.9 + bob];
    if l.comb.is_some() {
        return (swing_b, [x + f * 0.22, 1.95]);
    }
    if let Some(to) = l.smoke_to {
        let d = [to[0] - sh[0], to[1] - sh[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.1);
        let u = [d[0] / len, d[1] / len];
        return (
            [sh[0] + u[0] * 0.3, sh[1] + u[1] * 0.3],
            [sh[0] + u[0] * 0.55, sh[1] + u[1] * 0.55],
        );
    }
    if chop < 1.0 {
        let raise = if chop < 0.35 {
            chop / 0.35
        } else {
            1.0 - (chop - 0.35) / 0.65
        };
        let hand = [x + f * (0.32 - 0.2 * raise), 1.15 + 0.55 * raise];
        return (hand, hand);
    }
    if l.h.calling || l.t - l.anim.call_t < 1.2 {
        return (swing_b, [head[0] + f * 0.14, head[1] - 0.04]);
    }
    (swing_b, swing_f)
}

fn axe(pen: &mut Pen, grip: [f64; 2], head: [f64; 2], f: f64, a: f32) {
    pen.rod(grip, head, 0.025, Mat::Kneaded, 40, alpha(HANDLE, a));
    let d = [head[0] - grip[0], head[1] - grip[1]];
    pen.put(
        [head[0] + f * 0.04, head[1] - 0.02],
        [0.1, 0.07],
        turn([d[1] * f, -d[0] * f]) + if f < 0.0 { PI } else { 0.0 },
        Shape::Tri,
        Mat::Sleek,
        41,
        alpha(BLADE, a),
        RUST,
    );
}

/// A clay pot on a handle: the day's combs heaped in it, one slab each.
fn honey_pot(pen: &mut Pen, hand: [f64; 2], f: f64, combs: u8, a: f32) {
    let c = [hand[0] - f * 0.02, hand[1] - 0.22];
    for i in 0..combs.min(7) {
        let fi = i as f64;
        let p = [
            c[0] + (fi % 3.0 - 1.0) * 0.07,
            c[1] + 0.13 + 0.06 * (fi / 3.0).floor(),
        ];
        pen.put(
            p,
            [0.075, 0.055],
            (fi * 1.3).sin() * 0.4,
            Shape::Box,
            Mat::Cells,
            50 + i as u32,
            alpha([0.93, 0.72, 0.24, 1.0], a),
            [0.72, 0.42, 0.08, 0.03 * pen.v.s as f32],
        );
    }
    pen.rod(
        [c[0] - 0.12, c[1] + 0.12],
        hand,
        0.012,
        Mat::Coil,
        51,
        alpha(LIMB, a),
    );
    pen.rod(
        [c[0] + 0.12, c[1] + 0.12],
        hand,
        0.012,
        Mat::Coil,
        52,
        alpha(LIMB, a),
    );
    pen.put(
        c,
        [0.13, 0.13],
        0.0,
        Shape::Ellipse,
        Mat::Sleek,
        53,
        alpha([0.68, 0.36, 0.2, 1.0], a),
        [0.0; 4],
    );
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

/// The bird, as drawn this frame.
pub struct Perch<'a> {
    pub b: &'a Bird,
    pub anim: &'a Anim,
    pub clock: f64,
    pub t: f64,
    /// which way it looks when perched (toward its hunters)
    pub look: f64,
    pub seat: Option<u8>,
    pub eating: bool,
}

const BROWN: [f32; 4] = [0.36, 0.31, 0.26, 1.0];
const WHITE: [f32; 4] = [0.92, 0.9, 0.84, 1.0];
const PINK: [f32; 4] = [0.9, 0.55, 0.6, 1.0];

/// The tail: fanned when it calls or flies, the white outer feathers showing.
fn tail(
    pen: &mut Pen,
    tf: &dyn Fn(f64, f64) -> [f64; 2],
    rot: f64,
    f: f64,
    fanned: bool,
    flying: bool,
) {
    let fan = if fanned { 0.55 } else { 0.12 };
    for i in 0..5 {
        let s = (i as f64 - 2.0) / 2.0;
        let outer = i == 0 || i == 4;
        let ang = PI + s * fan - 0.15;
        let base = tf(-0.15, 0.0);
        let d = [ang.cos() * f, ang.sin() + if flying { 0.0 } else { -0.5 }];
        let c = [base[0] + d[0] * 0.13, base[1] + d[1] * 0.13];
        pen.put(
            c,
            [0.15, 0.035],
            rot + turn(d),
            Shape::Leaf,
            Mat::Sleek,
            70 + i,
            if outer { WHITE } else { BROWN },
            RUST,
        );
    }
}

/// The far wing in flight, the body and its white belly, the head.
fn body(
    pen: &mut Pen,
    tf: &dyn Fn(f64, f64) -> [f64; 2],
    rot: f64,
    f: f64,
    flying: bool,
    flap: f64,
) {
    // the far wing, the body and its white belly, the head
    if flying {
        let w = tf(0.0, 0.05);
        pen.put(
            [w[0] - f * 0.03, w[1] + 0.12 * flap],
            [0.2, 0.06],
            rot - f * 0.9 * flap,
            Shape::Leaf,
            Mat::Sleek,
            80,
            [0.27, 0.24, 0.21, 1.0],
            RUST,
        );
    }
    pen.put(
        tf(0.0, 0.0),
        [0.19, 0.09],
        rot,
        Shape::Ellipse,
        Mat::Sleek,
        81,
        BROWN,
        RUST,
    );
    pen.put(
        tf(0.03, -0.05),
        [0.12, 0.042],
        rot,
        Shape::Ellipse,
        Mat::Sleek,
        82,
        WHITE,
        RUST,
    );
    let head = tf(0.17, 0.05);
    pen.put(
        head,
        [0.085, 0.08],
        rot,
        Shape::Ellipse,
        Mat::Sleek,
        83,
        BROWN,
        RUST,
    );
    pen.put(
        tf(0.2, 0.0),
        [0.055, 0.04],
        rot,
        Shape::Ellipse,
        Mat::Rolled,
        84,
        [0.1, 0.1, 0.1, 1.0],
        [0.0; 4],
    );
    pen.put(
        tf(0.15, 0.06),
        [0.035, 0.03],
        rot,
        Shape::Ellipse,
        Mat::Sleek,
        85,
        WHITE,
        RUST,
    );
}

/// The near wing, folded or beating, and its pale shoulder.
fn near_wing(
    pen: &mut Pen,
    tf: &dyn Fn(f64, f64) -> [f64; 2],
    rot: f64,
    f: f64,
    flying: bool,
    flap: f64,
) {
    // the near wing: folded, or beating
    let w = tf(-0.02, 0.03);
    let wr = if flying {
        rot + f * 0.9 * flap
    } else {
        rot - f * 0.12
    };
    pen.put(
        [w[0], w[1] - if flying { 0.1 * flap } else { 0.0 }],
        [0.17, 0.055],
        wr,
        Shape::Leaf,
        Mat::Sleek,
        88,
        [0.3, 0.26, 0.22, 1.0],
        RUST,
    );
    // the pale shoulder
    pen.put(
        tf(0.06, 0.05),
        [0.04, 0.02],
        wr,
        Shape::Leaf,
        Mat::Sleek,
        92,
        [0.78, 0.72, 0.6, 1.0],
        RUST,
    );
}

pub fn bird(pen: &mut Pen, p: &Perch) {
    let (at, u) = p.b.pos(p.clock);
    let flying = u < 1.0;
    let f = if flying { p.b.facing() } else { p.look };
    let chat = p.b.chatting || p.t - p.anim.chat_t < 0.5;
    let peck = if p.eating && !flying {
        (p.t * 5.0).sin().max(0.0)
    } else {
        0.0
    };
    let tilt = if flying { 0.0 } else { 0.45 - 0.9 * peck };
    let bob = if chat { 0.03 * (p.t * 30.0).sin() } else { 0.0 };
    let tf = |lx: f64, ly: f64| -> [f64; 2] {
        let (s, c) = (tilt * f).sin_cos();
        let x = f * lx;
        [at[0] + c * x - s * ly, at[1] + bob + s * x + c * ly]
    };
    let rot = -tilt * f;
    tail(pen, &tf, rot, f, chat || flying, flying);
    let flap = if flying {
        (p.t * 2.0 * PI * 6.0).sin()
    } else {
        0.0
    };
    body(pen, &tf, rot, f, flying, flap);
    let gape = if chat {
        0.25 * (p.t * 26.0).sin().abs()
    } else {
        0.0
    };
    let bill = tf(0.27, 0.05);
    pen.put(
        bill,
        [0.05, 0.02],
        rot + f * gape - if f < 0.0 { PI } else { 0.0 },
        Shape::Tri,
        Mat::Sleek,
        86,
        PINK,
        RUST,
    );
    pen.put(
        tf(0.2, 0.075),
        [0.014, 0.014],
        0.0,
        Shape::Ellipse,
        Mat::Clay,
        87,
        [0.05, 0.04, 0.04, 1.0],
        [0.0; 4],
    );
    near_wing(pen, &tf, rot, f, flying, flap);
    if !flying {
        for k in 0..2 {
            let hip = tf(0.0 + 0.04 * k as f64, -0.07);
            pen.rod(
                hip,
                [hip[0] + f * 0.02, at[1] - 0.16],
                0.008,
                Mat::Coil,
                89 + k,
                LIMB,
            );
        }
    }
    if let Some(seat) = p.seat {
        let leg = if flying {
            tf(0.0, -0.08)
        } else {
            [at[0], at[1] - 0.14]
        };
        let sway = 0.05 * (p.t * 2.3).sin();
        // a friend's bird wears their colour: a streamer of clay at its leg and a collar
        let col = seat_colour(seat);
        let mid = [leg[0] - f * 0.05 + sway, leg[1] - 0.16];
        pen.rod(leg, mid, 0.026, Mat::Rolled, 95, col);
        pen.rod(
            mid,
            [mid[0] - f * 0.06 - sway, mid[1] - 0.16],
            0.022,
            Mat::Rolled,
            96,
            col,
        );
        pen.put(
            tf(0.11, 0.035),
            [0.03, 0.07],
            rot,
            Shape::Ellipse,
            Mat::Rolled,
            97,
            col,
            [0.0; 4],
        );
    }
    if p.t - p.anim.chat_t < 0.5 {
        flecks(pen, bill, f, p.t - p.anim.chat_t);
    }
}

/// The chatter: pellets of pale clay thrown out from its bill, gone in half a second.
fn flecks(pen: &mut Pen, from: [f64; 2], f: f64, age: f64) {
    let out = (age / 0.5).min(1.0);
    for i in 0..6 {
        let a = -0.6 + 0.24 * i as f64;
        let r = 0.12 + 0.55 * out;
        let p = [from[0] + f * a.cos() * r, from[1] + a.sin() * r];
        let s = 0.035 * (1.0 - out * 0.7);
        pen.put(
            p,
            [s, s * 0.7],
            a * f + i as f64,
            Shape::Shard,
            Mat::Sleek,
            100 + i,
            [0.98, 0.95, 0.8, 1.0],
            [0.0; 4],
        );
    }
}

/// A streamer of a friend's colour, fallen from a bird that has gone, settling to the floor.
pub fn thread(pen: &mut Pen, at: [f64; 2], age: f64, seat_col: [f32; 4]) {
    let fall = (age * age * 4.0).min(at[1].max(0.0));
    let y = at[1] - fall;
    let sway = 0.15 * (age * 5.0).sin() * (1.0 - (age / 3.0).min(1.0));
    let a = [at[0] + sway, y];
    let b = [at[0] - sway * 0.5 + 0.12, (y - 0.26).max(0.01)];
    pen.rod(a, b, 0.03, Mat::Clay, 120, seat_col);
}

/// The way a hunter looks: where he walks, or toward the bird.
pub fn facing(h: &Hunter, bird_x: f64) -> f64 {
    if h.walking() {
        (h.to - h.x).signum()
    } else if (bird_x - h.x).abs() > 0.3 {
        (bird_x - h.x).signum()
    } else {
        1.0
    }
}

/// How fast a walking hunter strides (for the step's sound): steps a second.
pub fn cadence() -> f64 {
    WALK / 1.1
}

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
