//! One drawing: everything on the table laid out as solids for the camera, as the animator laid the real
//! stones between two exposures. A stone that is going somewhere is set down a little off where it was
//! meant to be, a new error each time (the hand), and a stone left alone is not touched at all.

use crate::colony::{dist, height, Colony, Doing, Where};
use crate::figure::{self, Bit, Pose};
use crate::game::{tally, Seats};
use crate::rng::Rng;
use crate::set::Solid;

/// How much larger than a stone's size a figure's unit is.
pub const FIGURE: f64 = 1.4;

/// What the drawing remembers between drawings: each bird's figure and which way it last faced.
pub struct Cast {
    pub bits: Vec<Vec<Bit>>,
    pub facing: Vec<f64>,
}

impl Cast {
    pub fn new(n: usize) -> Cast {
        Cast {
            bits: (0..n).map(|i| figure::bits(17 + i as u64 * 101)).collect(),
            facing: (0..n)
                .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
                .collect(),
        }
    }
}

/// A bird's pose now (`t` the toy's clock, for the flipper's beat).
pub fn pose(c: &Colony, s: usize, t: f64) -> Pose {
    let b = &c.birds[s];
    let walk = |lean: f64| Pose {
        lean: lean + 0.07 * (b.stride * std::f64::consts::TAU).sin(),
        walking: 1.0,
        stride: b.stride,
        flipper: 0.5,
        ..Pose::default()
    };
    let struck = c.clock - b.struck;
    match b.doing {
        Doing::Sitting if (0.0..0.7).contains(&struck) => Pose {
            lean: 0.45,
            low: 0.35,
            raise: -0.15,
            gape: 0.5,
            flipper: 0.4 + 0.9 * (t * 22.0).sin().abs(),
            ..Pose::default()
        },
        Doing::Sitting if c.watched(s) => Pose {
            low: 0.55,
            raise: 0.45,
            gape: 0.3,
            flipper: 0.55,
            ..Pose::default()
        },
        Doing::Sitting => Pose {
            low: 1.0,
            turn: 1.0,
            raise: 0.1 * (t * 0.7 + s as f64).sin(),
            ..Pose::default()
        },
        Doing::Taking(..) => Pose {
            lean: 0.8,
            raise: -0.5,
            gape: 0.3,
            flipper: 0.6,
            ..Pose::default()
        },
        Doing::Beaten(_) => Pose {
            lean: -0.3,
            flipper: 1.3,
            raise: 0.3,
            walking: 1.0,
            stride: t * 4.0,
            ..Pose::default()
        },
        Doing::Wet => Pose {
            raise: -0.1 + 0.05 * (t * 2.0).sin(),
            flipper: 0.35,
            ..Pose::default()
        },
        Doing::Display => Pose {
            lean: -0.2,
            raise: 1.45,
            gape: 0.3 + 0.25 * (t * 9.0).sin().abs(),
            flipper: 1.0 + 0.55 * (t * 7.0).sin(),
            ..Pose::default()
        },
        _ => walk(0.16),
    }
}

/// A stone's look: its grey, its own pattern, how wet it shines.
#[derive(Clone, Copy)]
struct Look(f32, f32, f32);

fn solid(p: [f64; 2], z: f64, r: [f64; 3], turn: f64, look: Look, ppp: f64) -> Solid {
    Solid {
        at: [(p[0] * ppp) as f32, (p[1] * ppp) as f32, (z * ppp) as f32],
        turn: turn as f32,
        radii: [
            (r[0] * ppp) as f32,
            (r[1] * ppp) as f32,
            (r[2] * ppp) as f32,
        ],
        grey: look.0,
        seed: look.1,
        gloss: look.2,
        _p: [0.0; 2],
    }
}

/// Lays out drawing `d`: every stone, egg and figure, into `out` (px, `ppp` pixels a point).
#[allow(clippy::too_many_arguments)] // the drawing's whole state, passed once a drawing
pub fn lay(
    c: &Colony,
    cast: &mut Cast,
    seats: &Seats,
    scores: &[u32],
    first_to: u32,
    d: i64,
    t: f64,
    ppp: f64,
    hand: f64,
    out: &mut Vec<Solid>,
) {
    out.clear();
    let u = c.u;
    let mut rng = Rng::new(d as u64 ^ 0x5EED);
    let wet = |z: f64| if c.water > z { 1.0 } else { 0.0 };
    // the loose stones and the nests' stones (those in a bill go with the figure)
    for (i, st) in c.stones.iter().enumerate() {
        if matches!(st.at, Where::Bill(_)) || st.at == Where::Loose(crate::colony::OFF) {
            continue;
        }
        let to = c.target(i);
        let moving = dist([st.drawn[0], st.drawn[1]], [to[0], to[1]]) > 0.08 * u
            || (st.drawn[2] - to[2]).abs() > 0.05 * u;
        let k = if moving { 0.22 * u * hand } else { 0.0 };
        let p = [
            st.drawn[0] + k * rng.signed(),
            st.drawn[1] + k * rng.signed(),
        ];
        let r = st.size * u;
        let turn = st.turn
            + if moving {
                0.3 * rng.signed() * hand
            } else {
                0.0
            };
        out.push(solid(
            p,
            st.drawn[2],
            [r * st.long, r, r * 0.62],
            turn,
            Look(st.grey, st.seed, wet(st.drawn[2])),
            ppp,
        ));
    }
    for s in 0..c.nests.len() {
        eggs(c, s, ppp, out);
        bird(c, cast, s, t, &mut rng, ppp, hand, out);
        // the rounds this seat has won: white quartz along its edge
        let seat = &seats.seats[s.min(seats.len() - 1)];
        let inset = dist(c.centre[s], seat.at);
        let score = scores.get(s).copied().unwrap_or(0);
        for (k, q) in tally(score, first_to, u, inset).into_iter().enumerate() {
            let p = seat.to_screen(q);
            out.push(solid(
                p,
                0.0,
                [0.95 * u, 0.8 * u, 0.6 * u],
                k as f64 * 0.7,
                Look(0.97, 400.0 + k as f32, 0.0),
                ppp,
            ));
        }
    }
}

fn eggs(c: &Colony, s: usize, ppp: f64, out: &mut Vec<Solid>) {
    let u = c.u;
    let up = c.up(s);
    let side = [-up[1], up[0]];
    let z = (height(c.nests[s].len(), u) - 1.6 * u).max(0.0);
    for k in [-1.0, 1.0] {
        let p = [
            c.centre[s][0] + side[0] * 0.6 * u * k,
            c.centre[s][1] + side[1] * 0.6 * u * k,
        ];
        let wet = if c.water > z { 1.0 } else { 0.0 };
        out.push(solid(
            p,
            z,
            [0.62 * u, 0.82 * u, 0.6 * u],
            0.3 * k,
            Look(0.94, 900.0 + k as f32, wet),
            ppp,
        ));
    }
}

#[allow(clippy::too_many_arguments)] // one bird of the drawing
fn bird(
    c: &Colony,
    cast: &mut Cast,
    s: usize,
    t: f64,
    rng: &mut Rng,
    ppp: f64,
    hand: f64,
    out: &mut Vec<Solid>,
) {
    // the figures are laid a little larger than the stones they gather
    let u = c.u * FIGURE;
    let b = &c.birds[s];
    let up = c.up(s);
    let perp = [-up[1], up[0]];
    let side = b.face[0] * perp[0] + b.face[1] * perp[1];
    if side.abs() > 0.3 && !b.home() {
        cast.facing[s] = side.signum();
    }
    let fwd = [perp[0] * cast.facing[s], perp[1] * cast.facing[s]];
    let pose = pose(c, s, t);
    let f = figure::frames(&pose);
    let home = matches!(b.doing, Doing::Sitting | Doing::Wet | Doing::Display);
    // a flooded bird stands off its sunken nest, in the water beside it, so the nests show their heights
    let wet = b.doing == Doing::Wet;
    let aside = if wet { 5.6 * c.u } else { 0.0 };
    let origin = if home {
        // the bird over its eggs, its middle on the nest's
        let h = f.body.0;
        [
            c.centre[s][0] - (h[0] * fwd[0] + h[1] * up[0]) * u - fwd[0] * aside,
            c.centre[s][1] - (h[0] * fwd[1] + h[1] * up[1]) * u - fwd[1] * aside,
        ]
    } else {
        b.p
    };
    let base = c.lift(s).max(if home && !wet {
        height(c.nests[s].len(), c.u)
    } else {
        0.0
    });
    let still = b.doing == Doing::Sitting && !c.watched(s);
    let k = if still { 0.0 } else { 0.07 * u * hand };
    let screen = |q: [f64; 2]| {
        [
            origin[0] + (q[0] * fwd[0] + q[1] * up[0]) * u,
            origin[1] + (q[0] * fwd[1] + q[1] * up[1]) * u,
        ]
    };
    let turn0 = fwd[1].atan2(fwd[0]);
    for bit in &cast.bits[s] {
        let q = figure::place(bit, &f, &pose);
        let p = screen(q);
        let p = [p[0] + k * rng.signed(), p[1] + k * rng.signed()];
        let z = base + figure::layer(bit) * u;
        let r = bit.r * u;
        let wet = if c.water > z { 1.0 } else { 0.0 };
        out.push(solid(
            p,
            z,
            [r * bit.long, r, r * 0.5],
            turn0 + bit.seed as f64,
            Look(bit.grey, bit.seed, wet),
            ppp,
        ));
    }
    // the stones it carries, in its bill
    for (j, i) in b.bill.iter().flatten().enumerate() {
        let st = &c.stones[*i];
        let tip = screen([f.tip[0] + 0.5 + 0.7 * j as f64, f.tip[1] - 0.1]);
        let r = st.size * u;
        out.push(solid(
            tip,
            base + 0.5 * u,
            [r * st.long, r, r * 0.62],
            st.turn,
            Look(st.grey, st.seed, 0.0),
            ppp,
        ));
    }
}
