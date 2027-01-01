//! Where everything lies on the cloth. The board's frame is the south player's: x across from their left,
//! y from their edge toward the north player's, in points, over the whole screen; the north player's half
//! is the same turned half round. The cloth is ruled in squares a unit wide, the game filling the middle:
//! the twelve houses in two rows across it, each a panel a square wide and `HOUSE` squares deep, with a
//! narrow band between the rows; behind each row the player's store (a panel four squares by two, holding
//! the 25 seeds that win) and the toy's seat (a panel a square by two, the toy's player printed in it with
//! the mate masie of its strength), and every other square printed with the 1817 cloth's symbols.

use crate::print::Place;
use toy_kit::seats::Seats;

/// What a point of the cloth is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    House(usize),
    /// A side's computer square.
    Strength(u8),
    /// Somewhere else in a side's half.
    Side(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// The cloth across and deep (points).
    pub w: f64,
    pub d: f64,
    /// A square's side (points).
    pub u: f64,
    /// The left edge of the houses' first column.
    pub x0: f64,
    /// The band between the rows (points deep).
    pub band: f64,
    /// A house's depth (points).
    pub hd: f64,
    pub place: Place,
    /// Pixels a point.
    pub ppp: f64,
}

/// How the store's 25 places are laid: five across, five deep.
pub const STORE_ACROSS: usize = 5;

/// A house's depth, in squares.
pub const HOUSE: f64 = 2.6;

impl Layout {
    pub fn new(seats: &Seats, ppp: f64) -> Layout {
        let s = seats.seat(0);
        let [w, half] = s.size();
        let d = if seats.len() > 1 { half * 2.0 } else { half };
        let o = s.to_screen([0.0, 0.0]);
        let ex = s.to_screen([1.0, 0.0]);
        let ey = s.to_screen([0.0, 1.0]);
        let place = Place {
            o: [o[0] * ppp, o[1] * ppp],
            ex: [(ex[0] - o[0]) * ppp, (ex[1] - o[1]) * ppp],
            ey: [(ey[0] - o[0]) * ppp, (ey[1] - o[1]) * ppp],
        };
        let (w, d) = (w.max(1.0), d.max(1.0));
        // six houses across with a little cloth each side; deep enough for both halves' houses, stores and
        // a row of the cloth behind them
        let deep = if seats.len() > 1 { 2.0 } else { 1.0 } * (0.25 + HOUSE + 2.0 + 0.45);
        let u = (w / 6.6).min(d / deep).max(1.0);
        Layout {
            w,
            d,
            u,
            x0: (w - 6.0 * u) * 0.5,
            band: 0.5 * u,
            hd: HOUSE * u,
            place,
            ppp,
        }
    }

    /// A point of the south half turned to `side`'s (half round about the middle for the north).
    pub fn turn(&self, side: u8, q: [f64; 2]) -> [f64; 2] {
        if side == 0 {
            q
        } else {
            [self.w - q[0], self.d - q[1]]
        }
    }

    /// The south side's ruled line `j`: 0 the houses' near edge to the band, 1 their far edge (a fraction
    /// between is that far into a house), then one a square toward the player's edge.
    pub fn rule(&self, j: f64) -> f64 {
        let near = self.d * 0.5 - self.band * 0.5;
        if j <= 1.0 {
            near - j * self.hd
        } else {
            near - self.hd - (j - 1.0) * self.u
        }
    }

    /// The rows of squares from the houses' far edge out past the player's edge.
    pub fn reach(&self) -> i64 {
        ((self.rule(1.0) / self.u).ceil() as i64 + 2).max(2)
    }

    /// The middle of house `h`.
    pub fn house(&self, h: usize) -> [f64; 2] {
        let side = (h / 6) as u8;
        let k = (h % 6) as f64;
        self.turn(side, [self.x0 + (k + 0.5) * self.u, self.rule(0.5)])
    }

    /// Place `i` (0 to 24, and on past for more than 25) of `side`'s store.
    pub fn slot(&self, side: u8, i: usize) -> [f64; 2] {
        let (c, r) = (i % STORE_ACROSS, i / STORE_ACROSS);
        let pitch = [4.0 * self.u / STORE_ACROSS as f64, 1.84 * self.u / 5.0];
        // a sixth row and on squeezes in for a game that runs past 25
        let r = r as f64 + if r >= 5 { -4.5 } else { 0.0 };
        let q = [
            self.x0 + self.u + (c as f64 + 0.5) * pitch[0],
            self.rule(1.0) - 0.08 * self.u - (r + 0.5) * pitch[1],
        ];
        self.turn(side, q)
    }

    /// The middle of `side`'s seat (the toy's player, when the toy plays it).
    pub fn strength(&self, side: u8) -> [f64; 2] {
        self.turn(side, [self.x0 + 5.5 * self.u, self.rule(2.0)])
    }

    /// The middle of `side`'s store.
    pub fn store(&self, side: u8) -> [f64; 2] {
        self.turn(side, [self.x0 + 3.0 * self.u, self.rule(2.0)])
    }

    /// A screen point (points) in the board's frame.
    pub fn board_of(&self, p: [f64; 2]) -> [f64; 2] {
        let pl = &self.place;
        let (px, py) = (p[0] * self.ppp - pl.o[0], p[1] * self.ppp - pl.o[1]);
        let det = pl.ex[0] * pl.ey[1] - pl.ex[1] * pl.ey[0];
        if det.abs() < 1e-9 {
            return [0.0, 0.0];
        }
        [
            (px * pl.ey[1] - py * pl.ey[0]) / det,
            (pl.ex[0] * py - pl.ex[1] * px) / det,
        ]
    }

    /// A board point on the screen (points).
    pub fn screen_of(&self, q: [f64; 2]) -> [f64; 2] {
        let p = self.place.px(q);
        [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp]
    }

    /// What a screen point (points) is on.
    pub fn spot(&self, p: [f64; 2]) -> Spot {
        let q = self.board_of(p);
        let side = u8::from(q[1] > self.d * 0.5);
        let s = self.turn(side, q);
        let col = ((s[0] - self.x0) / self.u).floor();
        let into = self.rule(0.0) - s[1];
        // a finger a little into the band still means the house beside it
        if (0.0..6.0).contains(&col) && (-0.25 * self.u..self.hd).contains(&into) {
            return Spot::House(side as usize * 6 + col as usize);
        }
        if col == 5.0 && (self.hd..self.hd + 2.0 * self.u).contains(&into) {
            return Spot::Strength(side);
        }
        Spot::Side(side)
    }
}
