//! The score, chalked into the print at every seat's edge, the right way up for whoever sits there, and
//! stencilled in that seat's dye: a little casteller for each tower that seat has won, arm raised as the
//! enxaneta's is, on a chalk line with room for three (the night's winner fills it). A tower won is struck
//! big and settles into the row; at the night's end the winner's row stands tall and the others' fade. Under
//! each finger, a ring of its seat's dye: whose hands are whose.

use crate::dolls::Pen;
use crate::game::{Game, FIRST_TO};
use toy_kit::paint::pm;
use toy_kit::seats::Seat;

/// A finger on the glass: where it is (points), whose, since when.
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub id: u64,
    pub at: [f64; 2],
    pub seat: u8,
    pub since: f64,
}

/// The most rings drawn under fingers.
pub const RINGS: usize = 16;

const CHALK: [f32; 4] = [0.97, 0.96, 0.92, 0.95];

/// One seat's row, in the seat's own frame (points: x along its edge from the player's left, y inward).
struct Row<'a> {
    seat: &'a Seat,
    dye: u8,
    ppp: f64,
}

impl Row<'_> {
    fn px(&self, q: [f64; 2]) -> [f64; 2] {
        let p = self.seat.to_screen(q);
        [p[0] * self.ppp, p[1] * self.ppp]
    }

    /// A chalk stroke from `a` to `b` (seat frame), `w` points thick, dyed if `dyed`.
    fn line(&self, pen: &mut Pen, a: [f64; 2], b: [f64; 2], w: f64, alpha: f32, dyed: bool) {
        let (pa, pb) = (self.px(a), self.px(b));
        // the chalk wavers a little: the hand that made it
        let j = pen.rng.signed() * 0.25 * self.ppp;
        let r = w * self.ppp;
        pen.p.line(
            [pa[0] as f32, (pa[1] + j) as f32],
            [pb[0] as f32, (pb[1] - j) as f32],
            r as f32,
            (0.8 * self.ppp) as f32,
            pm([CHALK[0], CHALK[1], CHALK[2], CHALK[3] * alpha]),
        );
        if dyed {
            pen.stencil(pa, pb, r * 1.6, self.dye);
        }
    }

    /// A casteller `h` points tall, feet at `at` (seat frame), one arm raised.
    fn figure(&self, pen: &mut Pen, at: [f64; 2], h: f64, alpha: f32) {
        let w = h * 0.075;
        let hip = [at[0], at[1] + h * 0.42];
        let neck = [at[0], at[1] + h * 0.78];
        let head = self.px([at[0], at[1] + h * 0.9]);
        self.line(pen, [at[0] - h * 0.13, at[1]], hip, w, alpha, true);
        self.line(pen, [at[0] + h * 0.13, at[1]], hip, w, alpha, true);
        self.line(pen, hip, neck, w * 1.5, alpha, true);
        // the faixa: the sash at the waist, dark
        let (fa, fb) = (
            self.px([at[0] - h * 0.07, hip[1] + h * 0.05]),
            self.px([at[0] + h * 0.07, hip[1] + h * 0.05]),
        );
        pen.p.line(
            [fa[0] as f32, fa[1] as f32],
            [fb[0] as f32, fb[1] as f32],
            (w * 0.9 * self.ppp) as f32,
            (0.6 * self.ppp) as f32,
            pm([0.1, 0.08, 0.07, alpha]),
        );
        // one arm out, the other raised high: the enxaneta's aleta
        self.line(
            pen,
            neck,
            [at[0] - h * 0.24, at[1] + h * 0.6],
            w,
            alpha,
            true,
        );
        self.line(
            pen,
            neck,
            [at[0] + h * 0.2, at[1] + h * 1.12],
            w,
            alpha,
            true,
        );
        let r = h * 0.1 * self.ppp;
        pen.p.disc(
            [head[0] as f32, head[1] as f32],
            r as f32,
            (0.8 * self.ppp) as f32,
            pm([CHALK[0], CHALK[1], CHALK[2], CHALK[3] * alpha]),
        );
        pen.stencil(head, head, r * 1.3, self.dye);
    }
}

/// Every played seat's row: a figure for each tower it has won, room for the rest.
pub fn rows(pen: &mut Pen, game: &Game, t: f64, ppp: f64, big: bool) {
    let h = if big { 50.0 } else { 34.0 };
    let inset = if big { 26.0 } else { 18.0 };
    let gap = h * 0.85;
    let winner = game.winner();
    let scores = game.m.scores();
    for (i, seat) in game.seats.iter().enumerate() {
        if !game.sat.get(i).copied().unwrap_or(false) {
            continue;
        }
        let row = Row {
            seat,
            dye: i as u8,
            ppp,
        };
        let won = scores.get(i).copied().unwrap_or(0).min(FIRST_TO) as usize;
        let mid = seat.size()[0] * 0.5;
        let x0 = mid - gap * (FIRST_TO as f64 - 1.0) * 0.5;
        // at the night's end the winner's row stands tall; the others' fade
        let (k, alpha) = match winner {
            Some(w) if w == i => (1.35 + 0.08 * (t * 3.0).sin(), 1.0),
            Some(_) => (0.85, 0.35),
            None => (1.0, 1.0),
        };
        let fresh = match game.won_at {
            Some((at, who)) if who == i => (t - at).max(0.0),
            _ => 10.0,
        };
        for s in 0..FIRST_TO as usize {
            let x = x0 + gap * s as f64 * k;
            if s < won {
                // the last won is struck big, settling into the row
                let pop = if s + 1 == won && fresh < 1.0 {
                    1.0 + 0.8 * (1.0 - fresh)
                } else {
                    1.0
                };
                row.figure(pen, [x, inset], h * k * pop, alpha);
            } else {
                // room for one more: a short chalk mark on the line
                let a = [x - h * 0.16, inset];
                let b = [x + h * 0.16, inset];
                row.line(pen, a, b, 1.6, 0.6 * alpha, true);
            }
        }
    }
}

/// A ring of dye under each finger, the seat's own: drawn on the print round the fingertip.
pub fn rings(pen: &mut Pen, fingers: &[Finger], t: f64, ppp: f64) {
    for f in fingers.iter().take(RINGS) {
        let c = [f.at[0] * ppp, f.at[1] * ppp];
        // it lands wide and closes in on the finger
        let age = (t - f.since).clamp(0.0, 0.4) / 0.4;
        let r = (46.0 - 10.0 * age) * ppp;
        pen.p.ring(
            [c[0] as f32, c[1] as f32],
            r as f32,
            (3.0 * ppp) as f32,
            (1.0 * ppp) as f32,
            pm([CHALK[0], CHALK[1], CHALK[2], 0.85]),
        );
        pen.stencil_ring(c, r, 5.0 * ppp, f.seat);
    }
}
