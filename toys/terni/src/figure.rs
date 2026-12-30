//! The two little players, as a child draws two children of Rome: their frames, poses, faces and the
//! mark each wears (`overlay.rs` says what each is doing; this draws it).

use crate::overlay::{pebble, Body, Pose};
use crate::pencil::Pencil;
use crate::scene::Layout;

/// The figure's frame this picture: how it bobs, leans, and where its joints are (heights, from its feet).
struct Frame {
    bob: f64,
    hem: f64,
    sh: [f64; 2],
    head: [f64; 2],
}

fn frame(pose: Pose, t: f64, seat: usize) -> Frame {
    let bob = match pose {
        Pose::Cheer => (t * 9.0).sin().abs() * 0.12,
        Pose::Rest { lively: true } | Pose::Point => (t * 4.0).sin() * 0.02,
        Pose::Think => (t * 1.5).sin() * 0.01,
        _ => 0.0,
    };
    let lean = match pose {
        Pose::Reach { u, .. } => 0.12 * u,
        Pose::Slump => -0.05,
        Pose::Point => 0.05,
        Pose::Think => 0.03 * (t * 0.8).sin(),
        _ => 0.0,
    };
    let neck = 0.76 + bob - if pose == Pose::Slump { 0.06 } else { 0.0 };
    Frame {
        bob,
        // the bottom player's tunic short and belted, the top one's to the shins
        hem: if seat == 0 { 0.34 } else { 0.2 } + bob,
        sh: [lean * 0.9, neck - 0.03],
        head: [lean * 1.2, neck + 0.14],
    }
}

/// A child's drawing of a child of Rome, pressed hard into the paper as children press: a tunic scribbled
/// in back and forth, stick legs with sandals, stick arms with round hands, a big round head. The bottom
/// player a boy in a short belted tunic and a felt cap; the top one a girl with curls, her tunic long.
pub(crate) fn figure(
    p: &mut Pencil,
    l: &Layout,
    b: &Body,
    pose: Pose,
    t: f64,
    moving: bool,
    seat: usize,
) {
    let f = frame(pose, t, seat);
    let (w, d) = (2.0, 0.85);
    let line = |p: &mut Pencil, pts: &[[f64; 2]], w: f64, d: f64| {
        let q: Vec<[f64; 2]> = pts.iter().map(|&v| b.at(v)).collect();
        p.path(&q, w, d);
    };
    // legs and sandals
    for s in [-1.0, 1.0] {
        let lift = if pose == Pose::Cheer {
            f.bob * 0.6
        } else {
            0.0
        };
        let tap = if pose == Pose::Point && s > 0.0 {
            ((t * 6.0).sin() * 0.02).max(0.0)
        } else {
            0.0
        };
        let top = [s * 0.06, f.hem];
        let knee = [
            s * 0.085 + if pose == Pose::Cheer { s * 0.04 } else { 0.0 },
            f.hem * 0.5 + f.bob * 0.3,
        ];
        let foot = [s * 0.1, lift + tap];
        line(p, &[top, knee, foot], w, d);
        line(
            p,
            &[
                [foot[0] - s * 0.01, foot[1]],
                [foot[0] + s * 0.08, foot[1] - 0.005],
            ],
            w * 1.2,
            d,
        );
        line(
            p,
            &[
                [foot[0] + s * 0.02, foot[1] + 0.04],
                [foot[0] + s * 0.05, foot[1] + 0.005],
            ],
            1.0,
            d * 0.7,
        );
    }
    // the tunic: its outline, and coloured in back and forth as a child fills a shape
    let half_top = 0.1;
    let half_hem = if seat == 0 { 0.16 } else { 0.14 };
    let (sh, hem) = (f.sh, f.hem);
    let edge = |v: f64, side: f64| {
        let x = sh[0] + (0.0 - sh[0]) * v;
        [
            x + side * (half_top + (half_hem - half_top) * v),
            sh[1] + (hem - sh[1]) * v,
        ]
    };
    tunic(p, b, &f, &edge, seat);
    // the head
    let hr = 0.13;
    p.circle(b.at(f.head), hr * b.tall, w, d);
    face(p, b, &f, pose, t, seat);
    // the seat's own mark, on the tunic
    chest(p, b, [f.sh[0] * 0.7, f.sh[1] - 0.13], moving, seat);
    arms(p, l, b, &f, pose, seat);
}

fn arms(p: &mut Pencil, l: &Layout, b: &Body, f: &Frame, pose: Pose, seat: usize) {
    let sh = f.sh;
    let bob = f.bob;
    let arm = |p: &mut Pencil, hand: [f64; 2], side: f64| {
        let s = [sh[0] + side * 0.09, sh[1] - 0.01];
        let mid = [
            (s[0] + hand[0]) * 0.5 + (hand[1] - s[1]) * 0.12 * side,
            (s[1] + hand[1]) * 0.5 - (hand[0] - s[0]) * 0.12 * side,
        ];
        let q: Vec<[f64; 2]> = [s, mid, hand].iter().map(|&v| b.at(v)).collect();
        p.layered(&q, 1.8, 0.85);
        let dir = (hand[1] - mid[1]).atan2(hand[0] - mid[0]);
        let open = !matches!(pose, Pose::Rest { .. } | Pose::Slump | Pose::Think);
        self::hand(p, b, hand, dir, open, side);
    };
    match pose {
        Pose::Cheer => {
            arm(p, [-0.3, 1.12 + bob], -1.0);
            arm(p, [0.3, 1.12 + bob], 1.0);
        }
        Pose::Slump => {
            arm(p, [-0.13, 0.36], -1.0);
            arm(p, [0.13, 0.36], 1.0);
        }
        Pose::Point => {
            arm(p, [-0.22, 0.44], -1.0);
            arm(p, [0.28, 1.05], 1.0);
        }
        Pose::Think => {
            arm(p, [-0.2, 0.42], -1.0);
            arm(p, [f.head[0] + 0.05, f.head[1] - 0.15], 1.0);
        }
        Pose::Rest { .. } => {
            arm(p, [-0.22, 0.42 + bob], -1.0);
            arm(p, [0.22, 0.42 + bob], 1.0);
        }
        Pose::Reach { to, u, carry } => {
            arm(p, [-0.22, 0.44], -1.0);
            let rest = [0.22, 0.44];
            let goal = b.local(to);
            let hand = [
                rest[0] + (goal[0] - rest[0]) * u,
                rest[1] + (goal[1] - rest[1]) * u,
            ];
            arm(p, hand, 1.0);
            if carry {
                pebble(p, l, b.at(hand), seat, 1.0);
            }
        }
    }
}

/// The tunic as a draughtsman sketches cloth: its outline pressed twice, the hem rippling, short sleeves
/// at the shoulders, the folds falling from the belt (the boy's, his tunic pouched over it) or from the
/// shoulders (the girl's, to her shins), each with the shadow of its hollow rubbed in beside it, and the
/// wool's tone rubbed over all, darker for the boy's.
fn tunic(p: &mut Pencil, b: &Body, f: &Frame, edge: &dyn Fn(f64, f64) -> [f64; 2], seat: usize) {
    let at = |q: [f64; 2]| b.at(q);
    let tall = b.tall / p.ppp;
    // the wool's tone, rubbed down the tunic in two strokes of the stump
    let tone = if seat == 0 { 0.12 } else { 0.05 };
    for side in [-0.45, 0.45] {
        p.rub_line(at(edge(0.1, side)), at(edge(0.92, side)), tall * 0.13, tone);
    }
    // and shaded across in a slanting hatch, the boy's close and dark, the girl's sparse
    let (gap, dark) = if seat == 0 {
        (0.055, 0.42)
    } else {
        (0.11, 0.2)
    };
    let mut v = 0.06;
    while v < 0.9 {
        p.path(&[at(edge(v + 0.07, -0.9)), at(edge(v, 0.9))], 0.9, dark);
        v += gap;
    }
    // the outline: the sides, the hem rippling between them, the neck
    let hem: Vec<[f64; 2]> = (0..=12)
        .map(|k| {
            let v = k as f64 / 12.0;
            let q = edge(1.0, -1.0 + 2.0 * v);
            [q[0], q[1] + 0.012 * (v * std::f64::consts::TAU * 2.5).sin()]
        })
        .collect();
    let mut out = vec![edge(0.0, -1.0)];
    out.extend(hem.iter().copied());
    out.push(edge(0.0, 1.0));
    let pts: Vec<[f64; 2]> = out.iter().map(|&q| at(q)).collect();
    p.layered(&pts, 1.8, 0.85);
    p.path(
        &[
            at(edge(0.0, -0.45)),
            at([f.sh[0], f.sh[1] - 0.04]),
            at(edge(0.0, 0.45)),
        ],
        1.2,
        0.7,
    );
    // short sleeves at the shoulders
    for s in [-1.0, 1.0] {
        let o = edge(0.0, s);
        p.path(
            &[
                at(o),
                at([o[0] + s * 0.05, o[1] - 0.05]),
                at(edge(0.22, s * 1.05)),
            ],
            1.3,
            0.75,
        );
    }
    // the folds: where each starts and where it falls to on the hem
    let (top, folds): (f64, &[f64]) = if seat == 0 {
        (0.62, &[-0.6, -0.15, 0.3, 0.7])
    } else {
        (0.05, &[-0.55, -0.2, 0.15, 0.5])
    };
    for (k, &x) in folds.iter().enumerate() {
        let a = edge(top + 0.04, x * 0.7);
        let z = edge(1.0, x * 1.05);
        let bend = if k % 2 == 0 { 0.012 } else { -0.01 };
        let m = [(a[0] + z[0]) * 0.5 + bend, (a[1] + z[1]) * 0.5];
        p.path(&[at(a), at(m), at([z[0], z[1] + 0.008])], 1.0, 0.6);
        // the hollow's shadow beside it
        p.rub_line(
            at([m[0] + 0.018, m[1]]),
            at([z[0] + 0.02, z[1] + 0.02]),
            tall * 0.03,
            0.22,
        );
    }
    if seat == 0 {
        // the belt, and the tunic pouched over it
        p.layered(&[at(edge(top, -1.0)), at(edge(top, 1.0))], 2.2, 0.9);
        let pouch: Vec<[f64; 2]> = (0..=8)
            .map(|k| {
                let v = k as f64 / 8.0;
                let q = edge(top - 0.06, -1.02 + 2.04 * v);
                at([q[0], q[1] - 0.025 * (v * std::f64::consts::PI).sin()])
            })
            .collect();
        p.path(&pouch, 1.0, 0.6);
        // the folds above the belt, gathered to it
        for x in [-0.5, 0.0, 0.5] {
            p.path(
                &[at(edge(0.12, x * 0.8)), at(edge(top - 0.07, x))],
                0.8,
                0.45,
            );
        }
    } else {
        // a girdle high under the arms
        p.path(&[at(edge(0.2, -1.0)), at(edge(0.21, 1.0))], 1.3, 0.7);
    }
}

/// A hand at `wrist` (heights), the arm coming in along `dir` (radians, in the body's frame): a small
/// palm, four fingers and a thumb, spread when it reaches or cheers, curled at rest.
fn hand(p: &mut Pencil, b: &Body, wrist: [f64; 2], dir: f64, open: bool, side: f64) {
    let (dx, dy) = (dir.cos(), dir.sin());
    let palm = [wrist[0] + dx * 0.022, wrist[1] + dy * 0.022];
    let ring: Vec<[f64; 2]> = (0..=8)
        .map(|k| {
            let a = k as f64 / 8.0 * std::f64::consts::TAU;
            let (u, v) = (0.02 * a.cos(), 0.016 * a.sin());
            b.at([palm[0] + u * dx - v * dy, palm[1] + u * dy + v * dx])
        })
        .collect();
    p.path(&ring, 1.1, 0.8);
    let (spread, len) = if open { (0.34, 0.055) } else { (0.18, 0.03) };
    for k in 0..4 {
        let a = dir + spread * (k as f64 - 1.5);
        let s = [palm[0] + 0.02 * a.cos(), palm[1] + 0.02 * a.sin()];
        let l = len * [0.85, 1.0, 0.95, 0.75][k];
        let bend = if open { 0.0 } else { side * 0.5 };
        let e = [s[0] + l * (a + bend).cos(), s[1] + l * (a + bend).sin()];
        p.path(&[b.at(s), b.at(e)], 1.1, 0.85);
    }
    let ta = dir + side * 1.2;
    let s = [palm[0] + 0.015 * ta.cos(), palm[1] + 0.015 * ta.sin()];
    let e = [
        s[0] + 0.028 * (ta - side * 0.5).cos(),
        s[1] + 0.028 * (ta - side * 0.5).sin(),
    ];
    p.path(&[b.at(s), b.at(e)], 1.0, 0.8);
}

/// The hair or cap, the eyes on the board (blinking now and then), brows and mouth that say how it is
/// going, a nose.
fn face(p: &mut Pencil, b: &Body, f: &Frame, pose: Pose, t: f64, seat: usize) {
    let h = f.head;
    let d = 0.85;
    let line = |p: &mut Pencil, pts: &[[f64; 2]], w: f64| {
        let q: Vec<[f64; 2]> = pts.iter().map(|&v| b.at(v)).collect();
        p.path(&q, w, d);
    };
    if seat == 0 {
        // a felt cap, a rounded cone filled in back and forth
        let cap: Vec<[f64; 2]> = (0..=10)
            .map(|k| {
                let a = -1.25 + 2.5 * k as f64 / 10.0;
                let top = if k % 2 == 0 {
                    0.135
                } else {
                    0.2 - 0.05 * a.abs()
                };
                [h[0] + 0.13 * a.sin() * 0.95, h[1] + top * a.cos().max(0.5)]
            })
            .collect();
        line(p, &cap, 1.4);
        line(
            p,
            &[
                [h[0] - 0.135, h[1] + 0.06],
                [h[0], h[1] + 0.235],
                [h[0] + 0.135, h[1] + 0.06],
            ],
            1.8,
        );
    } else {
        // curls round the top of the head
        for k in -3..=3 {
            let a = k as f64 * 0.38;
            let c = [h[0] + 0.14 * a.sin(), h[1] + 0.135 * a.cos()];
            p.circle(b.at(c), 0.032 * b.tall, 1.4, d);
        }
    }
    // eyes, blinking now and then
    let blink = (t * 0.37 + seat as f64 * 0.31).fract() < 0.035;
    let look = match pose {
        Pose::Slump => -0.035,
        Pose::Think => 0.03,
        _ => 0.015,
    };
    for s in [-1.0, 1.0] {
        let e = [h[0] + s * 0.045, h[1] + look];
        if blink {
            line(p, &[[e[0] - 0.015, e[1]], [e[0] + 0.015, e[1]]], 1.2);
        } else {
            p.dab(b.at(e), 1.5, d);
        }
        // brows: up for a win, sloping down at the sides for a loss, one up while thinking
        let (lift, tilt) = match pose {
            Pose::Cheer => (0.07, 0.0),
            Pose::Slump => (0.05, -0.02),
            Pose::Think => (if s > 0.0 { 0.075 } else { 0.05 }, 0.012),
            _ => (0.055, 0.005),
        };
        line(
            p,
            &[
                [e[0] - 0.025, e[1] + lift - tilt * s],
                [e[0] + 0.025, e[1] + lift + tilt * s],
            ],
            1.1,
        );
    }
    line(
        p,
        &[
            [h[0] + 0.004, h[1] + 0.005],
            [h[0] + 0.016, h[1] - 0.03],
            [h[0] - 0.004, h[1] - 0.035],
        ],
        1.1,
    );
    let m = [h[0], h[1] - 0.07];
    match pose {
        Pose::Cheer => p.circle(b.at(m), 0.025 * b.tall, 1.3, d),
        Pose::Think => line(p, &[[m[0] + 0.0, m[1]], [m[0] + 0.035, m[1] + 0.006]], 1.2),
        _ => {
            let smile = if pose == Pose::Slump { -0.025 } else { 0.015 };
            line(
                p,
                &[
                    [m[0] - 0.04, m[1] + 0.005],
                    [m[0], m[1] - smile],
                    [m[0] + 0.04, m[1] + 0.005],
                ],
                1.2,
            );
        }
    }
}

/// The seat's mark on the tunic: its cross or ring, or its stone (black and round, or a white chip).
fn chest(p: &mut Pencil, b: &Body, at: [f64; 2], moving: bool, seat: usize) {
    let c = b.at(at);
    let m = 0.045 * b.tall;
    if moving && seat == 0 {
        p.circle(c, m, 1.4, 0.9);
        p.dab(c, m / p.ppp * 0.8, 0.85);
    } else if moving {
        let pts: Vec<[f64; 2]> = (0..=5)
            .map(|k| {
                let a = k as f64 / 5.0 * std::f64::consts::TAU;
                b.at([at[0] + 0.05 * a.cos(), at[1] + 0.04 * a.sin()])
            })
            .collect();
        p.path(&pts, 1.4, 0.9);
    } else if seat == 0 {
        p.path(&[[c[0] - m, c[1] - m], [c[0] + m, c[1] + m]], 1.6, 0.9);
        p.path(&[[c[0] + m, c[1] - m], [c[0] - m, c[1] + m]], 1.6, 0.9);
    } else {
        p.circle(c, m, 1.6, 0.9);
    }
}
