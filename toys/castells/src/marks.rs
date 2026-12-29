//! The score, scratched into the print at every seat's edge, the right way up for whoever sits there, and
//! stencilled in that seat's dye: one little castell for each tower this run brought down whole, as tall as
//! it was (three dots a level, the pom de dalt narrowing, as the barrera's tally chalks them), the one going
//! up now growing dot by dot as its levels climb, and a line at the height of tonight's record, the one to
//! beat. A tower brought down whole is struck big and settles into the row; a fall strikes the row through
//! and the next run starts a clean one. Under each finger, a ring of its seat's dye: whose hands are whose.

use crate::dolls::Pen;
use crate::game::{Game, Outcome};
use crate::tower::{Castell, Stage};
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

/// How many people stand on level `l` of a castell of `levels` (as `Plan::people`).
fn people(levels: u8, l: u8) -> usize {
    if l == levels || l + 1 == levels {
        1
    } else if l + 2 == levels {
        2
    } else {
        3
    }
}

/// One seat's row, in the seat's own frame (points: x along its edge from the player's left, y inward).
struct Row<'a> {
    seat: &'a Seat,
    dye: u8,
    /// a dot's spacing (points)
    dot: f64,
    ppp: f64,
}

impl Row<'_> {
    fn px(&self, q: [f64; 2]) -> [f64; 2] {
        let p = self.seat.to_screen(q);
        [p[0] * self.ppp, p[1] * self.ppp]
    }

    /// A castell's mark of `levels` with `up` of them shown, its foot's middle at `at` (seat frame), `k`
    /// times its size; `solid` chalked hard, or only sketched while it climbs.
    fn castell(&self, pen: &mut Pen, at: [f64; 2], levels: u8, up: u8, k: f64, solid: bool) {
        let d = self.dot * k;
        let r = d * 0.3 * self.ppp;
        let a = if solid { 1.0 } else { 0.55 };
        for l in 1..=up.min(levels) {
            let n = people(levels, l);
            for i in 0..n {
                let q = [
                    at[0] + (i as f64 - (n as f64 - 1.0) * 0.5) * d,
                    at[1] + (l as f64 - 0.5) * d,
                ];
                let p = self.px(q);
                // the scratch wavers a little: the hand that made it
                let w = pen.rng.signed() * 0.06 * d * self.ppp;
                let c = [p[0] + w, p[1] - w];
                pen.p.disc(
                    [c[0] as f32, c[1] as f32],
                    r as f32,
                    (0.8 * self.ppp) as f32,
                    pm([CHALK[0], CHALK[1], CHALK[2], CHALK[3] * a]),
                );
                pen.stencil(c, c, r * 1.25, self.dye);
            }
        }
    }

    fn line(&self, pen: &mut Pen, a: [f64; 2], b: [f64; 2], w: f64, alpha: f32) {
        let (pa, pb) = (self.px(a), self.px(b));
        let r = w * self.ppp;
        pen.p.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            r as f32,
            (0.8 * self.ppp) as f32,
            pm([CHALK[0], CHALK[1], CHALK[2], CHALK[3] * alpha]),
        );
        pen.stencil(pa, pb, r * 1.3, self.dye);
    }
}

/// Every seat's row: the run, the tower going up, the record.
pub fn rows(pen: &mut Pen, game: &Game, c: &Castell, t: f64, ppp: f64, big: bool) {
    let dot = if big { 13.0 } else { 8.0 };
    let inset = if big { 30.0 } else { 26.0 };
    let gap = dot * 4.2;
    let climbing = c.standing() || matches!(c.stage, Stage::Forming);
    let fallen = matches!(c.stage, Stage::Fallen);
    let up = if c.standing() {
        c.built.floor() as u8
    } else {
        0
    };
    let fresh = match game.ended {
        Some((at, Outcome::Descarregat(_))) => (t - at).max(0.0),
        _ => 10.0,
    };
    for (i, seat) in game.seats.iter().enumerate() {
        if !game.sat.get(i).copied().unwrap_or(false) {
            continue;
        }
        let row = Row {
            seat,
            dye: i as u8,
            dot,
            ppp,
        };
        let across = seat.size()[0];
        let n = game.run.len().min(crate::game::KEPT) + usize::from(climbing && !fallen);
        let shown = &game.run[game.run.len().saturating_sub(crate::game::KEPT)..];
        let width = gap * (n.max(1) as f64 - 1.0);
        let x0 = (across * 0.5 - width * 0.5).max(gap);
        for (k, &levels) in shown.iter().enumerate() {
            let last = k + 1 == shown.len();
            // struck big when it comes down whole, settling into the row
            let pop = if last && fresh < 0.9 {
                1.0 + 0.9 * (1.0 - fresh / 0.9)
            } else {
                1.0
            };
            row.castell(pen, [x0 + gap * k as f64, inset], levels, levels, pop, true);
        }
        if climbing && !fallen {
            let k = shown.len();
            let levels = c.plan.levels;
            row.castell(pen, [x0 + gap * k as f64, inset], levels, up, 1.0, false);
        }
        // tonight's record: the line to beat, across the row
        if game.record > 0 {
            let y = inset + game.record as f64 * dot + dot * 0.3;
            let a = x0 - gap * 0.6;
            let b = x0 + width + gap * 0.6;
            let w = if t - game.raised < 2.0 { 2.2 } else { 1.3 };
            row.line(pen, [a, y], [b, y], w, 0.9);
        }
        // a fall strikes this run through
        if fallen && !shown.is_empty() {
            let a = [x0 - gap * 0.5, inset];
            let b = [x0 + width + gap * 0.5, inset + 7.0 * dot];
            row.line(pen, a, b, 2.0, 0.95);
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
