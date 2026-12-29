//! Where things are on the screen: the board in the middle, turned so White's side faces the first seat's
//! edge (the bottom of a phone held upright, its right on its side) and Black's the second's; each player's
//! margin between the board and their edge, for the caps they have taken and the soda bottles.
//!
//! The board's own frame: `u` across from White's left, `v` from Black's back row toward White's, each from
//! -4 to 4 squares, so a square's middle is at its column and row less 3.5. Everything is in points.

use crate::game::board::{at, col, row, Side, NONE};
use toy_kit::seats::Seats;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// The screen, points.
    pub size: [f64; 2],
    /// The board's middle on the screen.
    pub centre: [f64; 2],
    /// One square, points.
    pub sq: f64,
    /// How far the board's frame is turned on the screen (radians, clockwise): 0 with White at the bottom.
    pub angle: f64,
}

impl Layout {
    pub fn new(size: [f64; 2]) -> Layout {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let seats = Seats::facing(2, size);
        let angle = seats.seat(0).angle();
        // the board's side: as wide as the short edge allows, leaving each player a margin for their pile
        let (short, long) = if size[1] >= size[0] {
            (size[0], size[1])
        } else {
            (size[1], size[0])
        };
        let side = (short * 0.94).min(long * 0.6).max(8.0);
        Layout {
            size,
            centre: [size[0] * 0.5, size[1] * 0.5],
            sq: side / 8.0,
            angle,
        }
    }

    /// A point in the board's frame (squares) on the screen.
    pub fn screen(&self, b: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (b[0] * self.sq, b[1] * self.sq);
        [
            self.centre[0] + x * c - y * s,
            self.centre[1] + x * s + y * c,
        ]
    }

    /// A screen point in the board's frame (squares).
    pub fn board(&self, p: [f64; 2]) -> [f64; 2] {
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (p[0] - self.centre[0], p[1] - self.centre[1]);
        [(x * c + y * s) / self.sq, (-x * s + y * c) / self.sq]
    }

    /// A square's middle in the board's frame.
    pub fn square_b(s: usize) -> [f64; 2] {
        [col(s) as f64 - 3.5, row(s) as f64 - 3.5]
    }

    /// A square's middle on the screen.
    pub fn square(&self, s: usize) -> [f64; 2] {
        self.screen(Layout::square_b(s))
    }

    /// The dark square under a screen point, if any (within the board).
    pub fn square_at(&self, p: [f64; 2]) -> Option<usize> {
        let b = self.board(p);
        if !(b[0].is_finite() && b[1].is_finite()) {
            return None;
        }
        let (c, r) = ((b[0] + 4.0).floor() as i32, (b[1] + 4.0).floor() as i32);
        let s = at(r, c);
        (s != NONE).then_some(s as usize)
    }

    /// The nearest of `squares` to a screen point, if within `reach` squares.
    pub fn nearest(
        &self,
        p: [f64; 2],
        squares: impl Iterator<Item = usize>,
        reach: f64,
    ) -> Option<usize> {
        let b = self.board(p);
        squares
            .map(|s| {
                let q = Layout::square_b(s);
                (s, (q[0] - b[0]).hypot(q[1] - b[1]))
            })
            .filter(|x| x.1 <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }

    /// The margin's depth beyond the board's edge on a side, in squares (to the screen's edge).
    pub fn margin(&self) -> f64 {
        let (w, h) = (self.size[0], self.size[1]);
        let long = w.max(h);
        ((long - 8.0 * self.sq) * 0.5 / self.sq).max(0.0)
    }

    /// Caps in a row of a pile: six where the margin is deep, four on a shallow one (an iPad), leaving the
    /// middle of the player's end for the toy's player.
    pub fn per_row(&self) -> usize {
        if self.margin() < 3.5 {
            4
        } else {
            6
        }
    }

    /// Where a side's pile of taken caps lies (the board's frame): in that player's margin, toward their
    /// left hand. White's player sits past row 7 (v > 4), Black's past row 0.
    pub fn pile(&self, side: Side, k: usize) -> [f64; 2] {
        // a loose heap: rows of four, nudged by a fixed scatter
        let h = |x: u64| {
            ((x.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as f64 / (1u64 << 24) as f64) - 0.5
        };
        let kk = k as u64;
        let per = self.per_row();
        let i = (k % per) as f64;
        let j = (k / per) as f64;
        let deep = (self.margin() * 0.5).clamp(0.6, 2.2);
        let u = -3.2 + i * 0.62 + h(kk * 3 + 1) * 0.22;
        let v = 4.0 + deep * 0.55 + j * 0.5 + h(kk * 5 + 2) * 0.2;
        match side {
            // White's taken caps lie on White's side (the bottom in the board's frame)
            Side::White => [u, v],
            Side::Black => [-u, -v],
        }
    }

    /// Where a side's soda bottles stand: in its margin, at its player's right hand.
    pub fn bottles(&self, side: Side) -> [f64; 2] {
        let deep = (self.margin() * 0.5).clamp(0.6, 2.2);
        let b = [2.9, (4.0 + deep * 0.62).max(5.1)];
        match side {
            Side::White => b,
            Side::Black => [-b[0], -b[1]],
        }
    }
}
