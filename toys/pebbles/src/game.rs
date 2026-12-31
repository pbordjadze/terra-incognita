//! Seats, rounds and marks: the one small seam a party toy keeps. The seats and the rounds are the kit's
//! (`toy_kit::seats`, `toy_kit::rounds`); what is the toy's own is each seat's mark, laid in pale quartz
//! pebbles round its nest, on its bird's belly, where its fingers land and in its row of rounds won.
//!
//! The match: Ready (the colony plays its own rounds), Countdown (the stones go back to the moraine),
//! Playing, Point (the melt has come; the dry nest lit, the rest under water), Won.

pub use toy_kit::rounds::{tally, Event as MatchEvent, Match, Outcome, Play, Rules, Stage};
pub use toy_kit::seats::{Edge, Seat, Seats};

/// The seats round the table.
pub const SEATS: usize = 4;

/// The match's shape: four nests, first to three dry rounds.
pub fn rules() -> Rules {
    Rules {
        players: SEATS,
        play: Play::Against,
        first_to: 3,
        countdown: 1.2,
        point_pause: 4.5,
        won_pause: 2.0,
    }
}

/// A seat's "up" (from its edge into the table) and its player's right, on the screen (unit).
pub fn frame(seat: &Seat) -> ([f64; 2], [f64; 2]) {
    let a = seat.angle();
    ([a.sin(), -a.cos()], [a.cos(), a.sin()])
}

/// Seat `s`'s mark: a ring, a cross, a triangle pointing away from its player, a square. Shapes that read
/// the same from any side of the table and are told apart at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Ring,
    Cross,
    Triangle,
    Square,
}

pub fn mark(s: usize) -> Mark {
    [Mark::Ring, Mark::Cross, Mark::Triangle, Mark::Square][s % 4]
}

/// The places of the pebbles that lay a mark out, `r` across from its middle and about `gap` apart, in
/// its player's frame (x to their right, y away from them), into `out`.
pub fn pebbles(m: Mark, r: f64, gap: f64, out: &mut Vec<[f64; 2]>) {
    out.clear();
    let gap = gap.max(1e-3);
    let line = |a: [f64; 2], b: [f64; 2], last: bool, out: &mut Vec<[f64; 2]>| {
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let n = ((l / gap).round() as usize).clamp(1, 64);
        let end = if last { n + 1 } else { n };
        for k in 0..end {
            let f = k as f64 / n as f64;
            out.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
        }
    };
    let corners = |n: usize, turn: f64| -> Vec<[f64; 2]> {
        (0..n)
            .map(|k| {
                let a = turn + std::f64::consts::TAU * k as f64 / n as f64;
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    };
    match m {
        Mark::Ring => {
            let n = ((std::f64::consts::TAU * r / gap).round() as usize).clamp(5, 64);
            out.extend(corners(n, 0.0));
        }
        Mark::Cross => {
            line([-r, 0.0], [r, 0.0], true, out);
            line([0.0, -r], [0.0, -gap * 0.9], true, out);
            line([0.0, gap * 0.9], [0.0, r], true, out);
        }
        Mark::Triangle | Mark::Square => {
            let (n, turn) = if m == Mark::Triangle {
                (3, std::f64::consts::FRAC_PI_2)
            } else {
                (4, std::f64::consts::FRAC_PI_4)
            };
            // a square's corners a little nearer, so it is no larger than the ring
            let c: Vec<[f64; 2]> = corners(n, turn)
                .into_iter()
                .map(|p| {
                    if n == 4 {
                        [p[0] * 0.86, p[1] * 0.86]
                    } else {
                        p
                    }
                })
                .collect();
            for k in 0..n {
                line(c[k], c[(k + 1) % n], false, out);
            }
        }
    }
}

/// How a round came out for the match: the dry nest's seat, or a draw.
pub fn outcome(who: Option<usize>) -> Outcome {
    match who {
        Some(s) => Outcome::Seat(s),
        None => Outcome::Draw,
    }
}

/// The seat whose result stands now (a round's or the match's), and how long it has stood (s).
pub fn standing(m: &Match) -> Option<(Option<usize>, f64)> {
    let seat = |o: Outcome| match o {
        Outcome::Seat(s) => Some(s),
        _ => None,
    };
    match m.stage() {
        Stage::Point { outcome, left } => Some((seat(outcome), m.rules().point_pause - left)),
        Stage::Won { outcome, for_s } => Some((seat(outcome), for_s)),
        _ => None,
    }
}
