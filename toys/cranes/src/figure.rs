//! The figures on the cel: cranes, the coyote, a tossed stick, as an animator of 1915 would ink and paint
//! them. Each figure is a handful of parts (a segment thickened to a stroke, in metres about its feet); the
//! whole figure is inked first, every part a little fatter in black, then painted over in its colours, so
//! it stands in one clean black line. The paint is what was on the back of the cel: greys for the
//! body, a red forehead (which the orthochromatic film, blind to red, prints black), black bill and legs.

use crate::dawn::{Coyote, Flier};
use crate::roost::{Act, Air, Crane, Far};
use crate::view::View;
use std::f32::consts::{PI, TAU};
use toy_kit::paint::Painter;

pub const INK: [f32; 4] = [0.035, 0.03, 0.03, 1.0];
pub const GREY: [f32; 4] = [0.66, 0.66, 0.68, 1.0];
pub const DARK: [f32; 4] = [0.38, 0.36, 0.36, 1.0];
pub const BUSTLE: [f32; 4] = [0.42, 0.36, 0.32, 1.0];
pub const CHEEK: [f32; 4] = [0.95, 0.95, 0.94, 1.0];
pub const CROWN: [f32; 4] = [0.78, 0.12, 0.08, 1.0];
pub const WHITE: [f32; 4] = [0.97, 0.97, 0.97, 1.0];

/// One part of a figure, in metres about its feet (x forward, y up).
#[derive(Clone, Copy)]
pub struct Part {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub c: [f32; 4],
    /// inked round (false for the eye and the little white marks)
    pub inked: bool,
}

fn part(a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) -> Part {
    Part {
        a,
        b,
        r,
        c,
        inked: true,
    }
}

fn mix2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn dir(a: f32, l: f32) -> [f32; 2] {
    [a.cos() * l, a.sin() * l]
}

/// How a crane holds itself, for one drawing.
#[derive(Clone, Copy)]
struct Pose {
    head: [f32; 2],
    mid: [f32; 2],
    bill: f32,
    wings: f32,
    raise: f32,
    lift: f32,
    tilt: f32,
    one_leg: bool,
    dangle: f32,
}

const STAND: Pose = Pose {
    head: [0.25, 1.12],
    mid: [0.27, 0.93],
    bill: -0.25,
    wings: 0.0,
    raise: 0.0,
    lift: 0.0,
    tilt: 0.0,
    one_leg: false,
    dangle: 0.0,
};

fn pose(c: &Crane, t: f32) -> Pose {
    let u = c.u();
    let env = smooth(0.0, 0.15, u) * (1.0 - smooth(0.82, 1.0, u));
    let bob = ((t * 0.7 + (c.seed % 97) as f32 * 0.31).sin()) * 0.012;
    let mut p = STAND;
    p.head[1] += bob;
    match c.act {
        Act::Stand => {}
        Act::Alert => {
            p.head = [0.19, 1.25];
            p.mid = [0.2, 1.0];
            p.bill = -0.05;
        }
        Act::Sleep => {
            p.head = [0.03, 0.85];
            p.mid = [0.13, 0.84];
            p.bill = -2.7;
            p.one_leg = true;
        }
        Act::Call => {
            let shake = (c.at * TAU * 14.0).sin() * 0.008 * env;
            p.head = mix2(STAND.head, [0.09 + shake, 1.25], env);
            p.mid = mix2(STAND.mid, [0.2, 1.02], env);
            p.bill = STAND.bill + (1.45 - STAND.bill) * env;
            p.wings = 0.3 * env;
            p.raise = -1.9;
        }
        Act::Bow => {
            let k = (PI * u).sin();
            p.head = mix2(STAND.head, [0.52, 0.5], k);
            p.mid = mix2(STAND.mid, [0.43, 0.76], k);
            p.bill = STAND.bill + (-1.2 - STAND.bill) * k;
            p.tilt = -0.3 * k;
            p.wings = 0.6 * k;
            p.raise = 0.35;
        }
        Act::Leap => {
            let k = (PI * u).sin();
            p.lift = 0.8 * k;
            p.wings = env;
            p.raise = 0.9 + 0.95 * (TAU * 2.0 * u).cos();
            p.tilt = 0.18 * k;
            p.dangle = k;
            p.head = mix2(STAND.head, [0.32, 1.12], k);
        }
        Act::Toss => {
            let reach = smooth(0.0, 0.42, u) * (1.0 - smooth(0.45, 0.6, u));
            let fling = smooth(0.48, 0.62, u) * (1.0 - smooth(0.8, 1.0, u));
            p.head = mix2(mix2(STAND.head, [0.44, 0.12], reach), [0.2, 1.27], fling);
            p.mid = mix2(mix2(STAND.mid, [0.42, 0.6], reach), [0.22, 1.03], fling);
            p.bill = STAND.bill + (-1.4 - STAND.bill) * reach + (1.2 - STAND.bill) * fling;
            p.wings = 0.35 * fling;
            p.raise = 0.6;
            p.tilt = -0.2 * reach;
        }
    }
    p
}

/// A crane on its feet, as parts.
fn standing(p: &Pose, out: &mut Vec<Part>) {
    let l = p.lift;
    let (ct, st) = (p.tilt.cos(), p.tilt.sin());
    let hip = [0.0, 0.62 + l];
    let body = |q: [f32; 2]| -> [f32; 2] {
        let d = [q[0], q[1] - 0.64];
        [
            hip[0] + d[0] * ct - d[1] * st,
            hip[1] + d[0] * st + d[1] * ct,
        ]
    };
    // legs: the far one first, then the near; dangling, the knees swing forward
    let knee = [0.03 + 0.16 * p.dangle, 0.33 + l + 0.1 * p.dangle];
    let foot = [0.02 - 0.06 * p.dangle, l + 0.02 * p.dangle];
    if !p.one_leg {
        out.push(part(
            add(hip, [0.05, 0.0]),
            add(knee, [0.05, 0.0]),
            0.0095,
            INK,
        ));
        out.push(part(
            add(knee, [0.05, 0.0]),
            add(foot, [0.05, 0.0]),
            0.0095,
            INK,
        ));
    }
    out.push(part(hip, knee, 0.0105, INK));
    out.push(part(knee, foot, 0.0105, INK));
    // the far wing behind the body
    let shoulder = body([0.08, 0.72]);
    if p.wings > 0.08 {
        wing(shoulder, p.raise + 0.2, p.wings * 0.9, DARK, out);
    }
    // the body, and the bustle of long feathers drooping over the tail
    out.push(part(body([-0.17, 0.65]), body([0.12, 0.7]), 0.1, GREY));
    out.push(part(body([0.1, 0.7]), body([0.14, 0.71]), 0.105, GREY));
    out.push(part(
        body([-0.08, 0.67]),
        body([-0.26, 0.61]),
        0.075,
        BUSTLE,
    ));
    out.push(part(body([-0.22, 0.62]), body([-0.31, 0.55]), 0.04, BUSTLE));
    // the neck and head (not tilted with the body: the head goes where it means to)
    let base = body([0.15, 0.74]);
    let head = add(p.head, [0.0, l]);
    let mid = add(p.mid, [0.0, l]);
    out.push(part(base, mid, 0.034, GREY));
    out.push(part(mid, head, 0.026, GREY));
    out.push(part(head, add(head, dir(p.bill, 0.025)), 0.044, GREY));
    // bill, red forehead, white cheek, eye
    let b0 = add(head, dir(p.bill, 0.045));
    out.push(part(b0, add(b0, dir(p.bill, 0.12)), 0.011, INK));
    let up = p.bill + PI / 2.0;
    let crown = add(head, add(dir(p.bill, 0.018), dir(up, 0.022)));
    out.push(Part {
        inked: false,
        ..part(crown, crown, 0.024, CROWN)
    });
    let cheek = add(head, add(dir(p.bill, -0.012), dir(up, -0.016)));
    out.push(Part {
        inked: false,
        ..part(cheek, add(cheek, dir(p.bill, -0.03)), 0.016, CHEEK)
    });
    let eye = add(head, add(dir(p.bill, 0.016), dir(up, 0.006)));
    out.push(Part {
        inked: false,
        ..part(eye, eye, 0.0075, INK)
    });
    // the near wing over it
    if p.wings > 0.08 {
        wing(shoulder, p.raise, p.wings, GREY, out);
    }
}

/// A wing from the shoulder, raised to `a` (radians from forward), `w` open (0..1): a broad arm with the
/// secondaries scalloped along its trailing edge, the hand, and the primaries spread like fingers.
fn wing(shoulder: [f32; 2], a: f32, w: f32, c: [f32; 4], out: &mut Vec<Part>) {
    let k = 0.4 + 0.6 * w;
    let back = PI * 0.95;
    let arm_a = back + (a - back) * w;
    let wrist = add(shoulder, dir(arm_a, 0.36 * k));
    let hand_a = arm_a + 0.18 * w;
    let tip = add(wrist, dir(hand_a, 0.3 * k));
    // the trailing side: toward the tail
    let mut n = dir(hand_a + PI / 2.0, 1.0);
    if n[0] > 0.0 {
        n = [-n[0], -n[1]];
    }
    for i in 0..4 {
        let f = (i as f32 + 0.5) / 4.0;
        let at = add(mix2(shoulder, wrist, f), [n[0] * 0.07 * k, n[1] * 0.07 * k]);
        out.push(part(at, at, 0.05 * k, c));
    }
    out.push(part(shoulder, wrist, 0.075 * k, c));
    for i in 0..5 {
        let f = i as f32 / 4.0;
        let from = add(
            mix2(wrist, tip, 0.2 + 0.2 * f),
            [n[0] * 0.05 * f, n[1] * 0.05 * f],
        );
        let left = dir(hand_a + PI / 2.0, 1.0);
        let side = if left[0] * n[0] + left[1] * n[1] > 0.0 {
            1.0
        } else {
            -1.0
        };
        let fa = hand_a + side * (0.08 + 0.32 * f);
        let to = add(from, dir(fa, (0.3 - 0.03 * f) * k));
        out.push(part(from, to, 0.02 * k, c));
        let end = mix2(from, to, 0.72);
        out.push(part(end, to, 0.019 * k, INK));
    }
    out.push(part(wrist, tip, 0.05 * k, c));
}

/// A crane in the air, as parts about its middle: neck out, legs trailing, the wings beating.
fn flying(f: &Flier, out: &mut Vec<Part>) {
    let up = if f.landing {
        1.75 + 0.08 * (f.age * 3.0).sin()
    } else {
        0.3 + 1.35 * (TAU * f.beat).sin()
    };
    let neck_up = if f.landing { 0.3 } else { 0.05 };
    let legs = if f.landing { -1.25 } else { -0.04 };
    for dy in [0.0, -0.02] {
        let hip = [-0.22, dy];
        out.push(part(hip, add(hip, dir(PI + legs, 0.6)), 0.0095, INK));
    }
    wing([0.02, 0.03], up + 0.2, 0.9, DARK, out);
    out.push(part([-0.28, 0.0], [0.15, 0.015], 0.085, GREY));
    out.push(part([-0.2, 0.0], [-0.34, -0.03], 0.05, BUSTLE));
    let head = add([0.14, 0.02], dir(neck_up, 0.48));
    out.push(part([0.13, 0.02], head, 0.024, GREY));
    out.push(part(head, add(head, dir(neck_up, 0.02)), 0.04, GREY));
    let b0 = add(head, dir(neck_up - 0.1, 0.04));
    out.push(part(b0, add(b0, dir(neck_up - 0.1, 0.12)), 0.01, INK));
    let crown = add(head, dir(neck_up + 1.2, 0.022));
    out.push(Part {
        inked: false,
        ..part(crown, crown, 0.02, CROWN)
    });
    wing([0.02, 0.03], up, 1.0, GREY, out);
}

/// The coyote, trotting, as parts about its feet.
fn coyote(k: &Coyote, out: &mut Vec<Part>) {
    let ph = k.t * TAU * 2.4;
    let fur = [0.52, 0.49, 0.46, 1.0];
    for (i, dx) in [(0, -0.25f32), (1, 0.22)] {
        let s = (ph + i as f32 * PI).sin() * 0.12;
        out.push(part([dx, 0.32], [dx + s, 0.0], 0.03, DARK));
    }
    out.push(part([-0.36, 0.42], [-0.68, 0.22], 0.07, fur));
    out.push(part([-0.3, 0.4], [0.28, 0.42], 0.14, fur));
    out.push(part([0.3, 0.46], [0.46, 0.55], 0.075, fur));
    out.push(part([0.5, 0.55], [0.66, 0.5], 0.035, fur));
    out.push(part([0.42, 0.62], [0.46, 0.72], 0.025, fur));
    for (i, dx) in [(0, -0.2f32), (1, 0.27)] {
        let s = (ph + 0.5 + i as f32 * PI).sin() * 0.12;
        out.push(part([dx, 0.32], [dx + s, 0.0], 0.032, fur));
    }
    out.push(Part {
        inked: false,
        ..part([0.52, 0.58], [0.52, 0.58], 0.012, INK)
    });
}

/// Puts a figure's parts on the cel at `feet` (px), `s` pixels a metre, facing `face`: inked, then painted.
fn lay(p: &mut Painter, parts: &[Part], feet: [f32; 2], s: f32, face: f32, ppp: f32) {
    let ink = (0.012 * s).clamp(0.7 * ppp, 1.8 * ppp);
    let soft = 0.7;
    let to = |q: [f32; 2]| [feet[0] + q[0] * face * s, feet[1] - q[1] * s];
    for q in parts.iter().filter(|q| q.inked) {
        p.line(to(q.a), to(q.b), q.r * s + ink, soft, INK);
    }
    for q in parts {
        p.line(to(q.a), to(q.b), (q.r * s).max(0.6), soft, q.c);
    }
}

/// The parts made for each figure: kept, so a drawing allocates nothing new.
#[derive(Default)]
pub struct Figures {
    parts: Vec<Part>,
}

impl Figures {
    /// A crane of the near roost (or a person's, or the reader's).
    pub fn crane(&mut self, p: &mut Painter, v: &View, c: &Crane, t: f32, dry: bool) {
        let (y, z) = match c.air {
            Air::Landing { h, from, at } => {
                let k = ((t - from) / (at - from).max(0.1)).clamp(0.0, 1.0);
                (h * (1.0 - k) * (1.0 - k), c.z)
            }
            Air::Ground => (0.0, c.z),
            Air::Gone => return,
        };
        let s = v.scale(z);
        let feet = v.at(c.x, y, z);
        if feet[1] - 1.4 * s > v.h || feet[0] + s < 0.0 || feet[0] - s > v.w {
            return;
        }
        self.parts.clear();
        if let Air::Landing { .. } = c.air {
            let f = Flier {
                p: [c.x, y, z],
                v: [0.0; 3],
                beat: 0.0,
                age: t,
                landing: true,
                who: c.who,
            };
            flying(&f, &mut self.parts);
            let mid = v.at(c.x, y + 0.6, z);
            lay(p, &self.parts, mid, s, c.face, v.ppp);
            return;
        }
        if s * 1.2 < 9.0 * v.ppp {
            small(p, feet, s, c.face, c.act == Act::Sleep, v.ppp);
            return;
        }
        let ps = pose(c, t);
        standing(&ps, &mut self.parts);
        lay(p, &self.parts, feet, s, c.face, v.ppp);
        if !dry {
            ripples(p, feet, s, v.ppp);
        }
        if let Some((q, _)) = c.stick {
            let a = v.at(q[0], q[1], q[2]);
            let r = t * 9.0;
            let d = [r.cos() * 0.14 * s, r.sin() * 0.14 * s];
            p.line(
                [a[0] - d[0], a[1] - d[1]],
                [a[0] + d[0], a[1] + d[1]],
                (0.016 * s).max(0.8 * v.ppp),
                0.7,
                INK,
            );
        }
    }

    pub fn flier(&mut self, p: &mut Painter, v: &View, f: &Flier) {
        let s = v.scale(f.p[2]);
        let at = v.at(f.p[0], f.p[1], f.p[2]);
        if at[1] + s < 0.0 || at[1] - s > v.h || at[0] + 1.5 * s < 0.0 || at[0] - 1.5 * s > v.w {
            return;
        }
        let face = if f.v[0] >= 0.0 { 1.0 } else { -1.0 };
        if s < 10.0 * v.ppp {
            let w = (TAU * f.beat).sin() * 0.5 * s;
            let r = (0.08 * s).max(0.7 * v.ppp);
            p.line(
                [at[0] - 0.4 * s, at[1]],
                [at[0] + 0.45 * s, at[1]],
                r,
                0.7,
                INK,
            );
            p.line(
                [at[0], at[1]],
                [at[0] - 0.3 * s * face, at[1] - w],
                r,
                0.7,
                INK,
            );
            return;
        }
        self.parts.clear();
        flying(f, &mut self.parts);
        lay(p, &self.parts, at, s, face, v.ppp);
    }

    pub fn coyote(&mut self, p: &mut Painter, v: &View, k: &Coyote) {
        let s = v.scale(k.z);
        let at = v.at(k.x, 0.0, k.z);
        self.parts.clear();
        coyote(k, &mut self.parts);
        lay(p, &self.parts, at, s, k.vx.signum(), v.ppp);
    }
}

/// A crane too small for its parts: a body, a neck and its legs.
fn small(p: &mut Painter, feet: [f32; 2], s: f32, face: f32, asleep: bool, ppp: f32) {
    let ink = (0.04 * s).max(0.7 * ppp);
    let body = [feet[0] - 0.02 * s * face, feet[1] - 0.66 * s];
    let head = if asleep {
        [feet[0] + 0.05 * s * face, feet[1] - 0.86 * s]
    } else {
        [feet[0] + 0.24 * s * face, feet[1] - 1.12 * s]
    };
    p.line(feet, body, (0.02 * s).max(0.5 * ppp), 0.7, INK);
    p.line(
        [body[0] - 0.18 * s * face, body[1] + 0.03 * s],
        [body[0] + 0.14 * s * face, body[1]],
        0.12 * s + ink,
        0.7,
        INK,
    );
    p.line(
        [body[0] + 0.14 * s * face, body[1]],
        head,
        0.045 * s + ink,
        0.7,
        INK,
    );
    p.line(
        [body[0] - 0.18 * s * face, body[1] + 0.03 * s],
        [body[0] + 0.14 * s * face, body[1]],
        0.12 * s,
        0.7,
        GREY,
    );
    p.line(
        [body[0] + 0.14 * s * face, body[1]],
        head,
        0.045 * s,
        0.7,
        GREY,
    );
}

/// White ripple marks where the legs meet the water.
fn ripples(p: &mut Painter, feet: [f32; 2], s: f32, ppp: f32) {
    let r = (0.012 * s).max(0.7 * ppp);
    for (a, b) in [(-0.3f32, -0.1f32), (0.1, 0.32)] {
        p.line(
            [feet[0] + a * s, feet[1] + 0.01 * s],
            [feet[0] + b * s, feet[1] + 0.01 * s],
            r,
            0.7,
            WHITE,
        );
    }
}

/// The far roost on its held sheet: each crane a few dabs.
pub fn far(p: &mut Painter, v: &View, f: &[Far]) {
    for c in f.iter().filter(|c| c.here) {
        let s = v.scale(c.z);
        let at = v.at(c.x, 0.0, c.z);
        if at[0] < -s || at[0] > v.w + s {
            continue;
        }
        let r = (0.12 * s).max(0.6 * v.ppp);
        let body = [at[0], at[1] - 0.66 * s];
        let head = match c.pose {
            0 => [at[0] + 0.22 * s * c.face, at[1] - 1.12 * s],
            1 => [at[0] + 0.35 * s * c.face, at[1] - 0.45 * s],
            _ => [at[0] + 0.04 * s * c.face, at[1] - 0.84 * s],
        };
        p.line(
            [body[0] - 0.2 * s * c.face, body[1]],
            [body[0] + 0.12 * s * c.face, body[1]],
            r + 0.6 * v.ppp,
            0.8,
            INK,
        );
        p.line(
            body,
            head,
            (0.05 * s).max(0.5 * v.ppp) + 0.4 * v.ppp,
            0.8,
            INK,
        );
        p.line(at, body, (0.02 * s).max(0.4 * v.ppp), 0.8, INK);
        p.line(
            [body[0] - 0.2 * s * c.face, body[1]],
            [body[0] + 0.12 * s * c.face, body[1]],
            r,
            0.8,
            GREY,
        );
    }
}
