//! What the table says without words while a hand is played: whose turn it is (the lamp's pool, and a
//! band of its light along that player's own edge of the table), and where a tile can go (a chalk tick and
//! a glint just past each of the line's open ends).

use crate::cel::Brush;
use crate::game::{End, Laid, Tile};
use crate::scene::{self, alpha, rgb};
use crate::table::{Phase, Sit};
use crate::Dominoes;

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

impl Dominoes {
    /// The lamp's light along the edge of the table where the player whose turn it is sits.
    pub(crate) fn lamp_rim(&self, b: &mut Brush, a: f32) {
        let s = match self.play.phase {
            Phase::Turn { .. } => self.play.turn(),
            Phase::Slide { .. } => self.play.slid.map_or(self.play.turn(), |x| x.seat),
            _ => return,
        };
        let seat = self.layout.seat(s);
        let across = seat.size()[0];
        let u = self.layout.tile[s];
        let up = seat.edge.up();
        let along = [-up[1], up[0]];
        let c = seat.to_screen([across * 0.5, u * 0.18]);
        let half = (self.row_half(s) + 3.2 * u).min(across * 0.5);
        b.soft(
            c,
            [half, u * 0.5],
            along,
            u * 0.5,
            u * 0.45,
            alpha(rgb(255, 222, 140), 0.9 * a),
        );
    }

    /// A short chalk tick and a slow glint just past each open end of the line, while a hand is played and
    /// no tile is being dragged (a dragged tile has its own lamps).
    pub(crate) fn open_ends(&self, b: &mut Brush) {
        if self.drag.is_some() || !matches!(self.play.phase, Phase::Turn { .. }) {
            return;
        }
        let h = &self.play.game.hand;
        let Some(ends) = h.ends else {
            return;
        };
        let s = self.play.turn();
        // a person who is choosing between ends sees the chosen tile's own ghosts instead
        if self.play.sit[s] == Sit::Person && self.chosen.is_some() {
            return;
        }
        for (i, end) in [End::A, End::B].into_iter().enumerate() {
            let n = ends[i];
            let laid = Laid {
                tile: Tile::new(n, if n == 0 { 1 } else { 0 }),
                arm: end,
                inner: n,
                outer: if n == 0 { 1 } else { 0 },
                by: s,
            };
            let g = self.layout.ghost(&h.line, laid);
            let w = g.w;
            let at = add(g.c, g.axis, -w * 0.45);
            let n_ = [-g.axis[1], g.axis[0]];
            let tw = (self.t * 2.2 + i as f64 * 2.1).sin() * 0.5 + 0.5;
            b.soft(
                at,
                [w * 0.32, w * 0.32],
                [1.0, 0.0],
                w * 0.32,
                w * 0.22,
                alpha(scene::WARM, (0.35 + 0.25 * tw) as f32),
            );
            // the tick: a short stroke across the line's way, as a player marks where it goes on
            b.stroke(
                add(at, n_, -w * 0.3),
                add(at, n_, w * 0.3),
                w * 0.06,
                alpha(scene::CHALK, 0.9),
                false,
            );
            // the glint: a small four-pointed star of light on the tick
            let r = w * (0.16 + 0.06 * tw);
            for d in [g.axis, n_] {
                b.stroke(
                    add(at, d, -r),
                    add(at, d, r),
                    w * 0.025,
                    alpha(rgb(255, 252, 238), (0.7 + 0.3 * tw) as f32),
                    false,
                );
            }
        }
    }
}
