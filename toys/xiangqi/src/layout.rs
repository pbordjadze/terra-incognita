//! Where things are on the screen: the board between the two players, facing each across its middle (the
//! kit's seats: Red at seat 0, Black at seat 1), and each player's strip between the board and their edge,
//! where the taken discs, the score, the computer's lamp and its hand at rest are. Everything in points.

use crate::game::{file, rank, Side, FILES, POINTS};
use toy_kit::seats::Seats;

#[derive(Clone, Debug)]
pub struct Layout {
    pub seats: Seats,
    pub size: [f64; 2],
    pub centre: [f64; 2],
    /// the board's spacing, points
    pub g: f64,
    /// Red's up the board and right across it, as screen directions
    pub up: [f64; 2],
    pub right: [f64; 2],
}

impl Layout {
    pub fn new(size: [f64; 2]) -> Layout {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let seats = Seats::facing(2, size);
        let red = seats.seat(0);
        let up = red.edge.up();
        let right = [-up[1], up[0]];
        // across: the edge the players sit along; deep: from one to the other
        let (across, deep) = if up[1].abs() > 0.5 {
            (size[0], size[1])
        } else {
            (size[1], size[0])
        };
        let g = (across / 9.7).min(deep / 15.0).max(1.0);
        Layout {
            seats,
            size,
            centre: [size[0] * 0.5, size[1] * 0.5],
            g,
            up,
            right,
        }
    }

    /// A place on the board (files from Red's left, ranks from Red's back rank; fractions between) on screen.
    pub fn board(&self, f: f64, r: f64) -> [f64; 2] {
        let x = (f - 4.0) * self.g;
        let y = (r - 4.5) * self.g;
        [
            self.centre[0] + self.right[0] * x + self.up[0] * y,
            self.centre[1] + self.right[1] * x + self.up[1] * y,
        ]
    }

    pub fn point(&self, p: usize) -> [f64; 2] {
        self.board(file(p) as f64, rank(p) as f64)
    }

    /// A screen place in board terms (file, rank, as fractions).
    pub fn unboard(&self, s: [f64; 2]) -> [f64; 2] {
        let d = [s[0] - self.centre[0], s[1] - self.centre[1]];
        let x = d[0] * self.right[0] + d[1] * self.right[1];
        let y = d[0] * self.up[0] + d[1] * self.up[1];
        [x / self.g + 4.0, y / self.g + 4.5]
    }

    /// The point a finger at `s` means: the nearest, within `reach` of a spacing.
    pub fn point_at(&self, s: [f64; 2], reach: f64) -> Option<usize> {
        let [f, r] = self.unboard(s);
        let (fi, ri) = (f.round(), r.round());
        let near = (f - fi).hypot(r - ri) <= reach;
        let on = (0.0..=8.0).contains(&fi) && (0.0..=9.0).contains(&ri);
        (near && on)
            .then(|| ri as usize * FILES + fi as usize)
            .filter(|&p| p < POINTS)
    }

    /// The angle that turns a thing upright for this side's player.
    pub fn angle(&self, side: Side) -> f64 {
        self.seats.seat(side.index()).angle()
    }

    /// A place in a side's strip: `x` across from its player's left (0 to 1 of the edge), `y` points in from
    /// its edge.
    pub fn strip(&self, side: Side, x: f64, y: f64) -> [f64; 2] {
        let s = self.seats.seat(side.index());
        s.to_screen([s.size()[0] * x, y])
    }

    /// How deep a side's strip is, from its edge to the board's frame (points).
    pub fn strip_depth(&self) -> f64 {
        let deep = if self.up[1].abs() > 0.5 {
            self.size[1]
        } else {
            self.size[0]
        };
        (deep - 10.4 * self.g) * 0.5
    }

    /// Where a side's taken disc number `k` lies in the taker's strip.
    pub fn taken(&self, taker: Side, k: usize) -> [f64; 2] {
        let s = self.seats.seat(taker.index());
        let across = s.size()[0];
        let step = (self.g * 0.62).min(across * 0.8 / 16.0);
        let x0 = across * 0.5 - step * 7.5;
        let row = (k / 16) as f64;
        let y = self.strip_depth() * 0.55 + row * self.g * 0.4;
        s.to_screen([x0 + step * (k % 16) as f64, y])
    }
}
