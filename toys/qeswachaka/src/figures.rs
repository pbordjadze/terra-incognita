//! The moved pieces, posed afresh for each exposure: the six cables as twisted cords, the handrails' ties,
//! the floor's mat of sticks, the carrier (a plasticine puppet on a wire armature, posed a little at a time),
//! his bundle, the bundles already carried across, and the ichu on the slopes nearest the bridge, which the
//! animator bends as a gust passes. Every one is a moved piece: it boils, and the key lamp throws its shadow.

use crate::bridge::{
    add, norm, scale, sub, Bridge, CABLES, FLOOR, N, SLACK_MAX, SLACK_MIN, SPAN, Z,
};
use crate::clay::{Blob, Mat};
use crate::go::{Go, FRONT};

use crate::set::{ground, lip, river_x, Rng};
use crate::walker::{Fall, State, Walker};

/// The grass of the cables by the months since it was cut: green-gold new, straw, then grey.
pub fn rope(month: u32) -> [f32; 3] {
    let k = (month as f32 / 11.0).clamp(0.0, 1.0);
    let new = [0.74, 0.70, 0.36];
    let mid = [0.80, 0.66, 0.40];
    let old = [0.56, 0.52, 0.46];
    let (a, b, t) = if k < 0.5 {
        (new, mid, k * 2.0)
    } else {
        (mid, old, k * 2.0 - 2.0 * 0.5)
    };
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The cables, their ties and the mat. A cable hauled near what its grass holds shows it: it thins as it
/// stretches, its strands go pale where they open, it thrums (the animator nudges it a little each
/// exposure, more the harder it pulls), and fibres start out of the braid.
pub fn bridge(out: &mut Vec<Blob>, b: &Bridge, month: u32, drawing: i64, hand: &Hand) {
    let c = rope(month);
    let mut r = Rng::new(drawing as u64 ^ 0x7e45);
    for k in 0..CABLES {
        let r0 = if k >= 4 { 0.07 } else { 0.075 };
        let most = b.pull[k].iter().fold(0.0f64, |a, &p| a.max(p));
        let t = strained(most / b.strength());
        let cc = mix(c, PALE, (t * 0.85) as f32);
        let rad = r0 * (1.0 - 0.3 * t);
        let thrum = 0.06 * t * t;
        let mut prev = b.nodes[k][0].p;
        for i in 0..N - 1 {
            let mut q = b.nodes[k][i + 1].p;
            if i + 1 < N - 1 {
                let env = (std::f64::consts::PI * (i + 1) as f64 / (N - 1) as f64).sin();
                q[1] += thrum * env * r.signed();
                q[2] += thrum * env * r.signed();
            }
            let p = prev;
            prev = q;
            if !b.whole[k][i] {
                continue;
            }
            let s = (i * 7 + k * 31) as f32;
            out.push(Blob::new(p, rad, q, rad, cc, Mat::Cord, s).moved());
            // fibres start out of the braid where it pulls nearly all the grass holds
            let fray = b.pull[k][i] / b.strength();
            if fray > 0.62 {
                hairs(out, p, q, fray, cc, s + (drawing % 7) as f32);
            }
        }
    }
    // the far bank: each cable runs on past the lip to its beam or posts
    for k in 0..CABLES {
        if !b.whole[k][N - 2] {
            continue;
        }
        let p = b.nodes[k][N - 1].p;
        let q = if k >= 4 {
            [p[0] + 1.9, 1.15, p[2] * 1.3]
        } else {
            [p[0] + 1.6, -0.05, p[2] * 1.6]
        };
        out.push(Blob::new(p, 0.075, q, 0.08, c, Mat::Cord, k as f32).moved());
    }
    anchors(out, b, c, drawing, hand);
    let tie = [c[0] * 0.92, c[1] * 0.9, c[2] * 0.85];
    for (rail, floor) in [(4usize, 0usize), (5, 3)] {
        for i in 1..N - 1 {
            if !b.rules.ties {
                break;
            }
            let (p, q) = (b.nodes[rail][i].p, b.nodes[floor][i].p);
            out.push(Blob::new(p, 0.022, q, 0.022, tie, Mat::Cord, i as f32).moved());
            // the side's woven net: a diagonal to the next tie
            if i + 1 < N - 1 {
                let q2 = b.nodes[floor][i + 1].p;
                out.push(Blob::new(p, 0.015, q2, 0.015, tie, Mat::Cord, i as f32 + 0.5).moved());
            }
        }
    }
    // the mat: sticks laid across the floor cables
    let stick = [0.46, 0.33, 0.2];
    let mut x = 0.4;
    while x < SPAN - 0.4 {
        let (p, q) = (b.at(FLOOR[0], x), b.at(FLOOR[3], x));
        let lift = [0.0, 0.06, 0.0];
        out.push(
            Blob::new(
                add(p, lift),
                0.03,
                add(q, lift),
                0.03,
                stick,
                Mat::Clay,
                x as f32,
            )
            .moved(),
        );
        x += 0.42;
    }
}

/// Bleached grass: a braid's strands opened by a hard pull.
const PALE: [f32; 3] = [0.97, 0.93, 0.8];

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// How much a pull (of what the grass holds) shows: nothing at a new bridge's ordinary pull, all of it as
/// the cable is about to part.
pub fn strained(k: f64) -> f64 {
    ((k - 0.42) / 0.5).clamp(0.0, 1.0)
}

/// Across the bank, where each anchor stone sits: the floor's in the middle of the path's end, the
/// handrails' either side of it.
pub const STONE_Z: [f64; 3] = [0.0, -0.95, 0.95];

/// An anchor stone (0 the floor's, 1 and 2 the handrails'): where it is for a haul (hauled in, it has been
/// dragged back from the lip), and its radius.
pub fn stone(slack: f64, which: usize) -> ([f64; 3], f64) {
    let k = ((SLACK_MAX - slack) / (SLACK_MAX - SLACK_MIN)).clamp(0.0, 1.0);
    let x = -1.45 - 1.3 * k;
    let r = if which == 0 { 0.36 } else { 0.3 };
    let z = STONE_Z[which.min(2)];
    let y = ground((x - river_x(z)).abs(), lip(z), z) + r * 0.55;
    ([x, y, z], r)
}

/// What the reader's hand is doing to the anchor stones this drawing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    /// rocks them a little, to say they move (0 none)
    pub beckon: f64,
    /// a touch that missed them, seconds ago: all three hop, to say "these" (None: none lately)
    pub missed: Option<f64>,
    /// the stone a finger has hold of (lifted a little off the earth)
    pub grip: Option<usize>,
    /// the stone whose cable parted, and how long ago (s): it was hauled too far for its grass
    pub burst: Option<(usize, f64)>,
}

/// The stone each cable is lashed round (0 the floor's, 1 and 2 the handrails').
pub fn stone_of(cable: usize) -> usize {
    match cable {
        4 => 1,
        5 => 2,
        _ => 0,
    }
}

/// The near bank's anchor stones and the ropes lashed round them: each a rough grey boulder dragged back
/// from the lip (two ridges of pushed earth along its track), leaning toward the gorge and shaking as its
/// cables pull nearer what they hold.
fn anchors(out: &mut Vec<Blob>, b: &Bridge, c: [f32; 3], drawing: i64, hand: &Hand) {
    let mut r = Rng::new(drawing as u64 ^ 0xa4c5);
    let rock = hand.beckon * 0.07 * (drawing as f64 * 1.9).sin();
    let hop = hand.missed.filter(|&a| a < 0.7).map_or(0.0, |a| {
        0.14 * (std::f64::consts::PI * a / 0.35).sin().abs()
    });
    for which in 0..3 {
        let g = usize::from(which > 0);
        let (mut at, rad) = stone(b.slack[g], which);
        let (_, k) = b.strain(g);
        let t = strained(k);
        let mut lean = 0.06 + 0.14 * t + rock;
        let shake = 0.035 * t * t;
        at = [
            at[0] + shake * r.signed(),
            at[1] + hop,
            at[2] + shake * r.signed(),
        ];
        if hand.grip == Some(which) {
            at[1] += 0.07;
            lean -= 0.05;
        }
        let burst = hand.burst.filter(|&(s, _)| s == which).map(|(_, a)| a);
        if let Some(a) = burst {
            // the pull let go all at once: the stone kicks back from the lip and settles tipped
            let kick = 1.0 - (-a * 7.0).exp();
            at[0] -= 0.28 * kick;
            lean = -0.12 * kick + 0.1 * (-a * 5.0).exp() * (a * 30.0).sin();
        }
        boulder(out, at, rad, lean, which);
        earth(out, at, rad);
        let mut cc = mix(c, PALE, (t * 0.85) as f32);
        if burst.is_some() {
            cc = mix(c, PALE, 0.9);
        }
        lashing(out, at, rad, lean, cc, burst.is_some());
        if let Some(a) = burst {
            frayed(out, [at[0] + rad * 0.9, at[1] + 0.05, at[2]], a, drawing);
        }
        // each of its cables from the lip to the stone's gorge side
        let cables: &[usize] = match which {
            0 => &FLOOR,
            1 => &[4],
            _ => &[5],
        };
        for &k in cables {
            if !b.whole[k][0] {
                continue;
            }
            let p = b.nodes[k][0].p;
            let lip_pt = [p[0] - 0.5, p[1] - 0.05, p[2] * 0.9];
            let q = [
                at[0] + rad * 0.9 + lean * 0.5,
                at[1] + 0.05,
                at[2] + (Z[k] - at[2]) * 0.3,
            ];
            out.push(Blob::new(p, 0.075, lip_pt, 0.075, cc, Mat::Cord, k as f32).moved());
            out.push(Blob::new(lip_pt, 0.075, q, 0.08, cc, Mat::Cord, k as f32 + 0.5).moved());
        }
    }
}

/// A field boulder of rough grey stone: a body and the knobs and edges that keep it from being round.
fn boulder(out: &mut Vec<Blob>, at: [f64; 3], rad: f64, lean: f64, which: usize) {
    let s = 60.0 + which as f32 * 7.0;
    let grey = [[0.56, 0.55, 0.52], [0.5, 0.5, 0.48], [0.6, 0.58, 0.54]][which.min(2)];
    let top = [at[0] + lean, at[1] + rad * 0.35, at[2]];
    let foot = [at[0], at[1] - rad * 0.25, at[2]];
    out.push(Blob::new(foot, rad, top, rad * 0.78, grey, Mat::Stone, s).moved());
    let mut r = Rng::new(0x5701 + which as u64);
    for k in 0..4 {
        let a = r.unit() * std::f64::consts::TAU;
        let up = 0.1 + 0.45 * r.unit();
        let p = [
            at[0] + lean * up + a.cos() * rad * 0.55,
            at[1] - rad * 0.1 + rad * up,
            at[2] + a.sin() * rad * 0.55,
        ];
        let v = 0.92 + 0.12 * r.unit() as f32;
        let c = [grey[0] * v, grey[1] * v, grey[2] * v * 0.98];
        out.push(
            Blob::ball(
                p,
                rad * (0.42 + 0.18 * r.unit()),
                c,
                Mat::Stone,
                s + 1.0 + k as f32,
            )
            .moved(),
        );
    }
    // a patch of pale lichen on its crown
    out.push(
        Blob::ball(
            [top[0] - rad * 0.2, top[1] + rad * 0.45, top[2] - rad * 0.25],
            rad * 0.22,
            [0.72, 0.74, 0.6],
            Mat::Stone,
            s + 9.0,
        )
        .moved(),
    );
}

/// The earth pushed up either side of the track a stone was dragged along.
fn earth(out: &mut Vec<Blob>, at: [f64; 3], rad: f64) {
    let earth = [0.5, 0.39, 0.26];
    for side in [-1.0, 1.0] {
        let z = at[2] + side * rad * 0.9;
        let from = [
            -1.35,
            ground((-1.35 - river_x(z)).abs(), lip(z), z) - 0.02,
            z,
        ];
        let to = [at[0] - rad * 0.2, at[1] - rad * 0.55, z];
        if from[0] - to[0] > 0.1 {
            out.push(Blob::new(
                from,
                0.05,
                to,
                0.08,
                earth,
                Mat::Clay,
                70.0 + side as f32,
            ));
        }
    }
}

/// The ropes lashed round a stone: two turns, the strands standing out of them where it has parted.
fn lashing(out: &mut Vec<Blob>, at: [f64; 3], rad: f64, lean: f64, cc: [f32; 3], torn: bool) {
    for (j, h) in [-0.04, 0.09].into_iter().enumerate() {
        let y = at[1] + h;
        let rr = rad * (1.0 - h.abs() * 0.6) + 0.025;
        const SIDES: usize = 10;
        for e in 0..SIDES {
            let a0 = e as f64 / SIDES as f64 * std::f64::consts::TAU;
            let a1 = (e + 1) as f64 / SIDES as f64 * std::f64::consts::TAU;
            let x0 = at[0] + lean * (h / rad + 0.3);
            let p = [x0 + rr * a0.cos(), y, at[2] + rr * a0.sin()];
            let q = [x0 + rr * a1.cos(), y, at[2] + rr * a1.sin()];
            out.push(Blob::new(p, 0.04, q, 0.04, cc, Mat::Cord, (j * 13 + e) as f32).moved());
            if torn && e % 2 == 0 {
                hairs(out, p, q, 0.9, cc, (j * 13 + e) as f32);
            }
        }
    }
}

/// Where a cable parted at its stone: the grass bursting out of the lashing in a flash of pale fibres that
/// fly out and then droop, a puff of the stone's dust, and the torn end left lying frayed.
fn frayed(out: &mut Vec<Blob>, at: [f64; 3], age: f64, drawing: i64) {
    let mut r = Rng::new(0xf7a);
    let fly = (age / 0.35).min(1.0);
    let droop = (age - 0.3).clamp(0.0, 1.5);
    for _ in 0..30 {
        let a = r.unit() * std::f64::consts::TAU;
        let up = r.signed();
        let long = (0.35 + 0.6 * r.unit()) * fly;
        let d = [
            a.cos() * long * 0.8 + 0.3 * long,
            up * long * 0.7 - droop * 0.35 * long,
            a.sin() * long,
        ];
        let c = if age < 0.25 { [1.0, 0.97, 0.86] } else { PALE };
        out.push(Blob::new(at, 0.016, add(at, d), 0.006, c, Mat::Cord, 3.0).moved());
    }
    if age < 1.2 {
        let mut w = Rng::new(drawing as u64 ^ 0xd5);
        let k = age / 1.2;
        for i in 0..7 {
            let a = i as f64 / 7.0 * std::f64::consts::TAU;
            let d = [a.cos(), 0.25 + 0.05 * w.signed(), a.sin()];
            let p = add([at[0] - 0.4, at[1] - 0.2, at[2]], scale(d, 0.3 + 0.9 * k));
            let q = add(p, scale(d, 0.3 + 0.3 * k));
            let rad = 0.06 * (1.0 - 0.6 * k);
            out.push(
                Blob::new(
                    p,
                    rad,
                    q,
                    rad * 0.3,
                    [0.9, 0.82, 0.68],
                    Mat::Cotton,
                    i as f32,
                )
                .moved(),
            );
        }
    }
}

/// Fibres starting out of an overstrained link.
fn hairs(out: &mut Vec<Blob>, p: [f64; 3], q: [f64; 3], fray: f64, c: [f32; 3], s: f32) {
    let mut r = Rng::new(s as u64 + 3);
    let n = ((fray - 0.6) * 24.0).clamp(1.0, 9.0) as usize;
    let long = 0.08 + 0.25 * (fray - 0.6).max(0.0);
    for _ in 0..n {
        let t = r.unit();
        let a = add(p, scale(sub(q, p), t));
        let d = [r.signed() * long, r.unit() * long * 1.4, r.signed() * long];
        out.push(Blob::new(a, 0.01, add(a, d), 0.006, c, Mat::Cord, s).moved());
    }
}

/// The carrier: a plasticine puppet on a wire armature. He faces the near bank (toward -x).
pub fn walker(out: &mut Vec<Blob>, w: &Walker, b: &Bridge, drawing: i64) {
    let f = w.feet(b);
    // past what he can ride, he sways: the animator tips him further each drawing as his balance goes
    let unsure = if w.state == State::Crossing {
        ((w.trouble - 0.8) / 0.6)
            .clamp(0.0, 1.0)
            .max(1.0 - w.balance)
    } else {
        0.0
    };
    let lean = w.lean + unsure * 0.22 * (drawing as f64 * 1.7).sin();
    let up = [0.0, lean.cos(), lean.sin()];
    let fwd = [-1.0, 0.0, 0.0];
    let side = [0.0, -lean.sin(), lean.cos()];
    let sat = matches!(w.state, State::Clinging);
    let crouch = if sat { 1.0 } else { w.crouch };
    let hip_h = if sat { 0.22 } else { 0.86 - 0.32 * crouch };
    // a footfall squashes him a little, as an animator would press the clay (cartoon timing in plasticine)
    let ph = w.stride * std::f64::consts::TAU;
    let walking = w.state == State::Crossing && !w.waiting() || w.state == State::Coming;
    let bob = if walking {
        0.03 * (2.0 * ph).cos()
    } else if w.state == State::Arrived && w.since < 3.0 {
        // home: a little jump or two
        0.1 * (w.since * 6.0).sin().abs()
    } else {
        0.0
    };
    let hip = add(f, scale(up, hip_h + bob));
    let chest = add(
        hip,
        add(scale(up, 0.52 - 0.12 * crouch), scale(fwd, 0.14 * crouch)),
    );
    // a puppet's big head and cap, a caricature that reads from across the gorge
    let head = add(chest, scale(up, 0.31));
    let skin = [0.56, 0.38, 0.27];
    let poncho = [0.62, 0.16, 0.14];
    let trousers = [0.18, 0.17, 0.2];
    let s = (drawing % 97) as f32;
    // legs: thigh and shin each, the knee forward when bent, the stride when walking
    for (k, sgn) in [(0.0, 1.0), (0.5, -1.0)] {
        let swing = if walking {
            0.26 * (ph + k * std::f64::consts::TAU).sin()
        } else {
            0.0
        };
        let hipj = add(hip, scale(side, 0.1 * sgn));
        let foot = add(add(f, scale(side, 0.12 * sgn)), scale(fwd, swing));
        let bend = if sat { 0.42 } else { 0.08 + 0.32 * crouch };
        let knee = add(
            scale(add(hipj, foot), 0.5),
            add(scale(fwd, bend), [0.0, if sat { 0.25 } else { 0.0 }, 0.0]),
        );
        out.push(Blob::new(hipj, 0.085, knee, 0.075, trousers, Mat::Clay, s).moved());
        out.push(Blob::new(knee, 0.07, foot, 0.06, trousers, Mat::Clay, s + 1.0).moved());
        out.push(
            Blob::new(
                foot,
                0.055,
                add(foot, scale(fwd, 0.12)),
                0.05,
                [0.3, 0.22, 0.16],
                Mat::Clay,
                s,
            )
            .moved(),
        );
    }
    // the poncho over the body
    out.push(Blob::new(hip, 0.2, chest, 0.24, poncho, Mat::Clay, s + 2.0).moved());
    out.push(Blob::ball(add(chest, scale(up, 0.02)), 0.2, poncho, Mat::Clay, s + 3.0).moved());
    // head and his knitted cap
    out.push(Blob::ball(head, 0.16, skin, Mat::Clay, s + 4.0).moved());
    // a face toward the bank he is coming to: two pressed-in eyes and a nose pinched out
    for sgn in [-1.0, 1.0] {
        let eye = add(
            add(head, scale(fwd, 0.14)),
            add(scale(side, 0.06 * sgn), scale(up, 0.03)),
        );
        out.push(Blob::ball(eye, 0.026, [0.1, 0.07, 0.06], Mat::Clay, s + 20.0).moved());
    }
    let nose = add(add(head, scale(fwd, 0.16)), scale(up, -0.02));
    out.push(Blob::ball(nose, 0.04, [0.5, 0.32, 0.22], Mat::Clay, s + 21.0).moved());
    out.push(
        Blob::new(
            add(head, scale(up, 0.08)),
            0.155,
            add(head, scale(up, 0.27)),
            0.06,
            [0.85, 0.72, 0.3],
            Mat::Clay,
            s + 5.0,
        )
        .moved(),
    );
    arms(out, w, b, (chest, up, side), unsure, s);
    if w.laden {
        let back = add(chest, add(scale(fwd, -0.3), scale(up, -0.05)));
        bundle(out, back, w.load_kg, s);
    }
}

/// His arms: each hand on the handrail at his side when it is in reach, else reaching out.
/// Unsure of his footing and not held, he lets go to throw his arms out for balance; across, he raises
/// them.
fn arms(
    out: &mut Vec<Blob>,
    w: &Walker,
    b: &Bridge,
    (chest, up, side): ([f64; 3], [f64; 3], [f64; 3]),
    unsure: f64,
    s: f32,
) {
    let poncho = [0.62, 0.16, 0.14];
    let skin = [0.56, 0.38, 0.27];
    let glad = w.state == State::Arrived;
    let flail = unsure > 0.5 && !w.waiting();
    for (rail, sgn) in [(4usize, -1.0), (5, 1.0)] {
        let sh = add(chest, scale(side, 0.2 * sgn));
        let want = if glad {
            let wave = 0.08 * (w.since * 9.0 + sgn).sin();
            add(sh, add(scale(up, 0.6 + wave), scale(side, 0.25 * sgn)))
        } else if flail {
            let k = (s as f64 * 2.3 + sgn).sin();
            add(sh, add(scale(side, 0.62 * sgn), scale(up, 0.15 + 0.25 * k)))
        } else if w.on_bridge() {
            b.at(rail, (w.x - 0.25).clamp(0.0, SPAN))
        } else {
            add(sh, [0.0, -0.55, sgn * 0.15])
        };
        let d = sub(want, sh);
        let reach = norm(d).max(1e-6);
        let hand = if reach < 0.75 {
            want
        } else {
            add(sh, scale(d, 0.7 / reach))
        };
        let elbow = add(scale(add(sh, hand), 0.5), [0.0, -0.08, 0.0]);
        out.push(Blob::new(sh, 0.07, elbow, 0.06, poncho, Mat::Clay, s + 6.0).moved());
        out.push(Blob::new(elbow, 0.055, hand, 0.045, skin, Mat::Clay, s + 7.0).moved());
    }
}

/// A bundle in its carrying cloth: bigger for a heavier load, the cloth's woven bands.
pub fn bundle(out: &mut Vec<Blob>, at: [f64; 3], kg: f64, s: f32) {
    let r = 0.17 + 0.004 * kg;
    roll(out, at, [0.0, 0.0, 1.0], r, s);
    // the knot over the shoulder
    out.push(
        Blob::ball(
            add(at, [r * 0.5, r * 0.75, 0.0]),
            r * 0.3,
            STRIPES[0],
            Mat::Clay,
            s + 13.0,
        )
        .moved(),
    );
}

/// A load wrapped in a striped cloth, a roll of coloured bands along `axis` (a unit vector).
fn roll(out: &mut Vec<Blob>, at: [f64; 3], axis: [f64; 3], r: f64, s: f32) {
    let half = r * 1.0;
    let n = STRIPES.len() as f64;
    let thick = |t: f64| r * (1.0 - (t / half).powi(2) * 0.25);
    for (k, c) in STRIPES.iter().enumerate() {
        let a = -half + 2.0 * half * k as f64 / n;
        let b = -half + 2.0 * half * (k + 1) as f64 / n;
        out.push(
            Blob::new(
                add(at, scale(axis, a)),
                thick(a),
                add(at, scale(axis, b)),
                thick(b),
                *c,
                Mat::Clay,
                s + 8.0 + k as f32,
            )
            .moved(),
        );
    }
}

/// The cloth's bands, from one end of the roll to the other.
const STRIPES: [[f32; 3]; 5] = [
    [0.72, 0.18, 0.2],
    [0.88, 0.5, 0.16],
    [0.2, 0.45, 0.4],
    [0.88, 0.5, 0.16],
    [0.72, 0.18, 0.2],
];

/// The bundle going over, turning as it falls.
pub fn fall(out: &mut Vec<Blob>, f: &Fall, kg: f64) {
    let r = 0.17 + 0.004 * kg;
    let a = f.turn;
    let axis = [a.sin() * 0.6, a.cos() * 0.6, 0.8];
    roll(out, f.p, axis, r, 8.0);
    let ax = scale(axis, r);
    // the cloth's loose ends fly behind it
    if f.wet.is_none() {
        let tail = scale(f.v, -0.06);
        out.push(
            Blob::new(
                add(f.p, ax),
                r * 0.15,
                add(add(f.p, ax), tail),
                r * 0.05,
                STRIPES[0],
                Mat::Clay,
                11.0,
            )
            .moved(),
        );
    } else if let Some(w) = f.wet {
        // rings spread on the water where it went in
        let k = (w * 1.2).min(3.0);
        for i in 0..10 {
            let th = i as f64 / 10.0 * std::f64::consts::TAU;
            let p = add(
                f.p,
                [th.cos() * (0.5 + k), -0.25, th.sin() * (0.5 + k) - 1.6 * w],
            );
            out.push(
                Blob::ball(
                    p,
                    0.12 * (1.0 - k / 3.0) + 0.02,
                    [0.88, 0.92, 0.9],
                    Mat::Cellophane,
                    i as f32,
                )
                .moved(),
            );
        }
    }
}

/// The bundles carried across, piled on the near bank behind the stones: one more for every crossing made,
/// in two heaps of six either side of the path, three on the ground, two on them, one on top.
pub fn pile(out: &mut Vec<Blob>, n: u32) {
    const ROWS: [u32; 3] = [3, 2, 1];
    let mut i = 0;
    for heap in [-1.0, 1.0] {
        for (row, &k) in ROWS.iter().enumerate() {
            for c in 0..k {
                if i >= n {
                    return;
                }
                let along = c as f64 - (k - 1) as f64 * 0.5;
                let z = heap * 0.48 + 0.24 * along;
                let x = -3.3 - 0.08 * along;
                let g = ground((x - river_x(z)).abs(), lip(z), z);
                let at = [x, g + 0.12 + row as f64 * 0.21, z + row as f64 * 0.02];
                roll(out, at, [0.0, 0.0, 1.0], 0.12, i as f32 * 3.0);
                i += 1;
            }
        }
    }
}

/// The ichu on the slopes nearest the bridge, bent by the wind there now (the gust's front reaches the
/// upstream tufts first).
pub fn grass(out: &mut Vec<Blob>, go: &Go, t: f64, dry: f32, rules_wind: bool) {
    let mut r = Rng::new(0x1c4u64);
    let c0 = crate::set::straw(dry, &mut r);
    let mut z = -8.0;
    while z < 40.0 {
        let w = lip(z);
        let xr = river_x(z);
        let wind = if rules_wind {
            go.wind(t, z / FRONT)
        } else {
            0.0
        };
        for side in [-1.0, 1.0] {
            for k in 0..3 {
                let s = w - 0.5 + k as f64 * 1.6 + r.unit();
                let p = [xr + side * s, ground(s, w, z) - 0.1, z + r.signed() * 0.5];
                let tall = 0.55 + 0.3 * r.unit();
                let v = 0.85 + 0.3 * r.unit() as f32;
                // none right under the lens, where they'd stand as tall as the stones
                if p[0] < -0.6 && p[2].abs() < 4.0 {
                    continue;
                }
                let c = [c0[0] * v, c0[1] * v, c0[2] * v];
                for _ in 0..4 {
                    let bend = (wind * 0.045).clamp(-0.9, 0.9)
                        + 0.04 * (t * 3.0 + z).sin() * wind.abs().min(8.0) / 8.0;
                    let a = r.signed() * 0.4;
                    let top = [
                        p[0] + a * tall * 0.5,
                        p[1] + tall * (1.0 - bend.abs() * 0.4),
                        p[2] + (r.signed() * 0.3 - bend) * tall,
                    ];
                    out.push(
                        Blob::new(p, tall * 0.035, top, tall * 0.008, c, Mat::Clay, z as f32)
                            .moved(),
                    );
                }
            }
        }
        z += 1.5;
    }
}
