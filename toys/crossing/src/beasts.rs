//! The animals in paint: a wildebeest or a zebra built of a score of strokes on its own skeleton (metres, in
//! its own frame), turned to face where it goes, tipped down a slide or a leap, sunk to its back in the river,
//! and seen through the camera. The water's marks, the crocodiles and the people's marks are `marks.rs`.
//!
//! A white-bearded wildebeest as the sources give it: slate grey, the forequarters darker and banded with
//! brindling, a black face and an upright black mane, a pale beard under the throat, horns like parentheses,
//! the shoulders high and the back sloping to slight hindquarters. A plains zebra: a straight back and round
//! rump, broad black stripes on white, a short upright mane, a dark muzzle.

use crate::herd::{Beast, Kind, State};
use crate::scene::{Pen, View};
use std::f64::consts::TAU;

const GNU: [f32; 3] = [0.30, 0.29, 0.31];
const GNU_HIND: [f32; 3] = [0.35, 0.34, 0.35];
const GNU_DARK: [f32; 3] = [0.13, 0.12, 0.13];
const GNU_FORE: [f32; 3] = [0.21, 0.20, 0.21];
const GNU_LEG: [f32; 3] = [0.22, 0.19, 0.18];
const GNU_LIGHT: [f32; 3] = [0.52, 0.52, 0.55];
const BEARD: [f32; 3] = [0.64, 0.61, 0.55];
const ZEBRA: [f32; 3] = [0.84, 0.82, 0.76];
const STRIPE: [f32; 3] = [0.10, 0.09, 0.09];
/// The reader's animal: the sun caught on it, warm.
pub const MARK: [f32; 3] = [1.0, 0.86, 0.55];

/// How an animal is painted: one of the herd's, the reader's own, or a stranger's (marked quietly).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Wild,
    Mine,
    Theirs,
}

/// An animal's pose in the world, from which its skeleton's points are placed.
pub struct Pose {
    p: [f64; 3],
    /// forward in the ground's plane
    fwd: [f64; 2],
    /// how far its nose tips down (radians)
    pitch: f64,
    /// how deep it sits in the water (m)
    sunk: f64,
}

impl Pose {
    pub fn of(a: &Beast) -> Pose {
        let u = (a.t / a.dur.max(0.1)).min(1.0);
        let pitch = match a.state {
            State::Down if a.leap => 0.35 + 0.75 * u,
            State::Down => 0.75,
            State::Climb => -0.25,
            // swimming, the head held up out of the water and the hindquarters low
            State::Swim => -0.28,
            _ => 0.0,
        };
        let sunk = match a.state {
            State::Swim => 0.85,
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
    pub fn at(&self, f: f64, u: f64, s: f64) -> [f64; 3] {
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

/// One limb or mass: from, through, to (skeleton points), its half width (m), colour and opacity.
type Bone = ([f64; 3], [f64; 3], [f64; 3], f64, [f32; 3], f32);

fn bone(p: [f64; 3], q: [f64; 3], r: [f64; 3], w: f64, col: [f32; 3]) -> Bone {
    (p, q, r, w, col, 1.0)
}

/// A beast's four legs, far side first, in step with its gait (reaching for the water as it goes down).
fn legs(a: &Beast, col: [f32; 3], v: &mut Vec<Bone>) {
    let sp = a.speed().min(4.0);
    let stride = (0.1 + 0.12 * sp).min(0.42);
    let ph = a.gait * TAU;
    let leaping = a.state == State::Down;
    for (k, (f, s)) in [(0.36, 0.12), (-0.48, 0.11), (0.36, -0.12), (-0.48, -0.11)]
        .iter()
        .enumerate()
    {
        let lag = [0.0, 0.5, 0.5, 0.0][k] * TAU;
        let swing = stride * (ph + lag).sin();
        let lift = (0.08 * (ph + lag).cos()).max(0.0) * f64::from(u8::from(sp > 0.3));
        let front = *f > 0.0;
        let (knee, foot) = match (leaping, front) {
            // going down: the forelegs reach out for the water, the hind legs push off behind
            (true, true) => ([f + 0.3, 0.45, *s], [f + 0.75, 0.15, *s]),
            (true, false) => ([f - 0.2, 0.5, *s], [f - 0.6, 0.35, *s]),
            _ => ([f + swing * 0.4, 0.42, *s], [f + swing, lift, *s]),
        };
        let top = if front { 0.9 } else { 0.86 };
        v.push(bone([*f, top, *s], knee, foot, 0.05, col));
    }
}

/// A wildebeest's bones in its own frame, in the order they are painted.
fn gnu(a: &Beast) -> Vec<Bone> {
    let mut v: Vec<Bone> = Vec::with_capacity(24);
    legs(a, GNU_LEG, &mut v);
    let d = lifted(a);
    // the slight hindquarters, the barrel, the back rising to the high shoulders
    v.push(bone(
        [-0.62, 1.0, 0.0],
        [-0.56, 0.86, 0.0],
        [-0.42, 0.8, 0.0],
        0.15,
        GNU_HIND,
    ));
    v.push(bone(
        [-0.5, 0.92, 0.0],
        [0.0, 0.86, 0.0],
        [0.42, 0.92, 0.0],
        0.25,
        GNU,
    ));
    v.push(bone(
        [-0.62, 1.02, 0.0],
        [-0.15, 1.1, 0.0],
        [0.3, 1.3, 0.0],
        0.15,
        GNU,
    ));
    // the darker forequarters, deep in the chest, under the high shoulders
    v.push(bone(
        [0.16, 1.34, 0.0],
        [0.36, 1.1, 0.0],
        [0.42, 0.8, 0.0],
        0.21,
        GNU_FORE,
    ));
    // the thick neck, and the head hung long and low: a black face, a broad muzzle
    let poll = [0.74, 1.08 - 0.62 * d, 0.0];
    let nose = [0.98, 0.62 - 0.5 * d, 0.0];
    v.push(bone(
        [0.32, 1.22, 0.0],
        [0.58, 1.16 - 0.35 * d, 0.0],
        poll,
        0.14,
        GNU_FORE,
    ));
    v.push(bone(poll, [0.9, 0.88 - 0.6 * d, 0.0], nose, 0.11, GNU_DARK));
    v.push(bone(nose, nose, [1.0, 0.54 - 0.5 * d, 0.0], 0.1, GNU_DARK));
    // the black mane standing up along the neck, from the hump to the poll
    v.push(bone(
        [0.12, 1.48, 0.0],
        [0.5, 1.38 - 0.38 * d, 0.0],
        [0.76, 1.2 - 0.62 * d, 0.0],
        0.045,
        GNU_DARK,
    ));
    // the pale beard hanging under the throat
    let mut beard = bone(
        [0.62, 0.98 - 0.5 * d, 0.0],
        [0.66, 0.86 - 0.5 * d, 0.0],
        [0.7, 0.8 - 0.5 * d, 0.0],
        0.028,
        BEARD,
    );
    beard.5 = 0.7;
    v.push(beard);
    // the horns, out sideways and curving up and in
    for s in [-1.0, 1.0] {
        v.push(bone(
            [0.76, 1.12 - 0.62 * d, 0.05 * s],
            [0.7, 1.18 - 0.62 * d, 0.27 * s],
            [0.78, 1.3 - 0.62 * d, 0.2 * s],
            0.028,
            GNU_DARK,
        ));
    }
    // the black tail
    v.push(bone(
        [-0.62, 1.04, 0.0],
        [-0.69, 0.86, 0.0],
        [-0.67, 0.58, 0.0],
        0.03,
        GNU_DARK,
    ));
    v
}

/// How far its head is down (0 up, 1 grazing; less than 0 held high, as a swimmer holds it).
fn lifted(a: &Beast) -> f64 {
    if a.state == State::Swim {
        -0.35
    } else {
        a.head
    }
}

/// A zebra's bones: a horse's straight back and round rump, a short upright mane, a dark muzzle.
fn zebra(a: &Beast) -> Vec<Bone> {
    let mut v: Vec<Bone> = Vec::with_capacity(16);
    // (striped legs, grey from any distance)
    legs(a, [0.38, 0.37, 0.35], &mut v);
    let d = lifted(a);
    v.push(bone(
        [-0.6, 0.98, 0.0],
        [-0.52, 0.86, 0.0],
        [-0.4, 0.8, 0.0],
        0.2,
        ZEBRA,
    ));
    v.push(bone(
        [-0.52, 0.94, 0.0],
        [0.0, 0.86, 0.0],
        [0.42, 0.94, 0.0],
        0.25,
        ZEBRA,
    ));
    v.push(bone(
        [-0.6, 1.08, 0.0],
        [-0.1, 1.12, 0.0],
        [0.34, 1.16, 0.0],
        0.12,
        ZEBRA,
    ));
    let poll = [0.78, 1.36 - 0.75 * d, 0.0];
    let nose = [1.0, 1.02 - 0.6 * d, 0.0];
    v.push(bone(
        [0.32, 1.06, 0.0],
        [0.56, 1.26 - 0.4 * d, 0.0],
        poll,
        0.13,
        ZEBRA,
    ));
    v.push(bone(poll, [0.92, 1.2 - 0.65 * d, 0.0], nose, 0.08, ZEBRA));
    v.push(bone(nose, nose, [1.03, 0.98 - 0.6 * d, 0.0], 0.06, STRIPE));
    v.push(bone(
        [0.34, 1.26, 0.0],
        [0.56, 1.42 - 0.4 * d, 0.0],
        [0.76, 1.46 - 0.75 * d, 0.0],
        0.04,
        STRIPE,
    ));
    v.push(bone(
        [-0.6, 1.06, 0.0],
        [-0.68, 0.9, 0.0],
        [-0.66, 0.66, 0.0],
        0.03,
        STRIPE,
    ));
    v
}

/// Paints one animal (the caller keeps its strokes, to paint it out next frame).
pub fn beast(pen: &mut Pen, v: &View, a: &Beast, look: Look) {
    if matches!(a.state, State::Gone) {
        return;
    }
    let pose = Pose::of(a);
    let s = v.scale(a.z) as f32;
    let far = s < 18.0;
    let bones = if a.kind == Kind::Zebra {
        zebra(a)
    } else {
        gnu(a)
    };
    let min = 0.55 * pen.ppp;
    rim(pen, v, &pose, &bones, s, a, look);
    for (i, (p, q, r, w, col, alpha)) in bones.into_iter().enumerate() {
        if far && i < 4 && i % 2 == 1 {
            // far off, two legs say four
            continue;
        }
        let Some(px) = seen(v, &pose, [p, q, r]) else {
            continue;
        };
        // a far zebra's stripes and white run together to a pale grey
        let col = if far && a.kind == Kind::Zebra {
            col.map(|c| c * 0.85)
        } else {
            col
        };
        let col = warm(shade(col, a.seed, i), look);
        pen.curve(px, (w as f32 * s).max(min), col, alpha, 0.1);
    }
    if a.kind == Kind::Zebra {
        stripes(pen, v, &pose, s, far);
    } else if s > 9.0 {
        brindle(pen, v, &pose, s, a.seed, look);
    }
    light(pen, v, a, &pose, s, look);
}

/// The light round a person's animal: its whole shape laid first in the light's colour a little wider, so
/// the body painted over it leaves a bright edge, as the sun catches the reader's from behind. A stranger's
/// only faintly.
fn rim(pen: &mut Pen, v: &View, pose: &Pose, bones: &[Bone], s: f32, a: &Beast, look: Look) {
    let (extra, alpha) = match look {
        Look::Mine => (1.6, 0.95),
        Look::Theirs => (0.8, 0.4),
        Look::Wild => return,
    };
    let k = a.rim as f32;
    if k < 0.02 {
        return;
    }
    for (p, q, r, w, _, _) in bones {
        if let Some(px) = seen(v, pose, [*p, *q, *r]) {
            pen.curve(
                px,
                (*w as f32 * s).max(0.55 * pen.ppp) + extra * pen.ppp,
                MARK,
                alpha * k,
                0.05,
            );
        }
    }
}

/// Three skeleton points on the canvas, with what's under the water held at its surface (None if all is).
fn seen(v: &View, pose: &Pose, pts: [[f64; 3]; 3]) -> Option<[[f32; 2]; 3]> {
    let pts = pts.map(|p| pose.at(p[0], p[1], p[2]));
    if pts.iter().all(|p| p[1] < -0.02) {
        return None;
    }
    // in the river only what's above the water shows
    Some(pts.map(|p| v.px(p[0], p[2], p[1].max(0.0))))
}

/// The reader's animal painted warmer, as if the light picked it out; a stranger's only a touch.
fn warm(c: [f32; 3], look: Look) -> [f32; 3] {
    let k = match look {
        Look::Mine => 0.42,
        Look::Theirs => 0.16,
        Look::Wild => return c,
    };
    let lum = (c[0] + c[1] + c[2]) / 3.0;
    let gold = [0.5 + 0.7 * lum, 0.34 + 0.55 * lum, 0.16 + 0.32 * lum];
    [
        c[0] + (gold[0] - c[0]) * k,
        c[1] + (gold[1] - c[1]) * k,
        c[2] + (gold[2] - c[2]) * k,
    ]
}

/// Each animal a shade of its own, and each stroke a little off the last, as mixed on the brush.
fn shade(c: [f32; 3], seed: u32, i: usize) -> [f32; 3] {
    let k = ((seed >> (i % 16)) & 15) as f32 / 15.0 - 0.5;
    let own = ((seed & 255) as f32 / 255.0 - 0.5) * 0.14;
    // some a little browner, as the herd is "slate to greyish-brown"
    let brown = ((seed >> 9) & 7) as f32 / 7.0 * 0.05;
    [
        (c[0] * (1.0 + 0.08 * k + own) + brown).clamp(0.0, 1.0),
        (c[1] * (1.0 + 0.06 * k + own) + brown * 0.5).clamp(0.0, 1.0),
        (c[2] * (1.0 + 0.04 * k + own * 0.8)).clamp(0.0, 1.0),
    ]
}

/// A zebra's broad stripes down its flank and neck: fewer and bolder far off, so it never reads as a white
/// animal.
fn stripes(pen: &mut Pen, v: &View, pose: &Pose, s: f32, far: bool) {
    let (n, step) = if far { (4, 0.3) } else { (8, 0.13) };
    let w = if far { 0.08 } else { 0.05 };
    for k in 0..n {
        let f = -0.5 + step * k as f64;
        let top = if f > 0.3 { 1.3 - 0.3 * (f - 0.3) } else { 1.16 };
        if let Some([a, _, b]) = seen(
            v,
            pose,
            [[f, top, 0.0], [f + 0.02, 0.95, 0.0], [f + 0.05, 0.7, 0.0]],
        ) {
            pen.line(a, b, (w * s).max(0.65 * pen.ppp), STRIPE, 0.95, 0.3);
        }
    }
    // and round the chest and down the face, seen from in front
    for side in [-0.2, -0.1, 0.0, 0.1, 0.2] {
        if let Some([a, _, b]) = seen(
            v,
            pose,
            [[0.47, 1.12, side], [0.48, 0.95, side], [0.46, 0.78, side]],
        ) {
            pen.line(a, b, (w * s).max(0.8 * pen.ppp), STRIPE, 0.9, 0.3);
        }
    }
}

/// The brindling: dark bands down the forequarters, from the neck to the back of the ribs.
fn brindle(pen: &mut Pen, v: &View, pose: &Pose, s: f32, seed: u32, look: Look) {
    let n = if s > 24.0 { 5 } else { 3 };
    let col = warm(GNU_DARK, look);
    for k in 0..n {
        let f = -0.08 + 0.42 / n as f64 * k as f64 + ((seed >> k) & 3) as f64 * 0.012;
        if let Some([a, _, b]) = seen(
            v,
            pose,
            [
                [f, 1.2 + 0.1 * f, 0.0],
                [f, 1.0, 0.0],
                [f + 0.04, 0.72, 0.0],
            ],
        ) {
            pen.line(a, b, (0.03 * s).max(0.45 * pen.ppp), col, 0.6, 0.6);
        }
    }
}

/// The sun on its back from the west; on the reader's animal, the light caught bright on its back and brow;
/// on a stranger's, a thin warm line only.
fn light(pen: &mut Pen, v: &View, a: &Beast, pose: &Pose, s: f32, look: Look) {
    let hump = if a.kind == Kind::Zebra { 1.24 } else { 1.38 };
    let Some(px) = seen(
        v,
        pose,
        [[-0.5, 1.18, 0.0], [-0.05, 1.25, 0.0], [0.3, hump, 0.0]],
    ) else {
        return;
    };
    let base = if a.kind == Kind::Zebra {
        ZEBRA
    } else {
        GNU_LIGHT
    };
    pen.curve(px, (0.05 * s).max(0.5 * pen.ppp), base, 0.3, 0.5);
    let rim = a.rim as f32;
    let (w, alpha) = match look {
        Look::Mine => (0.12, 0.95),
        Look::Theirs => (0.055, 0.6),
        Look::Wild => return,
    };
    if rim < 0.02 {
        return;
    }
    pen.curve(px, w * s + 0.6 * pen.ppp, MARK, alpha * rim, 0.15);
    if look == Look::Mine {
        // and its brow, where the light catches between the horns
        let d = a.head;
        if let Some([p, _, q]) = seen(
            v,
            pose,
            [
                [0.78, 1.1 - 0.62 * d, 0.0],
                [0.86, 0.95 - 0.6 * d, 0.0],
                [0.94, 0.8 - 0.55 * d, 0.0],
            ],
        ) {
            pen.line(p, q, (0.045 * s).max(0.6), MARK, alpha * rim, 0.3);
        }
    }
}

/// Animals posed in a row on the near bank, close, to judge how they are painted: a wildebeest side on,
/// three-quarters, head on, grazing and walking; a zebra side on and head on. Only for `CROSSING_SITTERS`.
pub fn sitters(t: f64) -> Vec<Beast> {
    use std::f64::consts::PI;
    let pose = [
        (Kind::Gnu, 0.0, 0.0, 0.0),
        (Kind::Gnu, -0.6, 0.0, 0.0),
        (Kind::Gnu, -PI / 2.0, 0.0, 0.0),
        (Kind::Gnu, PI, 1.0, 0.0),
        (Kind::Gnu, 0.3, 0.0, 1.2),
        (Kind::Zebra, 0.0, 0.0, 0.0),
        (Kind::Zebra, -PI / 2.0, 0.0, 0.0),
    ];
    pose.iter()
        .enumerate()
        .map(|(i, &(kind, face, head, run))| {
            let mut a = Beast::new(i as u32 * 7919 + 3, kind);
            a.state = State::Away;
            a.x = -6.0 + 2.0 * i as f64;
            a.z = 21.0;
            a.y = 0.0;
            a.face = face;
            a.head = head;
            a.vx = run * face.cos();
            a.vz = run * face.sin();
            a.gait = t * (0.35 + 0.9 * run);
            a
        })
        .collect()
}
