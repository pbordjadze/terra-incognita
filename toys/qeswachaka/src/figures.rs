//! The moved pieces, posed afresh for each exposure: the six cables as twisted cords, the handrails' ties,
//! the floor's mat of sticks, the carrier (a plasticine puppet on a wire armature, posed a little at a time),
//! his bundle, the bundles already carried across, and the ichu on the slopes nearest the bridge, which the
//! animator bends as a gust passes. Every one is a moved piece: it boils, and the key lamp throws its shadow.

use crate::bridge::{add, norm, scale, sub, Bridge, CABLES, FLOOR, N, SLACK_MAX, SPAN};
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

/// The cables, their ties and the mat.
pub fn bridge(out: &mut Vec<Blob>, b: &Bridge, month: u32) {
    let c = rope(month);
    for k in 0..CABLES {
        let r = if k >= 4 { 0.07 } else { 0.075 };
        let (_, strain) = b.strain(usize::from(k >= 4));
        for i in 0..N - 1 {
            if !b.whole[k][i] {
                continue;
            }
            let (p, q) = (b.nodes[k][i].p, b.nodes[k][i + 1].p);
            let s = (i * 7 + k * 31) as f32;
            out.push(Blob::new(p, r, q, r, c, Mat::Cord, s).moved());
            // a cable hauled near what it holds frays: fibres start out of the braid
            let fray = b.pull[k][i] / b.strength();
            if fray > 0.72 && strain > 0.72 {
                hairs(out, p, q, fray, c, s);
            }
        }
    }
    // each cable runs on past the lip to its anchor: the floor's round the beam, the handrails' to their posts
    for k in 0..CABLES {
        for (i, dir) in [(0usize, -1.0), (N - 1, 1.0)] {
            if !b.whole[k][i.min(N - 2)] {
                continue;
            }
            let p = b.nodes[k][i].p;
            let q = if k >= 4 {
                [p[0] + dir * 1.9, 1.15, p[2] * 1.3]
            } else {
                [p[0] + dir * 1.6, -0.05, p[2] * 1.6]
            };
            out.push(Blob::new(p, 0.075, q, 0.08, c, Mat::Cord, k as f32).moved());
            if i == 0 {
                wraps(out, b, k, q, c);
            }
        }
    }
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

/// Fibres starting out of an overstrained link.
fn hairs(out: &mut Vec<Blob>, p: [f64; 3], q: [f64; 3], fray: f64, c: [f32; 3], s: f32) {
    let mut r = Rng::new(s as u64 + 3);
    let n = ((fray - 0.7) * 20.0).clamp(1.0, 6.0) as usize;
    for _ in 0..n {
        let t = r.next();
        let a = add(p, scale(sub(q, p), t));
        let d = [r.signed() * 0.08, r.next() * 0.12, r.signed() * 0.08];
        out.push(Blob::new(a, 0.01, add(a, d), 0.006, c, Mat::Cord, s).moved());
    }
}

/// The carrier: a plasticine puppet on a wire armature. He faces the near bank (toward -x).
pub fn walker(out: &mut Vec<Blob>, w: &Walker, b: &Bridge, drawing: i64) {
    let f = w.feet(b);
    let lean = w.lean;
    let up = [0.0, lean.cos(), lean.sin()];
    let fwd = [-1.0, 0.0, 0.0];
    let side = [0.0, -lean.sin(), lean.cos()];
    let sat = matches!(w.state, State::Clinging);
    let crouch = if sat { 1.0 } else { w.crouch };
    let hip_h = if sat { 0.22 } else { 0.86 - 0.32 * crouch };
    // a footfall squashes him a little, as an animator would press the clay (cartoon timing in plasticine)
    let ph = w.stride * std::f64::consts::TAU;
    let walking = w.state == State::Crossing && !w.held || w.state == State::Coming;
    let bob = if walking {
        0.03 * (2.0 * ph).cos()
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
    arms(out, w, b, chest, side, s);
    if w.laden {
        let back = add(chest, add(scale(fwd, -0.3), scale(up, -0.05)));
        bundle(out, back, w.load_kg, s);
    }
}

/// His arms: each hand on the handrail at his side when it is in reach, else reaching out.
fn arms(out: &mut Vec<Blob>, w: &Walker, b: &Bridge, chest: [f64; 3], side: [f64; 3], s: f32) {
    let poncho = [0.62, 0.16, 0.14];
    let skin = [0.56, 0.38, 0.27];
    for (rail, sgn) in [(4usize, -1.0), (5, 1.0)] {
        let sh = add(chest, scale(side, 0.2 * -sgn * -1.0));
        let sh = add(sh, scale(side, 0.0));
        let want = if w.on_bridge() {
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

/// The rope hauled in, wound round the near anchors: a turn more on the beam or the post for every 40 cm
/// hauled, so a haul shows where the finger is.
fn wraps(out: &mut Vec<Blob>, b: &Bridge, k: usize, end: [f64; 3], c: [f32; 3]) {
    let rail = k >= 4;
    let n = ((SLACK_MAX - b.slack[usize::from(rail)]) * 2.5)
        .round()
        .clamp(1.0, 12.0) as usize;
    const SIDES: usize = 8;
    for j in 0..n {
        let off = (j as f64 - (n - 1) as f64 * 0.5) * 0.075;
        let ring = |a: f64| {
            if rail {
                let r = 0.2;
                [
                    -1.9 + r * a.cos(),
                    1.0 - j as f64 * 0.075,
                    end[2].signum() * 0.9 + r * a.sin(),
                ]
            } else {
                let r = 0.35;
                [-1.6 + r * a.cos(), -0.15 + r * a.sin(), end[2] + off]
            }
        };
        for e in 0..SIDES {
            let a0 = e as f64 / SIDES as f64 * std::f64::consts::TAU;
            let a1 = (e + 1) as f64 / SIDES as f64 * std::f64::consts::TAU;
            out.push(
                Blob::new(
                    ring(a0),
                    0.05,
                    ring(a1),
                    0.05,
                    c,
                    Mat::Cord,
                    (j * 9 + e) as f32,
                )
                .moved(),
            );
        }
    }
}

/// The bundles carried across, piled on the near bank beside the path.
pub fn pile(out: &mut Vec<Blob>, n: u32) {
    // a heap beside the path: five on the ground, four on them, three, two, one
    const ROWS: [u32; 5] = [5, 4, 3, 2, 1];
    let mut i = 0;
    for (row, &k) in ROWS.iter().enumerate() {
        for c in 0..k {
            if i >= n {
                return;
            }
            let along = c as f64 - (k - 1) as f64 * 0.5;
            let at = [
                -1.6 + 0.05 * along,
                0.3 + row as f64 * 0.36,
                2.5 + 0.6 * along + row as f64 * 0.03,
            ];
            bundle(out, at, 0.0, i as f32 * 3.0);
            i += 1;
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
                let s = w - 0.5 + k as f64 * 1.6 + r.next();
                let p = [xr + side * s, ground(s, w, z) - 0.1, z + r.signed() * 0.5];
                let tall = 0.55 + 0.3 * r.next();
                let v = 0.85 + 0.3 * r.next() as f32;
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
