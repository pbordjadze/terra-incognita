//! A sifaka as the camera catches it in a thousandth of a second: seen from the front, white with brown
//! flanks, crown and arms, a black bare face; on the sand its long hind legs push it sideways with its arms
//! up for balance and its tail streaming; on a trunk it clings upright, knees to its chest. Each pose is a
//! skeleton (metres, the lateral axis and up) worked out from the move under way and drawn as soft
//! strokes.

use crate::troop::{Kind, Sifaka, CROUCH, STAND};
use crate::view::View;
use toy_kit::paint::Painter;

const WHITE: [f32; 4] = [0.95, 0.94, 0.90, 1.0];
const CREAM: [f32; 4] = [0.86, 0.83, 0.76, 1.0];
const FLANK: [f32; 4] = [0.62, 0.48, 0.36, 1.0];
const ARM: [f32; 4] = [0.76, 0.64, 0.52, 1.0];
const CROWN: [f32; 4] = [0.52, 0.38, 0.27, 1.0];
const FACE: [f32; 4] = [0.07, 0.06, 0.06, 1.0];
const EYE: [f32; 4] = [0.85, 0.62, 0.15, 1.0];
const SOLE: [f32; 4] = [0.30, 0.26, 0.24, 1.0];
const SHADE_SIDE: [f32; 4] = [0.50, 0.50, 0.58, 0.40];

/// The skeleton, local metres: x to the sifaka's travel side on the screen, y up, the root at (0, 0).
#[derive(Clone, Copy, Default, Debug)]
pub struct Bones {
    pub pelvis: [f32; 2],
    pub chest: [f32; 2],
    pub head: [f32; 2],
    /// hip, knee, ankle, toe for the left leg then the right (screen left and right)
    pub legs: [[[f32; 2]; 4]; 2],
    /// shoulder, elbow, hand
    pub arms: [[[f32; 2]; 3]; 2],
    pub tail: [[f32; 2]; 6],
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn rot(p: [f32; 2], a: f32) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

/// A two-bone limb from `a` to the end `e`, the middle joint bent toward `bend` (a unit-ish direction).
fn knee(a: [f32; 2], e: [f32; 2], l1: f32, l2: f32, bend: [f32; 2]) -> [f32; 2] {
    let d = [e[0] - a[0], e[1] - a[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
    let reach = len.min(l1 + l2 - 1e-3);
    let x = (l1 * l1 - l2 * l2 + reach * reach) / (2.0 * reach);
    let y = (l1 * l1 - x * x).max(0.0).sqrt();
    let u = [d[0] / len, d[1] / len];
    let mut n = [-u[1], u[0]];
    if n[0] * bend[0] + n[1] * bend[1] < 0.0 {
        n = [-n[0], -n[1]];
    }
    [a[0] + u[0] * x + n[0] * y, a[1] + u[1] * x + n[1] * y]
}

const THIGH: f32 = 0.17;
const SHIN: f32 = 0.18;
const UPPER: f32 = 0.12;
const FORE: f32 = 0.13;

/// Legs from the hips to the feet given, knees bent outward (and up by `up`).
fn legs(b: &mut Bones, hips: [[f32; 2]; 2], feet: [[f32; 2]; 2], up: f32, toe: [f32; 2]) {
    for s in 0..2 {
        let out = if s == 0 { -1.0 } else { 1.0 };
        let k = knee(hips[s], feet[s], THIGH, SHIN, [out, up]);
        let t = add(
            feet[s],
            [toe[0] * out.abs() * if s == 0 { -1.0 } else { 1.0 }, toe[1]],
        );
        b.legs[s] = [hips[s], k, feet[s], t];
    }
}

fn arms(b: &mut Bones, shoulders: [[f32; 2]; 2], hands: [[f32; 2]; 2]) {
    for s in 0..2 {
        let out = if s == 0 { -1.0 } else { 1.0 };
        let e = knee(shoulders[s], hands[s], UPPER, FORE, [out, -0.3]);
        b.arms[s] = [shoulders[s], e, hands[s]];
    }
}

fn tail(b: &mut Bones, swing: f32, lift: f32) {
    let mut p = add(b.pelvis, [0.0, -0.02]);
    let mut a = std::f32::consts::PI * 1.5 + swing * 0.3;
    for i in 0..6 {
        b.tail[i] = p;
        a += swing * 0.18 + lift * 0.06;
        p = add(p, [a.cos() * 0.105, a.sin() * 0.105]);
    }
}

/// The pose for the move under way.
pub fn pose(s: &Sifaka, arms_up: bool) -> Bones {
    let u = s.u();
    let d = s.dir;
    let mut b = Bones::default();
    let breath = (s.t * 2.1 + s.lane as f32).sin() * 0.004;
    match s.kind {
        Kind::Cling | Kind::Climb => {
            b.pelvis = [0.0, 0.0];
            b.chest = [0.0, 0.25 + breath];
            b.head = [s.look * 0.025, 0.36 - 0.03 * s.down];
            let hips = [[-0.045, 0.0], [0.045, 0.0]];
            let hitch = if s.kind == Kind::Climb {
                (u * 12.0).sin() * 0.05
            } else {
                0.0
            };
            legs(
                &mut b,
                hips,
                [[-0.06, -0.03 + hitch], [0.06, -0.03 - hitch]],
                1.0,
                [0.05, -0.01],
            );
            arms(
                &mut b,
                [[-0.06, 0.23], [0.06, 0.23]],
                [[-0.045, 0.40 - hitch], [0.045, 0.40 + hitch]],
            );
            tail(&mut b, 0.25 * (s.t * 0.7 + s.lane as f32).sin(), 0.0);
        }
        Kind::Bound => bound(&mut b, u, d, arms_up, s),
        Kind::Shuffle => shuffle(&mut b, u, d),
        Kind::Down | Kind::Up => leap(&mut b, u, d, s.kind == Kind::Up),
    }
    b
}

fn bound(b: &mut Bones, u: f32, d: f32, arms_up: bool, s: &Sifaka) {
    let c = 0.22;
    let pi = std::f32::consts::PI;
    let (pelvis_y, v, flight) = if u < c {
        let w = u / c;
        (STAND - (STAND - CROUCH) * (pi * w).sin(), 0.0, false)
    } else {
        let v = (u - c) / (1.0 - c);
        (STAND - 0.05 * (pi * v).sin(), v, true)
    };
    // without the arms to balance, the body sways off true at each landing
    let sway = if arms_up {
        -d * 0.06
    } else {
        ((s.bounds as f32) * 2.3 + s.lane as f32).sin() * 0.32 * (1.0 - v * 0.5)
    };
    b.pelvis = [0.0, pelvis_y];
    b.chest = add(b.pelvis, rot([0.0, 0.25], sway));
    b.head = add(b.pelvis, rot([0.0, 0.37], sway * 1.2));
    let hips = [add(b.pelvis, [-0.045, 0.0]), add(b.pelvis, [0.045, 0.0])];
    let (lead, trail) = if d > 0.0 { (1, 0) } else { (0, 1) };
    let mut feet = [[0.0; 2]; 2];
    if flight {
        let s = (pi * v).sin();
        // the trailing leg stretched out from the push, the leading one reaching ahead to land
        feet[lead] = add(b.pelvis, [d * (0.14 + 0.12 * v), -0.30 + 0.06 * s]);
        feet[trail] = add(b.pelvis, [-d * (0.24 - 0.14 * v), -0.24 + 0.05 * s]);
    } else {
        feet[lead] = [d * 0.12, 0.0];
        feet[trail] = [-d * 0.08, 0.0];
    }
    legs(b, hips, feet, 0.6, [0.06, -0.005]);
    let sh = [
        add(b.chest, rot([-0.065, -0.02], sway)),
        add(b.chest, rot([0.065, -0.02], sway)),
    ];
    let hands = if arms_up {
        let lift = if flight { 1.0 } else { 0.75 };
        let mut h = [[0.0; 2]; 2];
        h[lead] = add(sh[lead], [d * 0.12, 0.19 * lift]);
        h[trail] = add(sh[trail], [-d * 0.07, 0.23 * lift]);
        h
    } else {
        [add(sh[0], [-0.03, -0.22]), add(sh[1], [0.03, -0.22])]
    };
    arms(b, sh, hands);
    tail(b, -d * (0.6 + 0.9 * (pi * v).sin()), 0.4);
}

fn shuffle(b: &mut Bones, u: f32, d: f32) {
    // on all fours the short arms can't reach the ground under a level back: the rump high, the chest low
    let pi = std::f32::consts::PI;
    let hop = (pi * u).sin();
    b.pelvis = [-d * 0.08, 0.30 + 0.02 * hop];
    b.chest = [d * 0.16, 0.17 + 0.01 * hop];
    b.head = [d * 0.26, 0.20];
    let hips = [add(b.pelvis, [-0.03, 0.0]), add(b.pelvis, [0.03, 0.0])];
    let fwd = 0.05 * (2.0 * pi * u).sin();
    legs(
        b,
        hips,
        [[-d * 0.10 + fwd, 0.0], [-d * 0.02 - fwd, 0.0]],
        0.2,
        [0.05, 0.0],
    );
    let sh = [add(b.chest, [-0.02, 0.0]), add(b.chest, [0.02, 0.0])];
    arms(b, sh, [[d * 0.20 - fwd, 0.0], [d * 0.24 + fwd, 0.0]]);
    tail(b, -d * 1.2, 0.0);
}

fn leap(b: &mut Bones, u: f32, d: f32, up: bool) {
    let pi = std::f32::consts::PI;
    let s = (pi * u).sin();
    // head first off the trunk, turning in the air to land feet first
    let tilt = d * (0.9 * s - if up { 0.35 * u * u } else { 0.0 });
    b.pelvis = [0.0, if up { 0.0 } else { STAND * u }];
    b.chest = add(b.pelvis, rot([0.0, 0.25], -tilt));
    b.head = add(b.pelvis, rot([0.0, 0.37], -tilt));
    let hips = [add(b.pelvis, [-0.04, 0.0]), add(b.pelvis, [0.04, 0.0])];
    let reach = if u < 0.5 { -1.0 } else { 1.0 };
    let f = rot([d * 0.10 * reach, -0.30], -tilt * 0.5);
    let feet = [
        add(b.pelvis, add(f, [-0.04, 0.02])),
        add(b.pelvis, add(f, [0.04, -0.01])),
    ];
    legs(b, hips, feet, 0.3, [0.05, -0.01]);
    let sh = [
        add(b.chest, rot([-0.06, -0.02], -tilt)),
        add(b.chest, rot([0.06, -0.02], -tilt)),
    ];
    let hand = rot([d * 0.10, 0.22], -tilt * 0.7);
    arms(
        b,
        sh,
        [
            add(sh[0], add(hand, [-0.03, 0.0])),
            add(sh[1], add(hand, [0.03, 0.0])),
        ],
    );
    tail(b, -d * (0.8 + 0.6 * s), 0.5);
}

/// Its shadow on the sand (not while it clings: the trunk takes it).
pub fn shadow(p: &mut Painter, v: &View, s: &Sifaka, b: &Bones) {
    if matches!(s.kind, Kind::Cling | Kind::Climb) {
        return;
    }
    let k = s.size;
    let at = |q: [f32; 2]| {
        v.shadow([
            s.pos[0] + q[0] * k,
            (s.pos[1] + q[1] * k).max(0.0),
            s.pos[2],
        ])
    };
    let r = 0.075 * k * v.scale(s.pos[2]);
    let col = [0.20, 0.11, 0.08, 0.62];
    let soft = r * 0.3 + v.k;
    let feet = [b.legs[0][2], b.legs[1][2]];
    p.line(at(b.pelvis), at(b.head), r, soft, col);
    for f in feet {
        p.line(at(b.pelvis), at(f), r * 0.45, soft, col);
    }
    for a in &b.arms {
        p.line(at(a[0]), at(a[2]), r * 0.3, soft, col);
    }
}

/// The animal itself.
pub fn body(p: &mut Painter, v: &View, s: &Sifaka, b: &Bones) {
    let k = s.size;
    let sc = v.scale(s.pos[2]) * k;
    let root = v.project(s.pos);
    let at = |q: [f32; 2]| [root[0] + q[0] * sc, root[1] - q[1] * sc];
    let soft = 0.7 * v.k;
    // fur: every edge a little soft
    let fur = soft + 0.008 * sc;
    // the tail, behind
    for w in b.tail.windows(2) {
        p.line(at(w[0]), at(w[1]), 0.026 * sc, soft + 0.01 * sc, CREAM);
    }
    // the hind legs: thick white thighs, brown-washed shins, black soles
    for leg in &b.legs {
        p.line(at(leg[0]), at(leg[1]), 0.052 * sc, fur, WHITE);
        p.line(at(leg[1]), at(leg[2]), 0.030 * sc, fur, CREAM);
        p.line(at(leg[2]), at(leg[3]), 0.018 * sc, soft, SOLE);
    }
    // the body: brown flanks, a white front
    // the body: pear-shaped, broad at the haunches, brown on the flanks, the front white
    p.disc(at(add(b.pelvis, [0.0, 0.03])), 0.098 * sc, fur, FLANK);
    p.line(at(b.pelvis), at(b.chest), 0.082 * sc, fur, FLANK);
    p.disc(at(add(b.pelvis, [0.0, 0.04])), 0.080 * sc, fur, WHITE);
    p.line(
        at(add(b.pelvis, [0.0, 0.03])),
        at(b.chest),
        0.064 * sc,
        fur + 0.01 * sc,
        WHITE,
    );
    // the shade side (the sun is on our left)
    p.line(
        at(add(b.pelvis, [0.05, 0.02])),
        at(add(b.chest, [0.05, 0.0])),
        0.03 * sc,
        0.03 * sc,
        SHADE_SIDE,
    );
    if s.baby {
        // the infant clinging at its mother's chest, its small face peeping out
        let c = add(b.chest, [0.0, -0.08]);
        p.disc(at(c), 0.045 * sc, soft, WHITE);
        p.disc(at(add(c, [0.0, -0.01])), 0.017 * sc, soft, FACE);
        p.disc(at(add(c, [0.0, 0.025])), 0.02 * sc, soft, CROWN);
    }
    // the arms, brown-washed, with dark hands
    for arm in &b.arms {
        p.line(at(arm[0]), at(arm[1]), 0.028 * sc, fur, ARM);
        p.line(at(arm[1]), at(arm[2]), 0.022 * sc, fur, ARM);
        let dir = [arm[2][0] - arm[1][0], arm[2][1] - arm[1][1]];
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-4);
        let tip = add(arm[2], [dir[0] / l * 0.022, dir[1] / l * 0.022]);
        p.line(at(arm[2]), at(tip), 0.009 * sc, soft, SOLE);
    }
    head(p, b, s, &at, sc, soft);
}

fn head<F: Fn([f32; 2]) -> [f32; 2]>(
    p: &mut Painter,
    b: &Bones,
    s: &Sifaka,
    at: &F,
    sc: f32,
    soft: f32,
) {
    let h = b.head;
    let turn = s.look * 0.018;
    let down = s.down * 0.012;
    p.disc(at(h), 0.064 * sc, soft + 0.01 * sc, WHITE);
    // the brown crown
    p.line(
        at(add(h, [turn * 0.4 - 0.022, 0.048])),
        at(add(h, [turn * 0.4 + 0.022, 0.048])),
        0.012 * sc,
        soft + 0.008 * sc,
        CROWN,
    );
    // the bare black face, its muzzle
    let f = add(h, [turn, -0.012 - down]);
    p.line(
        at(add(f, [0.0, 0.006])),
        at(add(f, [0.0, -0.024])),
        0.020 * sc,
        soft,
        FACE,
    );
    for e in [-1.0f32, 1.0] {
        let q = at(add(f, [e * 0.017, 0.010]));
        p.disc(q, 0.0075 * sc, soft, EYE);
        p.disc(q, 0.0035 * sc, soft, FACE);
    }
}
