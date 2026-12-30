//! One drawing: everything on the table laid out as solids for the camera, as the animator laid the real
//! stones between two exposures. A stone that is going somewhere is set down a little off where it was
//! meant to be, a new error each time (the hand), and a stone left alone is not touched at all.

use crate::colony::{dist, height, Colony, Doing, Where};
use crate::figure::{self, Bit, Pose};
use crate::game::{self, tally, Seat, Seats};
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
    // the thief and the owner hauling on one stone, each leaning back from it in turn
    let tugged = c.tug(s).is_some() || matches!(b.doing, Doing::Tugging(..));
    if tugged {
        let pull = (c.clock * 11.0 + s as f64 * 1.7).sin();
        return Pose {
            lean: 0.35 - 0.3 * pull,
            low: if b.home() { 0.2 } else { 0.0 },
            raise: -0.25,
            gape: 0.15,
            flipper: 0.6 + 0.6 * (t * 16.0 + s as f64).sin().abs(),
            ..Pose::default()
        };
    }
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

/// How long a robbed nest's mark stays dark and is laid back (s).
const ROBBED: f64 = 2.4;

/// How long a flag takes to lay and to take up (s).
pub const FLAG_LAY: f64 = 0.35;

/// What else a drawing shows: the seats, the rows of rounds won, the fingers' flags.
pub struct Show<'a> {
    pub seats: &'a Seats,
    pub rows: Rows,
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
    let mut places = Vec::with_capacity(64);
    // the stones being tugged at: each nest's top stone while a thief and its owner both hold it
    let mut tugged = [None; game::SEATS];
    for (r, t) in tugged.iter_mut().enumerate().take(c.nests.len()) {
        if c.tug(r).is_some() {
            *t = c.nests[r].last().copied();
        }
    }
    nest_marks(c, show, &mut places, out);
    loose_and_nests(c, show, &tugged, &mut rng, out);
    // where each bird stands, then the tugs: thief and owner drawn in to the stone between their bills
    let n = c.nests.len().min(game::SEATS);
    let mut at: [Option<Placed>; game::SEATS] = [None; game::SEATS];
    for s in 0..n {
        at[s] = Some(place(c, cast, s, t));
    }
    for r in 0..n {
        let (Some((s, _)), Some(i)) = (c.tug(r), tugged[r]) else {
            continue;
        };
        if let (Some(mut a), Some(mut b)) = (at[s], at[r]) {
            let st = &c.stones[i];
            let (mid, tips) = tug(c, (s, r), &mut a, &mut b);
            (at[s], at[r]) = (Some(a), Some(b));
            let size = st.size * u * 1.3;
            out.push(solid(
                mid,
                0.5 * (a.base + b.base) + 0.9 * u,
                [size * st.long, size, size * 0.62],
                st.turn,
                Look(st.grey, st.seed, 0.0),
                ppp,
            ));
            // each bill stretched out to it: two dark pebbles from the tip to the stone
            for (k, tip) in tips.iter().enumerate() {
                for f in [0.22, 0.48] {
                    let p = [
                        tip[0] + (mid[0] - tip[0]) * f,
                        tip[1] + (mid[1] - tip[1]) * f,
                    ];
                    out.push(solid(
                        p,
                        0.5 * (a.base + b.base) + 0.45 * u,
                        [0.42 * u, 0.3 * u, 0.25 * u],
                        f + k as f64,
                        Look(0.08, 950.0 + f as f32, 0.0),
                        ppp,
                    ));
                }
            }
        }
    }
    for s in 0..n {
        eggs(c, s, ppp, out);
        if let Some(p) = &at[s] {
            bird(c, cast, s, p, &mut rng, ppp, hand, out);
        }
        rounds_won(c, show, s, out);
    }
    for f in show.flags {
        flag(c, show, f, &mut places, out);
    }
}

/// Each nest's mark, laid flat in pale quartz in the grit round it.
fn nest_marks(c: &Colony, show: &Show, places: &mut Vec<[f64; 2]>, out: &mut Vec<Solid>) {
    let (u, ppp) = (c.u, show.ppp);
    let wet = |z: f64| if c.water > z { 1.0 } else { 0.0 };
    // the highest nest, if one stands alone highest: its mark brighter and raised, so a table can see who
    // leads before the melt decides it
    let lead = leader(c);
    for s in 0..c.nests.len() {
        let seat = show.seats.seat(s);
        // each shape as large as it must be to show round the mound: the ring just outside it, the
        // cross's arms and the triangle's and square's corners standing out past it
        let m = game::mark(s);
        let r = match m {
            game::Mark::Ring => 5.2,
            game::Mark::Cross => 5.6,
            game::Mark::Triangle | game::Mark::Square => 7.4,
        };
        game::pebbles(m, r * u, 1.2 * u, places);
        let n = places.len();
        // a nest that has just lost a stone: its mark turned to dark basalt and knocked outward, then laid
        // back in pale quartz a pebble at a time
        let age = c.clock - c.robbed.get(s).copied().unwrap_or(-10.0);
        let back = if (0.0..ROBBED).contains(&age) {
            (((age - 0.9) / (ROBBED - 0.9)).clamp(0.0, 1.0) * n as f64) as usize
        } else {
            n
        };
        let knock = if (0.0..ROBBED).contains(&age) {
            1.0 + 0.16 * (1.0 - age / ROBBED)
        } else {
            1.0
        };
        let (pale, lift, big) = if lead == Some(s) {
            (1.2, 0.15 * u, 1.15)
        } else {
            (0.84, 0.0, 1.0)
        };
        for (k, q) in places.iter().enumerate() {
            let dark = k >= back;
            let q = if dark {
                [q[0] * knock, q[1] * knock]
            } else {
                *q
            };
            let p = local(seat, c.centre[s], q);
            out.push(solid(
                p,
                if dark { 0.0 } else { lift },
                [0.62 * u * big, 0.5 * u * big, 0.42 * u * big],
                k as f64 * 1.3,
                Look(
                    if dark { 0.1 } else { pale },
                    300.0 + (s * 40 + k) as f32,
                    wet(0.0),
                ),
                ppp,
            ));
        }
    }
}

/// The seat whose nest stands highest by itself (more stones than any other), if one does.
pub fn leader(c: &Colony) -> Option<usize> {
    let most = c.nests.iter().map(Vec::len).max().unwrap_or(0);
    let mut at = c.nests.iter().enumerate().filter(|(_, n)| n.len() == most);
    match (at.next(), at.next()) {
        (Some((s, _)), None) if most > 0 => Some(s),
        _ => None,
    }
}

/// The loose stones and the nests' stones (those in a bill go with the figure, the tugged between bills).
fn loose_and_nests(
    c: &Colony,
    show: &Show,
    tugged: &[Option<usize>; game::SEATS],
    rng: &mut Rng,
    out: &mut Vec<Solid>,
) {
    let (u, ppp, hand) = (c.u, show.ppp, show.hand);
    let wet = |z: f64| if c.water > z { 1.0 } else { 0.0 };
    // the loose stones and the nests' stones (those in a bill go with the figure)
    for (i, st) in c.stones.iter().enumerate() {
        if matches!(st.at, Where::Bill(_))
            || st.at == Where::Loose(crate::colony::OFF)
            || tugged.contains(&Some(i))
        {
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
        // a stone higher up the mound is nearer the lens and laid larger, so the tiers read from above
        let r = st.size * u * (1.0 + 0.13 * (st.drawn[2] / (crate::colony::STEP * u)).max(0.0));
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
}

/// A point `q` (pt) in a seat's frame about `centre`, on the screen.
fn local(seat: &crate::game::Seat, centre: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    let (up, right) = game::frame(seat);
    [
        centre[0] + q[0] * right[0] + q[1] * up[0],
        centre[1] + q[0] * right[1] + q[1] * up[1],
    ]
}

/// The rows of rounds won, as the table should read them now: each seat's rounds won (the match's, or with
/// nobody playing the colony's own), how many win, and the seat whose newest round is being laid and how
/// long its result has stood (s).
#[derive(Clone, Copy, Debug, Default)]
pub struct Rows {
    pub score: [u32; game::SEATS],
    pub first_to: u32,
    pub laying: Option<(usize, f64)>,
}

/// One mark of a seat's row: whether it is a round won, and its pebbles' places on the screen (pt): a round
/// to come its outline; a round won its outline, the same shape smaller inside it, and the middle.
pub fn row_marks(
    seat: &Seat,
    s: usize,
    score: u32,
    first_to: u32,
    u: f64,
) -> Vec<(bool, Vec<[f64; 2]>)> {
    let mark = game::mark(s);
    let r = TALLY_R * u;
    let mut places = Vec::with_capacity(24);
    tally(seat, score, first_to, TALLY_IN * u, TALLY_GAP * u)
        .into_iter()
        .map(|t| {
            let sizes: &[f64] = if t.won { &[1.0, 0.6, 0.22] } else { &[1.0] };
            let gap = if t.won { 0.85 } else { 0.8 } * u;
            let mut at = Vec::with_capacity(48);
            for k in sizes {
                game::pebbles(mark, r * k, gap, &mut places);
                at.extend(places.iter().map(|q| local(seat, t.at, *q)));
            }
            (t.won, at)
        })
        .collect()
}

/// The rounds a seat has won: a row of its marks along its edge, in dark basalt for the rounds to come;
/// a round won fills its mark solid with big white quartz, standing proud of the grit so the lamp
/// catches it (the newest laid a pebble a drawing as its result stands), and it stays so to the match's end.
fn rounds_won(c: &Colony, show: &Show, s: usize, out: &mut Vec<Solid>) {
    let u = c.u;
    let rows = &show.rows;
    let score = rows.score.get(s).copied().unwrap_or(0);
    // the newest round won is laid while its result stands
    let laying = match rows.laying {
        Some((w, age)) if w == s && score > 0 => Some(((age - 0.6) / 1.4).clamp(0.0, 1.0)),
        _ => None,
    };
    let marks = row_marks(show.seats.seat(s), s, score, rows.first_to, u);
    for (j, (won, at)) in marks.iter().enumerate() {
        let newest = *won && j + 1 == score as usize;
        let shown = match laying {
            Some(k) if newest => (k * at.len() as f64).ceil() as usize,
            _ => at.len(),
        };
        for (k, p) in at.iter().enumerate().take(shown) {
            let (z, size, grey) = if *won {
                (0.15 * u, [0.62 * u, 0.56 * u, 0.5 * u], 1.3)
            } else {
                (-0.2 * u, [0.4 * u, 0.36 * u, 0.26 * u], 0.16)
            };
            out.push(solid(
                *p,
                z,
                size,
                (k + j) as f64 * 0.9,
                Look(grey, 500.0 + (s * 60 + j * 12 + k) as f32, 0.0),
                show.ppp,
            ));
        }
    }
}

/// A row of rounds won: each mark's size, how far in from the edge, how far apart (stones' sizes).
const TALLY_R: f64 = 1.9;
const TALLY_IN: f64 = 2.5;
const TALLY_GAP: f64 = 4.5;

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

/// Where a bird is laid this drawing: its frame on the screen, its pose and the height it stands at.
#[derive(Clone, Copy)]
struct Placed {
    origin: [f64; 2],
    fwd: [f64; 2],
    up: [f64; 2],
    pose: Pose,
    base: f64,
}

impl Placed {
    /// A point of the figure (figure units) on the screen (pt), `u` a figure unit.
    fn screen(&self, q: [f64; 2], u: f64) -> [f64; 2] {
        [
            self.origin[0] + (q[0] * self.fwd[0] + q[1] * self.up[0]) * u,
            self.origin[1] + (q[0] * self.fwd[1] + q[1] * self.up[1]) * u,
        ]
    }

    fn tip(&self, u: f64) -> [f64; 2] {
        let f = figure::frames(&self.pose);
        self.screen([f.tip[0] + 0.4, f.tip[1]], u)
    }
}

/// A tug: the owner reaches off its nest and the thief leans in until both bills hold the one stone,
/// the pair swaying together as each hauls in turn. Moves both figures; gives the stone's place (pt).
fn tug(
    c: &Colony,
    (s, r): (usize, usize),
    thief: &mut Placed,
    owner: &mut Placed,
) -> ([f64; 2], [[f64; 2]; 2]) {
    let u = c.u * FIGURE;
    // along the line from the owner's nest to the thief's body (the bills may have crossed)
    let (m, o) = (c.body(s), c.centre[r]);
    let d = [m[0] - o[0], m[1] - o[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let dir = [d[0] / l, d[1] / l];
    let (a, b) = (thief.tip(u), owner.tip(u));
    let gap = (a[0] - b[0]) * dir[0] + (a[1] - b[1]) * dir[1];
    // the bodies kept apart, so the two figures and the stone between them read as three things: the
    // owner holds its nest, the thief hauls back from it until the bills are a stone apart, and both
    // sway together as each pulls in turn
    let sway = 0.6 * c.u * (c.clock * 5.5).sin();
    for (k, v) in owner.origin.iter_mut().enumerate() {
        *v += dir[k] * sway;
    }
    let back = (2.6 * c.u - gap).clamp(-2.0 * c.u, 9.0 * c.u);
    for (k, v) in thief.origin.iter_mut().enumerate() {
        *v += dir[k] * (sway + back);
    }
    let (a, b) = (thief.tip(u), owner.tip(u));
    ([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], [a, b])
}

/// A figure's axes turned on the table so that `reach` (from its middle to its bill, in figure units)
/// points from `from` toward `q`, keeping which way round the figure lies.
fn face(
    from: [f64; 2],
    q: [f64; 2],
    reach: [f64; 2],
    (fwd, up): ([f64; 2], [f64; 2]),
) -> Option<([f64; 2], [f64; 2])> {
    let d = [q[0] - from[0], q[1] - from[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if l < 1e-6 {
        return None;
    }
    let k = if fwd[0] * up[1] - fwd[1] * up[0] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let (sn, cs) = (-k * reach[1].atan2(reach[0])).sin_cos();
    let d = [d[0] / l, d[1] / l];
    let f = [d[0] * cs - d[1] * sn, d[0] * sn + d[1] * cs];
    Some((f, [-f[1] * k, f[0] * k]))
}

/// A bird's place this drawing.
fn place(c: &Colony, cast: &mut Cast, s: usize, t: f64) -> Placed {
    // the figures are laid a little larger than the stones they gather
    let u = c.u * FIGURE;
    let b = &c.birds[s];
    let up = c.up(s);
    let perp = [-up[1], up[0]];
    let side = b.face[0] * perp[0] + b.face[1] * perp[1];
    // a bird out faces where it goes; an owner in a tug turns its bill to the thief
    if side.abs() > 0.3 && (!b.home() || c.tug(s).is_some()) {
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
    // in a tug the two figures turn on the table until their bills point at each other
    let toward = match b.doing {
        Doing::Tugging(r, ..) => Some(c.centre[r]),
        _ => c.tug(s).map(|(thief, _)| c.body(thief)),
    };
    let reach = [f.tip[0] - f.body.0[0], f.tip[1] - f.body.0[1]];
    let (fwd, up) = match toward {
        Some(q) => face(c.body(s), q, reach, (fwd, up)).unwrap_or((fwd, up)),
        None => (fwd, up),
    };
    let home = matches!(b.doing, Doing::Sitting | Doing::Wet | Doing::Display);
    // a flooded bird stands off its sunken nest, in the water beside it, so the nests show their heights
    let wet = b.doing == Doing::Wet;
    let aside = if wet { 5.6 * c.u } else { 0.0 };
    let lunge = lunge(c, s);
    let h = f.body.0;
    let origin = if home {
        // the bird over its eggs, its middle on the nest's
        [
            c.centre[s][0] - (h[0] * fwd[0] + h[1] * up[0]) * u - fwd[0] * aside + lunge[0],
            c.centre[s][1] - (h[0] * fwd[1] + h[1] * up[1]) * u - fwd[1] * aside + lunge[1],
        ]
    } else {
        // its feet where it stands; a tumbling bird turns about its middle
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
    Placed {
        origin,
        fwd,
        up,
        pose,
        base,
    }
}

#[allow(clippy::too_many_arguments)] // one bird of the drawing
fn bird(
    c: &Colony,
    cast: &Cast,
    s: usize,
    at: &Placed,
    rng: &mut Rng,
    ppp: f64,
    hand: f64,
    out: &mut Vec<Solid>,
) {
    let u = c.u * FIGURE;
    let b = &c.birds[s];
    let (pose, base) = (at.pose, at.base);
    let f = figure::frames(&pose);
    let still = b.doing == Doing::Sitting && !c.watched(s) && c.tug(s).is_none();
    let k = if still { 0.0 } else { 0.07 * u * hand };
    let turn0 = at.fwd[1].atan2(at.fwd[0]);
    for bit in &cast.bits[s] {
        let q = figure::place(bit, &f, &pose);
        let p = at.screen(q, u);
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
        let tip = at.screen([f.tip[0] + 0.5 + 0.7 * j as f64, f.tip[1] - 0.1], u);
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

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
