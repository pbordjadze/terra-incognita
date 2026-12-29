//! Where the table lies on the screen: the board in the middle, each player's side of it facing their
//! own edge (`toy_kit::seats::Seats::facing(2)`: White at the bottom of a phone held upright, Black at the
//! top; on its side, White at the right). Places on the table are in squares (`table.rs`); here they
//! become points on the screen and back.

use toy_kit::seats::{Seat, Seats};

#[derive(Clone, Debug)]
pub struct Layout {
    pub seats: Seats,
    /// The screen, points.
    pub size: [f64; 2],
    /// A square's side, points.
    pub sq: f64,
    white: Seat,
    black: Seat,
    /// across White's edge, and from White's edge to Black's, points
    across: f64,
    deep: f64,
}

impl Layout {
    pub fn new(size: [f64; 2]) -> Layout {
        let size = [size[0].max(1.0), size[1].max(1.0)];
        let seats = Seats::facing(2, size);
        let white = *seats.seat(0);
        let black = *seats.seat(1);
        let across = white.size()[0];
        let deep = white.size()[1] * 2.0;
        // the board as wide as the near edge allows, leaving each player at least two squares of table
        let sq = (across * 0.86 / 8.0).min(deep / 12.4).max(0.1);
        Layout {
            seats,
            size,
            sq,
            white,
            black,
            across,
            deep,
        }
    }

    /// A place on the table (squares) on the screen (points).
    pub fn to_screen(&self, b: [f64; 2]) -> [f64; 2] {
        let u = self.across * 0.5 + (b[0] - 4.0) * self.sq;
        let v = self.deep * 0.5 + (b[1] - 4.0) * self.sq;
        self.white.to_screen([u, v])
    }

    /// A screen point (points) on the table (squares).
    pub fn to_board(&self, p: [f64; 2]) -> [f64; 2] {
        let q = self.white.to_local(p);
        [
            (q[0] - self.across * 0.5) / self.sq + 4.0,
            (q[1] - self.deep * 0.5) / self.sq + 4.0,
        ]
    }

    /// The turn (radians, clockwise on the screen) that sets a thing upright for side `c`'s player.
    pub fn angle(&self, c: u8) -> f64 {
        if c == 0 {
            self.white.angle()
        } else {
            self.black.angle()
        }
    }

    /// The side (WHITE or BLACK) whose seat holds a screen point, if any.
    pub fn seat_at(&self, p: [f64; 2]) -> Option<u8> {
        self.seats.at(p).map(|i| if i == 0 { 0 } else { 8 })
    }

    /// How deep each player's margin is, from their edge to the board (squares).
    pub fn margin(&self) -> f64 {
        (self.deep * 0.5 / self.sq - 4.0).max(0.0)
    }

    /// Each side's light (the toy's candle or a person's lamp): its middle and its card's size, squares.
    /// It stands right of its player's middle, halfway out to them, as big as the margin allows.
    pub fn light_at(&self, side: u8) -> ([f64; 2], f64) {
        let m = self.margin();
        let size = (m * 0.55).clamp(1.2, 3.2);
        // far enough in from the edge to keep clear of the corners' buttons
        let v = (m * 0.5).clamp(size * 0.5 + 0.15, (m - size * 0.5 - 0.3).max(size * 0.5));
        let x = 4.0 + (self.width() * 0.5 - size * 0.5 - 0.35).clamp(1.5, 2.3);
        let p = [x, v - m];
        let p = if side == 0 {
            p
        } else {
            [8.0 - p[0], 8.0 - p[1]]
        };
        (p, size)
    }

    /// Where the toy's player sits for a side: across its middle from the light, the same size.
    pub fn player_at(&self, side: u8) -> ([f64; 2], f64) {
        let (c, size) = self.light_at(side);
        ([8.0 - c[0], c[1]], size)
    }

    /// The sand's gap between White's islander and light: its left and right (squares), where the
    /// prizes lie and the tally is kept.
    pub fn gap(&self) -> (f64, f64) {
        let (c, size) = self.light_at(0);
        let (pc, _) = self.player_at(0);
        (pc[0] + 0.36 * size, c[0] - 0.3 * size)
    }

    /// The prizes' rows for White (`table::prize_at`): the first card's x, the step, the back row's y
    /// and the front row's distance in front of it, squares. On the sand of the bay (`bay.wgsl`: from a
    /// fifth to two fifths of the way from the player's edge to the board), between the islander and
    /// the light.
    pub fn prize_row(&self) -> [f64; 4] {
        let (left, right) = self.gap();
        let m = self.margin();
        let top = m - 0.5;
        let back = (top * 0.36 - m).clamp(-m + 0.75, -0.75);
        let dy = (top * 0.09).clamp(0.25, 0.45);
        let step = ((right - left - 0.6) / 7.0).clamp(0.1, 0.4);
        [left + 0.3, step, back, dy]
    }

    /// Where White's tally of games won is kept, squares: its middle, over the prizes in the gap.
    pub fn tally_at(&self) -> [f64; 2] {
        let (left, right) = self.gap();
        let r = self.prize_row();
        [(left + right) * 0.5, (r[2] + 0.55).min(-0.95)]
    }

    /// How wide the table is across a player's edge (squares, the board's 8 in the middle).
    pub fn width(&self) -> f64 {
        self.across / self.sq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_go_to_the_screen_and_back() {
        for size in [[390.0, 844.0], [844.0, 390.0], [1024.0, 1366.0], [1.0, 1.0]] {
            let l = Layout::new(size);
            for b in [[0.5, 0.5], [7.5, 7.5], [4.0, -1.0], [3.2, 9.4]] {
                let p = l.to_screen(b);
                let back = l.to_board(p);
                assert!((back[0] - b[0]).abs() < 1e-9 && (back[1] - b[1]).abs() < 1e-9);
            }
            let mid = l.to_screen([4.0, 4.0]);
            assert!((mid[0] - size[0] * 0.5).abs() < 1e-6 && (mid[1] - size[1] * 0.5).abs() < 1e-6);
        }
    }

    #[test]
    fn white_sits_at_the_bottom_of_a_phone_held_upright() {
        let l = Layout::new([390.0, 844.0]);
        let a1 = l.to_screen([0.5, 0.5]);
        let h8 = l.to_screen([7.5, 7.5]);
        assert!(a1[1] > h8[1] && a1[0] < h8[0], "a1 bottom left for White");
        assert_eq!(l.seat_at([200.0, 800.0]), Some(0));
        assert_eq!(l.seat_at([200.0, 40.0]), Some(8));
        assert!(l.margin() > 2.0);
        assert!(l.sq * 8.0 < 390.0);
    }

    #[test]
    fn prizes_and_tally_lie_on_the_sand_between_islander_and_light() {
        for size in [
            [390.0, 844.0],
            [1024.0, 1366.0],
            [844.0, 390.0],
            [375.0, 667.0],
        ] {
            let l = Layout::new(size);
            let (left, right) = l.gap();
            assert!(left < right, "{size:?}: a gap between islander and light");
            let r = l.prize_row();
            for slot in [0, 7, 8, 15] {
                let p = crate::table::prize_at(0, slot, r);
                assert!(
                    p[0] >= left && p[0] <= right,
                    "{size:?} slot {slot} across: {p:?}"
                );
                assert!(
                    p[1] < -0.5 && p[1] > -l.margin(),
                    "{size:?} slot {slot} off the board: {p:?}"
                );
            }
            let t = l.tally_at();
            assert!(
                t[1] + 0.4 < -0.5,
                "{size:?}: the tally clear of the board's border"
            );
        }
    }
}
