//! A penguin laid out in stones, as Švankmajer laid figures and faces out of pebbles: dark basalt for the
//! back, the head and the flipper, white quartz for the belly, a ring of white round the eye as an Adélie
//! has, two small stones for the bill and pale ones for the feet. The figure lies flat on the ground in
//! profile, head away from its player, and every drawing its stones are moved to the next pose: a stone
//! belongs to a part (body, head, flipper, foot) and keeps its place in it, so the figure walks, sits,
//! turns its head away to doze and rises to strike as the parts move, the stones travelling with them.
//!
//! Figure units are stones' sizes (`u`): x forward (the way it faces), y up (its head), from its feet.

use crate::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Body,
    Head,
    Eye,
    Pupil,
    Bill,
    Flipper,
    Foot(u8),
    Tail,
    /// the seat's mark, laid in small dark pebbles on the white belly
    Mark,
}

/// One stone of the figure: its part, where it sits in the part (the part's own frame), its size and grey.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub part: Part,
    pub at: [f64; 2],
    pub r: f64,
    pub grey: f32,
    pub seed: f32,
    pub long: f64,
}

/// A pose: how the parts sit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// the body's tilt forward (rad) and how low it lies (0 standing, 1 lying on the nest)
    pub lean: f64,
    pub low: f64,
    /// the head turned back over the shoulder (0 forward, 1 back: dozing, looking away)
    pub turn: f64,
    /// the head raised (rad, + up) and the bill open (rad)
    pub raise: f64,
    pub gape: f64,
    /// the flipper out from the body (rad), and the stride (cycles)
    pub flipper: f64,
    pub stride: f64,
    pub walking: f64,
}

/// The standing figure: the body an ellipse about the hip, the head a round on the neck.
const HIP: [f64; 2] = [0.0, 2.6];
const BODY: [f64; 2] = [1.45, 2.6];
const NECK: [f64; 2] = [0.15, 2.05];
const HEAD: [f64; 2] = [0.2, 0.85];
const HEAD_R: f64 = 1.02;

/// Hexagonal places inside an outline, `step` apart.
fn pack(step: f64, lo: [f64; 2], hi: [f64; 2], inside: impl Fn([f64; 2]) -> bool) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    let mut y = lo[1];
    let mut row = 0;
    while y <= hi[1] {
        let mut x = lo[0] + if row % 2 == 1 { step * 0.5 } else { 0.0 };
        while x <= hi[0] {
            if inside([x, y]) {
                out.push([x, y]);
            }
            x += step;
        }
        y += step * 0.866;
        row += 1;
    }
    out
}

/// The figure's stones: the same for a bird all its life (its seed), its seat's mark on its belly.
pub fn bits(seed: u64, mark: crate::game::Mark) -> Vec<Bit> {
    let mut r = Rng::new(seed);
    let mut out = Vec::new();
    let mut put = |part: Part, at: [f64; 2], rad: f64, grey: f64, r: &mut Rng| {
        let j = 0.06;
        out.push(Bit {
            part,
            at: [at[0] + j * r.signed(), at[1] + j * r.signed()],
            r: rad * (0.86 + 0.26 * r.unit()),
            grey: (grey + 0.05 * r.signed()) as f32,
            seed: (r.unit() * 1000.0) as f32,
            long: 1.0 + 0.4 * r.unit(),
        });
    };
    // the body round the hip: white quartz down the front from the throat, basalt down the back
    let body = pack(0.76, [-1.4, -2.5], [1.4, 2.4], |q| {
        (q[0] / BODY[0]).powi(2) + (q[1] / BODY[1]).powi(2) < 0.9
    });
    for q in body {
        let edge = -0.15 + 0.75 * ((q[1] - 0.2) / BODY[1]).powi(2);
        let white = q[0] > edge && q[1] < 1.9;
        put(Part::Body, q, 0.47, if white { 0.92 } else { 0.1 }, &mut r);
    }
    // the head, all dark, round on the neck
    for q in pack(0.62, [-0.9, -0.9], [0.9, 0.9], |q| {
        q[0] * q[0] + q[1] * q[1] < 0.95
    }) {
        put(
            Part::Head,
            [HEAD[0] + q[0] * HEAD_R, HEAD[1] + q[1] * HEAD_R],
            0.4,
            0.08,
            &mut r,
        );
    }
    put(
        Part::Eye,
        [HEAD[0] + 0.42, HEAD[1] + 0.18],
        0.36,
        0.97,
        &mut r,
    );
    put(
        Part::Pupil,
        [HEAD[0] + 0.42, HEAD[1] + 0.18],
        0.13,
        0.04,
        &mut r,
    );
    put(Part::Bill, [0.0, 0.0], 0.26, 0.36, &mut r);
    put(Part::Bill, [0.45, 0.0], 0.2, 0.36, &mut r);
    for k in 0..5 {
        put(
            Part::Flipper,
            [0.04 * k as f64, -0.42 * k as f64],
            0.34 - 0.03 * k as f64,
            0.06,
            &mut r,
        );
    }
    for f in 0..2u8 {
        put(Part::Foot(f), [0.0, 0.0], 0.27, 0.7, &mut r);
        put(Part::Foot(f), [0.42, 0.02], 0.22, 0.7, &mut r);
    }
    put(Part::Tail, [0.0, 0.0], 0.3, 0.1, &mut r);
    let mut places = Vec::new();
    crate::game::pebbles(mark, 0.62, 0.3, &mut places);
    for q in places {
        // in the figure's frame the mark's "away" is the bird's head
        out.push(Bit {
            part: Part::Mark,
            at: [BELLY[0] + q[0], BELLY[1] + q[1]],
            r: 0.17,
            grey: 0.05,
            seed: (r.unit() * 1000.0) as f32,
            long: 1.0,
        });
    }
    out
}

/// The belly's middle, from the hip.
const BELLY: [f64; 2] = [0.66, 0.15];

fn rot(p: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// Where the parts' frames are for a pose: (origin, turn) of the body, head and flipper, the feet and the
/// tail, and the bill's tip, in figure units from the feet.
pub struct Frames {
    pub body: ([f64; 2], f64),
    pub head: ([f64; 2], f64),
    pub flipper: ([f64; 2], f64),
    pub feet: [[f64; 2]; 2],
    pub tail: [f64; 2],
    pub tip: [f64; 2],
}

pub fn frames(p: &Pose) -> Frames {
    // lying on the nest the body tips forward toward level
    let tilt = -(p.lean + p.low * 1.3);
    let hip = [0.0, HIP[1] * (1.0 - 0.5 * p.low)];
    let neck = add(hip, rot(NECK, tilt));
    // the head turns on the neck: up when the body lies, back over the shoulder when dozing
    let head_turn = tilt * 0.3 + p.raise - p.turn * 2.75;
    let shoulder = add(hip, rot([-0.15, 1.45], tilt));
    let sw = (p.stride * std::f64::consts::TAU).sin() * p.walking;
    let foot = |k: f64| {
        let lift = 0.25 * (k * sw).max(0.0);
        add(
            hip,
            rot(
                [0.25 + 0.5 * k * sw, -HIP[1] + 0.05 + lift + 0.9 * p.low],
                tilt * 0.5,
            ),
        )
    };
    let tail = add(hip, rot([-1.35, -2.05], tilt));
    let tip = add(neck, rot([HEAD[0] + 1.75, HEAD[1] - 0.1], head_turn));
    Frames {
        body: (hip, tilt),
        head: (neck, head_turn),
        flipper: (shoulder, tilt - p.flipper),
        feet: [foot(1.0), foot(-1.0)],
        tail,
        tip,
    }
}

/// Where a stone of the figure lies in a pose (figure units).
pub fn place(b: &Bit, f: &Frames, p: &Pose) -> [f64; 2] {
    match b.part {
        Part::Body | Part::Mark => add(f.body.0, rot(b.at, f.body.1)),
        Part::Head | Part::Eye | Part::Pupil => add(f.head.0, rot(b.at, f.head.1)),
        Part::Bill => {
            // the lower stone drops as the bill opens
            let a = f.head.1 - if b.at[0] > 0.1 { p.gape } else { 0.0 };
            let root = add(f.head.0, rot([HEAD[0] + 0.95, HEAD[1] - 0.12], f.head.1));
            add(root, rot([0.25 + b.at[0], 0.0], a))
        }
        Part::Flipper => add(f.flipper.0, rot(b.at, f.flipper.1)),
        Part::Foot(k) => add(f.feet[k as usize], b.at),
        Part::Tail => f.tail,
    }
}

/// How high above its ground a stone of the figure lies: parts laid over parts.
pub fn layer(b: &Bit) -> f64 {
    match b.part {
        Part::Body | Part::Tail | Part::Foot(_) => 0.0,
        Part::Head | Part::Bill => 0.12,
        Part::Flipper => 0.45,
        Part::Eye => 0.35,
        Part::Mark => 0.22,
        Part::Pupil => 0.55,
    }
}
