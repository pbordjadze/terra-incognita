//! What the brush lays besides the animals: the bow waves, the crocodiles, the splashes and swirls, the dust
//! and hoof-scuffs, the mud they carry down the slide and up the ramp, and the light on the reader's animal.
//! Most of these are not painted out: the canvas keeps them until the ground is painted over them again, so
//! the crossing piles up on it (`land::refresh` lays the ground back thinly, a little each frame).

use crate::beasts::MARK;
use crate::herd::{Beast, Croc, State, H_FAR};
use crate::scene::{Pen, View};
use std::f64::consts::TAU;

const CROC: [f32; 3] = [0.24, 0.23, 0.16];
const CROC_PALE: [f32; 3] = [0.42, 0.41, 0.28];
const FOAM: [f32; 3] = [0.93, 0.91, 0.84];
const MUD: [f32; 3] = [0.30, 0.20, 0.13];
const WET: [f32; 3] = [0.24, 0.17, 0.12];
const DUST: [f32; 3] = [0.86, 0.74, 0.55];

/// The bow wave round a swimmer; a bigger one, and white water at its chest, when it is pushed on.
pub fn wake(pen: &mut Pen, v: &View, a: &Beast) {
    if a.state != State::Swim {
        return;
    }
    let s = v.scale(a.z) as f32;
    let (fx, fz) = (a.face.cos(), a.face.sin());
    let nose = [a.x + fx * 0.9, a.z + fz * 0.9];
    let push = if a.hold { 1.6 } else { 1.0 };
    for side in [-1.0, 1.0] {
        let p0 = v.px(nose[0], nose[1], 0.0);
        let p2 = v.px(
            nose[0] - fx * 1.4 * push - fz * side * 0.7 * push,
            nose[1] - fz * 1.4 * push + fx * side * 0.7 * push,
            0.0,
        );
        let p1 = [(p0[0] + p2[0]) * 0.5, (p0[1] + p2[1]) * 0.5 + 0.05 * s];
        pen.curve([p0, p1, p2], (0.05 * s).max(0.6), FOAM, 0.7, 0.6);
    }
    if a.hold {
        for k in 0..3 {
            let p = v.px(nose[0] + 0.3 * pen.rng.s(), nose[1], 0.15 + 0.2 * k as f64);
            pen.dab(p, 0.0, 0.5 * s, 0.08 * s + 0.6, FOAM, 0.8);
        }
    }
}

/// A crocodile in the water: as much of it as shows, the eyes and nostrils always, the ripple round it.
pub fn croc(pen: &mut Pen, v: &View, c: &Croc) {
    if c.under > 0.0 {
        return;
    }
    let s = v.scale(c.z) as f32;
    let l = c.len / 4.6;
    let head = 2.0 * l;
    if c.show > 0.1 {
        croc_back(pen, v, c, s, l);
    }
    // the head turned as far as it looks toward the lane
    let h = Croc {
        face: c.head_face(),
        ..*c
    };
    croc_water(pen, v, c, s, l, head);
    croc_parting(pen, v, c, s, l, head);
    croc_head(pen, v, &h, s, l, head);
}

/// The water standing up against it: a faint pale line along each side of the head, which is how one
/// reads from the bank, a long low shape the river parts round. Along its body, not its turning head, and
/// thin, so a turn leaves no fan of them on the canvas.
fn croc_parting(pen: &mut Pen, v: &View, c: &Croc, s: f32, l: f64, head: f64) {
    let at = |f: f64, side: f64| along(c, f, side);
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    for side in [-1.0, 1.0] {
        pen.curve(
            [
                p(at(head - 1.0 * l, side * 0.2 * l), 0.0),
                p(at(head - 0.45 * l, side * 0.17 * l), 0.0),
                p(at(head - 0.1 * l, side * 0.07 * l), 0.0),
            ],
            0.015 * s + 0.5,
            FOAM,
            0.22,
            0.4,
        );
    }
}

/// A point along a crocodile (`f` forward, `side` to its left) on the water's plane.
fn along(c: &Croc, f: f64, side: f64) -> [f64; 2] {
    let (fx, fz) = (c.face.cos(), c.face.sin());
    [c.x + fx * f - fz * side, c.z + fz * f + fx * side]
}

fn croc_back(pen: &mut Pen, v: &View, c: &Croc, s: f32, l: f64) {
    let at = |f: f64, side: f64| along(c, f, side);
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    // the back just at the surface, broken: the water over it in places
    let back = c.show;
    pen.curve(
        [
            p(at(-2.5 * l, 0.0), 0.0),
            p(at(-1.6 * l, 0.03), 0.02),
            p(at(-0.9 * l, 0.0), 0.04),
        ],
        0.06 * s * (0.5 + 0.5 * back as f32),
        CROC,
        0.85,
        0.5,
    );
    pen.curve(
        [
            p(at(-l, 0.0), 0.04),
            p(at(-0.1 * l, 0.0), 0.08 * back),
            p(at(0.8 * l, 0.0), 0.05),
        ],
        (0.2 * l * (0.45 + 0.55 * back)) as f32 * s,
        CROC,
        0.9,
        0.35,
    );
    // the scutes along its back catching the light, irregular
    let n = (4.0 + 4.0 * back) as usize;
    for k in 0..n {
        let f = (-1.5 + 2.1 * k as f64 / n as f64) * l;
        let jitter = ((k * 7 + (c.len * 10.0) as usize) % 5) as f32 / 5.0;
        pen.dab(
            p(at(f, 0.0), 0.1 * back),
            0.0,
            (0.16 + 0.1 * jitter) * s,
            0.03 * s + 0.5,
            CROC_PALE,
            0.75,
        );
    }
}

fn croc_head(pen: &mut Pen, v: &View, c: &Croc, s: f32, l: f64, head: f64) {
    let at = |f: f64, side: f64| along(c, f, side);
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    // the head: a flat dark snout, the eyes and the nostrils standing out of the water
    pen.curve(
        [
            p(at(head - 0.85 * l, 0.0), 0.03),
            p(at(head - 0.35 * l, 0.0), 0.04),
            p(at(head + 0.05, 0.0), 0.02),
        ],
        (0.13 * l) as f32 * s + 0.6,
        CROC,
        0.95,
        0.25,
    );
    for side in [-0.13, 0.13] {
        let e = p(at(head - 0.8 * l, side * l), 0.12);
        pen.dab(e, 0.0, 0.19 * s, 0.09 * s + 0.9, [0.13, 0.13, 0.08], 1.0);
        // the light on the wet top of each eye
        pen.dab(
            [e[0], e[1] - 0.04 * s],
            0.0,
            0.06 * s,
            0.02 * s + 0.4,
            CROC_PALE,
            0.8,
        );
    }
    pen.dab(
        p(at(head, 0.0), 0.06),
        0.0,
        0.12 * s,
        0.04 * s + 0.5,
        [0.17, 0.17, 0.10],
        0.9,
    );
    // the nostrils' wet knob catching the light, so the snout's end reads from the bank
    pen.dab(
        p(at(head - 0.05 * l, 0.0), 0.1),
        0.0,
        0.07 * s,
        0.025 * s + 0.4,
        CROC_PALE,
        0.85,
    );
}

fn croc_water(pen: &mut Pen, v: &View, c: &Croc, s: f32, l: f64, head: f64) {
    let at = |f: f64, side: f64| along(c, f, side);
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    // the water's line round it, and its wake if it moves: a long one for a back showing, for eyes only
    // two small rings
    if c.show < 0.3 {
        for (k, r) in [(0.0, 0.35), (1.0, 0.6)] {
            let o = p(at(head - 0.6 * l, 0.0), 0.0);
            let rr = r * s as f64 * l;
            let q = |ang: f64| {
                [
                    o[0] + (rr * ang.cos()) as f32,
                    o[1] + (rr * 0.35 * ang.sin()) as f32,
                ]
            };
            let a = 0.3 + 1.1 * k;
            pen.curve(
                [q(a), q(a + 0.9), q(a + 1.8)],
                0.02 * s + 0.5,
                FOAM,
                0.4,
                0.7,
            );
            pen.curve(
                [q(a + 3.1), q(a + 4.0), q(a + 4.9)],
                0.02 * s + 0.5,
                FOAM,
                0.3,
                0.7,
            );
        }
        croc_vee(pen, v, c, s, l, head);
        return;
    }
    let reach = 2.2 * l;
    pen.curve(
        [
            p(at(-reach, 0.25), 0.0),
            p(at(head * 0.4, 0.32), 0.0),
            p(at(head + 0.2, 0.12), 0.0),
        ],
        0.022 * s + 0.5,
        FOAM,
        0.35,
        0.7,
    );
    croc_vee(pen, v, c, s, l, head);
}

/// The slow vee the river opens behind its head: always a little, for the current goes past it, and long
/// when it swims, so a crocodile reads as something moving in the water and not a log.
fn croc_vee(pen: &mut Pen, v: &View, c: &Croc, s: f32, l: f64, head: f64) {
    let at = |f: f64, side: f64| along(c, f, side);
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    let go = (c.vx.abs() / 0.5).min(1.0);
    let reach = (1.6 + 2.6 * go) * l;
    for side in [-1.0, 1.0] {
        for (k, w) in [(0.0, 1.0), (1.0, 0.6)] {
            let back = reach * (1.0 + 0.5 * k);
            let a0 = p(at(head - 0.1 * l - 0.6 * k * l, side * 0.12 * l), 0.0);
            let a1 = p(
                at(head - 0.5 * back, side * (0.25 + 0.35 * back / l) * l * 0.5),
                0.0,
            );
            let a2 = p(
                at(head - back, side * (0.3 + 0.45 * back / l) * l * 0.5),
                0.0,
            );
            pen.curve(
                [a0, a1, a2],
                0.02 * s + 0.5,
                FOAM,
                ((0.2 + 0.25 * go) * w) as f32,
                0.7,
            );
        }
    }
}

/// What a mark on the canvas is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// a beast hits the water (`big`: off the cut)
    Splash { big: bool },
    /// rings where one went under
    Swirl,
    /// the dust kicked up where the reader's animal is pushed on
    Kick,
}

/// Something brief: a splash going up and spreading as foam, a swirl, a kick of dust.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub age: f64,
    pub kind: Kind,
}

pub const MARK_LIFE: f64 = 2.2;

pub fn mark(pen: &mut Pen, v: &View, m: &Mark) {
    let s = v.scale(m.z) as f32;
    let u = (m.age / MARK_LIFE).clamp(0.0, 1.0) as f32;
    let fade = 1.0 - u;
    match m.kind {
        Kind::Swirl => {
            // rings spreading, slower, darker water in the middle
            for k in 0..3 {
                let r = (0.5 + 1.6 * u + 0.5 * k as f32) * s;
                ring(pen, m, v, r, FOAM, 0.55 * fade);
            }
        }
        Kind::Kick => {
            if u < 0.35 {
                let k = u / 0.35;
                for j in 0..5 {
                    let ang = j as f64 / 5.0 * TAU + 0.3;
                    let r = 0.5 + 1.2 * k as f64;
                    let p = v.px(m.x + r * ang.cos(), m.z + 0.4 * r * ang.sin(), m.y + 0.2);
                    let col = if m.y > 0.1 { DUST } else { FOAM };
                    pen.dab(p, 0.0, 0.7 * s, 0.2 * s, col, 0.55 * (1.0 - k));
                }
            }
        }
        Kind::Splash { big } => {
            let h = if big { 2.4 } else { 1.3 };
            if u < 0.45 {
                let up = (u / 0.45).sqrt();
                for k in 0..7 {
                    let ang = -1.2 + 0.4 * k as f64;
                    let base = v.px(m.x + 0.25 * ang, m.z, 0.0);
                    let top = v.px(
                        m.x + 0.6 * ang * up as f64,
                        m.z,
                        h * (up as f64) * (1.0 - 0.15 * ang.abs()),
                    );
                    let a = 0.85 * (1.0 - u / 0.45);
                    pen.line(base, top, (0.07 * s).max(0.7), FOAM, a, 0.6);
                }
            }
            let r = (0.6 + 1.8 * u) * s;
            ring(pen, m, v, r, FOAM, 0.6 * fade);
        }
    }
}

fn ring(pen: &mut Pen, m: &Mark, v: &View, r: f32, col: [f32; 3], alpha: f32) {
    let c = v.px(m.x, m.z, 0.0);
    // flattened: the river seen from up on the hill
    let squash = ((crate::scene::EYE / m.z) as f32).min(1.0);
    for k in 0..8 {
        let a0 = k as f32 / 8.0 * TAU as f32;
        let a1 = a0 + 0.55;
        let p = |a: f32| [c[0] + r * a.cos(), c[1] + r * squash * a.sin()];
        let mid = (a0 + a1) * 0.5;
        let b = [
            c[0] + r * 1.04 * mid.cos(),
            c[1] + r * 1.04 * squash * mid.sin(),
        ];
        pen.curve([p(a0), b, p(a1)], (0.03 * r).max(0.6), col, alpha, 0.5);
    }
}

/// The dust the herd's hooves raise off the bank's top.
pub fn dust(pen: &mut Pen, v: &View, x: f64, z: f64, amount: f32) {
    if amount <= 0.01 {
        return;
    }
    let s = v.scale(z) as f32;
    let p = v.px(x, z, H_FAR + 1.6 + 0.8 * pen.r());
    let r = pen.r() as f32;
    pen.dab(p, 0.0, 3.5 * s, 0.7 * s, DUST, amount * (0.10 + 0.08 * r));
}

/// The dust going up behind the reader's animal as the bank presses after it: soft dabs rising off the lip
/// and drifting back, laid thinly each frame so the canvas builds them into a cloud that hangs and thins.
pub fn plume(pen: &mut Pen, v: &View, a: &Beast, surge: f64) {
    let s = v.scale(a.z) as f32;
    for _ in 0..4 {
        let up = pen.r();
        let x = a.x + 3.0 * pen.rng.s();
        let z = a.z + 0.8 + 5.0 * pen.r();
        let p = v.px(x, z, a.y + 0.6 + 3.2 * up * surge);
        let w = (1.6 + 2.4 * up as f32) * s;
        let alpha = (0.10 + 0.08 * pen.r() as f32) * surge as f32;
        pen.dab(p, 0.0, w * 1.6, w * 0.45, DUST, alpha);
    }
}

/// What a moving animal leaves on the canvas where it went: scuffs of hoof on the bank, the wet mud it
/// carries down the slide and up the ramp, the trodden water behind a swimmer. Kept, not painted out.
pub fn trace(pen: &mut Pen, v: &View, a: &Beast) {
    let s = v.scale(a.z) as f32;
    let sp = a.speed();
    if sp < 0.25 || pen.r() > 0.35 + 0.15 * sp.min(2.0) {
        return;
    }
    let (col, alpha, y, len) = match a.state {
        State::Plain => (MUD, 0.3, a.y, 0.45),
        State::Down => (WET, 0.42, a.y + 0.2, 0.7),
        State::Climb | State::Away => (WET, 0.4, a.y, 0.5),
        State::Swim => (FOAM, 0.24, 0.0, 1.1),
        _ => return,
    };
    let back = [a.x - a.face.cos() * 0.6, a.z - a.face.sin() * 0.6];
    let p = v.px(back[0] + 0.3 * pen.rng.s(), back[1] + 0.2 * pen.rng.s(), y);
    let ang = if a.state == State::Down { 1.3 } else { 0.0 };
    pen.dab(p, ang, len * s, 0.06 * s + 0.5, col, alpha);
}

/// The light on the ground round a person's animal: a pool the brush lays under it each frame (warm and
/// full for the reader's, pale and faint for another's). The canvas keeps it a while, so where it has been
/// shows as a fading track of light.
pub fn pool(pen: &mut Pen, v: &View, a: &Beast, col: [f32; 3], alpha: f32) {
    if matches!(a.state, State::Gone | State::Under) {
        return;
    }
    let s = v.scale(a.z) as f32;
    let y = if a.state == State::Swim { 0.0 } else { a.y };
    let c = v.px(a.x, a.z, y);
    let squash = ((crate::scene::EYE / a.z.max(1.0)) as f32).clamp(0.25, 1.0);
    for k in 0..9 {
        let ang = k as f32 / 9.0 * TAU as f32 + pen.r() as f32 * 0.6;
        let r = (0.5 + 0.9 * pen.r() as f32) * s;
        let p = [c[0] + r * ang.cos(), c[1] + r * squash * ang.sin()];
        pen.dab(p, 0.0, 1.1 * s, 0.3 * s + 0.6, col, alpha);
    }
}

/// The reader's push gathering while the finger is held: beads of light laid one by one round its feet,
/// from its left across the front and on round, until the ring closes and it goes.
pub fn gathering(pen: &mut Pen, v: &View, a: &Beast, full: f64) {
    let s = v.scale(a.z) as f32;
    let c = v.px(a.x, a.z - 0.1, a.y);
    let squash = ((crate::scene::EYE / a.z.max(1.0)) as f32).clamp(0.42, 1.0);
    let n = 12;
    let full = full.clamp(0.0, 1.0);
    let lit = (full * n as f64).ceil() as usize;
    // the ring draws in as it fills: wide at the first bead, close round its feet as it is about to go
    let r = (1.75 - 0.55 * full as f32) * s;
    for k in 0..n {
        let ang = std::f32::consts::PI - k as f32 / n as f32 * TAU as f32;
        let p = [c[0] + r * ang.cos(), c[1] + r * squash * ang.sin()];
        let on = k < lit.max(1);
        // the beads still to come faint, so the ring to fill shows from the first moment
        let (len, alpha) = if on {
            (0.34 * s, 0.95)
        } else {
            (0.16 * s, 0.3)
        };
        pen.dab(
            p,
            ang + std::f32::consts::FRAC_PI_2,
            len,
            0.12 * s + 1.0,
            MARK,
            alpha,
        );
    }
}
