//! Where everything lies on the table, in the table's own frame: points, `u` across from player 0's left
//! hand, `v` from player 0's edge toward player 1's. The table frame is seat 0's (`toy_kit::seats`) laid
//! over the whole screen, so a phone on its side turns the table with it. Player 1 sits opposite: their
//! own frame is the table turned half round (`Layout::local`).
//!
//! The board runs from one player to the other down the middle of the table, so it can be as large as the
//! phone is long: its big block of twelve at player 1's end, its small block of six at player 0's, each
//! player's own column on their left hand. At each end, nearest the player, a strip of wet clay where their
//! seal is rolled one figure on for each piece they bear off, the borne-off pieces stacked beside it, and
//! between that and the board the ground their dice are thrown on. Beside the board in each player's half,
//! on their right, the clay tag of the toy's player when the toy plays that end.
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

/// The board's frame, in squares.
pub const FRAME: f64 = 1.0 / 6.0;
/// The clay strip's height and the gaps, in squares.
const STRIP: f64 = 0.88;
const GAP: f64 = 0.1;
/// The ground for the dice: at least this many points (a few dice's edges), or this many squares.
const DICE: f64 = 0.85;
const DICE_POINTS: f64 = 88.0;

impl Layout {
    /// The layout for a screen `size` points, player 0 at `edge`.
    pub fn new(size: [f64; 2], edge: Edge) -> Layout {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let table = Seat {
            edge,
            rect: [0.0, 0.0, size[0], size[1]],
        };
        let [across, deep] = table.size();
        // the dice are their own size whatever the board's: their ground needs a few of their edges, or
        // (on a large screen) some of a square
        let end = 0.25 + STRIP + 2.0 * GAP;
        let board = 8.0 + 2.0 * FRAME;
        let by_points = (deep - 2.0 * DICE_POINTS) / (board + 2.0 * end);
        let by_squares = deep / (board + 2.0 * (end + DICE));
        let s = (across / 5.8).min(by_points).min(by_squares).max(1.0);
        Layout {
            table,
            across,
            deep,
            s,
            mid: [across * 0.5, deep * 0.5],
        }
    }

    /// The room left at each player's very edge (squares, for a square of `s` points).
    fn edge_room(s: f64) -> f64 {
        (10.0 / s).max(0.15)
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

    /// The middle of a board cell (column 0 to 7, row 0 to 2) on the table: column 0 at player 1's end,
    /// row 0 (player 0's own) on player 0's left.
    pub fn cell(&self, col: u8, row: u8) -> [f64; 2] {
        [
            self.mid[0] + (row as f64 - 1.0) * self.s,
            self.mid[1] + (3.5 - col as f64) * self.s,
        ]
    }

    /// Where route square `sq` (1 to 14) of player `p` lies.
    pub fn square(&self, p: usize, sq: u8) -> [f64; 2] {
        let (c, r) = cell(p, sq);
        self.cell(c, r)
    }

    /// The board cell under a table point, if it is a square.
    pub fn cell_at(&self, q: [f64; 2]) -> Option<(u8, u8)> {
        let c = (4.0 - (q[1] - self.mid[1]) / self.s).floor();
        let r = ((q[0] - self.mid[0]) / self.s + 1.5).floor();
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

    /// Where player `p`'s waiting pieces lie, the `k`th from the bottom: shingled down the notch beside the
    /// bridge, the top one nearest the square they enter on.
    pub fn waiting(&self, p: usize, k: usize) -> [f64; 2] {
        let own = if p == 0 { 0 } else { 2 };
        let c = self.cell(5, own);
        [
            c[0] + (k as f64 % 2.0 - 0.5) * self.s * 0.04,
            c[1] + k as f64 * self.s * 0.15,
        ]
    }

    /// Where player `p`'s borne-off pieces stand, the `k`th from the bottom: a stack at their end, beside
    /// their strip of clay.
    pub fn home(&self, p: usize, k: usize) -> [f64; 2] {
        let b = self.band();
        let local = [
            b[2] + self.s * 0.55 + (k as f64 % 2.0 - 0.5) * self.s * 0.04,
            (b[1] + b[3]) * 0.5 + k as f64 * self.s * 0.05,
        ];
        self.local(p, local)
    }

    /// The board's end nearer player 0 (with its frame), on the table.
    pub fn board_near(&self) -> f64 {
        self.mid[1] - (4.0 + FRAME) * self.s
    }

    /// The board's sides (with its frame), across the table.
    pub fn board_sides(&self) -> [f64; 2] {
        let w = (1.5 + FRAME) * self.s;
        [self.mid[0] - w, self.mid[0] + w]
    }

    /// Each figure's width along a strip (points): a quarter of the seal's round.
    pub fn pitch(&self) -> f64 {
        let b = self.band();
        (b[3] - b[1]) * crate::seal::AROUND as f64
            / crate::seal::TALL as f64
            / crate::seal::POSES as f64
    }

    /// Player `p`'s strip of clay in their own frame: from their edge `v0` to `v1`, across `u0` to `u1`,
    /// long enough for the seal and the seven figures it rolls out; the home stack beside it, the two
    /// together in the middle of the end, clear of the screen's corners.
    pub fn band(&self) -> [f64; 4] {
        let s = self.s;
        let v0 = Self::edge_room(s) * s;
        let v1 = v0 + STRIP * s;
        let circ = (v1 - v0) * crate::seal::AROUND as f64 / crate::seal::TALL as f64;
        let long = s * 0.25
            + circ / std::f64::consts::PI
            + 7.0 * circ / crate::seal::POSES as f64
            + s * 0.3;
        let all = long + s * 1.1;
        let u0 = ((self.across - all) * 0.5).max(4.0);
        [u0, v0, u0 + long, v1]
    }

    /// The ground the dice may roll on for player `p`, on the table: `[u0, v0, u1, v1]`.
    pub fn dice_ground(&self, p: usize) -> [f64; 4] {
        let b = self.band();
        let (lo, hi) = (b[3] + self.s * GAP, self.board_near() - self.s * 0.15);
        let (lo, hi) = (lo.min(hi - 10.0), hi);
        let (u0, u1) = (self.s * 0.3, self.across - self.s * 0.3);
        if p == 0 {
            [u0, lo, u1, hi]
        } else {
            [
                self.across - u1,
                self.deep - hi,
                self.across - u0,
                self.deep - lo,
            ]
        }
    }

    /// Where the dice wait for player `p`'s throw.
    pub fn dice_rest(&self, p: usize) -> [f64; 2] {
        let g = self.dice_ground(0);
        let local = [self.across * 0.36, (g[1] + g[3]) * 0.5];
        self.local(p, local)
    }

    /// Where the toy's player sits for player `p`'s end: a clay tag beside the board on their right.
    pub fn token(&self, p: usize) -> [f64; 2] {
        let right = self.board_sides()[1];
        let local = [
            (right + self.across) * 0.5,
            self.board_near() + self.s * 1.9,
        ];
        self.local(p, local)
    }

    /// The tag's half size (across, along), points.
    pub fn token_half(&self) -> [f64; 2] {
        let room = (self.across - self.board_sides()[1]) * 0.5 - 4.0;
        [(self.s * 0.62).min(room), self.s * 0.95]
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
        // player 0's own column on their left of an upright phone, and the board's small block at their end
        let near = l.screen(l.square(0, 1));
        let far = l.screen(l.square(1, 1));
        assert!(near[0] < far[0]);
        assert!(l.screen(l.square(0, 14))[1] > l.screen(l.square(0, 4))[1]);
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
            let b = l.band();
            assert!(b[3] < l.board_near(), "{size:?}");
            assert!(
                b[0] > 0.0 && l.home(0, 6)[0] + l.piece() < l.across,
                "{size:?} {b:?}"
            );
            for p in 0..2 {
                let g = l.dice_ground(p);
                assert!(g[3] - g[1] > crate::dice::EDGE * 2.0, "{size:?} {g:?}");
                let k = l.token(p);
                let h = l.token_half();
                assert!(
                    k[0] - h[0] > l.board_sides()[1] || k[0] + h[0] < l.board_sides()[0],
                    "{size:?}"
                );
            }
            // the board is the size of the phone: at least half as long as the table is deep
            assert!(l.s * 8.0 > l.deep * 0.5, "{size:?} {}", l.s);
        }
    }
}
