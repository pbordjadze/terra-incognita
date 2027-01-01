//! What a seat says to someone handed the phone cold, drawn rather than written: a hand's print waiting on
//! every mat the toy is playing (lay yours there to sit down and play that side), and by each of the toy's
//! hands the tops it has brought, one, two or three: how hard it throws (a tap on its hand brings another).

use crate::cut::{oval, Look, Stand};
use crate::figures::{self, upright, TopLook};
use crate::physics::Kind;
use crate::scene::{tone, Shot};

/// The waiting hand on seat `seat`'s mat and the toy's tops by its hand, for every seat the toy plays.
pub fn seat(shot: &Shot, s: &mut Stand, seat: usize) {
    let t = shot.table;
    let (Some(h), Some(_)) = (t.hands.get(seat), t.places.get(seat)) else {
        return;
    };
    if h.human || crate::keep::gathered(t).is_some() {
        return;
    }
    print(shot, s, seat);
    strength(shot, s, seat, h.level.min(2));
}

/// The toy's strength: one, two or three tops stood face up in a file on its mat, between the waiting
/// hand print and its own hand, the right way up for whoever sits there, big enough to count and read.
fn strength(shot: &Shot, s: &mut Stand, seat: usize, level: usize) {
    let p = &shot.table.places[seat];
    let m = p.mat;
    let at = |fx: f64, fy: f64| {
        [
            m[0][0] + (m[1][0] - m[0][0]) * fx + (m[3][0] - m[0][0]) * fy,
            m[0][1] + (m[1][1] - m[0][1]) * fx + (m[3][1] - m[0][1]) * fy,
        ]
    };
    let c = at(0.3, 0.62);
    let across = (m[1][0] - m[0][0]).hypot(m[1][1] - m[0][1]);
    let r = (across * 0.06).clamp(11.0, 15.0);
    let step = r * 2.15;
    // stood in a file from the player's edge in toward the tub, between the print and the hand
    let n = level + 1;
    let spots: Vec<(f64, f64)> = (0..n)
        .map(|j| (0.0, j as f64 - (n as f64 - 1.0) * 0.5))
        .collect();
    let up = upright(p.up);
    for (j, &(x, y)) in spots.iter().enumerate() {
        let q = shot.pt([
            c[0] + (p.right[0] * x + p.up[0] * y) * step,
            c[1] + (p.right[1] * x + p.up[1] * y) * step,
        ]);
        figures::top(
            shot,
            s,
            TopLook {
                at: q,
                r: r as f32 * shot.ppp,
                kind: Kind::Chudaka,
                tone: tone::TOPS[seat % 4],
                spin: 0.0,
                turn: up,
                lean: [0.0, 0.0],
                seed: 230.0 + j as f32,
                lift: 0.0,
                seat,
            },
        );
    }
}

/// A child's hand pressed into the straw: a darker print, fingers spread toward the tub, breathing
/// slowly darker and lighter while the seat waits for someone.
fn print(shot: &Shot, s: &mut Stand, seat: usize) {
    let p = &shot.table.places[seat];
    let m = p.mat;
    let at = |fx: f64, fy: f64| {
        [
            m[0][0] + (m[1][0] - m[0][0]) * fx + (m[3][0] - m[0][0]) * fy,
            m[0][1] + (m[1][1] - m[0][1]) * fx + (m[3][1] - m[0][1]) * fy,
        ]
    };
    let c = shot.pt(at(0.12, 0.55));
    let across = (m[1][0] - m[0][0]).hypot(m[1][1] - m[0][1]) as f32;
    let u = (across * 0.2 / 34.0).clamp(0.9, 1.8) * shot.ppp;
    let (r, w) = (
        [p.right[0] as f32, p.right[1] as f32],
        [p.up[0] as f32, p.up[1] as f32],
    );
    let q = |x: f32, y: f32| {
        [
            c[0] + (r[0] * x + w[0] * y) * u,
            c[1] + (r[1] * x + w[1] * y) * u,
        ]
    };
    let d = |x: f32, y: f32| {
        let v = [r[0] * x + w[0] * y, r[1] * x + w[1] * y];
        let l = v[0].hypot(v[1]).max(1e-6);
        [v[0] / l, v[1] / l]
    };
    let breath = 0.5 + 0.5 * (shot.table.clock as f32 * 2.6 + seat as f32).sin();
    let alpha = 0.22 + 0.2 * breath;
    let look = Look::plain(0.12, 240.0 + seat as f32);
    // a palm squarer than it is long, four fingers spread longer than it, the thumb out to the side
    let palm: Vec<[f32; 2]> = [
        (-11.0, -19.0),
        (11.0, -19.0),
        (13.0, -9.0),
        (12.5, 5.0),
        (9.5, 8.0),
        (-9.5, 8.0),
        (-12.5, 4.0),
        (-13.0, -9.0),
    ]
    .iter()
    .map(|&(x, y)| q(x, y))
    .collect();
    s.flat(&palm, c, 0.0, look, alpha);
    for (j, (x, a)) in [(-9.0f32, -0.3f32), (-3.0, -0.1), (3.0, 0.1), (9.0, 0.3)]
        .iter()
        .enumerate()
    {
        let half = [5.5, 7.0, 6.8, 5.2][j];
        let mid = q(x + a * half, 6.0 + half);
        s.flat(
            &oval(mid, d(*a, 1.0), half * u, 2.6 * u, 10),
            c,
            0.0,
            look,
            alpha,
        );
    }
    let thumb = oval(q(-16.0, -2.0), d(-0.85, 0.55), 6.0 * u, 2.9 * u, 10);
    s.flat(&thumb, c, 0.0, look, alpha);
}
