//! Where everything sits. The table is laid out in its own frame, as the player in seat 0 sees it
//! (their edge at the bottom), then turned onto the screen: upright on a phone held upright, a quarter
//! turn when the screen is on its side (the seats then face across its long way). The player in seat 1
//! sees the same table turned half round: everything of theirs is seat 0's reflected through the middle.
//!
//! A shogi board's squares are a little taller than wide (about 11 by 12); each player's piece stand
//! (駒台) sits at their right hand (対局規則 第3条2項).

use crate::game::{Color, Kind};

/// The screen's frame and the table's, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub screen: [f64; 2],
    /// The table turned a quarter turn onto the screen (its bottom at the screen's right).
    pub turned: bool,
    /// The table's own size.
    pub table: [f64; 2],
    /// One square, wide and tall.
    pub sq: [f64; 2],
    /// The grid's top left corner.
    pub grid: [f64; 2],
    /// The board's wood round the grid, each side.
    pub border: f64,
    /// Seat 0's piece stand: x, y, w, h.
    pub stand: [f64; 4],
    /// Seat 0's strength cartouche: x, y, w, h.
    pub cartouche: [f64; 4],
    /// Seat 0's side of the table, from the board's edge to theirs: x, y, w, h.
    pub strip: [f64; 4],
}

/// How tall a square is for its width.
pub const ASPECT: f64 = 12.0 / 11.0;

/// How tall a stand is, in squares.
const STAND_ROWS: f64 = 2.2;

impl Layout {
    pub fn new(screen: [f64; 2]) -> Layout {
        let screen = [screen[0].max(1.0), screen[1].max(1.0)];
        let turned = screen[0] > screen[1];
        let table = if turned {
            [screen[1], screen[0]]
        } else {
            screen
        };
        let [w, h] = table;
        // the board, its border, and each side the gap, a stand and its thickness, and 55 points at the
        // seat's edge (the far seat's is the screen's top, its buttons there)
        let per_side = 0.35 + 0.5 + STAND_ROWS * ASPECT + 0.5;
        let sw = (w * 0.95 / 9.7).min((h - 110.0).max(h * 0.5) / (9.0 * ASPECT + 2.0 * per_side));
        let sq = [sw, sw * ASPECT];
        let border = sw * 0.35;
        let gw = sq[0] * 9.0;
        let gh = sq[1] * 9.0;
        let grid = [(w - gw) * 0.5, (h - gh) * 0.5];
        // the stand at the right, below the board, kept off the screen's edges
        let st_w = sw * 4.3;
        let st_h = sq[1] * STAND_ROWS;
        let below = grid[1] + gh + border;
        // close under the board, so the far player's stand keeps clear of the screen's top corners
        let st_y = below + sw * 0.5;
        let st_x = (w - st_w - sw * 0.35).min(grid[0] + gw - st_w + sw * 0.25);
        // the seat's figure, head and shoulders, in the room left of the stand: from the stand's top past its
        // legs and on down toward the seat's edge (64 points kept clear: the far seat's is the screen's
        // top, its buttons there), a chūban's upright shape where there is room
        let left = grid[0].max(sw * 0.7) + sw * 0.15;
        let ch = ((st_h + sw * 0.42) * 1.45).min(h - 64.0 - st_y).max(st_h);
        let c = (st_x - left - sw * 0.4).clamp(sw * 1.6, ch / 1.15);
        let cartouche = [left, st_y, c, ch];
        Layout {
            screen,
            turned,
            table,
            sq,
            grid,
            border,
            stand: [st_x, st_y.max(below + sw * 0.2), st_w, st_h],
            cartouche,
            strip: [0.0, below, w, (h - below).max(1.0)],
        }
    }

    /// A table point on the screen.
    pub fn to_screen(&self, p: [f64; 2]) -> [f64; 2] {
        if self.turned {
            // the table's bottom at the screen's right: (x, y) to (y, W - x), W the table's width
            [p[1], self.table[0] - p[0]]
        } else {
            p
        }
    }

    /// A screen point on the table.
    pub fn to_table(&self, p: [f64; 2]) -> [f64; 2] {
        if self.turned {
            [self.table[0] - p[1], p[0]]
        } else {
            p
        }
    }

    /// How much a table angle turns on the screen.
    pub fn screen_angle(&self, a: f64) -> f64 {
        if self.turned {
            a - std::f64::consts::FRAC_PI_2
        } else {
            a
        }
    }

    /// Seat 1's point for seat 0's: reflected through the table's middle.
    pub fn mirror(&self, p: [f64; 2]) -> [f64; 2] {
        [self.table[0] - p[0], self.table[1] - p[1]]
    }

    /// The middle of a square of the board grid as seen from seat 0 (column `vx` from their left, row `vy`
    /// from the far side).
    pub fn cell(&self, vx: i32, vy: i32) -> [f64; 2] {
        [
            self.grid[0] + (vx as f64 + 0.5) * self.sq[0],
            self.grid[1] + (vy as f64 + 0.5) * self.sq[1],
        ]
    }

    /// The grid cell under a table point, if any.
    pub fn cell_at(&self, p: [f64; 2]) -> Option<(i32, i32)> {
        let x = ((p[0] - self.grid[0]) / self.sq[0]).floor();
        let y = ((p[1] - self.grid[1]) / self.sq[1]).floor();
        ((0.0..9.0).contains(&x) && (0.0..9.0).contains(&y)).then_some((x as i32, y as i32))
    }

    /// A piece's size on the board: real sets make the king largest, the pawn smallest.
    pub fn piece_size(&self, k: Kind) -> [f64; 2] {
        let s = match k.unpromoted() {
            Kind::King => 1.0,
            Kind::Rook | Kind::Bishop => 0.97,
            Kind::Gold | Kind::Silver => 0.94,
            Kind::Knight => 0.91,
            Kind::Lance => 0.88,
            _ => 0.86,
        };
        [self.sq[0] * 0.8 * s, self.sq[1] * 0.86 * s]
    }

    /// Where the `n`th of `count` pieces of hand kind `i` lies on seat 0's stand (table points): rook,
    /// bishop, gold and silver on the row nearer the board, knight, lance and the pawns' wider place on
    /// the far row; several of a kind fanned out, the last on top.
    pub fn stand_slot(&self, i: usize, n: usize, count: usize) -> [f64; 2] {
        let [x, y, w, h] = self.stand;
        let (col, row, span) = match i {
            6 => (0.0, 0.0, 1.0),
            5 => (1.0, 0.0, 1.0),
            4 => (2.0, 0.0, 1.0),
            3 => (3.0, 0.0, 1.0),
            2 => (0.0, 1.0, 1.0),
            1 => (1.0, 1.0, 1.0),
            _ => (2.0, 1.0, 2.0),
        };
        let cw = w / 4.0;
        let ch = h / 2.0;
        let room = cw * span - self.sq[0] * 0.9;
        let step = if count > 1 {
            (room / (count - 1) as f64).min(self.sq[0] * 0.3)
        } else {
            0.0
        };
        let fan = step * (count.max(1) - 1) as f64;
        let left = x + col * cw + (cw * span - fan) * 0.5;
        [left + step * n as f64, y + (row + 0.5) * ch]
    }

    /// The square a hand piece is lifted from, for seat 0, given what is on the stand.
    pub fn stand_hit(&self, p: [f64; 2], hand: &[u8; 7]) -> Option<usize> {
        let mut best = None;
        let mut near = self.sq[0] * 0.6;
        for (i, &n) in hand.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let c = self.stand_slot(i, n as usize - 1, n as usize);
            let d = (c[0] - p[0]).hypot(c[1] - p[1]);
            if d < near {
                near = d;
                best = Some(i);
            }
        }
        best
    }

    /// Whether a point is on seat 0's cartouche.
    pub fn on_cartouche(&self, p: [f64; 2]) -> bool {
        let [x, y, w, h] = self.cartouche;
        let m = self.sq[0] * 0.3;
        p[0] >= x - m && p[0] <= x + w + m && p[1] >= y - m && p[1] <= y + h + m
    }
}

/// How a colour's pieces are seen from seat 0: `bottom` plays from the bottom edge.
pub fn view(bottom: Color, x: i32, y: i32) -> (i32, i32) {
    match bottom {
        Color::Black => (x, y),
        Color::White => (8 - x, 8 - y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_goes_to_the_screen_and_back() {
        for size in [[390.0, 844.0], [844.0, 390.0], [1024.0, 1366.0], [1.0, 1.0]] {
            let l = Layout::new(size);
            let p = [37.0, 101.0];
            let q = l.to_table(l.to_screen(p));
            assert!((q[0] - p[0]).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9);
        }
    }

    #[test]
    fn the_board_and_stands_fit_the_phone() {
        for size in [
            [390.0, 844.0],
            [1024.0, 1366.0],
            [375.0, 667.0],
            [844.0, 390.0],
        ] {
            fits(size);
        }
    }

    fn fits(size: [f64; 2]) {
        let l = Layout::new(size);
        let [_, height] = l.table;
        let width = l.table[0];
        let right = l.grid[0] + l.sq[0] * 9.0 + l.border;
        assert!(l.grid[0] - l.border > 0.0 && right < width);
        let [x, y, w, h] = l.stand;
        assert!(x > 0.0 && x + w < width && y + h < height, "{:?}", l.stand);
        assert!(y > l.grid[1] + l.sq[1] * 9.0 + l.border);
        // seat 1's stand, mirrored, stays clear of the top corners' buttons
        let top = l.mirror([x + w, y + h + l.sq[0] * 0.5]);
        assert!(top[1] > 40.0, "{size:?}: {top:?}");
        // the board fills the phone's width
        assert!(l.sq[0] * 9.0 > width * 0.6, "{size:?}");
        // each seat's figure beside its stand, off the board, clear of the seat's edge (seat 1's the
        // screen's top with its buttons)
        let [cx, cy, cw, ch] = l.cartouche;
        assert!(cx > 0.0 && cx + cw < x, "{size:?}: {:?}", l.cartouche);
        assert!(cy > l.grid[1] + l.sq[1] * 9.0 + l.border, "{size:?}");
        assert!(
            cy + ch * 1.04 < height - 50.0,
            "{size:?}: {:?}",
            l.cartouche
        );
    }

    #[test]
    fn a_cell_and_its_middle_agree() {
        let l = Layout::new([390.0, 844.0]);
        for (x, y) in [(0, 0), (8, 8), (3, 5)] {
            assert_eq!(l.cell_at(l.cell(x, y)), Some((x, y)));
        }
    }
}
