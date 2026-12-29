//! The animals in paint: a wildebeest or a zebra built of a dozen strokes on its own skeleton (metres, in its
//! own frame), turned to face where it goes, tipped down a slide or a leap, sunk to its back in the river, and
//! seen through the camera; the crocodiles low in the water; the splashes, wakes and swirls.

use crate::herd::{Beast, Croc, Kind, State, Who, H_FAR};
use crate::scene::{Pen, View};
use std::f64::consts::TAU;

/// The animal's colours: white-bearded wildebeest (slate, with darker brindled forequarters and a pale beard),
/// a plains zebra's white and black.
const GNU: [f32; 3] = [0.40, 0.40, 0.43];
const GNU_DARK: [f32; 3] = [0.17, 0.16, 0.17];
const GNU_LIGHT: [f32; 3] = [0.62, 0.60, 0.58];
const BEARD: [f32; 3] = [0.90, 0.87, 0.78];
const ZEBRA: [f32; 3] = [0.93, 0.91, 0.86];
const STRIPE: [f32; 3] = [0.10, 0.09, 0.09];
/// A person's animal: the sun caught on its back, warm.
const MARK: [f32; 3] = [1.0, 0.90, 0.62];
const CROC: [f32; 3] = [0.22, 0.22, 0.16];
const FOAM: [f32; 3] = [0.95, 0.93, 0.86];

/// An animal's pose in the world, from which its skeleton's points are placed.
struct Pose {
    p: [f64; 3],
    /// forward and to its left in the ground's plane
    fwd: [f64; 2],
    /// how far its nose tips down (radians)
    pitch: f64,
    /// how deep it sits in the water (m)
    sunk: f64,
}

impl Pose {
    fn of(a: &Beast) -> Pose {
        let u = (a.t / a.dur.max(0.1)).min(1.0);
        let pitch = match a.state {
            State::Down if a.leap => 0.35 + 0.75 * u,
            State::Down => 0.75,
            State::Climb => -0.25,
            _ => 0.0,
        };
        let sunk = match a.state {
            State::Swim => 1.0,
            State::Under => 1.0 + (a.t * 0.8).min(1.5),
            _ => 0.0,
        };
        Pose {
            p: [a.x, a.y, a.z],
            fwd: [a.face.cos(), a.face.sin()],
            pitch,
            sunk,
        }
    }

    /// A point of the skeleton: `f` forward, `u` up, `s` to its side (m).
    fn at(&self, f: f64, u: f64, s: f64) -> [f64; 3] {
        let (c, sn) = (self.pitch.cos(), self.pitch.sin());
        let (f2, u2) = (f * c, u - f * sn);
        let side = [-self.fwd[1], self.fwd[0]];
        [
            self.p[0] + self.fwd[0] * f2 + side[0] * s,
            self.p[1] + u2 - self.sunk,
            self.p[2] + self.fwd[1] * f2 + side[1] * s,
        ]
    }
}

/// One limb or mass: from, through, to (skeleton points), its half width (m) and colour.
type Bone = ([f64; 3], [f64; 3], [f64; 3], f64, [f32; 3]);

/// A beast's four legs, far side first, in step with its gait (reaching for the water as it goes down).
fn legs(a: &Beast, body: [f32; 3], dark: [f32; 3], v: &mut Vec<Bone>) {
    let zebra = a.kind == Kind::Zebra;
    let sp = a.speed().min(4.0);
    let stride = (0.1 + 0.12 * sp).min(0.42);
    let ph = a.gait * TAU;
    let leaping = a.state == State::Down;
    for (k, (f, s)) in [(0.38, 0.13), (-0.45, 0.13), (0.38, -0.13), (-0.45, -0.13)]
        .iter()
        .enumerate()
    {
        let lag = [0.0, 0.5, 0.5, 0.0][k] * TAU;
        let swing = stride * (ph + lag).sin();
        let lift = (0.08 * (ph + lag).cos()).max(0.0) * (sp > 0.3) as u8 as f64;
        let col = if zebra { body } else { dark };
        let front = *f > 0.0;
        let (knee, foot) = match (leaping, front) {
            // going down: the forelegs reach out for the water, the hind legs push off behind
            (true, true) => ([f + 0.3, 0.45, *s], [f + 0.75, 0.15, *s]),
            (true, false) => ([f - 0.2, 0.5, *s], [f - 0.6, 0.35, *s]),
            _ => ([f + swing * 0.4, 0.42, *s], [f + swing, lift, *s]),
        };
        v.push(([*f, 0.86, *s], knee, foot, 0.055, col));
    }
}

/// A wildebeest's or zebra's bones in their own frame, in the order they are painted.
fn bones(a: &Beast) -> Vec<Bone> {
    let zebra = a.kind == Kind::Zebra;
    let (body, dark) = if zebra {
        (ZEBRA, STRIPE)
    } else {
        (GNU, GNU_DARK)
    };
    let mut v: Vec<Bone> = Vec::with_capacity(20);
    legs(a, body, dark, &mut v);
    // the body: belly and back, the hump of the shoulders
    let hump = if zebra { 1.22 } else { 1.36 };
    v.push((
        [-0.58, 0.9, 0.0],
        [0.0, 0.78, 0.0],
        [0.48, 0.86, 0.0],
        0.3,
        body,
    ));
    v.push((
        [-0.6, 1.1, 0.0],
        [-0.1, 1.18, 0.0],
        [0.32, hump, 0.0],
        0.2,
        body,
    ));
    if !zebra {
        // the darker forequarters
        v.push((
            [0.18, 1.2, 0.0],
            [0.3, 1.0, 0.0],
            [0.42, 0.8, 0.0],
            0.24,
            dark,
        ));
    }
    let down = a.head;
    let poll = [0.82, 1.12 - 0.75 * down, 0.0];
    let nose = [1.02, 0.62 - 0.55 * down, 0.0];
    v.push((
        [0.3, 1.2, 0.0],
        [0.55, 1.18 - 0.4 * down, 0.0],
        poll,
        0.15,
        body,
    ));
    // the mane along the neck
    v.push((
        [0.2, hump + 0.04, 0.0],
        [0.5, 1.3 - 0.4 * down, 0.0],
        [0.8, 1.2 - 0.75 * down, 0.0],
        0.05,
        dark,
    ));
    v.push((
        poll,
        [0.95, 0.9 - 0.65 * down, 0.0],
        nose,
        0.1,
        if zebra { body } else { dark },
    ));
    if zebra {
        v.push(([0.96, 0.75 - 0.6 * down, 0.0], nose, nose, 0.07, STRIPE));
    } else {
        // the white beard, and the horns curving out and up
        v.push((
            [0.72, 0.92 - 0.6 * down, 0.0],
            [0.74, 0.78 - 0.6 * down, 0.0],
            [0.7, 0.62 - 0.55 * down, 0.0],
            0.06,
            BEARD,
        ));
        for s in [-1.0, 1.0] {
            v.push((
                [0.8, 1.16 - 0.75 * down, 0.05 * s],
                [0.74, 1.24 - 0.75 * down, 0.3 * s],
                [0.86, 1.38 - 0.75 * down, 0.2 * s],
                0.035,
                GNU_DARK,
            ));
        }
    }
    v.push((
        [-0.6, 1.08, 0.0],
        [-0.7, 0.85, 0.0],
        [-0.7, 0.55, 0.0],
        0.035,
        dark,
    ));
    v
}

/// Paints one animal; returns the rectangle it covers on the canvas, to paint out when it moves.
pub fn beast(pen: &mut Pen, v: &View, a: &Beast) -> Option<[f32; 4]> {
    if matches!(a.state, State::Gone) {
        return None;
    }
    let pose = Pose::of(a);
    let s = v.scale(a.z) as f32;
    let mut rect = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let far = s < 18.0;
    for (i, (p, q, r, w, col)) in bones(a).into_iter().enumerate() {
        if far && i < 4 && i % 2 == 1 {
            // far off, two legs say four
            continue;
        }
        let pts = [
            pose.at(p[0], p[1], p[2]),
            pose.at(q[0], q[1], q[2]),
            pose.at(r[0], r[1], r[2]),
        ];
        if pts.iter().all(|p| p[1] < -0.02) {
            continue;
        }
        // in the river only what's above the water shows
        let pts = pts.map(|p| if p[1] < 0.0 { [p[0], 0.0, p[2]] } else { p });
        let px = pts.map(|p| v.px(p[0], p[2], p[1]));
        let shade = warm(shade(col, a.seed, i), a);
        pen.curve(
            [px[0], px[1], px[2]],
            (w as f32 * s).max(0.7),
            shade,
            1.0,
            0.1,
        );
        for q in px {
            rect = [
                rect[0].min(q[0]),
                rect[1].min(q[1]),
                rect[2].max(q[0]),
                rect[3].max(q[1]),
            ];
        }
    }
    if a.kind == Kind::Zebra && !far {
        stripes(pen, v, &pose, s);
    } else if !far {
        brindle(pen, v, &pose, s, a.seed);
    }
    light(pen, v, a, &pose, s);
    let pad = 0.4 * s;
    (rect[0] < rect[2]).then_some([rect[0] - pad, rect[1] - pad, rect[2] + pad, rect[3] + pad])
}

/// A person's animal painted warmer, as if the light picked it out: the reader's own most.
fn warm(c: [f32; 3], a: &Beast) -> [f32; 3] {
    let k = a.rim as f32 * if a.who == Who::Me { 0.8 } else { 0.42 };
    let lum = (c[0] + c[1] + c[2]) / 3.0;
    let gold = [0.55 + 0.6 * lum, 0.38 + 0.5 * lum, 0.2 + 0.3 * lum];
    [
        c[0] + (gold[0] - c[0]) * k,
        c[1] + (gold[1] - c[1]) * k,
        c[2] + (gold[2] - c[2]) * k,
    ]
}

/// Each animal a shade of its own, and each stroke a little off the last, as mixed on the brush.
fn shade(c: [f32; 3], seed: u32, i: usize) -> [f32; 3] {
    let k = ((seed >> (i % 16)) & 15) as f32 / 15.0 - 0.5;
    let own = ((seed & 255) as f32 / 255.0 - 0.5) * 0.12;
    [
        (c[0] * (1.0 + 0.08 * k + own)).clamp(0.0, 1.0),
        (c[1] * (1.0 + 0.06 * k + own)).clamp(0.0, 1.0),
        (c[2] * (1.0 + 0.04 * k + own * 0.8)).clamp(0.0, 1.0),
    ]
}

fn stripes(pen: &mut Pen, v: &View, pose: &Pose, s: f32) {
    for k in 0..7 {
        let f = -0.5 + 0.15 * k as f64;
        let top = pose.at(f, 1.18, 0.0);
        let bot = pose.at(f + 0.04, 0.68, 0.0);
        if top[1] < 0.0 {
            continue;
        }
        let bot = if bot[1] < 0.0 {
            [bot[0], 0.0, bot[2]]
        } else {
            bot
        };
        let a = v.px(top[0], top[2], top[1]);
        let b = v.px(bot[0], bot[2], bot[1]);
        pen.line(a, b, (0.035 * s).max(0.6), STRIPE, 0.95, 0.35);
    }
}

fn brindle(pen: &mut Pen, v: &View, pose: &Pose, s: f32, seed: u32) {
    for k in 0..3 {
        let f = 0.05 + 0.12 * k as f64 + ((seed >> k) & 3) as f64 * 0.01;
        let top = pose.at(f, 1.25, 0.0);
        if top[1] < 0.05 {
            continue;
        }
        let bot = pose.at(f + 0.05, 0.85, 0.0);
        let bot = if bot[1] < 0.0 {
            [bot[0], 0.0, bot[2]]
        } else {
            bot
        };
        let a = v.px(top[0], top[2], top[1]);
        let b = v.px(bot[0], bot[2], bot[1]);
        pen.line(a, b, (0.04 * s).max(0.5), GNU_DARK, 0.55, 0.6);
    }
}

/// The sun on its back from the west, and on a person's animal the warm mark.
fn light(pen: &mut Pen, v: &View, a: &Beast, pose: &Pose, s: f32) {
    let b0 = pose.at(-0.5, 1.2, 0.0);
    let b1 = pose.at(-0.05, 1.27, 0.0);
    let b2 = pose.at(0.3, 1.38, 0.0);
    if b2[1] < 0.0 {
        return;
    }
    let px = [b0, b1, b2].map(|p| v.px(p[0], p[2], p[1].max(0.0)));
    let base = if a.kind == Kind::Zebra {
        ZEBRA
    } else {
        GNU_LIGHT
    };
    pen.curve([px[0], px[1], px[2]], (0.07 * s).max(0.6), base, 0.6, 0.5);
    if a.rim > 0.02 {
        let mine = a.who == Who::Me;
        let (w, alpha) = if mine { (0.13, 0.95) } else { (0.09, 0.6) };
        pen.curve(
            [px[0], px[1], px[2]],
            (w * s as f64) as f32 + 0.8,
            MARK,
            alpha * a.rim as f32,
            0.15,
        );
        // and its forehead, where the light catches between the horns
        let f = pose.at(0.86, 1.1 - 0.75 * a.head, 0.0);
        let g = pose.at(0.96, 0.85 - 0.6 * a.head, 0.0);
        if g[1] > 0.0 {
            let (p, q) = (v.px(f[0], f[2], f[1]), v.px(g[0], g[2], g[1]));
            pen.line(p, q, (0.05 * s).max(0.6), MARK, alpha * a.rim as f32, 0.3);
        }
    }
}

/// The bow wave round a swimmer.
pub fn wake(pen: &mut Pen, v: &View, a: &Beast) {
    if a.state != State::Swim {
        return;
    }
    let s = v.scale(a.z) as f32;
    let (fx, fz) = (a.face.cos(), a.face.sin());
    let nose = [a.x + fx * 0.9, a.z + fz * 0.9];
    for side in [-1.0, 1.0] {
        let p0 = v.px(nose[0], nose[1], 0.0);
        let p2 = v.px(
            nose[0] - fx * 1.4 - fz * side * 0.7,
            nose[1] - fz * 1.4 + fx * side * 0.7,
            0.0,
        );
        let p1 = [(p0[0] + p2[0]) * 0.5, (p0[1] + p2[1]) * 0.5 + 0.05 * s];
        pen.curve([p0, p1, p2], (0.05 * s).max(0.6), FOAM, 0.7, 0.6);
    }
}

/// A crocodile lying in the water: its back's ridge, the eyes and the nostrils, and its wake if it moves.
pub fn croc(pen: &mut Pen, v: &View, c: &Croc) {
    if c.under > 0.0 {
        return;
    }
    let s = v.scale(c.z) as f32;
    let (fx, fz) = (c.face.cos(), c.face.sin());
    let at = |f: f64, side: f64| [c.x + fx * f - fz * side, c.z + fz * f + fx * side];
    let p = |q: [f64; 2], y: f64| v.px(q[0], q[1], y);
    // a log that isn't one: the long dark back just at the surface, the head's flat snout
    // tapering: the tail thin, the body broad, the head narrowing to the snout
    pen.curve(
        [
            p(at(-2.6, 0.0), 0.0),
            p(at(-1.8, 0.05), 0.02),
            p(at(-0.9, 0.0), 0.05),
        ],
        0.07 * s,
        CROC,
        0.9,
        0.3,
    );
    pen.curve(
        [
            p(at(-1.1, 0.0), 0.05),
            p(at(-0.2, 0.0), 0.1),
            p(at(0.8, 0.0), 0.07),
        ],
        0.2 * s,
        CROC,
        0.95,
        0.1,
    );
    pen.curve(
        [
            p(at(0.7, 0.0), 0.07),
            p(at(1.3, 0.0), 0.06),
            p(at(2.0, 0.0), 0.02),
        ],
        0.1 * s,
        CROC,
        0.95,
        0.2,
    );
    // the scutes along its back catching the light
    for k in 0..7 {
        let f = -1.6 + 0.38 * k as f64;
        pen.dab(
            p(at(f, 0.0), 0.14),
            0.0,
            0.22 * s,
            0.035 * s + 0.5,
            [0.44, 0.44, 0.30],
            0.8,
        );
    }
    // the eyes standing up out of the water
    for side in [-0.13, 0.13] {
        pen.dab(
            p(at(1.2, side), 0.16),
            0.0,
            0.12 * s,
            0.06 * s + 0.6,
            [0.18, 0.18, 0.11],
            1.0,
        );
    }
    // the water's line along its side
    pen.curve(
        [
            p(at(-2.2, 0.25), 0.0),
            p(at(0.0, 0.32), 0.0),
            p(at(2.0, 0.15), 0.0),
        ],
        0.025 * s + 0.5,
        FOAM,
        0.35,
        0.7,
    );
    if c.vx.abs() > 0.08 {
        let tip = at(1.8, 0.0);
        for side in [-1.0, 1.0] {
            let a0 = p(tip, 0.0);
            let a2 = p(at(-0.6, side * 0.9), 0.0);
            let a1 = [(a0[0] + a2[0]) * 0.5, (a0[1] + a2[1]) * 0.5];
            pen.curve([a0, a1, a2], 0.03 * s + 0.5, FOAM, 0.45, 0.7);
        }
    }
}

/// Something brief on the water: a splash going up and spreading as foam, or a swirl where one went under.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub x: f64,
    pub z: f64,
    pub age: f64,
    pub big: bool,
    pub swirl: bool,
}

pub const MARK_LIFE: f64 = 2.2;

pub fn mark(pen: &mut Pen, v: &View, m: &Mark) {
    let s = v.scale(m.z) as f32;
    let u = (m.age / MARK_LIFE).clamp(0.0, 1.0) as f32;
    let fade = 1.0 - u;
    if m.swirl {
        // rings spreading, slower, darker water in the middle
        for k in 0..3 {
            let r = (0.5 + 1.6 * u + 0.5 * k as f32) * s;
            ring(pen, v, m, r, FOAM, 0.55 * fade);
        }
        return;
    }
    let h = if m.big { 2.4 } else { 1.3 };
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
            pen.line(
                base,
                top,
                (0.07 * s).max(0.7),
                FOAM,
                0.85 * (1.0 - u / 0.45),
                0.6,
            );
        }
    }
    let r = (0.6 + 1.8 * u) * s;
    ring(pen, v, m, r, FOAM, 0.7 * fade);
}

fn ring(pen: &mut Pen, v: &View, m: &Mark, r: f32, col: [f32; 3], alpha: f32) {
    let c = v.px(m.x, m.z, 0.0);
    // flattened: the river seen from up on the hill
    let squash = ((crate::scene::EYE / m.z) as f32).min(1.0);
    for k in 0..8 {
        let a0 = k as f32 / 8.0 * TAU as f32;
        let a1 = a0 + 0.55;
        let p = |a: f32| [c[0] + r * a.cos(), c[1] + r * squash * a.sin()];
        let mid = (a0 + a1) * 0.5;
        pen.curve(
            [
                p(a0),
                [
                    c[0] + r * 1.04 * mid.cos(),
                    c[1] + r * 1.04 * squash * mid.sin(),
                ],
                p(a1),
            ],
            (0.03 * r).max(0.6),
            col,
            alpha,
            0.5,
        );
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
    pen.dab(
        p,
        0.0,
        3.5 * s,
        0.7 * s,
        [0.86, 0.74, 0.55],
        amount * (0.10 + 0.08 * r),
    );
}
