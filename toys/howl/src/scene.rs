//! The figures painted on top, in liquid wax, each frame of the film: the pack on the ridge, each wolf's
//! howl as a ribbon of its own colour climbing into the sky to its pitch and drifting off over the lake
//! (time along, pitch up: a sonogram's line, the way the howls were studied), their reflections in the
//! water, the moon's glints, the crowd on the road and the naturalist at its front, and the far pack's
//! ribbons coming in over the hills when it answers.

use crate::layout::{self, Layout, BONE, FAR_BLUE, HUMAN};
use crate::pack::{Night, Who};
use crate::voice::{Voice, RIBBON, RIBBON_HZ};
use crate::wax::Dab;

/// A brush stroke.
#[allow(clippy::too_many_arguments)] // (a stroke's every word)
pub fn stroke(
    out: &mut Vec<Dab>,
    a: [f32; 2],
    b: [f32; 2],
    r: f32,
    c: [f32; 3],
    alpha: f32,
    seed: f32,
    grain: f32,
) {
    if alpha <= 0.01
        || r <= 0.2
        || !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite())
    {
        return;
    }
    out.push(Dab {
        a,
        b,
        r,
        seed: seed.fract() * 97.0,
        ridge: 0.5,
        grain,
        color: [c[0], c[1], c[2], alpha.min(1.2)],
    });
}

/// A stroke with its own pile of wax at the edges.
#[allow(clippy::too_many_arguments)] // (a stroke's every word)
pub fn dab(
    out: &mut Vec<Dab>,
    a: [f32; 2],
    b: [f32; 2],
    r: f32,
    c: [f32; 3],
    alpha: f32,
    seed: f32,
    grain: f32,
    ridge: f32,
) {
    let n = out.len();
    stroke(out, a, b, r, c, alpha, seed, grain);
    if let Some(d) = out.get_mut(n) {
        d.ridge = ridge;
    }
}

pub fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

fn hash(i: f32) -> f32 {
    ((i * 12.9898).sin() * 43758.545).fract().abs()
}

/// A figure's strokes, in its own units (`len` long, from its feet).
struct Pen<'a> {
    out: &'a mut Vec<Dab>,
    foot: [f32; 2],
    len: f32,
    seed: f32,
}

impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> [f32; 2] {
        [self.foot[0] + x * self.len, self.foot[1] + y * self.len]
    }

    /// From `a` to `b` (already placed), `w` wide in the figure's units.
    #[allow(clippy::too_many_arguments)] // (a stroke's every word)
    fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 3], al: f32, ds: f32, g: f32) {
        stroke(self.out, a, b, w * self.len, c, al, self.seed + ds, g);
    }

    /// The same in the figure's units.
    #[allow(clippy::too_many_arguments)] // (a stroke's every word)
    fn at(&mut self, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 3], al: f32, ds: f32, g: f32) {
        let (a, b) = (self.p(a[0], a[1]), self.p(b[0], b[1]));
        self.line(a, b, w, c, al, ds, g);
    }
}

/// A stroke in a figure's units: (from, to, width, seed, grain).
type Part = ([f32; 2], [f32; 2], f32, f32, f32);

/// The body's strokes that don't move.
const BODY: [Part; 5] = [
    // hips, back and the deep chest, and the belly tucked up under it
    ([-0.28, -0.43], [-0.04, -0.44], 0.105, 0.5, 0.7),
    ([-0.04, -0.44], [0.15, -0.42], 0.13, 0.6, 0.7),
    ([-0.18, -0.36], [0.08, -0.33], 0.075, 0.7, 0.6),
    // the tail, bushy and hung low
    ([-0.36, -0.46], [-0.48, -0.34], 0.065, 0.8, 0.9),
    ([-0.48, -0.34], [-0.52, -0.17], 0.055, 0.9, 0.9),
];

/// A wolf standing on `foot`, `len` long, facing right, its head level or (`lift` 0..1) thrown
/// back in a howl; `gait` its legs' swing while it walks. Its coat is a dark of `tint` (its pigment); the
/// moon along its back is `rim`, brighter as it howls. Gives where its muzzle is.
#[allow(clippy::too_many_arguments)] // (a figure's every word)
pub fn wolf(
    out: &mut Vec<Dab>,
    foot: [f32; 2],
    len: f32,
    lift: f32,
    gait: f32,
    tint: [f32; 3],
    rim_a: f32,
    alpha: f32,
    seed: f32,
) -> [f32; 2] {
    let mut pen = Pen {
        out,
        foot,
        len,
        seed,
    };
    let coat = mix3([0.075, 0.068, 0.072], tint, 0.30);
    let a = alpha * 1.3;
    legs(&mut pen, coat, a, 0.06 * gait.sin());
    for (f, t, w, ds, g) in BODY {
        pen.at(f, t, w, coat, a, ds, g);
    }
    // the moon on its flank and shoulder, a lighter coat over the dark
    let lit = mix3(coat, [0.62, 0.62, 0.66], 0.22);
    pen.at(
        [-0.24, -0.47],
        [0.12, -0.47],
        0.05,
        lit,
        a * 0.55,
        0.75,
        1.0,
    );
    let rim = mix3(tint, [1.0, 0.98, 0.92], 0.35);
    head(&mut pen, lift.clamp(0.0, 1.0), coat, a, rim, alpha * rim_a)
}

/// The far legs, then the near, swung by `sw`.
fn legs(pen: &mut Pen, coat: [f32; 3], a: f32, sw: f32) {
    let far = mix3(coat, [0.0; 3], 0.45);
    for (dx, c, sw) in [(-0.05, far, sw), (0.0, coat, -sw)] {
        let (knee_h, knee_f) = (
            [-0.33 + dx + sw * 0.5, -0.17],
            [0.17 + dx - sw * 0.5, -0.18],
        );
        pen.at([-0.27 + dx, -0.38], knee_h, 0.07, c, a, 0.1 + dx, 0.5);
        pen.at(knee_h, [-0.29 + dx + sw, 0.0], 0.032, c, a, 0.2 + dx, 0.4);
        pen.at([0.16 + dx, -0.36], knee_f, 0.055, c, a, 0.3 + dx, 0.5);
        pen.at(knee_f, [0.19 + dx - sw, 0.0], 0.032, c, a, 0.4 + dx, 0.4);
    }
}

/// The ruff and the head, level or thrown back, its ears, and the moon along its back and head; gives
/// the muzzle.
fn head(pen: &mut Pen, lift: f32, coat: [f32; 3], a: f32, rim: [f32; 3], ra: f32) -> [f32; 2] {
    let len = pen.len;
    let base = pen.p(0.28 - 0.03 * lift, -0.53 - 0.09 * lift);
    let ruff = pen.p(0.15, -0.44);
    pen.line(ruff, base, 0.105, coat, a, 1.0, 0.8);
    let ang = (-15.0 + 72.0 * lift).to_radians();
    let dir = [ang.cos(), -ang.sin()];
    let at = |k: f32| [base[0] + dir[0] * k * len, base[1] + dir[1] * k * len];
    let up = [dir[1], -dir[0]];
    let by = |q: [f32; 2], k: f32| [q[0] + up[0] * k * len, q[1] + up[1] * k * len];
    pen.line(base, at(0.10), 0.08, coat, a, 1.1, 0.5);
    pen.line(at(0.10), at(0.21), 0.042, coat, a, 1.2, 0.4);
    // the ears, pricked
    let ear = by(at(-0.01), 0.07);
    pen.line(by(at(0.01), 0.03), ear, 0.024, coat, a, 1.3, 0.3);
    pen.line(ear, by(at(-0.02), 0.11), 0.010, coat, a, 1.4, 0.3);
    // the moon along its back, its ruff and its head
    let back = [
        [-0.44, -0.50],
        [-0.28, -0.53],
        [-0.04, -0.55],
        [0.13, -0.545],
    ];
    for w in back.windows(2) {
        pen.at(w[0], w[1], 0.016, rim, ra * 0.8, 1.5 + w[0][0] * 0.01, 0.9);
    }
    let shoulder = pen.p(0.13, -0.545);
    pen.line(shoulder, by(base, 0.085), 0.016, rim, ra * 0.9, 1.6, 0.9);
    pen.line(
        by(at(0.04), 0.075),
        by(at(0.21), 0.035),
        0.0144,
        rim,
        ra,
        1.7,
        0.9,
    );
    at(0.21)
}

/// A line of wax laid by the brush along `pts` (each a point, a radius and how much wax), in stamps close
/// enough to run together as one stroke, its colour bled a little into the ground around it.
fn trail(out: &mut Vec<Dab>, pts: &[([f32; 2], f32, f32, [f32; 3])], seed: f32, bleed: f32) {
    for (j, w) in pts.windows(2).enumerate() {
        let ((a, ra, aa, ca), (b, rb, ab, _)) = (w[0], w[1]);
        if aa < 0.02 && ab < 0.02 {
            continue;
        }
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let r = ra.min(rb).max(0.5);
        let n = ((len / (0.45 * r)).ceil() as usize).clamp(1, 24);
        let u = if len > 1e-3 {
            [d[0] / len, d[1] / len]
        } else {
            [1.0, 0.0]
        };
        for i in 0..n {
            let t = i as f32 / n as f32;
            let p = [a[0] + d[0] * t, a[1] + d[1] * t];
            let rr = ra + (rb - ra) * t;
            let al = aa + (ab - aa) * t;
            // (one stamp of n laps over its neighbours: its share of the wax)
            let each = 1.0 - (1.0 - al.min(0.95)).powf(0.23);
            let q = [p[0] + u[0] * 0.35 * rr, p[1] + u[1] * 0.35 * rr];
            dab(
                out,
                p,
                q,
                rr,
                ca,
                each,
                seed + (j * 31 + i) as f32 * 0.0071,
                0.9,
                0.05,
            );
            if bleed > 0.0 && i % 3 == 0 {
                dab(out, p, q, rr * 3.2, ca, al * bleed, seed + 0.5, 0.2, 0.0);
            }
        }
    }
}

/// A voice's ribbon from `from`: its newest sample there, older ones carried along by `dir` (1 rightward),
/// each climbing to its pitch's height.
#[allow(clippy::too_many_arguments)] // (a ribbon's every word)
pub fn ribbon(
    out: &mut Vec<Dab>,
    v: &Voice,
    from: [f32; 2],
    dir: f32,
    l: &Layout,
    pitch_y: &dyn Fn(f32) -> f32,
    c: [f32; 3],
    width: f32,
    seed: f32,
) {
    let mut pts: Vec<([f32; 2], f32, f32, [f32; 3])> = Vec::with_capacity(RIBBON);
    for i in 0..RIBBON - 1 {
        let s = v.at_age(i);
        let age = i as f32 / RIBBON_HZ;
        let k = (age / l.climb).min(1.0);
        let ease = k * k * (3.0 - 2.0 * k);
        let x = from[0] + dir * age * l.speed;
        let y = from[1] + (pitch_y(s.pitch) - from[1]) * ease;
        let fade = (1.0 - age / (RIBBON as f32 / RIBBON_HZ)).max(0.0).powf(1.3);
        // (the climb from the muzzle thinner than the held note, which is the howl)
        let a = s.level * fade * (0.45 + 0.55 * ease);
        let swell = 0.85 + 0.15 * (i as f32 * 0.55 + seed).sin();
        let r = width * (0.3 + 0.7 * s.level) * swell * (1.0 + 0.5 * age / 7.0);
        // hot at its newest, the colour cooling as it drifts
        let col = mix3(c, [1.0, 0.97, 0.9], (0.35 - age * 0.25).max(0.0));
        pts.push(([x, y], r, a * 0.95, col));
    }
    trail(out, &pts, seed, 0.06);
}

/// The moon's glints on the lake: short level strokes under it, never the same two frames running.
fn glints(out: &mut Vec<Dab>, l: &Layout, drawing: i64) {
    let k = l.h.min(l.w * 1.7);
    for i in 0..44 {
        let s = (drawing % 4093) as f32 * 0.618 + i as f32 * 7.31;
        let depth = hash(s).powf(0.8);
        let y = l.shore + 4.0 + depth * (l.near - l.shore - 8.0);
        let spread = l.moon[2] * (1.2 + 4.5 * depth);
        let g = (hash(s + 1.7) + hash(s + 2.9) + hash(s + 4.1) - 1.5) * 1.2;
        let x = l.moon[0] + g * spread;
        // (none across the naturalist, who stands in the moon's road)
        let nat = l.moon[0] - if l.wide { 0.07 * l.w } else { 0.12 * l.w };
        if y > l.near - 0.07 * k && (x - nat - 0.01 * k).abs() < 0.05 * k {
            continue;
        }
        let len = (0.006 + 0.022 * hash(s + 3.3)) * k * (0.5 + depth);
        let a = (0.25 + 0.45 * hash(s + 5.0)) * (1.0 - 0.5 * g.abs()).max(0.0);
        stroke(
            out,
            [x - len, y],
            [x + len, y],
            0.0016 * k * (1.0 + depth),
            [0.97, 0.90, 0.66],
            a,
            s,
            0.6,
        );
    }
}

/// The naturalist's howl, from the mouth of the figure painted in the ground (ground.wgsl's naturalist: keep
/// the two in step).
fn naturalist(out: &mut Vec<Dab>, l: &Layout, night: &Night, k: f32) {
    let x = l.moon[0] - if l.wide { 0.07 * l.w } else { 0.12 * l.w };
    let y = l.near - 0.035 * k;
    let r = 0.026 * k;
    let mouth = [x + 1.15 * r, y - 0.55 * r];
    let pitch = |p: f32| l.pitch_y(p);
    ribbon(
        out,
        &night.naturalist,
        mouth,
        1.0,
        l,
        &pitch,
        HUMAN,
        0.0045 * k,
        9.0,
    );
}

/// Every figure of this frame of the night.
pub fn paint(out: &mut Vec<Dab>, night: &Night, l: &Layout, drawing: i64, motion: bool) {
    out.clear();
    glints(out, l, if motion { drawing } else { 0 });
    let k = l.h.min(l.w * 1.7);
    let pitch = |p: f32| l.pitch_y(p);
    let width = 0.0075 * k;
    // the far pack's voices over the hills on the right, drifting left
    for (i, (v, _)) in night.far.iter().enumerate() {
        let f = i as f32;
        // (each from its own place along the far hills, not one point)
        let along = [0.0, 0.09, 0.04, 0.14, 0.02, 0.11, 0.06][i % 7];
        let from = [
            l.far[0] - along * l.w,
            l.far[1] - 0.012 * k * (1.0 + hash(f)),
        ];
        ribbon(
            out,
            v,
            from,
            -1.0,
            l,
            &pitch,
            FAR_BLUE,
            width * 0.8,
            20.0 + f,
        );
    }
    let mut order: Vec<usize> = (0..night.wolves.len()).collect();
    // the back row first
    order.sort_by_key(|&i| night.wolves[i].number.is_multiple_of(2) as u8);
    let mut muzzles = Vec::with_capacity(order.len());
    for (k2, &i) in order.iter().enumerate() {
        let w = &night.wolves[i];
        let row = (k2 % 2) as u8;
        let (foot, len) = l.stand(w.spot, row);
        let walking = (w.goal - w.spot).abs() > 0.004 || w.here < 1.0;
        let gait = if walking { drawing as f32 * 1.3 } else { 0.0 };
        let rim = if w.who == Who::Place {
            [0.55, 0.50, 0.44]
        } else {
            layout::pigment(w.number)
        };
        let rim_a = if w.who == Who::Place { 0.5 } else { 0.95 } + 0.3 * w.voice.level;
        let a = w.here.clamp(0.0, 1.0);
        let seed = w.number as f32 * 3.7 + i as f32 * 0.31;
        let tip = wolf(out, foot, len, w.voice.level, gait, rim, rim_a, a, seed);
        let voice_c = if w.who == Who::Place { BONE } else { rim };
        muzzles.push((i, tip, voice_c, a));
    }
    for (i, tip, c, a) in muzzles {
        let v = &night.wolves[i].voice;
        if a > 0.05 && v.trail() {
            ribbon(out, v, tip, 1.0, l, &pitch, c, width, i as f32 * 1.9);
        }
    }
    naturalist(out, l, night, k);
}
