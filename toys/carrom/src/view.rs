//! Where the board lies on the screen, and the seats round it: the kit's seats (`toy_kit::seats`) give each
//! player an edge and a frame the right way up for them; the board is laid square in the middle, turned so
//! seat 0's side is at seat 0's edge (on a phone on its side, its bottom is the screen's right).

use crate::board::HALF;
use crate::shot::{turn, unturn};
use toy_kit::seats::{Seat, Seats};

/// The frame round the playing surface (m): real boards have borders of 5 to 10 cm (the thinnest here, so the
/// playing surface gets the phone's width).
pub const FRAME: f64 = 0.05;

#[derive(Clone, Debug)]
pub struct View {
    pub seats: Seats,
    /// The screen in points, and its middle.
    pub size: [f64; 2],
    /// Points a metre of board.
    pub s: f64,
    /// Seat 0's frame, and the board's centre in it.
    zero: Seat,
    mid: [f64; 2],
    /// Quarter turns round the board from seat 0 to each seat.
    quarter: usize,
}

impl View {
    pub fn new(players: usize, size: [f64; 2]) -> View {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let seats = Seats::facing(players, size);
        let zero = *seats.seat(0);
        let mid = zero.to_local([size[0] * 0.5, size[1] * 0.5]);
        let (short, long) = (size[0].min(size[1]), size[0].max(size[1]));
        let whole = 2.0 * (HALF + FRAME);
        // two players: across the short edge, leaving their long margins; four: room at every edge for a label
        // its player can read (the sides are the shallow bands)
        let fit = if players >= 4 {
            short * 0.72
        } else {
            (short * 0.99).min(long * 0.62)
        };
        View {
            seats,
            size,
            s: (fit / whole).max(1e-3),
            zero,
            mid,
            quarter: if players >= 4 { 1 } else { 2 },
        }
    }

    pub fn players(&self) -> usize {
        self.seats.len()
    }

    /// Quarter turns from seat 0 to seat `i`.
    pub fn turns(&self, i: usize) -> usize {
        i * self.quarter
    }

    /// A board point (m) on the screen (points).
    pub fn pt(&self, p: [f64; 2]) -> [f64; 2] {
        self.zero
            .to_screen([self.mid[0] + p[0] * self.s, self.mid[1] + p[1] * self.s])
    }

    /// A screen point (points) on the board (m).
    pub fn board(&self, q: [f64; 2]) -> [f64; 2] {
        let l = self.zero.to_local(q);
        [(l[0] - self.mid[0]) / self.s, (l[1] - self.mid[1]) / self.s]
    }

    /// A screen point in seat `i`'s own frame on the board: along its base line (to its right) and toward
    /// the far side (m).
    pub fn local(&self, i: usize, q: [f64; 2]) -> [f64; 2] {
        unturn(self.turns(i), self.board(q))
    }

    /// Seat `i`'s point (its frame on the board, m) on the screen.
    pub fn from_local(&self, i: usize, l: [f64; 2]) -> [f64; 2] {
        self.pt(turn(self.turns(i), l))
    }

    /// The angle that turns a thing drawn upright for the screen to face seat `i` (radians, clockwise).
    pub fn angle(&self, i: usize) -> f64 {
        self.seats.seat(i).angle()
    }

    /// A length on the board (m) in points.
    pub fn len(&self, m: f64) -> f64 {
        m * self.s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_board_fits_and_round_trips_on_any_screen() {
        for (n, size) in [
            (2, [390.0, 844.0]),
            (2, [844.0, 390.0]),
            (4, [1024.0, 1366.0]),
            (4, [1366.0, 1024.0]),
        ] {
            let v = View::new(n, size);
            let c = v.pt([0.0, 0.0]);
            assert!((c[0] - size[0] / 2.0).abs() < 1e-6 && (c[1] - size[1] / 2.0).abs() < 1e-6);
            for p in [[0.3, -0.2], [-HALF, HALF]] {
                let b = v.board(v.pt(p));
                assert!((b[0] - p[0]).abs() < 1e-9 && (b[1] - p[1]).abs() < 1e-9);
                let q = v.pt(p);
                assert!(q[0] >= 0.0 && q[0] <= size[0] && q[1] >= 0.0 && q[1] <= size[1]);
            }
            // each seat's own side of the board is in its own part of the screen
            for i in 0..n {
                let q = v.from_local(i, [0.0, -HALF - FRAME * 0.5]);
                assert_eq!(v.seats.at(q), Some(i), "{n} seats, {size:?}, seat {i}");
            }
        }
    }
}
