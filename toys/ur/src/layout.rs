//! Where everything lies on the table, in the table's own frame: points, `u` across from player 0's left
//! hand, `v` from player 0's edge toward player 1's. The table frame is seat 0's (`toy_kit::seats`) laid
//! over the whole screen, so a phone on its side turns the table with it. Player 1 sits opposite: their
//! own frame is the table turned half round (`Layout::local`).
//!
//! Between the players, the board, lengthwise across the table as Kendall had it ("the board placed
//! lengthwise between them"); each player's own row nearer them. Toward each player from the board, the
//! ground where the dice are thrown, and nearest each, a strip of wet clay where their seal is rolled.

use crate::game::{cell, is_square};
use toy_kit::seats::{Edge, Seat};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The table over the whole screen, as seat 0 sits.
    pub table: Seat,
    /// The table's size: across and deep (points).
    pub across: f64,
    pub deep: f64,
    /// A square's side (points).
    pub s: f64,
    /// The board's middle.
    pub mid: [f64; 2],
}

impl Layout {
    /// The layout for a screen `size` points, player 0 at `edge`.
    pub fn new(size: [f64; 2], edge: Edge) -> Layout {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let table = Seat {
            edge,
            rect: [0.0, 0.0, size[0], size[1]],
        };
        let [across, deep] = table.size();
        let s = (across / 8.8).min(deep / 19.0).max(1.0);
        Layout {
            table,
            across,
            deep,
            s,
            mid: [across * 0.5, deep * 0.5],
        }
    }

    /// A table point on the screen (points).
    pub fn screen(&self, q: [f64; 2]) -> [f64; 2] {
        self.table.to_screen(q)
    }

    /// A screen point (points) on the table.
    pub fn at(&self, p: [f64; 2]) -> [f64; 2] {
        self.table.to_local(p)
    }

    /// Player `p`'s own frame: a table point as they see it (the same map both ways).
    pub fn local(&self, p: usize, q: [f64; 2]) -> [f64; 2] {
        if p == 0 {
            q
        } else {
            [self.across - q[0], self.deep - q[1]]
        }
    }

    /// The middle of a board cell (column 0 to 7, row 0 to 2) on the table.
    pub fn cell(&self, col: u8, row: u8) -> [f64; 2] {
        [
            self.mid[0] + (col as f64 - 3.5) * self.s,
            self.mid[1] + (row as f64 - 1.0) * self.s,
        ]
    }

    /// Where route square `sq` (1 to 14) of player `p` lies.
    pub fn square(&self, p: usize, sq: u8) -> [f64; 2] {
        let (c, r) = cell(p, sq);
        self.cell(c, r)
    }

    /// The board cell under a table point, if it is a square.
    pub fn cell_at(&self, q: [f64; 2]) -> Option<(u8, u8)> {
        let c = ((q[0] - self.mid[0]) / self.s + 4.0).floor();
        let r = ((q[1] - self.mid[1]) / self.s + 1.5).floor();
        if !(0.0..8.0).contains(&c) || !(0.0..3.0).contains(&r) {
            return None;
        }
        let (c, r) = (c as u8, r as u8);
        is_square(c, r).then_some((c, r))
    }

    /// A piece's radius.
    pub fn piece(&self) -> f64 {
        self.s * 0.4
    }

    /// Where player `p`'s waiting pieces stand, the `k`th from the bottom of the stack: in the notch beside
    /// the bridge, next to where they enter, stacked toward the player.
    pub fn waiting(&self, p: usize, k: usize) -> [f64; 2] {
        self.stack(p, 4, k)
    }

    /// Where player `p`'s borne-off pieces stand: in the notch next to where they leave the board.
    pub fn home(&self, p: usize, k: usize) -> [f64; 2] {
        self.stack(p, 5, k)
    }

    fn stack(&self, p: usize, col: u8, k: usize) -> [f64; 2] {
        let own = if p == 0 { 0 } else { 2 };
        let c = self.cell(col, own);
        let toward = if p == 0 { -1.0 } else { 1.0 };
        // a little leaning heap: each piece a shade toward the player and to the side
        [
            c[0] + (k as f64 % 2.0 - 0.5) * self.s * 0.05,
            c[1] + toward * (k as f64 * self.s * 0.11 - self.s * 0.05),
        ]
    }

    /// The near edge of the board (with its frame) as player `p` sees it, from their edge.
    pub fn board_near(&self) -> f64 {
        self.mid[1] - 1.5 * self.s - self.s * 0.17
    }

    /// Player `p`'s strip of clay in their own frame: from their edge `v0` to `v1`, across `u0` to `u1`.
    pub fn band(&self) -> [f64; 4] {
        let v0 = (self.s * 1.3).max(self.deep * 0.06);
        let v1 = v0 + self.s * 1.45;
        let m = (self.s * 1.2).max(40.0);
        [m, v0, self.across - m, v1]
    }

    /// The ground the dice may roll on for player `p`, on the table: `[u0, v0, u1, v1]`.
    pub fn dice_ground(&self, p: usize) -> [f64; 4] {
        let b = self.band();
        let (lo, hi) = (b[3] + self.s * 0.2, self.board_near() - self.s * 0.15);
        let (lo, hi) = (lo.min(hi - 10.0), hi);
        let (u0, u1) = (self.s * 0.3, self.across - self.s * 0.3);
        if p == 0 {
            [u0, lo, u1, hi]
        } else {
            [u0, self.deep - hi, u1, self.deep - lo]
        }
    }

    /// Where the dice wait for player `p`'s throw.
    pub fn dice_rest(&self, p: usize) -> [f64; 2] {
        let g = self.dice_ground(0);
        let local = [self.across * 0.3, (g[1] + g[3]) * 0.5];
        self.local(p, local)
    }

    /// The token that says how strongly the toy plays a side, in player `p`'s part of the table.
    pub fn token(&self, p: usize) -> [f64; 2] {
        let g = self.dice_ground(0);
        let local = [self.across - self.s * 1.4, (g[1] + g[3]) * 0.5];
        self.local(p, local)
    }

    /// Which player's half a table point is in.
    pub fn half(&self, q: [f64; 2]) -> usize {
        usize::from(q[1] > self.mid[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_and_points_agree() {
        let l = Layout::new([390.0, 844.0], Edge::Bottom);
        for p in 0..2 {
            for sq in 1..=14 {
                let q = l.square(p, sq);
                assert_eq!(l.cell_at(q), Some(cell(p, sq)));
            }
        }
        // player 0's row is nearer the bottom of an upright phone
        let near = l.screen(l.square(0, 1));
        let far = l.screen(l.square(1, 1));
        assert!(near[1] > far[1]);
        assert!(l.cell_at(l.cell(4, 0)).is_none());
    }

    #[test]
    fn everything_fits_on_the_screen() {
        for size in [
            [390.0, 844.0],
            [320.0, 568.0],
            [1024.0, 1366.0],
            [844.0, 390.0],
        ] {
            let edge = if size[0] > size[1] {
                Edge::Right
            } else {
                Edge::Bottom
            };
            let l = Layout::new(size, edge);
            let corners = [l.cell(0, 0), l.cell(7, 2)];
            for c in corners {
                let p = l.screen(c);
                assert!(
                    p[0] > 0.0 && p[0] < size[0] && p[1] > 0.0 && p[1] < size[1],
                    "{size:?}"
                );
            }
            for p in 0..2 {
                let g = l.dice_ground(p);
                assert!(g[3] - g[1] > l.s * 2.0, "{size:?} {g:?}");
                let b = l.band();
                assert!(b[3] < l.board_near(), "{size:?}");
            }
        }
    }
}
