//! A crane as the animator draws it, one drawing at a time: a handful of parts (a segment thickened to a
//! stroke, in metres about its feet, x forward, y up), laid in layers as a cel is inked: the far leg, the far
//! wing, the body with its neck and head, the near leg, the near wing. Each layer is inked and painted before
//! the next goes over it (`figure::lay`), so a wing in front of the body keeps its own line instead of
//! melting into it.
//!
//! The wing is built feather by feather, as an animator's model sheet has it: the arm's leading edge, the
//! secondaries hanging from it in a row (their rounded tips the trailing edge), and the primaries fanned
//! from the hand, the outer ones parted at the tips like fingers. The neck is one curve from the shoulders to
//! the head. The paint is what was on the back of the cel: greys for the body, darker for the flight
//! feathers, a red forehead (stencilled red on the print, the film being blind to red), a white cheek, black
//! bill and legs.

use crate::dawn::Flier;
use crate::roost::{Act, Crane};
use std::f32::consts::{PI, TAU};

pub const INK: [f32; 4] = [0.035, 0.03, 0.03, 1.0];
pub const GREY: [f32; 4] = [0.66, 0.66, 0.68, 1.0];
pub const PALE: [f32; 4] = [0.76, 0.76, 0.77, 1.0];
pub const QUILL: [f32; 4] = [0.5, 0.5, 0.52, 1.0];
pub const DARK: [f32; 4] = [0.34, 0.33, 0.34, 1.0];
pub const FAR_WING: [f32; 4] = [0.27, 0.26, 0.27, 1.0];
pub const BUSTLE: [f32; 4] = [0.5, 0.46, 0.43, 1.0];
pub const CHEEK: [f32; 4] = [0.95, 0.95, 0.94, 1.0];
/// Every crane's crown (both sexes have the red skin) is stencilled red on the print: painted on the cel in
/// the stencil's red, its blue telling the colourist how deep a red to lay (`camera.wgsl`): the roost's own
/// a deep red, a person's brighter, the reader's the brightest.
pub const CROWN: [f32; 4] = [1.0, 0.0, 0.26, 1.0];
pub const WHITE: [f32; 4] = [0.97, 0.97, 0.97, 1.0];
pub const STENCIL: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
pub const PEOPLE: [f32; 4] = [1.0, 0.0, 0.12, 1.0];

/// The layers of a figure, laid far to near.
pub const FAR_LEG: u8 = 0;
pub const FAR_WING_L: u8 = 1;
pub const BODY: u8 = 2;
pub const NEAR_LEG: u8 = 3;
pub const NEAR_WING: u8 = 4;
pub const LAYERS: u8 = 5;

/// One part of a figure, in metres about its feet (x forward, y up).
#[derive(Clone, Copy)]
pub struct Part {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub c: [f32; 4],
    /// inked round (false for the eye, the marks and the lines drawn over the paint)
    pub inked: bool,
    pub layer: u8,
    /// only drawn when the figure is big enough for it (a feather's line)
    pub fine: bool,
}

/// Parts are pushed into a layer.
pub struct Sheet<'a> {
    pub out: &'a mut Vec<Part>,
    pub layer: u8,
}

impl Sheet<'_> {
    fn part(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        self.out.push(Part {
            a,
            b,
            r,
            c,
            inked: true,
            layer: self.layer,
            fine: false,
        });
    }
    /// A mark painted without its own ink line (an eye, a cheek, a crown).
    fn mark(&mut self, a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) {
        self.out.push(Part {
            a,
            b,
            r,
            c,
            inked: false,
            layer: self.layer,
            fine: false,
        });
    }
    /// A line inked over the paint: a feather's edge, a fold.
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        self.out.push(Part {
            a,
            b,
            r,
            c: INK,
            inked: false,
            layer: self.layer,
            fine: true,
        });
    }
}

pub fn mix2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

pub fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn scale(a: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] * k, a[1] * k]
}

pub fn dir(a: f32, l: f32) -> [f32; 2] {
    [a.cos() * l, a.sin() * l]
}

/// A wing as it is drawn: from the shoulder, the arm at `arm` (radians from forward, up positive), the hand
/// bent on from the wrist by `bend`, `open` (0 half folded .. 1 spread), `fore` how much of its length
/// shows (1 broadside, less as it turns toward or away from the eye).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wing {
    pub arm: f32,
    pub bend: f32,
    pub open: f32,
    pub fore: f32,
}

/// How a crane holds itself, for one drawing.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// the head's centre and the neck's bend (a control point), standing
    pub head: [f32; 2],
    pub bend: [f32; 2],
    pub bill: f32,
    /// feet off the ground (m), the body's pitch (nose up positive), how far it sinks at the knees
    pub lift: f32,
    pub tilt: f32,
    pub sink: f32,
    pub wing: Option<Wing>,
    /// the near leg's foot off the ground (m) and how the legs hang in the air (0 standing .. 1 dangling)
    pub raise_foot: f32,
    pub dangle: f32,
    pub one_leg: bool,
}

pub const STAND: Pose = Pose {
    head: [0.25, 1.13],
    bend: [0.13, 0.98],
    bill: -0.22,
    lift: 0.0,
    tilt: 0.0,
    sink: 0.0,
    wing: None,
    raise_foot: 0.0,
    dangle: 0.0,
    one_leg: false,
};

pub(crate) fn wing_lerp(a: Wing, b: Wing, k: f32) -> Wing {
    Wing {
        arm: a.arm + (b.arm - a.arm) * k,
        bend: a.bend + (b.bend - a.bend) * k,
        open: a.open + (b.open - a.open) * k,
        fore: a.fore + (b.fore - a.fore) * k,
    }
}

/// The wing folded against the body: where a stroke starts and ends.
pub(crate) const FOLDED: Wing = Wing {
    arm: PI * 1.02,
    bend: 0.1,
    open: 0.0,
    fore: 0.55,
};
/// Up over the back at the top of a leap, the primaries fanned.
pub(crate) const RAISED: Wing = Wing {
    arm: PI * 0.56,
    bend: 0.5,
    open: 1.0,
    fore: 1.0,
};
/// Swept down and forward, the stroke that holds it in the air.
const DOWN: Wing = Wing {
    arm: PI * 1.42,
    bend: -0.25,
    open: 0.9,
    fore: 0.8,
};
/// Half open and drooped, in a bow.
const DROOP: Wing = Wing {
    arm: PI * 1.13,
    bend: -0.3,
    open: 0.45,
    fore: 0.85,
};

/// The leap's wingstroke at `u` (0..1 through the leap): out and up, held at the top, down, folded.
fn leap_wing(u: f32) -> Wing {
    if u < 0.32 {
        wing_lerp(FOLDED, RAISED, smooth(0.0, 0.32, u))
    } else if u < 0.55 {
        let mut w = RAISED;
        w.arm += 0.06 * ((u - 0.32) / 0.23 * PI).sin();
        w
    } else if u < 0.78 {
        wing_lerp(RAISED, DOWN, smooth(0.55, 0.78, u))
    } else {
        wing_lerp(DOWN, FOLDED, smooth(0.78, 1.0, u))
    }
}

pub fn pose(c: &Crane, t: f32) -> Pose {
    let u = c.u();
    let bob = ((t * 0.7 + (c.seed % 97) as f32 * 0.31).sin()) * 0.012;
    let breathe = ((t * 1.3 + (c.seed % 53) as f32).sin()) * 0.006;
    let mut p = STAND;
    p.head[1] += bob;
    p.sink = breathe;
    match c.act {
        Act::Stand if c.who == crate::roost::Who::Wild => rest(c, t, &mut p),
        Act::Stand => {}
        Act::Alert => {
            p.head = [0.17, 1.27];
            p.bend = [0.16, 1.05];
            p.bill = -0.05;
        }
        Act::Sleep => {
            p.head = [0.0, 0.88];
            p.bend = [0.16, 0.92];
            p.bill = -2.8;
            p.one_leg = true;
        }
        Act::Call => {
            // the unison call: head thrown back, bill to the sky, at once
            let env = smooth(0.0, 0.05, u) * (1.0 - smooth(0.85, 1.0, u));
            let shake = (c.at * TAU * 14.0).sin() * 0.008 * env;
            p.head = mix2(STAND.head, [0.08 + shake, 1.28], env);
            p.bend = mix2(STAND.bend, [0.2, 1.06], env);
            p.bill = STAND.bill + (1.4 - STAND.bill) * env;
            p.tilt = 0.08 * env;
            if !c.female {
                // the cock lifts his wings a little, drooped over the back
                p.wing = Some(wing_lerp(
                    FOLDED,
                    Wing {
                        arm: PI * 0.9,
                        bend: 0.0,
                        open: 0.3,
                        fore: 0.7,
                    },
                    env,
                ));
            }
        }
        Act::Bow => {
            let k = (PI * u).sin();
            let fast = smooth(0.0, 0.12, u) * (1.0 - smooth(0.7, 1.0, u));
            p.head = mix2(STAND.head, [0.5, 0.42], k);
            p.bend = mix2(STAND.bend, [0.42, 0.8], k);
            p.bill = STAND.bill + (-1.25 - STAND.bill) * k;
            p.tilt = -0.32 * k;
            p.sink = 0.06 * k;
            p.wing = Some(wing_lerp(FOLDED, DROOP, fast));
        }
        Act::Leap => {
            let k = (PI * u).sin();
            p.lift = 0.85 * smooth(0.12, 0.42, u) * (1.0 - smooth(0.6, 0.95, u));
            p.sink = 0.1 * (1.0 - smooth(0.0, 0.12, u)) * (1.0 - smooth(0.9, 1.0, u)) * k.max(0.3);
            p.wing = Some(leap_wing(u));
            p.tilt = 0.22 * k;
            p.dangle = smooth(0.15, 0.4, u) * (1.0 - smooth(0.7, 0.95, u));
            p.head = mix2(STAND.head, [0.3, 1.26], k);
            p.bend = mix2(STAND.bend, [0.24, 1.0], k);
            p.bill = STAND.bill + (0.15 - STAND.bill) * k;
        }
        Act::Toss => {
            let reach = smooth(0.0, 0.42, u) * (1.0 - smooth(0.45, 0.6, u));
            let fling = smooth(0.48, 0.62, u) * (1.0 - smooth(0.8, 1.0, u));
            p.head = mix2(mix2(STAND.head, [0.46, 0.14], reach), [0.2, 1.3], fling);
            p.bend = mix2(mix2(STAND.bend, [0.42, 0.62], reach), [0.24, 1.06], fling);
            p.bill = STAND.bill + (-1.4 - STAND.bill) * reach + (1.2 - STAND.bill) * fling;
            p.tilt = -0.25 * reach + 0.12 * fling;
            p.sink = 0.05 * reach;
            if fling > 0.05 {
                p.wing = Some(wing_lerp(FOLDED, DROOP, fling));
            }
        }
        Act::Preen => {
            // the bill run down the feathers of the back, nibbling
            let env = smooth(0.0, 0.15, u) * (1.0 - smooth(0.85, 1.0, u));
            let nib = (c.at * TAU * 3.0).sin() * 0.02 * env;
            p.head = mix2(STAND.head, [-0.06 + nib, 0.86 + nib * 0.5], env);
            p.bend = mix2(STAND.bend, [0.26, 1.02], env);
            p.bill = STAND.bill + (-2.5 - STAND.bill) * env;
        }
        Act::Shift => {
            // weight from one foot to the other, the near foot lifted and set down again
            let k = (PI * u).sin();
            p.raise_foot = 0.12 * k;
            p.tilt = 0.05 * (TAU * u).sin();
            p.head[0] += 0.03 * k;
        }
    }
    p
}

/// The ways a crane of the roost's own stands between its calls (head, neck's bend, bill), each a while.
const RESTS: [([f32; 2], [f32; 2], f32); 5] = [
    (STAND.head, STAND.bend, STAND.bill),
    // head down, the bill in the water
    ([0.44, 0.3], [0.4, 0.74], -1.3),
    // the neck drawn in, resting
    ([0.13, 0.97], [0.15, 0.9], -0.12),
    // the bill laid back in the feathers of the back, dozing on its feet
    ([0.02, 0.9], [0.17, 0.93], -2.75),
    // tall, looking round
    ([0.18, 1.26], [0.16, 1.05], -0.06),
];

/// Which rest a crane keeps in the `n`th stretch of its night (one in three the plain stand).
fn rest_of(seed: u32, n: i64) -> usize {
    let mut x = (seed as u64) ^ (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    match x % 12 {
        0..=3 => 0,
        4..=5 => 1,
        6..=7 => 2,
        8..=9 => 3,
        _ => 4,
    }
}

/// A crane of the roost's own standing: not stamped from one drawing, each keeps a way of standing for a
/// stretch of seconds of its own and moves into the next over most of a second.
fn rest(c: &Crane, t: f32, p: &mut Pose) {
    let span = 7.0 + (c.seed % 5) as f32;
    let at = t / span + (c.seed % 1000) as f32 / 1000.0;
    let n = at.floor();
    let k = smooth(0.0, 0.9 / span, at - n);
    let a = RESTS[rest_of(c.seed, n as i64 - 1)];
    let b = RESTS[rest_of(c.seed, n as i64)];
    let bob = p.head[1] - STAND.head[1];
    p.head = mix2(a.0, b.0, k);
    p.head[1] += bob;
    p.bend = mix2(a.1, b.1, k);
    p.bill = a.2 + (b.2 - a.2) * k;
    let down = |r: ([f32; 2], [f32; 2], f32)| if r.2 < -1.0 && r.2 > -2.0 { 1.0 } else { 0.0 };
    p.tilt = -0.22 * (down(a) + (down(b) - down(a)) * k);
}

/// A point on the neck's curve (a quadratic from the shoulders to the head).
fn neck_at(a: [f32; 2], b: [f32; 2], c: [f32; 2], t: f32) -> [f32; 2] {
    let m = 1.0 - t;
    [
        m * m * a[0] + 2.0 * m * t * b[0] + t * t * c[0],
        m * m * a[1] + 2.0 * m * t * b[1] + t * t * c[1],
    ]
}

/// A crane on its feet (or just off them, leaping), as parts in layers. `crown` is the forehead's paint.
pub fn standing(p: &Pose, crown: [f32; 4], out: &mut Vec<Part>) {
    let l = p.lift;
    let (ct, st) = (p.tilt.cos(), p.tilt.sin());
    let hip = [0.0, 0.62 + l - p.sink];
    let body = |q: [f32; 2]| -> [f32; 2] {
        let d = [q[0], q[1] - 0.64];
        [
            hip[0] + d[0] * ct - d[1] * st,
            hip[1] + d[0] * st + d[1] * ct,
        ]
    };
    legs(p, hip, out);
    let shoulder = body([0.06, 0.76]);
    if let Some(w) = p.wing {
        let mut s = Sheet {
            out,
            layer: FAR_WING_L,
        };
        let far = Wing {
            arm: w.arm + 0.16,
            open: w.open * 0.95,
            fore: w.fore * 0.92,
            ..w
        };
        wing(
            &mut s,
            add(shoulder, [-0.04, 0.03]),
            far,
            FAR_WING,
            FAR_WING,
        );
    }
    let mut s = Sheet {
        out: &mut *out,
        layer: BODY,
    };
    // the body: an egg, deepest at the breast; the tail, and the bustle drooping over it
    s.part(body([-0.2, 0.67]), body([0.06, 0.71]), 0.1, GREY);
    s.part(body([0.08, 0.72]), body([0.12, 0.73]), 0.098, GREY);
    s.part(body([-0.2, 0.67]), body([-0.33, 0.65]), 0.05, GREY);
    let folded = p.wing.is_none_or(|w| w.open < 0.15);
    for (a, b, r) in [
        ([-0.08, 0.74], [-0.31, 0.6], 0.042f32),
        ([-0.04, 0.72], [-0.27, 0.55], 0.036),
        ([-0.14, 0.73], [-0.36, 0.64], 0.03),
    ] {
        s.part(body(a), body(b), r, BUSTLE);
    }
    // the neck in one curve, the head on it
    let base = body([0.15, 0.8]);
    let head = add(p.head, [0.0, l - p.sink]);
    let bend = add(p.bend, [0.0, l - p.sink]);
    let mut last = base;
    for i in 1..=6 {
        let t = i as f32 / 6.0;
        let q = neck_at(base, bend, head, t);
        let r = 0.042 + (0.024 - 0.042) * t;
        s.part(last, q, r, if t > 0.7 { PALE } else { GREY });
        last = q;
    }
    face(&mut s, head, p.bill, crown);
    // the lines over the paint: the folded wing's edge, the bustle's feathers
    if folded {
        let mut q = body([0.12, 0.76]);
        for (x, y) in [(0.0, 0.72), (-0.14, 0.69), (-0.26, 0.64)] {
            let n = body([x, y]);
            s.line(q, n, 0.0045);
            q = n;
        }
    }
    s.line(body([-0.1, 0.7]), body([-0.28, 0.58]), 0.004);
    s.line(body([-0.15, 0.7]), body([-0.33, 0.63]), 0.004);
    if let Some(w) = p.wing {
        let mut s = Sheet {
            out,
            layer: NEAR_WING,
        };
        wing(&mut s, shoulder, w, GREY, DARK);
    }
}

/// The legs: the far one behind the body, the near one in front of it; dangling in a leap, the joints swing
/// forward and the feet hang.
fn legs(p: &Pose, hip: [f32; 2], out: &mut Vec<Part>) {
    let l = p.lift;
    let d = p.dangle;
    let knee = [0.03 + 0.14 * d, 0.33 + l + 0.12 * d - p.sink * 0.6];
    let foot = [0.02 - 0.12 * d, l + 0.04 * d];
    let toes = |s: &mut Sheet, f: [f32; 2], r: f32| {
        if d > 0.2 || f[1] > 0.04 {
            s.part(f, add(f, dir(-0.35 - 0.6 * d, 0.08)), r * 0.8, INK);
            s.part(f, add(f, [-0.04, 0.01]), r * 0.7, INK);
        }
    };
    if !p.one_leg {
        let mut s = Sheet {
            out: &mut *out,
            layer: FAR_LEG,
        };
        let o = [0.06, 0.005];
        let k2 = add(knee, [0.05 - 0.07 * d, -0.03 * d]);
        let f2 = add(foot, [0.06 + 0.04 * d, 0.04 * d]);
        s.part(add(hip, o), k2, 0.0095, INK);
        s.part(k2, f2, 0.0095, INK);
        toes(&mut s, f2, 0.0095);
    }
    let mut s = Sheet {
        out,
        layer: NEAR_LEG,
    };
    let foot = add(foot, [0.04 * p.raise_foot, p.raise_foot]);
    let knee = add(knee, [0.06 * p.raise_foot, 0.5 * p.raise_foot]);
    let knee = if p.one_leg {
        [knee[0] - 0.04, knee[1]]
    } else {
        knee
    };
    s.part(hip, knee, 0.011, INK);
    s.part(knee, foot, 0.011, INK);
    toes(&mut s, foot, 0.011);
}

/// The head: crown, cheek, eye and bill, at `head`, the bill at `bill`.
fn face(s: &mut Sheet, head: [f32; 2], bill: f32, crown: [f32; 4]) {
    let up = bill + PI / 2.0;
    let fwd = |k: f32| dir(bill, k);
    s.part(add(head, fwd(-0.025)), add(head, fwd(0.03)), 0.04, PALE);
    // the bill, thick at the base, to a point
    let b0 = add(head, fwd(0.05));
    let b1 = add(b0, fwd(0.07));
    s.part(b0, b1, 0.012, INK);
    s.part(b1, add(b1, fwd(0.055)), 0.0075, INK);
    // the bare red skin of the forehead and crown, from the bill to behind the eye
    let c0 = add(head, add(fwd(0.04), dir(up, 0.012)));
    let c1 = add(head, add(fwd(-0.006), dir(up, 0.022)));
    s.mark(c0, c1, 0.024, crown);
    // the white cheek below and behind the eye
    let w0 = add(head, add(fwd(0.01), dir(up, -0.02)));
    let w1 = add(head, add(fwd(-0.03), dir(up, -0.012)));
    s.mark(w0, w1, 0.018, CHEEK);
    let eye = add(head, add(fwd(0.02), dir(up, 0.0)));
    s.mark(eye, eye, 0.0085, CHEEK);
    s.mark(eye, eye, 0.0045, INK);
}

/// A wing drawn feather by feather from the shoulder: `c` the coverts' paint, `q` the flight feathers'.
pub fn wing(s: &mut Sheet, shoulder: [f32; 2], w: Wing, c: [f32; 4], q: [f32; 4]) {
    let open = w.open.clamp(0.0, 1.0);
    let k = (0.55 + 0.45 * open) * w.fore.clamp(0.2, 1.2);
    let arm = dir(w.arm, 1.0);
    let wrist = add(shoulder, scale(arm, 0.38 * k));
    let hand_a = w.arm + w.bend;
    let tip = add(wrist, dir(hand_a, 0.2 * k));
    // the trailing side: toward the tail (or down, for a wing laid back along the body)
    let mut n = [-arm[1], arm[0]];
    if n[0] > 0.5 {
        n = [-n[0], -n[1]];
    }
    let chord = (0.14 + 0.15 * open) * k.max(0.6);
    let rf = 0.028 * k.max(0.7);
    // the secondaries, hanging in a row from the arm. Spread, they are a little longer toward the body; half
    // open and drooped (a bow, a call), they fan from the arm, short at the body and longest at the wrist, so
    // the trailing edge sweeps down into the primaries in a curve and not a straight edge under a block
    let rows = 9;
    let droop = smooth(0.85, 0.3, open);
    let feather = |i: usize| {
        let f = (i as f32 + 0.3) / rows as f32;
        let root = mix2(shoulder, wrist, f);
        let spread = 1.08 - 0.25 * f;
        let fanned = 0.5 + 0.62 * f.powf(0.8) + 0.06 * (f * 7.0).sin();
        let len = chord * (spread + (fanned - spread) * droop);
        let along = -0.25 + 0.2 * f + droop * (-0.45 + 0.85 * f);
        let lean = add(n, scale(arm, along));
        let ll = (lean[0] * lean[0] + lean[1] * lean[1]).sqrt().max(1e-3);
        (root, scale(lean, 1.0 / ll), len)
    };
    for i in 0..rows {
        let (root, u, len) = feather(i);
        s.part(root, add(root, scale(u, len)), rf, q);
    }
    // the primaries fanned from the hand, the outer ones longest, parted at the tips
    let fan = 0.1 + 0.16 * open + 0.1 * droop;
    let side = if n[0] * (-arm[1]) + n[1] * arm[0] > 0.0 {
        1.0
    } else {
        -1.0
    };
    for i in 0..7 {
        let f = i as f32 / 6.0;
        let root = mix2(tip, wrist, 0.15 + 0.75 * f);
        let a = hand_a + side * (0.05 + fan * i as f32 * 0.55);
        let len = (0.33 - 0.07 * f) * k;
        let r = (0.021 - 0.004 * f) * k.max(0.7);
        s.part(root, add(root, dir(a, len)), r, q);
    }
    // the coverts over the bones: the leading edge, thick at the shoulder and fining to the wrist and hand
    let r0 = 0.05 * k.max(0.7);
    for i in 0..4 {
        let (f0, f1) = (i as f32 / 4.0, (i + 1) as f32 / 4.0);
        let r = r0 * (1.0 - 0.45 * f0);
        s.part(mix2(shoulder, wrist, f0), mix2(shoulder, wrist, f1), r, c);
    }
    s.part(wrist, tip, r0 * 0.5, c);
    // and the coverts in a scalloped row over the flight feathers
    for i in 0..6 {
        let f = (i as f32 + 0.5) / 6.0;
        let root = mix2(shoulder, wrist, f * 0.95);
        let len = chord * (0.46 - 0.12 * f);
        let end = add(root, scale(add(n, scale(arm, -0.15)), len));
        s.part(root, end, 0.026 * k.max(0.7), c);
    }
    // the lines over it: each flight feather's shaft, and the hand's covert edge
    for i in 0..rows {
        if i % 2 == 1 {
            continue;
        }
        let (root, u, len) = feather(i);
        s.line(
            add(root, scale(u, len * 0.5)),
            add(root, scale(u, len * 0.92)),
            0.0035,
        );
    }
    for i in 0..7 {
        let f = i as f32 / 6.0;
        let root = mix2(tip, wrist, 0.15 + 0.75 * f);
        let a = hand_a + side * (0.05 + fan * i as f32 * 0.55);
        let len = (0.33 - 0.07 * f) * k;
        s.line(
            add(root, dir(a, len * 0.35)),
            add(root, dir(a, len * 0.9)),
            0.0035,
        );
    }
}

/// A crane in the air, as parts about its middle: neck out, legs trailing, the wings beating (or set, gliding
/// in to land, legs down).
pub fn flying(f: &Flier, crown: [f32; 4], out: &mut Vec<Part>) {
    let ph = TAU * f.beat;
    let (arm, fore) = if f.landing {
        (PI * 0.62 + 0.06 * (f.age * 3.0).sin(), 1.0)
    } else {
        // up over the back, then down past the body, turned toward the eye between
        let a = PI * 0.5 - 1.0 * PI * (0.5 - 0.5 * ph.cos());
        (a, 0.45 + 0.55 * a.sin().abs())
    };
    let neck_up = if f.landing { 0.3 } else { 0.05 };
    // legs down and forward coming in; going, hanging at first (as it left the water) and drawn up behind
    let legs = if f.landing {
        1.25
    } else {
        -0.03 + 1.43 * (1.0 - smooth(0.0, 0.9, f.age))
    };
    let w = Wing {
        arm,
        bend: if f.landing { 0.4 } else { 0.2 },
        open: 1.0,
        fore,
    };
    {
        let mut s = Sheet {
            out: &mut *out,
            layer: FAR_LEG,
        };
        for dy in [0.0, -0.025] {
            let hip = [-0.22, dy];
            let foot = add(hip, dir(PI + legs, 0.6));
            s.part(hip, foot, 0.0095, INK);
        }
    }
    {
        let mut s = Sheet {
            out: &mut *out,
            layer: FAR_WING_L,
        };
        let far = Wing {
            arm: arm + 0.18,
            fore: fore * 0.9,
            ..w
        };
        wing(&mut s, [0.0, 0.04], far, FAR_WING, FAR_WING);
    }
    let mut s = Sheet {
        out: &mut *out,
        layer: BODY,
    };
    s.part([-0.28, 0.0], [0.12, 0.015], 0.085, GREY);
    s.part([-0.22, 0.01], [-0.36, -0.02], 0.045, BUSTLE);
    let head = add([0.12, 0.02], dir(neck_up, 0.5));
    s.part([0.12, 0.02], head, 0.026, GREY);
    face(&mut s, head, neck_up - 0.08, crown);
    let mut s = Sheet {
        out,
        layer: NEAR_WING,
    };
    wing(&mut s, [0.02, 0.03], w, GREY, DARK);
}
