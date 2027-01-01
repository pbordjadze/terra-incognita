//! Where everything lies on the table, in the table's own frame: points, `u` across from player 0's left
//! hand, `v` from player 0's edge toward player 1's. The table frame is seat 0's (`toy_kit::seats`) laid
//! over the whole screen, so a phone on its side turns the table with it. Player 1 sits opposite: their
//! own frame is the table turned half round (`Layout::local`).
//!
//! The board runs from one player to the other down the middle of the table, so it can be as large as the
//! phone is long: its big block of twelve at player 1's end, its small block of six at player 0's, each
//! player's own column on their left hand. At each end, nearest the player, a strip of wet clay where their
//! seal is rolled one figure on for each piece they bear off, and between that and the board the ground
//! their dice are thrown on. Each player's pieces wait off the board, stacked beside its frame on their own
//! side by the square they enter on; borne off they stand in the notch beside the bridge, by the square
//! they leave from. At each end, beside the dice's ground and both on the same side of the phone (player
//! 0's right, player 1's left) so the dice handed round the other side never cross them, the clay tag of
//! the toy's player for that end, when the toy plays it. Every end keeps clear of the screen's corners,
//! where the native frame's buttons sit, and of a tall phone's sensor housing and home bar.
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
/// The clay strip's height, in squares.
const STRIP: f64 = 0.88;
/// The dice keep this far (squares) past the strip, clear of its seal held up.
const SEAL_CLEAR: f64 = 0.28;
/// The ground for the dice: at least this many points (a few dice's edges), or this many squares.
const DICE: f64 = 0.85;
const DICE_POINTS: f64 = 76.0;
/// The dice keep this far (squares) from the board's frame.
const BOARD_CLEAR: f64 = 0.25;
/// How far a native frame's corner buttons reach in from the side (points).
pub const CORNER: f64 = 64.0;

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
        let end = STRIP + SEAL_CLEAR + BOARD_CLEAR;
        let board = 8.0 + 2.0 * FRAME;
        let room = Self::edge_room(across, deep);
        let dice = DICE_POINTS.min(deep * 0.13);
        let by_points = (deep - 2.0 * dice - 2.0 * room) / (board + 2.0 * end);
        let by_squares = (deep - 2.0 * room) / (board + 2.0 * (end + DICE));
        let s = (across / 5.8).min(by_points).min(by_squares).max(1.0);
        Layout {
            table,
            across,
            deep,
            s,
            mid: [across * 0.5, deep * 0.5],
        }
    }

    /// The room left at each player's very edge (points): a phone taller than two to one has a sensor
    /// housing at one end and a home bar at the other, both under about 50 points; a squarer screen has
    /// only a status bar's width to keep.
    fn edge_room(across: f64, deep: f64) -> f64 {
        if deep > across * 2.0 {
            46.0
        } else {
            (deep * 0.02).clamp(10.0, 24.0)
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

    /// Where player `p`'s waiting pieces lie, the `k`th from the bottom: off the board, a stack beside its
    /// frame on their own side, just their side of the table's middle (both enter beside it, on the big
    /// block's last squares), shingled toward their end.
    pub fn waiting(&self, p: usize, k: usize) -> [f64; 2] {
        let out = (1.5 + FRAME + 0.2) * self.s + self.piece();
        let (u, toward) = if p == 0 {
            (self.mid[0] - out, -1.0)
        } else {
            (self.mid[0] + out, 1.0)
        };
        [
            u + (k as f64 % 2.0 - 0.5) * self.s * 0.04,
            self.mid[1] + toward * ((FRAME + 0.4) * self.s + k as f64 * self.s * 0.03),
        ]
    }

    /// Where player `p`'s borne-off pieces stand, the `k`th from the bottom: a stack in the notch beside the bridge, by
    /// the square they leave from, at its small block end.
    pub fn home(&self, p: usize, k: usize) -> [f64; 2] {
        let own = if p == 0 { 0 } else { 2 };
        let c = self.cell(5, own);
        [
            c[0] + (k as f64 % 2.0 - 0.5) * self.s * 0.04,
            self.mid[1] - (2.0 - FRAME - 0.4) * self.s + k as f64 * self.s * 0.03,
        ]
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
    /// long enough for the seal and the seven figures it rolls out, in the middle of the end, clear of the
    /// screen's corners.
    pub fn band(&self) -> [f64; 4] {
        let s = self.s;
        let v0 = Self::edge_room(self.across, self.deep);
        let v1 = v0 + STRIP * s;
        let circ = (v1 - v0) * crate::seal::AROUND as f64 / crate::seal::TALL as f64;
        let long = s * 0.25
            + circ / std::f64::consts::PI
            + 7.0 * circ / crate::seal::POSES as f64
            + s * 0.3;
        let u0 = ((self.across - long) * 0.5).max(4.0);
        [u0, v0, u0 + long, v1]
    }

    /// The ground the dice may roll on for player `p`, on the table: `[u0, v0, u1, v1]`, between the strip
    /// and the board, short of the toy's player at that end.
    pub fn dice_ground(&self, p: usize) -> [f64; 4] {
        let b = self.band();
        let (lo, hi) = (
            b[3] + self.s * SEAL_CLEAR,
            self.board_near() - self.s * BOARD_CLEAR,
        );
        let (lo, hi) = (lo.min(hi - 10.0), hi);
        let u0 = self.s * 0.3;
        let u1 = (self.token(0)[0] - self.token_half()[0] - self.s * 0.15).max(u0 + 10.0);
        if p == 0 {
            [u0, lo, u1, hi]
        } else {
            [u0, self.deep - hi, u1, self.deep - lo]
        }
    }

    /// Where the dice wait for player `p`'s throw: on their ground, a little to the player's left of its
    /// middle.
    pub fn dice_rest(&self, p: usize) -> [f64; 2] {
        let g = self.dice_ground(p);
        let k = if p == 0 { 0.42 } else { 0.58 };
        [g[0] + (g[2] - g[0]) * k, (g[1] + g[3]) * 0.5]
    }

    /// Where the toy's player sits for player `p`'s end: a clay tag at that end, beside the dice's ground,
    /// between the strip's end and the phone's side (player 0's right, player 1's left), above the corner's
    /// buttons and short of the board.
    pub fn token(&self, p: usize) -> [f64; 2] {
        let u = (self.band()[2] + self.across) * 0.5;
        let v = (CORNER + self.board_near()) * 0.5;
        if p == 0 {
            [u, v]
        } else {
            [u, self.deep - v]
        }
    }

    /// Where the dice are handed round the board, across the table: past its side away from the tags.
    pub fn round_side(&self) -> f64 {
        -self.across * 0.3
    }

    /// The tag's half size (across, along), points: as tall as its end allows.
    pub fn token_half(&self) -> [f64; 2] {
        let room = (self.across - self.band()[2]) * 0.5 - 6.0;
        let tall = (self.board_near() - CORNER) * 0.5 - 2.0;
        [(self.s * 0.62).min(room), (self.s * 0.95).min(tall)]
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
            // the strips keep clear of the corners' buttons, both ends (the layout is turned half round)
            if l.across > 300.0 {
                assert!(b[0] > CORNER && b[2] < l.across - CORNER, "{size:?} {b:?}");
            }
            // the borne-off stand in the notches, off the squares; the waiting off the board, beside its
            // frame in their own half, on the screen
            let [a, bb] = l.board_sides();
            for p in 0..2 {
                for k in [0, 6] {
                    let q = l.home(p, k);
                    assert!(l.cell_at(q).is_none(), "{size:?} {q:?}");
                    assert!(q[0] > a && q[0] < bb, "{size:?} {q:?}");
                    let w = l.waiting(p, k);
                    let r = l.piece();
                    assert!(w[0] + r < a || w[0] - r > bb, "{size:?} {w:?}");
                    assert!(
                        w[0] - r > 8.0 && w[0] + r < l.across - 8.0,
                        "{size:?} {w:?}"
                    );
                    assert_eq!(l.half(w), p, "{size:?} {w:?}");
                }
            }
            // the board is the size of the phone: at least half as long as the table is deep
            assert!(l.s * 8.0 > l.deep * 0.5, "{size:?} {}", l.s);
        }
    }

    fn sizes() -> [Layout; 4] {
        [
            [390.0, 844.0],
            [320.0, 568.0],
            [1024.0, 1366.0],
            [844.0, 390.0],
        ]
        .map(|size| {
            let edge = if size[0] > size[1] {
                Edge::Right
            } else {
                Edge::Bottom
            };
            Layout::new(size, edge)
        })
    }

    #[test]
    fn each_end_has_its_dice_and_its_tag() {
        for l in sizes() {
            let size = [l.across, l.deep];
            let b = l.band();
            for p in 0..2 {
                let g = l.dice_ground(p);
                assert!(g[3] - g[1] > crate::dice::EDGE * 2.0, "{size:?} {g:?}");
                assert!(g[2] - g[0] > crate::dice::EDGE * 4.0, "{size:?} {g:?}");
                let rest = l.dice_rest(p);
                assert!(rest[0] > g[0] && rest[0] < g[2] && rest[1] > g[1] && rest[1] < g[3]);
                // the tag at its own end: past the strip's end and beside the dice's ground, off the
                // board, above the corners' buttons at that end, its half of the table
                let k = l.token(p);
                let h = l.token_half();
                assert_eq!(l.half(k), p, "{size:?}");
                let own = l.local(p, k);
                assert!(own[1] - h[1] >= CORNER - 0.5, "{size:?} {own:?} {h:?}");
                assert!(
                    own[1] + h[1] <= l.board_near() + 0.5,
                    "{size:?} {own:?} {h:?}"
                );
                assert!(k[0] - h[0] > g[2] && k[0] - h[0] > b[2], "{size:?}");
                assert!(k[0] + h[0] < l.across - 4.0, "{size:?}");
                assert!(h[0] > l.s * 0.3 && h[1] > l.s * 0.5, "{size:?} {h:?}");
                assert!(k[0] > l.mid[0] && l.round_side() < l.mid[0]);
            }
        }
    }
}
