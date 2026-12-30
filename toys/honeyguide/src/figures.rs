//! The puppets, built as the trash-heap artists build theirs: the hunters on bent-wire armatures, a cork
//! for a head, a shirt cut from a printed rag (each hunter's own print, the same on every phone), shorts of
//! sacking, an axe of stick and tin; the bird of painted tin, its throat a scrap of inner tube, its bill
//! tin painted pink, the white in its tail flashing when it fans. A friend's bird has a thread of their
//! colour tied at its leg. What they do leaves a mark where they did it: a call springs out as a coil of
//! wire, the bird's chatter as flecks of bright tin.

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

const SKIN: [f32; 4] = [0.42, 0.27, 0.18, 1.0];
const CORK: [f32; 4] = [0.5, 0.34, 0.22, 1.0];
const SACK: [f32; 4] = [0.6, 0.5, 0.34, 1.0];
const BLACK_WIRE: [f32; 4] = [0.16, 0.14, 0.13, 1.0];
const HANDLE: [f32; 4] = [0.56, 0.4, 0.24, 1.0];
const BLADE: [f32; 4] = [0.55, 0.56, 0.58, 1.0];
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
    /// combs in the honey tin he carries (the party's first hunter carries it)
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
    let head = [x + f * 0.06, 1.62 + bob];
    // legs: bent wire, one forward as the other goes back
    for (k, s) in [(0u32, step), (1, -step)] {
        let foot = [x + f * s * 0.26, if s > 0.0 { lift } else { 0.0 }];
        let knee = [(hip[0] + foot[0]) * 0.5 + f * 0.06, 0.46 + bob * 0.5];
        pen.rod(hip, knee, 0.03, Mat::Wire, 10 + k, alpha(BLACK_WIRE, a));
        pen.rod(knee, foot, 0.028, Mat::Wire, 12 + k, alpha(BLACK_WIRE, a));
        pen.rod(
            foot,
            [foot[0] + f * 0.12, foot[1]],
            0.03,
            Mat::Rubber,
            14 + k,
            alpha([0.12, 0.11, 0.1, 1.0], a),
        );
    }
    let chop = ((l.t - l.anim.chop_t) / 0.5).clamp(0.0, 1.0);
    let chopping = chop < 1.0;
    let (back, front) = hands(l, sh, head, chop, step, bob);
    // the back arm, behind the body
    let ba = arm(sh, back, f, -1.0);
    pen.rod(ba[0], ba[1], 0.028, Mat::Wire, 20, alpha(BLACK_WIRE, a));
    pen.rod(ba[1], ba[2], 0.026, Mat::Wire, 21, alpha(BLACK_WIRE, a));
    if let Some(n) = l.combs {
        honey_tin(pen, back, f, n, a);
    }
    torso(pen, l, [x, f, bob], head, a);
    // the front arm and what it holds
    let fa = arm(sh, front, f, 1.0);
    if !chopping && l.smoke_to.is_none() {
        axe(
            pen,
            [x - f * 0.28, 1.2 + bob],
            [x + f * 0.22, 1.62 + bob],
            f,
            a,
        );
    }
    pen.rod(fa[0], fa[1], 0.028, Mat::Wire, 22, alpha(BLACK_WIRE, a));
    pen.rod(fa[1], fa[2], 0.026, Mat::Wire, 23, alpha(BLACK_WIRE, a));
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
        pen.rod(front, to, 0.03, Mat::Wood, 30, alpha(HANDLE, a));
    }
    if let Some(age) = l.comb {
        // the comb held up, honey running off it
        let c = [front[0] + f * 0.04, front[1] + 0.16];
        pen.put(
            c,
            [0.15, 0.2],
            f * 0.15,
            Shape::Box,
            Mat::Sponge,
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
fn torso(pen: &mut Pen, l: &Look, xfb: [f64; 3], head: [f64; 2], a: f32) {
    let [x, f, bob] = xfb;
    // shorts of sacking, the shirt a printed rag
    let (ground, print) = SEATS[(l.seat as usize) % SEATS.len()];
    pen.put(
        [x, 0.86 + bob],
        [0.19, 0.13],
        0.0,
        Shape::Box,
        Mat::Hessian,
        3,
        alpha(SACK, a),
        [0.0, 0.0, 0.0, 0.04],
    );
    pen.put(
        [x + f * 0.02, 1.17 + bob],
        [0.2, 0.29],
        f * 0.05,
        Shape::Box,
        Mat::Cloth,
        l.seat as u32 * 7 + 1,
        alpha(ground, a),
        [print[0], print[1], print[2], 0.07 * pen.v.s as f32],
    );
    // the head: a cork, the face painted on, a cap of the rag
    pen.rod(
        [x + f * 0.03, 1.42 + bob],
        head,
        0.045,
        Mat::Wood,
        4,
        alpha(SKIN, a),
    );
    pen.put(
        head,
        [0.12, 0.135],
        0.0,
        Shape::Ellipse,
        Mat::Wood,
        5,
        alpha(CORK, a),
        [0.0; 4],
    );
    pen.put(
        [head[0] + f * 0.12, head[1] - 0.01],
        [0.03, 0.025],
        0.0,
        Shape::Ellipse,
        Mat::Wood,
        6,
        alpha(CORK, a),
        [0.0; 4],
    );
    pen.put(
        [head[0] + f * 0.06, head[1] + 0.03],
        [0.018, 0.018],
        0.0,
        Shape::Ellipse,
        Mat::Paint,
        7,
        alpha([0.08, 0.06, 0.05, 1.0], a),
        [0.0; 4],
    );
    pen.put(
        [head[0] - f * 0.01, head[1] + 0.1],
        [0.13, 0.05],
        0.0,
        Shape::Box,
        Mat::Cloth,
        8,
        alpha(ground, a),
        [print[0], print[1], print[2], 0.04 * pen.v.s as f32],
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
    pen.rod(grip, head, 0.025, Mat::Wood, 40, alpha(HANDLE, a));
    let d = [head[0] - grip[0], head[1] - grip[1]];
    pen.put(
        [head[0] + f * 0.04, head[1] - 0.02],
        [0.1, 0.07],
        turn([d[1] * f, -d[0] * f]) + if f < 0.0 { PI } else { 0.0 },
        Shape::Tri,
        Mat::Tin,
        41,
        alpha(BLADE, a),
        RUST,
    );
}

/// A paint tin on a wire handle: the day's combs heaped in it, one piece of sponge each.
fn honey_tin(pen: &mut Pen, hand: [f64; 2], f: f64, combs: u8, a: f32) {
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
            Mat::Sponge,
            50 + i as u32,
            alpha([0.93, 0.72, 0.24, 1.0], a),
            [0.72, 0.42, 0.08, 0.03 * pen.v.s as f32],
        );
    }
    pen.rod(
        [c[0] - 0.12, c[1] + 0.12],
        hand,
        0.012,
        Mat::Wire,
        51,
        alpha(BLACK_WIRE, a),
    );
    pen.rod(
        [c[0] + 0.12, c[1] + 0.12],
        hand,
        0.012,
        Mat::Wire,
        52,
        alpha(BLACK_WIRE, a),
    );
    pen.put(
        c,
        [0.13, 0.13],
        0.0,
        Shape::Box,
        Mat::Can,
        53,
        alpha([0.78, 0.74, 0.62, 1.0], a),
        [0.2, 0.32, 0.6, 1.0],
    );
}

/// A call springs out of his mouth as a coil of painted wire, and is drawn back in.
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
        pen.rod(prev, p, 0.016, Mat::Wire, 60 + i as u32, col);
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
            Mat::Tin,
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
            Mat::Tin,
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
        Mat::Tin,
        81,
        BROWN,
        RUST,
    );
    pen.put(
        tf(0.03, -0.05),
        [0.12, 0.042],
        rot,
        Shape::Ellipse,
        Mat::Tin,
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
        Mat::Tin,
        83,
        BROWN,
        RUST,
    );
    pen.put(
        tf(0.2, 0.0),
        [0.055, 0.04],
        rot,
        Shape::Ellipse,
        Mat::Rubber,
        84,
        [0.1, 0.1, 0.1, 1.0],
        [0.0; 4],
    );
    pen.put(
        tf(0.15, 0.06),
        [0.035, 0.03],
        rot,
        Shape::Ellipse,
        Mat::Tin,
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
        Mat::Tin,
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
        Mat::Tin,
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
        Mat::Tin,
        86,
        PINK,
        RUST,
    );
    pen.put(
        tf(0.2, 0.075),
        [0.014, 0.014],
        0.0,
        Shape::Ellipse,
        Mat::Paint,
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
                Mat::Wire,
                89 + k,
                BLACK_WIRE,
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
        pen.rod(
            leg,
            [leg[0] - f * 0.06 + sway, leg[1] - 0.24],
            0.012,
            Mat::Paint,
            95,
            seat_colour(seat),
        );
    }
    if p.t - p.anim.chat_t < 0.5 {
        flecks(pen, bill, f, p.t - p.anim.chat_t);
    }
}

/// The chatter: flecks of bright tin thrown out from its bill, gone in half a second.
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
            Mat::Tin,
            100 + i,
            [0.98, 0.95, 0.8, 1.0],
            [0.0; 4],
        );
    }
}

/// A thread of a friend's colour, fallen from a bird that has gone, settling to the floor.
pub fn thread(pen: &mut Pen, at: [f64; 2], age: f64, seat_col: [f32; 4]) {
    let fall = (age * age * 4.0).min(at[1].max(0.0));
    let y = at[1] - fall;
    let sway = 0.15 * (age * 5.0).sin() * (1.0 - (age / 3.0).min(1.0));
    let a = [at[0] + sway, y];
    let b = [at[0] - sway * 0.5 + 0.12, (y - 0.26).max(0.01)];
    pen.rod(a, b, 0.013, Mat::Paint, 120, seat_col);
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
