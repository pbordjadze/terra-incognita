//! The board: the 32 dark squares of an 8×8 board, numbered 1 to 32 as checker players number them (APCA
//! Rules 2, 4 and 5: the corner square at each player's near left is dark; Black's twelve men stand on 1 to
//! 12, White's on 21 to 32, and Black moves first). Inside, a square is 0 to 31 (its number less one), and a
//! side's pieces are a 32-bit mask.
//!
//! Rows run from Black's back row (row 0, squares 1 to 4) to White's (row 7, squares 29 to 32); columns from
//! White's left. Square 1 is row 0, column 1; square 29 is row 7, column 0, White's single corner.

/// A side: Black moves first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Side {
    Black,
    White,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Black => Side::White,
            Side::White => Side::Black,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Side::Black => 0,
            Side::White => 1,
        }
    }
    /// The row this side's men are crowned on.
    pub fn king_row(self) -> usize {
        match self {
            Side::Black => 7,
            Side::White => 0,
        }
    }
}

/// The four diagonal directions: toward row 0 (up the diagram) left and right, toward row 7 left and right.
pub const UP_LEFT: usize = 0;
pub const UP_RIGHT: usize = 1;
pub const DOWN_LEFT: usize = 2;
pub const DOWN_RIGHT: usize = 3;

/// No square.
pub const NONE: u8 = 255;

/// A square's row (0 to 7).
pub const fn row(s: usize) -> usize {
    s / 4
}

/// A square's column (0 to 7).
pub const fn col(s: usize) -> usize {
    let r = s / 4;
    2 * (s % 4) + if r.is_multiple_of(2) { 1 } else { 0 }
}

/// The square at a row and column, if it is a dark one on the board.
pub const fn at(r: i32, c: i32) -> u8 {
    if r < 0 || r > 7 || c < 0 || c > 7 || (r + c) % 2 == 0 {
        return NONE;
    }
    (r * 4 + c / 2) as u8
}

const fn neighbours() -> [[u8; 4]; 32] {
    let mut n = [[NONE; 4]; 32];
    let mut s = 0;
    while s < 32 {
        let r = row(s) as i32;
        let c = col(s) as i32;
        n[s][UP_LEFT] = at(r - 1, c - 1);
        n[s][UP_RIGHT] = at(r - 1, c + 1);
        n[s][DOWN_LEFT] = at(r + 1, c - 1);
        n[s][DOWN_RIGHT] = at(r + 1, c + 1);
        s += 1;
    }
    n
}

/// The next square along each diagonal from each square (`NONE` off the board).
pub const NEXT: [[u8; 4]; 32] = neighbours();

/// The directions a man of this side moves forward in.
pub fn forward(side: Side) -> [usize; 2] {
    match side {
        Side::Black => [DOWN_LEFT, DOWN_RIGHT],
        Side::White => [UP_LEFT, UP_RIGHT],
    }
}

/// The squares of a side's king row.
pub fn king_row_mask(side: Side) -> u32 {
    match side {
        Side::Black => 0xF000_0000,
        Side::White => 0x0000_000F,
    }
}

/// A position: each side's pieces, which of them are kings, and whose move it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Position {
    /// Every piece of each side (Black, White).
    pub pieces: [u32; 2],
    /// Which pieces (of either side) are kings.
    pub kings: u32,
    pub to_move: Side,
}

impl Position {
    /// The opening: Black on 1 to 12, White on 21 to 32, Black to move.
    pub fn start() -> Position {
        Position {
            pieces: [0x0000_0FFF, 0xFFF0_0000],
            kings: 0,
            to_move: Side::Black,
        }
    }

    pub fn empty(&self) -> u32 {
        !(self.pieces[0] | self.pieces[1])
    }

    pub fn side_at(&self, s: usize) -> Option<Side> {
        let b = 1u32 << s;
        if self.pieces[0] & b != 0 {
            Some(Side::Black)
        } else if self.pieces[1] & b != 0 {
            Some(Side::White)
        } else {
            None
        }
    }

    pub fn is_king(&self, s: usize) -> bool {
        self.kings & (1 << s) != 0
    }

    /// How many men and kings a side has.
    pub fn count(&self, side: Side) -> (u32, u32) {
        let p = self.pieces[side.index()];
        (
            (p & !self.kings).count_ones(),
            (p & self.kings).count_ones(),
        )
    }

    /// Whether the position is one a game could hold: no square held twice, no man on its own king row (it
    /// would have been crowned), twelve a side at most, kings only where pieces are.
    pub fn whole(&self) -> bool {
        let [b, w] = self.pieces;
        b & w == 0
            && self.kings & !(b | w) == 0
            && b.count_ones() <= 12
            && w.count_ones() <= 12
            && b & !self.kings & king_row_mask(Side::Black) == 0
            && w & !self.kings & king_row_mask(Side::White) == 0
    }

    /// The position's key for repetition and the engine's table (Zobrist).
    pub fn hash(&self) -> u64 {
        let mut h = if self.to_move == Side::White {
            SIDE_KEY
        } else {
            0
        };
        for side in 0..2 {
            let mut p = self.pieces[side];
            while p != 0 {
                let s = p.trailing_zeros() as usize;
                p &= p - 1;
                let k = usize::from(self.kings & (1 << s) != 0);
                h ^= KEYS[(side * 2 + k) * 32 + s];
            }
        }
        h
    }
}

const fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

const fn keys() -> [u64; 128] {
    let mut k = [0u64; 128];
    let mut i = 0;
    while i < 128 {
        k[i] = splitmix(0xC0FF_EE00 + i as u64 * 7919);
        i += 1;
    }
    k
}

/// One key for each kind of piece (black man, black king, white man, white king) on each square.
pub const KEYS: [u64; 128] = keys();
pub const SIDE_KEY: u64 = splitmix(0x5EED_5EED);
