//! The figures painted on top, in liquid wax, each frame of the film: the pack on the ridge (`wolf.rs`), each
//! player's wolf with its mark over it (`mark.rs`), each wolf's howl as a thick stroke of its own pigment
//! climbing into the sky to its pitch and drifting off over the lake (time along, pitch up: a sonogram's
//! line, the way the howls were studied), the moon's glints, the naturalist's howl, and the pack across
//! coming out onto the far shore to listen as the chorus grows, then howling back, its howls doubled in
//! the water.

use crate::layout::{self, Layout, BONE, FAR_BLUE, HUMAN};
use crate::mark::mark;
use crate::pack::{Night, Phase, Who};
use crate::voice::{Voice, RIBBON, RIBBON_HZ};
use crate::wax::{Dab, Strokes};
use crate::wolf::{wolf, Coat, Pose};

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
                0.95,
                0.6,
            );
            if bleed > 0.0 && i % 3 == 0 {
                dab(out, p, q, rr * 2.0, ca, al * bleed, seed + 0.5, 0.9, 0.0);
            }
        }
    }
}

type Pt = ([f32; 2], f32, f32, [f32; 3]);

/// A voice's ribbon from `from`: its newest sample there, older ones carried along by `dir` (1 rightward),
/// each climbing to its pitch's height; its points, to lay or to mirror.
#[allow(clippy::too_many_arguments)] // (a ribbon's every word)
pub fn ribbon_pts(
    v: &Voice,
    from: [f32; 2],
    dir: f32,
    l: &Layout,
    pitch_y: &dyn Fn(f32) -> f32,
    c: [f32; 3],
    width: f32,
    seed: f32,
) -> Vec<Pt> {
    let mut pts: Vec<Pt> = Vec::with_capacity(RIBBON);
    for i in 0..RIBBON - 1 {
        let s = v.at_age(i);
        let age = i as f32 / RIBBON_HZ;
        let k = (age / l.climb).min(1.0);
        let ease = k * k * (3.0 - 2.0 * k);
        let x = from[0] + dir * age * l.speed;
        let y = from[1] + (pitch_y(s.pitch) - from[1]) * ease;
        let fade = (1.0 - age / (RIBBON as f32 / RIBBON_HZ)).max(0.0).powf(1.2);
        // (the climb from the muzzle thinner than the held note, which is the howl)
        let a = s.level * fade * (0.5 + 0.5 * ease);
        let swell = 0.85 + 0.15 * (i as f32 * 0.55 + seed).sin();
        // the brush loaded, laid until it runs dry, and loaded again: thick and wet, then thin and broken
        let load = 1.0 - (age * 0.9 + seed * 0.13).fract();
        let r = width
            * (0.35 + 0.65 * s.level)
            * swell
            * (0.65 + 0.55 * load)
            * (1.0 + 0.4 * age / 7.0);
        let a = a * (0.55 + 0.6 * load);
        // the pigment as laid, dulling a little toward umber as it drifts and the wax is worked
        let col = mix3(c, layout::UMBER, (age * 0.05).min(0.3));
        pts.push(([x, y], r, a, col));
    }
    pts
}

/// A voice's ribbon laid in wax.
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
    let pts = ribbon_pts(v, from, dir, l, pitch_y, c, width, seed);
    trail(out, &pts, seed, 0.0);
}

/// A ribbon's double in the lake under it: mirrored at the far shore's waterline and squashed, broken
/// into level strokes as the water breaks it, darker.
fn reflect(out: &mut Vec<Dab>, pts: &[Pt], l: &Layout, seed: f32) {
    let bottom = l.near - 0.03 * l.h;
    for (i, (p, r, a, c)) in pts.iter().enumerate() {
        if i % 2 == 1 || *a < 0.05 {
            continue;
        }
        let y = l.shore + (l.shore - p[1]).max(0.0) * 0.42 + 0.01 * l.h;
        // (on the water only: not over the granite point)
        let rock = l.ridge_top(p[0]).is_some_and(|top| y > top - 0.02 * l.h);
        if y > bottom || rock {
            continue;
        }
        let wob = (hash(seed + i as f32 * 0.37) - 0.5) * 0.6 * r;
        let len = r * (1.6 + 1.6 * hash(seed + i as f32));
        let col = mix3(*c, [0.10, 0.06, 0.04], 0.35);
        stroke(
            out,
            [p[0] - len + wob, y],
            [p[0] + len + wob, y],
            r * 0.45,
            col,
            a * 0.55,
            seed + i as f32 * 0.07,
            0.9,
        );
    }
}

/// The moon's glints on the lake: dry, level drags of cream under it, a few broad and many small, never
/// the same two frames running (thin: each leaves its stain in the wax a while, so the road builds of them).
fn glints(out: &mut Vec<Dab>, l: &Layout, drawing: i64) {
    let k = l.h.min(l.w * 1.7);
    for i in 0..16 {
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
            0.0032 * k * (1.0 + depth),
            [0.95, 0.84, 0.58],
            a * 0.6,
            s,
            1.0,
        );
    }
}

/// The naturalist's howl, from among the few of the crowd sunk behind the boulders in the moon's road
/// (ground.wgsl's `crowd`: keep the two in step); the naturalist is one of the heads, not a figure apart.
fn naturalist(out: &mut Vec<Dab>, l: &Layout, night: &Night, k: f32) {
    let x = l.moon[0] - if l.wide { 0.07 * l.w } else { 0.12 * l.w };
    let mouth = [x + 0.012 * k, l.near - 0.04 * k];
    let pitch = |p: f32| l.pitch_y(p);
    ribbon(
        out,
        &night.naturalist,
        mouth,
        1.0,
        l,
        &pitch,
        HUMAN,
        0.006 * k,
        9.0,
    );
}

/// The pack across: as many as have come out to listen, small on the far shore under the trees, facing
/// the lake; those answering throw their heads back, and their howls drift over the water toward the
/// crowd, doubled in it.
fn far_pack(s: &mut Strokes, night: &Night, l: &Layout, k: f32, drawing: i64) {
    let n = (night.listening.ceil() as usize).min(crate::pack::FAR);
    let pitch = |p: f32| l.pitch_y(p);
    // (smaller on a tall glass, where the far shore lies behind the point; drawn a little in from the
    // spit's middle, so the last of them keeps its tail in the picture)
    let len = if l.wide { 0.145 } else { 0.085 } * k;
    let spread = if l.wide { 0.055 } else { 0.06 };
    let mid = l.far[0] - if l.wide { 0.04 } else { 0.03 } * l.w;
    // (while they answer, those not howling this moment keep their heads well up, listening to each other)
    let answering =
        matches!(night.phase, Phase::Heard { answer, .. } if answer != crate::pack::Answer::None);
    for i in 0..n {
        let f = i as f32;
        let a = (night.listening - f).clamp(0.0, 1.0);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = mid + side * (f * 0.5).ceil() * spread * l.w;
        let foot = [x, l.far[1] + 0.008 * k * (f % 3.0)];
        let voice = night.far.get(i).map(|(v, _)| v);
        let lift = voice
            .map_or(0.0, |v| v.level)
            .max(if answering { 0.7 } else { 0.0 });
        let pose = Pose {
            lift,
            gait: 0.0,
            face: -1.0,
        };
        let coat = Coat {
            pigment: None,
            light: 0.9,
        };
        let seed = 50.0 + f * 2.3 + (drawing % 5) as f32 * 0.11;
        let tip = wolf(s, foot, len, pose, coat, a, seed);
        if let Some(v) = voice.filter(|v| v.trail()) {
            let pts = ribbon_pts(v, tip, -1.0, l, &pitch, FAR_BLUE, 0.013 * k, 20.0 + f);
            trail(&mut s.paint, &pts, 20.0 + f, 0.0);
            reflect(&mut s.paint, &pts, l, 30.0 + f);
        }
    }
}

/// Every figure of this frame of the night.
pub fn paint(s: &mut Strokes, night: &Night, l: &Layout, drawing: i64, motion: bool) {
    s.clear();
    // (the heat gun goes harder over the frame where the answer comes: the night before it runs into it)
    if let Phase::Heard { at, .. } = night.phase {
        if night.t - at < 0.8 {
            s.heat = 2.2;
        }
    }
    glints(&mut s.paint, l, if motion { drawing } else { 0 });
    let k = l.h.min(l.w * 1.7);
    let pitch = |p: f32| l.pitch_y(p);
    let width = 0.0105 * k;
    far_pack(s, night, l, k, drawing);
    let mut order: Vec<usize> = (0..night.wolves.len()).collect();
    // the back row first; on a phone alone, its own wolf last of all, in front
    let mine = |i: usize| !l.wide && night.wolves[i].who == Who::Here;
    order.sort_by_key(|&i| (mine(i), night.wolves[i].number.is_multiple_of(2)));
    let alone = order.iter().any(|&i| mine(i));
    let mut muzzles = Vec::with_capacity(order.len());
    let mut marks = Vec::with_capacity(order.len());
    for (k2, &i) in order.iter().enumerate() {
        let w = &night.wolves[i];
        let row = (k2 % 2) as u8;
        let (foot, len) = if mine(i) {
            l.own()
        } else if alone {
            // (the place's wolves stand back along the point, clear of yours)
            l.stand(0.6 + 0.5 * w.spot, row)
        } else {
            l.stand(w.spot, row)
        };
        let walking = (w.goal - w.spot).abs() > 0.004 || w.here < 1.0;
        let gait = if walking { drawing as f32 * 1.3 } else { 0.0 };
        let pigment = (w.who != Who::Place).then(|| layout::pigment(w.number));
        let a = w.here.clamp(0.0, 1.0);
        // (repainted each frame, never quite the same: the strokes' hairs fall anew)
        let seed = w.number as f32 * 3.7 + i as f32 * 0.31 + (drawing % 7) as f32 * 0.013;
        let pose = Pose {
            lift: w.voice.level,
            gait,
            face: 1.0,
        };
        let coat = Coat {
            pigment,
            light: 0.6 + 0.4 * w.voice.level,
        };
        let tip = wolf(s, foot, len, pose, coat, a, seed);
        let voice_c = pigment.unwrap_or(BONE);
        muzzles.push((i, tip, voice_c, a));
        if let Some(p) = pigment {
            let at = [foot[0] - 0.12 * len, foot[1] - 1.02 * len];
            marks.push((at, p, w.number, a, seed));
        }
    }
    for (i, tip, c, a) in muzzles {
        let v = &night.wolves[i].voice;
        if a > 0.05 && v.trail() {
            ribbon(
                &mut s.paint,
                v,
                tip,
                1.0,
                l,
                &pitch,
                c,
                width,
                i as f32 * 1.9,
            );
        }
    }
    for (at, p, n, a, seed) in marks {
        mark(s, at, 0.03 * k, p, n, a, seed);
    }
    naturalist(&mut s.paint, l, night, k);
}
