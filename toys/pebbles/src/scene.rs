//! One drawing: everything on the table laid out as solids for the camera, as the animator laid the real
//! stones between two exposures. A stone that is going somewhere is set down a little off where it was
//! meant to be, a new error each time (the hand), and a stone left alone is not touched at all.

use crate::colony::{dist, height, Colony, Doing, Where};
use crate::figure::{self, Bit, Pose};
use crate::game::{self, tally, Match, Seats};
use crate::rng::Rng;
use crate::set::Solid;

pub use crate::colony::FIGURE;

/// What the drawing remembers between drawings: each bird's figure and which way it last faced.
pub struct Cast {
    pub bits: Vec<Vec<Bit>>,
    pub facing: Vec<f64>,
}

impl Cast {
    pub fn new(n: usize) -> Cast {
        Cast {
            bits: (0..n)
                .map(|i| figure::bits(17 + i as u64 * 101, game::mark(i)))
                .collect(),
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

/// A finger's mark where it came down: its seat's mark laid in pale pebbles, one a drawing, and taken up
/// again a moment after the finger lifts.
#[derive(Clone, Copy, Debug)]
pub struct Flag {
    pub id: u64,
    pub seat: usize,
    pub at: [f64; 2],
    pub born: f64,
    pub gone: Option<f64>,
}

/// How long a flag takes to lay and to take up (s).
pub const FLAG_LAY: f64 = 0.35;

/// What else a drawing shows: the seats, the match (for the rows of rounds won), the fingers' flags.
pub struct Show<'a> {
    pub seats: &'a Seats,
    pub game: &'a Match,
    pub flags: &'a [Flag],
    pub d: i64,
    pub t: f64,
    pub ppp: f64,
    pub hand: f64,
}

/// Lays out drawing `d`: every stone, egg and figure, into `out` (px, `ppp` pixels a point).
pub fn lay(c: &Colony, cast: &mut Cast, show: &Show, out: &mut Vec<Solid>) {
    out.clear();
    let (t, ppp, hand) = (show.t, show.ppp, show.hand);
    let u = c.u;
    let mut rng = Rng::new(show.d as u64 ^ 0x5EED);
    let wet = |z: f64| if c.water > z { 1.0 } else { 0.0 };
    let mut places = Vec::with_capacity(64);
    // each nest's mark, laid flat in pale quartz in the grit round it
    for s in 0..c.nests.len() {
        let seat = show.seats.seat(s);
        // each shape as large as it must be to show round the mound: the ring just outside it, the
        // cross's arms and the triangle's and square's corners standing out past it
        let m = game::mark(s);
        let r = match m {
            game::Mark::Ring => 5.2,
            game::Mark::Cross => 6.4,
            game::Mark::Triangle | game::Mark::Square => 7.4,
        };
        game::pebbles(m, r * u, 1.2 * u, &mut places);
        for (k, q) in places.iter().enumerate() {
            let p = local(seat, c.centre[s], *q);
            out.push(solid(
                p,
                0.0,
                [0.62 * u, 0.5 * u, 0.42 * u],
                k as f64 * 1.3,
                Look(0.84, 300.0 + (s * 40 + k) as f32, wet(0.0)),
                ppp,
            ));
        }
    }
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
        rounds_won(c, show, s, &mut places, out);
    }
    for f in show.flags {
        flag(c, show, f, &mut places, out);
    }
}

/// A point `q` (pt) in a seat's frame about `centre`, on the screen.
fn local(seat: &crate::game::Seat, centre: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    let (up, right) = game::frame(seat);
    [
        centre[0] + q[0] * right[0] + q[1] * up[0],
        centre[1] + q[0] * right[1] + q[1] * up[1],
    ]
}

/// The rounds a seat has won: a row of its marks along its edge, laid in white quartz for each round
/// won (the newest laid a pebble a drawing as its result stands), in dark basalt for the rounds to come.
fn rounds_won(c: &Colony, show: &Show, s: usize, places: &mut Vec<[f64; 2]>, out: &mut Vec<Solid>) {
    let u = c.u;
    let seat = show.seats.seat(s);
    let m = show.game;
    let score = m.scores().get(s).copied().unwrap_or(0);
    let first_to = m.rules().first_to;
    // the newest round won is laid while its result stands
    let laying = match game::standing(m) {
        Some((Some(w), age)) if w == s && score > 0 => Some(((age - 0.6) / 1.2).clamp(0.0, 1.0)),
        _ => None,
    };
    game::pebbles(game::mark(s), 1.2 * u, 0.78 * u, places);
    let n = places.len();
    for (j, mark) in tally(seat, score, first_to, 2.0 * u, 3.6 * u)
        .into_iter()
        .enumerate()
    {
        let newest = mark.won && j + 1 == score as usize;
        let shown = match laying {
            Some(k) if newest => (k * n as f64).ceil() as usize,
            _ => n,
        };
        for (k, q) in places.iter().enumerate() {
            let p = local(seat, mark.at, *q);
            let white = mark.won && k < shown;
            let (r, z, grey) = if white {
                (0.48 * u, 0.0, 0.96)
            } else {
                (0.36 * u, -0.2 * u, 0.16)
            };
            out.push(solid(
                p,
                z,
                [r * 1.1, r, r * 0.7],
                (k + j) as f64 * 0.9,
                Look(grey, 500.0 + (s * 60 + j * 12 + k) as f32, 0.0),
                show.ppp,
            ));
        }
    }
}

/// A finger's flag: its seat's mark in pale pebbles, laid one a drawing, taken up the same way.
fn flag(c: &Colony, show: &Show, f: &Flag, places: &mut Vec<[f64; 2]>, out: &mut Vec<Solid>) {
    let u = c.u;
    let seat = show.seats.seat(f.seat);
    // wide enough to show round the fingertip that laid it
    game::pebbles(game::mark(f.seat), 2.3 * u, 1.0 * u, places);
    let n = places.len() as f64;
    let laid = ((show.t - f.born) / FLAG_LAY).clamp(0.0, 1.0);
    let lifted = f
        .gone
        .map_or(0.0, |g| ((show.t - g) / FLAG_LAY).clamp(0.0, 1.0));
    let from = (lifted * n).ceil() as usize;
    let to = (laid * n).ceil() as usize;
    for (k, q) in places.iter().enumerate().take(to).skip(from) {
        let p = local(seat, f.at, *q);
        out.push(solid(
            p,
            0.0,
            [0.46 * u, 0.4 * u, 0.36 * u],
            k as f64 * 0.8,
            Look(0.95, 700.0 + k as f32, 0.0),
            show.ppp,
        ));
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

/// A bird's forward and up on the screen: a thief driven off goes head over heels, turning right over as
/// it is shoved back.
fn axes(c: &Colony, s: usize, fwd: [f64; 2], up: [f64; 2], facing: f64) -> ([f64; 2], [f64; 2]) {
    let b = &c.birds[s];
    if !matches!(b.doing, Doing::Beaten(_)) {
        return (fwd, up);
    }
    let k = ((c.clock - b.tumble) / 0.9).clamp(0.0, 1.0);
    let a = std::f64::consts::TAU * (1.0 - (1.0 - k) * (1.0 - k)) * -facing;
    let (sn, cs) = a.sin_cos();
    let turn = |v: [f64; 2]| [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs];
    (turn(fwd), turn(up))
}

/// An owner striking lunges off its nest at the thief, and settles back (pt).
fn lunge(c: &Colony, s: usize) -> [f64; 2] {
    let b = &c.birds[s];
    let struck = c.clock - b.struck;
    if (0.0..0.7).contains(&struck) && b.home() {
        let k = (struck / 0.7 * std::f64::consts::PI).sin() * 2.2 * c.u;
        let l = (b.face[0] * b.face[0] + b.face[1] * b.face[1])
            .sqrt()
            .max(1e-6);
        [b.face[0] / l * k, b.face[1] / l * k]
    } else {
        [0.0, 0.0]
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
    let (fwd, up) = axes(
        c,
        s,
        [perp[0] * cast.facing[s], perp[1] * cast.facing[s]],
        up,
        cast.facing[s],
    );
    let pose = pose(c, s, t);
    let f = figure::frames(&pose);
    let home = matches!(b.doing, Doing::Sitting | Doing::Wet | Doing::Display);
    // a flooded bird stands off its sunken nest, in the water beside it, so the nests show their heights
    let wet = b.doing == Doing::Wet;
    let aside = if wet { 5.6 * c.u } else { 0.0 };
    let lunge = lunge(c, s);
    let origin = if home {
        // the bird over its eggs, its middle on the nest's
        let h = f.body.0;
        [
            c.centre[s][0] - (h[0] * fwd[0] + h[1] * up[0]) * u - fwd[0] * aside + lunge[0],
            c.centre[s][1] - (h[0] * fwd[1] + h[1] * up[1]) * u - fwd[1] * aside + lunge[1],
        ]
    } else {
        // its feet where it stands; a tumbling bird turns about its middle
        let h = f.body.0;
        let m = c.body(s);
        [
            m[0] - (h[0] * fwd[0] + h[1] * up[0]) * u,
            m[1] - (h[0] * fwd[1] + h[1] * up[1]) * u,
        ]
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
