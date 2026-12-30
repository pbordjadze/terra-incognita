//! A crane going up, drawn as the animator in-betweens it rather than cut from standing to flying: it raises
//! its wings first ("in a sort of lazy flap, almost like a yawn", SOURCES.md), crouches, runs a few steps on
//! the water with the wings beating, and climbs on its first full wingbeats with the legs left hanging; only
//! then is it a `Flier`, on the very wingbeat it had reached, its legs drawn up behind it over the next
//! second. The roost's own lift in a wave a little after one another; a few of them, and a person's crane
//! (the reader's with its mate), circle back and come down again a few seconds later, so the river is never
//! left empty while the morning lasts.

use crate::body::{mix2, smooth, Pose, Wing, FOLDED, RAISED, STAND};
use crate::dawn::{Flier, FLIERS};
use crate::roost::{Air, Crane, Roost, Who, OUT_AT};
use std::f32::consts::{PI, TAU};

/// How long it takes from the first raise of the wings to flying (s).
pub const RISE: f32 = 1.4;
/// The wings beat this often going up (Hz), from this far into the rise (s).
const BEAT: f32 = 3.0;
const BEAT_FROM: f32 = 0.28;
/// How high its feet are once it flies (m), so the flier is drawn on from the same place.
pub const UP: f32 = 0.7;
/// The hip's height standing (m; `body::standing`).
const HIP: f32 = 0.62;
/// A person's crane comes back down this long after it went (s).
pub const BACK: f32 = 4.5;
/// The reader's comes back after this long (s), having circled out over the river and back in sight, and
/// glides in from this high (m) over this long (s), low and close, in sight the whole way.
pub const ME_BACK: f32 = 5.6;
const ME_GLIDE: (f32, f32) = (1.9, 3.0);

/// Crane `i` starts to go up `wait` seconds from now. A crane already going, or gone, is left as it is.
pub fn rise(r: &mut Roost, i: usize, go: f32, wait: f32) {
    let t = r.t as f32;
    let vz = if r.r.chance(0.7) {
        r.r.range(1.0, 4.0)
    } else {
        r.r.range(-0.6, 0.6)
    };
    let Some(c) = r.cranes.get_mut(i) else { return };
    if matches!(c.air, Air::Gone | Air::Rising { .. }) {
        return;
    }
    c.air = Air::Rising {
        from: t + wait.max(0.0),
        go,
        vz,
    };
    c.act = crate::roost::Act::Stand;
    c.at = 0.0;
    c.bout = 0;
    c.stick = None;
}

/// How fast it runs along the water at `u` through the rise (m/s).
fn run(u: f32) -> f32 {
    2.2 * smooth(0.2, 0.55, u)
}

/// A crane not on the ground, a step: one going up runs on and then flies; one gone may come back.
pub fn aloft(r: &mut Roost, i: usize, dt: f32) {
    let t = r.t as f32;
    let c = &mut r.cranes[i];
    match c.air {
        Air::Rising { from, go, vz } => {
            let u = (t - from) / RISE;
            if u > 0.0 {
                c.x += c.face * run(u) * dt;
            }
            if u >= 1.0 {
                fly_off(r, i, go, vz);
            }
        }
        Air::Gone if c.back_at >= 0.0 && t >= c.back_at => {
            c.back_at = -1.0;
            if r.t >= OUT_AT - 7.0 || c.aside {
                return;
            }
            let who = c.who;
            c.x = c.to[0];
            c.z = c.to[1];
            c.act = crate::roost::Act::Stand;
            c.at = 0.0;
            let (h, long) = if who == Who::Me {
                ME_GLIDE
            } else {
                (r.r.range(8.0, 14.0), 4.0)
            };
            r.cranes[i].air = Air::Landing {
                h,
                from: t,
                at: t + long,
            };
            if who != Who::Wild {
                // the same crane, coming round: the one flying off is it
                r.fliers.retain(|f| f.who != who);
            }
        }
        _ => {}
    }
}

/// The rise done: the crane is a flier now, at its feet's height and on its wingbeat.
fn fly_off(r: &mut Roost, i: usize, go: f32, vz: f32) {
    let vx = r.r.range(1.6, 2.6);
    let vy = r.r.range(1.6, 2.6) * go;
    let room = r.fliers.len() < FLIERS;
    let c = &mut r.cranes[i];
    c.air = Air::Gone;
    let f = Flier {
        p: [c.x, HIP + UP, c.z],
        v: [c.face * vx, vy, vz],
        beat: ((RISE - BEAT_FROM) * BEAT).fract(),
        age: 0.0,
        landing: false,
        who: c.who,
    };
    if room {
        r.fliers.push(f);
    }
}

/// How far through its rise a crane is (0 standing .. 1 flying), at the roost's time `t`; None if it isn't.
pub fn progress(c: &Crane, t: f32) -> Option<f32> {
    match c.air {
        Air::Rising { from, .. } => Some(((t - from) / RISE).clamp(0.0, 1.0)),
        _ => None,
    }
}

/// The wings beating going up, as the flier beats them (`body::flying`), `s` seconds into the rise.
fn beating(s: f32) -> Wing {
    let ph = TAU * (s - BEAT_FROM).max(0.0) * BEAT;
    let arm = PI * 0.5 - PI * (0.5 - 0.5 * ph.cos());
    Wing {
        arm,
        bend: 0.2,
        open: 1.0,
        fore: 0.45 + 0.55 * arm.sin().abs(),
    }
}

/// The drawing of a crane `u` through its rise.
pub fn pose(u: f32) -> Pose {
    let u = u.clamp(0.0, 1.0);
    let s = u * RISE;
    let crouch = smooth(0.0, 0.2, u) * (1.0 - smooth(0.25, 0.5, u));
    let low = smooth(0.0, 0.2, u);
    let out = smooth(0.2, 0.42, u);
    let climb = smooth(0.58, 1.0, u);
    let running = smooth(0.18, 0.3, u) * (1.0 - smooth(0.6, 0.8, u));
    let mut p = STAND;
    // the neck reaching forward and down, then out level as it flies
    p.head = mix2(STAND.head, [0.48, 0.8], low);
    p.head = mix2(p.head, [0.56, 0.84], out);
    p.head = mix2(p.head, [0.62, HIP + 0.05], climb);
    p.bend = mix2(STAND.bend, [0.34, 0.84], low);
    p.bend = mix2(p.bend, [0.36, 0.74], climb);
    p.bill = -0.22 - 0.15 * low + 0.25 * out + 0.04 * climb;
    p.sink = 0.13 * crouch;
    p.tilt = -0.22 * crouch - 0.12 * running - 0.04 * climb;
    // skimming the water, then up on the wingbeats
    p.lift = 0.1 * smooth(0.3, 0.6, u) + (UP - 0.1) * climb * climb;
    p.dangle = smooth(0.5, 0.95, u);
    // its feet slapping the water, a step at each half wingbeat
    p.raise_foot = running * 0.15 * (TAU * 4.0 * s).sin().max(0.0);
    // the wings: raised first, then beating
    let opening = crate::body::wing_lerp(FOLDED, RAISED, smooth(0.0, 0.2, u));
    let k = smooth(0.18, 0.24, u);
    p.wing = Some(crate::body::wing_lerp(opening, beating(s), k));
    p
}

/// Whether its feet are on the water at `u` (for the spray): running, the near foot down.
pub fn splashing(u: f32) -> bool {
    (0.22..0.62).contains(&u) && (TAU * 4.0 * u * RISE).sin() < 0.2
}

/// Where a crane gliding in is, `k` (0..1) through its glide from `h` m up: (height, across). It comes from
/// behind it and down, flattening out over the water; the reader's comes in close (a fifth of its distance
/// behind, not six metres, which near the blind is off the glass).
pub fn gliding(c: &Crane, h: f32, k: f32) -> (f32, f32) {
    let m = 1.0 - k;
    let back = if c.who == Who::Me { 0.2 * c.z } else { 6.0 };
    (h * m * m, c.x - c.face * back * m * m.sqrt())
}

/// Where the reader's crane is making for, `u` (0..1) through its flight: out over the river a few lengths
/// and round, in sight, and back to where its glide in begins (the flier is drawn about its middle, 0.6 m
/// over the glide's feet).
fn circling(home: [f32; 2], face: f32, u: f32) -> [f32; 3] {
    let u = u.clamp(0.0, 1.0);
    let k = (PI * u).sin();
    let z = home[1];
    let x = home[0] - face * 0.2 * z + face * 1.1 * (TAU * u).sin();
    [x, ME_GLIDE.0 + 0.6 + 1.2 * k, z + 5.0 * k]
}

/// The reader's crane in the air after it went up at dawn: steered round its circle so it stays in sight.
pub fn steer(f: &mut Flier, home: [f32; 2], face: f32, u: f32, dt: f32) {
    let ahead = 0.12;
    let span = ME_BACK - RISE;
    let t = circling(home, face, u + ahead);
    let mut want = [0.0; 3];
    for k in 0..3 {
        want[k] = (t[k] - f.p[k]) / (ahead * span);
    }
    let speed = (want[0].powi(2) + want[1].powi(2) + want[2].powi(2)).sqrt();
    let cap = if speed > 6.0 { 6.0 / speed } else { 1.0 };
    let pull = (6.0 * dt).min(1.0);
    for k in 0..3 {
        f.v[k] += (want[k] * cap - f.v[k]) * pull;
    }
}
