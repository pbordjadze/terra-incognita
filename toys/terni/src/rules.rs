//! The rules: three in a row on nine points, as the boards scratched into the Basilica Julia's steps give
//! them, in the variants the switches choose (`Variant`). Nothing here draws or sounds: a game is a value,
//! and a move (`Move`) a small serialisable one, so a game can be carried elsewhere move by move.
//!
//! The nine points are numbered as a square's, row by row from the top left: 0 1 2 / 3 4 5 / 6 7 8, the
//! middle 4. The wheel (a circle with four lines through its middle, eight points on its rim and one at the
//! centre) uses the same numbers, each rim point where its square twin lies: so its rim, going round, is
//! 0 1 2 5 8 7 6 3.
//!
//! - Noughts and crosses (`moving: false`): the two sides take turns marking an empty point until one has
//!   three in a line or the nine are full (a draw).
//! - The moving game (`moving: true`, three men's morris): three pebbles each, laid in turn; then each turn
//!   slides one pebble along a line to the next point, if it is empty. The first pebble of a game may not
//!   be laid in the middle (Murray's rule: the first player otherwise wins). A side that cannot slide loses.
//!   After `MOST_SLIDES` slides without a line the game is drawn (our rule: the sources give none).
//! - Misère (`misere: true`): three in a line loses.
//!
//! Lines: on the square, the three rows, three columns and two diagonals; on the wheel, the four lines
//! through the middle and any three points next to each other round the rim (Torquay Museum's rules).

use serde::{Deserialize, Serialize};

/// The middle point.
pub const MIDDLE: u8 = 4;
/// The rim, going round (clockwise on the screen from the top left).
pub const RING: [u8; 8] = [0, 1, 2, 5, 8, 7, 6, 3];
/// Slides in the moving game before it is called drawn.
pub const MOST_SLIDES: u16 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Board {
    /// The square: a noughts-and-crosses grid, or for the moving game a square with its middle lines and
    /// diagonals.
    Square,
    /// The circle with spokes.
    Wheel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Variant {
    pub board: Board,
    pub moving: bool,
    pub misere: bool,
}

impl Default for Variant {
    fn default() -> Variant {
        Variant {
            board: Board::Square,
            moving: false,
            misere: false,
        }
    }
}

/// One turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Move {
    /// A mark or a pebble laid on an empty point.
    Place(u8),
    /// A pebble slid from one point to the next along a line.
    Slide(u8, u8),
}

/// How a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    /// `side` (1 or 2) won; `line` is the three in a row that settled it (the winner's, or under misère the
    /// loser's).
    Won {
        side: u8,
        line: [u8; 3],
    },
    Drawn,
}

/// The lines of a board, each as three points.
pub fn lines(board: Board) -> &'static [[u8; 3]] {
    const SQUARE: [[u8; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];
    const WHEEL: [[u8; 3]; 12] = [
        [0, 4, 8],
        [1, 4, 7],
        [2, 4, 6],
        [3, 4, 5],
        [0, 1, 2],
        [1, 2, 5],
        [2, 5, 8],
        [5, 8, 7],
        [8, 7, 6],
        [7, 6, 3],
        [6, 3, 0],
        [3, 0, 1],
    ];
    match board {
        Board::Square => &SQUARE,
        Board::Wheel => &WHEEL,
    }
}

/// The points next to `p` along a line (the same on both boards: round the rim, and in to the middle).
pub fn next_to(p: u8) -> [u8; 8] {
    let mut out = [u8::MAX; 8];
    if p == MIDDLE {
        out = RING;
        return out;
    }
    if let Some(k) = RING.iter().position(|&r| r == p) {
        out[0] = RING[(k + 1) % 8];
        out[1] = RING[(k + 7) % 8];
        out[2] = MIDDLE;
    }
    out
}

/// A game: whose mark is where (0 empty, 1 the side that began, 2 the other), whose turn, and how it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub variant: Variant,
    pub cells: [u8; 9],
    /// 1 or 2.
    pub to_move: u8,
    /// Slides made (the moving game).
    pub slides: u16,
    pub end: Option<End>,
}

impl Game {
    pub fn new(variant: Variant) -> Game {
        Game {
            variant,
            cells: [0; 9],
            to_move: 1,
            slides: 0,
            end: None,
        }
    }

    pub fn count(&self, side: u8) -> usize {
        self.cells.iter().filter(|&&c| c == side).count()
    }

    /// Whether the side to move still lays (the moving game's first six turns; every turn of noughts and
    /// crosses).
    pub fn placing(&self) -> bool {
        !self.variant.moving || self.count(self.to_move) < 3
    }

    /// Every legal move now (none once the game is over).
    pub fn moves(&self) -> Vec<Move> {
        let mut out = Vec::with_capacity(24);
        if self.end.is_some() {
            return out;
        }
        if self.placing() {
            let first = self.cells.iter().all(|&c| c == 0);
            for p in 0..9u8 {
                if self.cells[p as usize] == 0 && !(first && self.variant.moving && p == MIDDLE) {
                    out.push(Move::Place(p));
                }
            }
        } else {
            for p in 0..9u8 {
                if self.cells[p as usize] != self.to_move {
                    continue;
                }
                for q in next_to(p).into_iter().filter(|&q| q < 9) {
                    if self.cells[q as usize] == 0 {
                        out.push(Move::Slide(p, q));
                    }
                }
            }
        }
        out
    }

    pub fn legal(&self, m: Move) -> bool {
        self.moves().contains(&m)
    }

    /// The points a pebble at `p` may slide to now.
    pub fn slides_from(&self, p: u8) -> Vec<u8> {
        self.moves()
            .into_iter()
            .filter_map(|m| match m {
                Move::Slide(a, b) if a == p => Some(b),
                _ => None,
            })
            .collect()
    }

    /// The line `side` has, if any.
    pub fn line_of(&self, side: u8) -> Option<[u8; 3]> {
        lines(self.variant.board)
            .iter()
            .copied()
            .find(|l| l.iter().all(|&p| self.cells[p as usize] == side))
    }

    /// Plays `m` (false, and nothing changes, if it isn't legal).
    pub fn play(&mut self, m: Move) -> bool {
        if !self.legal(m) {
            return false;
        }
        let side = self.to_move;
        match m {
            Move::Place(p) => self.cells[p as usize] = side,
            Move::Slide(a, b) => {
                self.cells[a as usize] = 0;
                self.cells[b as usize] = side;
                self.slides = self.slides.saturating_add(1);
            }
        }
        let other = 3 - side;
        self.to_move = other;
        self.end = if let Some(line) = self.line_of(side) {
            let winner = if self.variant.misere { other } else { side };
            Some(End::Won { side: winner, line })
        } else if self.full_or_worn() {
            Some(End::Drawn)
        } else if self.variant.moving && !self.placing() && self.moves().is_empty() {
            // blocked: the side to move can't slide, and loses
            Some(End::Won { side, line: [9; 3] })
        } else {
            None
        };
        true
    }

    /// Noughts and crosses with all nine marked, or a moving game slid past its limit: drawn.
    fn full_or_worn(&self) -> bool {
        if self.variant.moving {
            self.slides >= MOST_SLIDES
        } else {
            self.cells.iter().all(|&c| c != 0)
        }
    }

    /// A game given back from a save: whole, or None.
    pub fn whole(&self) -> bool {
        let (a, b) = (self.count(1), self.count(2));
        let laid = if self.to_move == 1 {
            a == b
        } else {
            a == b + 1
        };
        let counts = laid || (self.variant.moving && a == 3 && b == 3);
        self.cells.iter().all(|&c| c <= 2)
            && (self.to_move == 1 || self.to_move == 2)
            && counts
            && a <= 5
            && b <= 5
            && (!self.variant.moving || (a <= 3 && b <= 3))
            && self.slides <= MOST_SLIDES
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
