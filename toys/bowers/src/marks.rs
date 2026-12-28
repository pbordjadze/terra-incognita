//! Whose is whose, and the score, painted as the field does it. Researchers band the birds they follow
//! with coloured leg bands and tie coloured flagging tape on a stake by each bower they watch; here each
//! player has one colour, worn as their male's leg bands, ringed on the floor where he stands, and tied as
//! tape on the stake by their bower: one long streamer for each round the female chose them, and a short
//! tag waiting for each round still to win. A new streamer unrolls on the beat it is won.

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

/// One length of tape from `knot` streaming to the player's left, `len` long (points), stirred by the air.
fn streamer(p: &mut Painter, pen: &Pen, knot: [f32; 2], len: f32, t: f32, s: usize, alpha: f32) {
    const N: usize = 7;
    let mut pts = [[0.0f32; 2]; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let u = i as f32 / (N - 1) as f32;
        let wave = (t * 5.5 - u * 4.0 + s as f32).sin() * 3.2 * u;
        let droop = -9.0 * u * u * (1.0 - len / 60.0).max(0.2);
        *q = [knot[0] - len * u, knot[1] + wave + droop];
    }
    let width = 4.6;
    let line = tone(TAPE_LINE[s], 1.0, alpha);
    let fill = tone(TAPE[s], 1.0, alpha);
    let light = tone(TAPE[s], 1.25, alpha);
    for w in pts.windows(2) {
        p.line(pen.at(w[0]), pen.at(w[1]), (width + 0.9) * pen.s, 0.9, line);
    }
    for w in pts.windows(2) {
        p.line(pen.at(w[0]), pen.at(w[1]), width * pen.s, 0.9, fill);
    }
    for w in pts.windows(2) {
        let a = [w[0][0], w[0][1] + 1.6];
        let b = [w[1][0], w[1][1] + 1.6];
        p.line(pen.at(a), pen.at(b), 1.0 * pen.s, 0.9, light);
    }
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
        let knot = [-1.0, top - 8.0 - 24.0 * k as f32];
        let won = k < score;
        let newest = won && k + 1 == score;
        if won {
            // the knot round the stake
            p.disc(pen.at([0.4, knot[1]]), 4.8 * pen.s, 0.9, TAPE_LINE[s]);
            p.disc(pen.at([0.4, knot[1]]), 3.8 * pen.s, 0.9, TAPE[s]);
            let u = if newest {
                unroll.clamp(0.0, 1.0) as f32
            } else {
                1.0
            };
            // unrolls, overshooting a little as the tape snaps out, and settles
            let e = 1.0 - (1.0 - u).powi(3);
            let snap = 1.0 + 0.15 * (u * std::f32::consts::PI).sin();
            streamer(p, &pen, knot, 52.0 * e * snap, tf + k as f32, s, 1.0);
        } else {
            // a loop of the tape, waiting to be tied
            p.ring(
                pen.at([0.4, knot[1]]),
                5.0 * pen.s,
                2.6 * pen.s,
                0.9,
                TAPE_LINE[s],
            );
            p.ring(
                pen.at([0.4, knot[1]]),
                5.0 * pen.s,
                1.5 * pen.s,
                0.9,
                TAPE[s],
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
