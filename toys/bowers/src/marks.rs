//! Whose is whose, and the score, painted as the field does it. Researchers band the birds they follow
//! with coloured leg bands and tie coloured flagging tape on a stake by each bower they watch; here each
//! player has one colour, worn as their male's leg bands, ringed on the floor where he stands, and tied as
//! tape on the stake by their bower: one long streamer for each round the female chose them, and a short
//! notch cut in the stake for each round still to win. A new streamer unrolls on the beat it is won.

use crate::cels::{Pen, Rgba};
use crate::game::Game;
use toy_kit::paint::Painter;

/// Each seat's colour: the near player's marigold tape, the far player's pink.
pub const TAPE: [Rgba; 2] = [[1.0, 0.56, 0.08, 1.0], [0.98, 0.36, 0.66, 1.0]];
const TAPE_LINE: [Rgba; 2] = [[0.42, 0.18, 0.0, 1.0], [0.40, 0.06, 0.22, 1.0]];
const STAKE: Rgba = [0.70, 0.58, 0.38, 1.0];
const STAKE_LINE: Rgba = [0.22, 0.15, 0.08, 1.0];

fn tone(c: Rgba, k: f32, a: f32) -> Rgba {
    [
        (c[0] * k).min(1.0),
        (c[1] * k).min(1.0),
        (c[2] * k).min(1.0),
        c[3] * a,
    ]
}

/// Where seat `s`'s stake stands (its foot), in that seat's frame: beside the avenue, toward the
/// player's left.
pub fn stake_at(g: &Game, s: usize) -> [f64; 2] {
    let b = &g.bowers[s];
    [b.bower[0] - 64.0, (b.bower[1] - 40.0).max(18.0)]
}

/// One length of flagging tape from `knot`, `len` long (points), streaming to the player's left in the air:
/// a flat ribbon that twists as it flutters (narrow where it turns edge on, its paler back showing past
/// each turn), its free end cut on the slant and fraying into two tails. `limp` hangs it straight down.
#[allow(clippy::too_many_arguments)] // a ribbon's every measure, kept together where it is painted
fn streamer(
    p: &mut Painter,
    pen: &Pen,
    knot: [f32; 2],
    len: f32,
    t: f32,
    s: usize,
    alpha: f32,
    limp: bool,
) {
    const N: usize = 12;
    let mut pts = [[0.0f32; 2]; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let u = i as f32 / (N - 1) as f32;
        *q = if limp {
            [
                knot[0] - 1.5 * u + (t * 1.3 + s as f32).sin() * 0.8 * u,
                knot[1] - len * u,
            ]
        } else {
            let wave = (t * 6.0 - u * 5.0 + s as f32).sin() * 4.2 * u;
            let droop = -10.0 * u * u * (1.0 - len / 60.0).max(0.25);
            [knot[0] - len * u, knot[1] + wave + droop]
        };
    }
    let width = 3.2;
    let front = tone(TAPE[s], 1.0, alpha);
    let back = tone(TAPE[s], 0.72, alpha);
    let edge = tone(TAPE_LINE[s], 1.0, alpha * 0.7);
    let soft = 1.0 + 0.4 * pen.s;
    let face_at = |i: usize| {
        let u = (i as f32 + 0.5) / (N - 1) as f32;
        // the twist: how much of its face shows, and which face
        let turn = (u * 1.7 - t * 2.4 + s as f32 * 0.7).cos();
        let col = if turn >= 0.0 || limp { front } else { back };
        (width * (0.2 + 0.8 * turn.abs()), col)
    };
    for (i, w) in pts.windows(2).enumerate() {
        let (face, _) = face_at(i);
        let (a, b) = (pen.at(w[0]), pen.at(w[1]));
        let sink = |q: [f32; 2]| [q[0] + 0.6 * pen.s, q[1] + 0.9 * pen.s];
        p.line(sink(a), sink(b), (face + 0.3) * pen.s, soft, edge);
    }
    for (i, w) in pts.windows(2).enumerate() {
        let (face, col) = face_at(i);
        p.line(pen.at(w[0]), pen.at(w[1]), face * pen.s, soft, col);
    }
    // the cut end, fraying into two short tails
    let end = pts[N - 1];
    let prev = pts[N - 2];
    let d = [end[0] - prev[0], end[1] - prev[1]];
    let l = d[0].hypot(d[1]).max(1e-3);
    let (dx, dy) = (d[0] / l, d[1] / l);
    for side in [-1.0f32, 1.0] {
        let flick = (t * 9.0 + side * 1.7 + s as f32).sin() * 1.2;
        let tip = [
            end[0] + dx * 5.0 - dy * side * (1.6 + flick),
            end[1] + dy * 5.0 + dx * side * (1.6 + flick),
        ];
        p.line(pen.at(end), pen.at(tip), width * 0.38 * pen.s, soft, front);
    }
}

/// The knot round the stake: the tape wound twice, bunched, its short end sticking out.
fn knot(p: &mut Painter, pen: &Pen, at: [f32; 2], s: usize, alpha: f32) {
    let front = tone(TAPE[s], 1.0, alpha);
    let shade = tone(TAPE[s], 0.7, alpha);
    let edge = tone(TAPE_LINE[s], 1.0, alpha * 0.8);
    let soft = 1.0 + 0.4 * pen.s;
    for (dy, col) in [(1.5f32, shade), (-1.2, front)] {
        let a = pen.at([at[0] - 3.4, at[1] + dy]);
        let b = pen.at([at[0] + 4.2, at[1] + dy - 0.8]);
        p.line(a, b, 2.4 * pen.s, soft, edge);
        p.line(a, b, 1.8 * pen.s, soft, col);
    }
    // the short end, poking out to the right and down
    let a = pen.at([at[0] + 3.4, at[1] - 0.5]);
    let b = pen.at([at[0] + 8.0, at[1] - 5.0]);
    p.line(a, b, 1.3 * pen.s, soft, front);
}

/// Seat `s`'s stake and its tapes: `score` rounds won of `first_to`, the newest unrolling (`unroll`, 0..1
/// since it was won).
pub fn stake(
    p: &mut Painter,
    g: &Game,
    s: usize,
    (score, first_to): (u32, u32),
    unroll: f64,
    t: f64,
    ppp: f64,
) {
    let seat = g.bowers[s].seat;
    let pen = Pen::new(seat.to_screen(stake_at(g, s)), &seat, ppp, 1.0, 1.0);
    let n = first_to.clamp(1, 5);
    let top = 26.0 + 24.0 * n as f32;
    // its painted shadow, then the stake: a split stick pushed into the floor
    p.line(
        pen.at([-3.0, 0.0]),
        pen.at([9.0, -2.0]),
        3.5 * pen.s,
        2.5 * pen.s,
        [0.05, 0.04, 0.02, 0.3],
    );
    p.line(
        pen.at([0.0, 0.0]),
        pen.at([0.6, top]),
        3.2 * pen.s,
        0.9,
        STAKE_LINE,
    );
    p.line(
        pen.at([0.0, 0.0]),
        pen.at([0.6, top]),
        2.3 * pen.s,
        0.9,
        STAKE,
    );
    p.line(
        pen.at([0.8, 2.0]),
        pen.at([1.2, top - 2.0]),
        0.6 * pen.s,
        0.9,
        [0.88, 0.78, 0.56, 1.0],
    );
    let tf = t as f32;
    for k in 0..n {
        let knot_at = [-1.0, top - 8.0 - 24.0 * k as f32];
        let won = k < score;
        let newest = won && k + 1 == score;
        if won {
            let u = if newest {
                unroll.clamp(0.0, 1.0) as f32
            } else {
                1.0
            };
            // unrolls, overshooting a little as the tape snaps out, and settles
            let e = 1.0 - (1.0 - u).powi(3);
            let snap = 1.0 + 0.15 * (u * std::f32::consts::PI).sin();
            streamer(
                p,
                &pen,
                knot_at,
                52.0 * e * snap,
                tf + k as f32,
                s,
                1.0,
                false,
            );
            knot(p, &pen, [0.4, knot_at[1]], s, 1.0);
        } else {
            // a bare notch cut in the stake where a round's tape will be tied: nothing won yet, so no
            // colour (a tag of tape here read, cold, as a round already won)
            p.line(
                pen.at([-0.6, knot_at[1]]),
                pen.at([2.2, knot_at[1] - 0.8]),
                0.5 * pen.s,
                0.9,
                [0.52, 0.42, 0.28, 0.85],
            );
        }
    }
}

/// A ring round seat `s`'s male (his player's colour); before anyone plays a second ring spreads from it,
/// saying hold here.
pub fn ring(p: &mut Painter, g: &Game, s: usize, ready: bool, t: f64, ppp: f64) {
    let b = &g.birds[s];
    let k = ppp as f32;
    // round his body, wherever he is (standing or flying)
    let seat = g.bowers[s].seat;
    let q = seat.to_local(b.p);
    let lift = if b.speed > 90.0 || b.lunge > 0.0 {
        14.0
    } else {
        0.0
    };
    let c = seat.to_screen([q[0], q[1] + (16.0 + lift) * 1.6]);
    let c = [(c[0] * ppp) as f32, (c[1] * ppp) as f32];
    let r = 30.0 * k;
    p.ring(c, r, 3.6 * k, 0.9, TAPE_LINE[s]);
    p.ring(c, r, 2.4 * k, 0.9, TAPE[s]);
    if ready {
        // a second ring spreads from him and fades, slowly
        let u = ((t / 1.8).fract()) as f32;
        let a = 0.6 * (1.0 - u);
        p.ring(c, r + 22.0 * u * k, 2.0 * k, 1.2, tone(TAPE[s], 1.0, a));
    }
}
