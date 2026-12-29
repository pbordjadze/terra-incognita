//! Xiangqi, the rules alone: no drawing here. The board is the 90 points where its nine files and ten ranks
//! cross; the pieces stand on points, not in squares. Red sits at ranks 0 to 4 and moves first; Black at 5 to 9.
//! A point is `rank * 9 + file`, file 0 the `a` file on Red's left, as ICCS writes it ("h2e2": the cannon from
//! h2 to e2).
//!
//! The laws are the Asian Xiangqi Federation's (`SOURCES.md`): the general and advisors in the palace, the
//! elephants on their own side of the river and blocked at the eye, the horse hobbled at its leg, the cannon
//! capturing over exactly one screen, the soldier moving sideways once across the river, the generals never
//! facing on an open file, and a side with no legal move (mate or stalemate) losing. Four of them are
//! switches ([`Laws`]): a reader can turn one off and see the game change.

pub mod movegen;
pub mod rules;

pub use rules::{End, Game, Refused};

/// Files across, ranks up.
pub const FILES: usize = 9;
pub const RANKS: usize = 10;
pub const POINTS: usize = FILES * RANKS;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Side {
    Red,
    Black,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Red => Side::Black,
            Side::Black => Side::Red,
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    General = 1,
    Advisor = 2,
    Elephant = 3,
    Horse = 4,
    Chariot = 5,
    Cannon = 6,
    Soldier = 7,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::General,
        Kind::Advisor,
        Kind::Elephant,
        Kind::Horse,
        Kind::Chariot,
        Kind::Cannon,
        Kind::Soldier,
    ];
    /// The kind's index from 0 (General) to 6 (Soldier).
    pub fn index(self) -> usize {
        self as usize - 1
    }
    /// Its letter in FEN: k a e h r c p (Red's in capitals).
    pub fn letter(self) -> char {
        ['k', 'a', 'e', 'h', 'r', 'c', 'p'][self.index()]
    }
}

/// A piece on a point: 0 is none; the kind's number, plus 8 for Black.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Piece(pub u8);

impl Piece {
    pub const NONE: Piece = Piece(0);
    pub fn new(side: Side, kind: Kind) -> Piece {
        Piece(kind as u8 + if side == Side::Black { 8 } else { 0 })
    }
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
    pub fn side(self) -> Option<Side> {
        match self.0 {
            0 => None,
            1..=7 => Some(Side::Red),
            _ => Some(Side::Black),
        }
    }
    pub fn kind(self) -> Option<Kind> {
        if self.0 == 0 {
            return None;
        }
        Kind::ALL.get((self.0 & 7) as usize - 1).copied()
    }
    pub fn is(self, side: Side, kind: Kind) -> bool {
        self == Piece::new(side, kind)
    }
    /// Its index in 0..14 (Red's kinds then Black's), for tables.
    pub fn slot(self) -> usize {
        let k = (self.0 & 7) as usize - 1;
        k + if self.0 > 8 { 7 } else { 0 }
    }
}

/// The laws a reader may switch off. All on is the real game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Laws {
    /// The generals may never face each other along an open file.
    pub flying_general: bool,
    /// An elephant can't step over a piece on the point between (its eye).
    pub elephant_eye: bool,
    /// A horse can't step past a piece on the point next to it (its leg).
    pub horse_leg: bool,
    /// A cannon captures only by jumping exactly one piece, its screen.
    pub cannon_screen: bool,
}

impl Default for Laws {
    fn default() -> Laws {
        Laws {
            flying_general: true,
            elephant_eye: true,
            horse_leg: true,
            cannon_screen: true,
        }
    }
}

impl Laws {
    pub fn as_array(&self) -> [bool; 4] {
        [
            self.flying_general,
            self.elephant_eye,
            self.horse_leg,
            self.cannon_screen,
        ]
    }
    pub fn set(&mut self, i: usize, on: bool) {
        match i {
            0 => self.flying_general = on,
            1 => self.elephant_eye = on,
            2 => self.horse_leg = on,
            3 => self.cannon_screen = on,
            _ => {}
        }
    }
}

/// A move: from one point to another.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Move {
    pub from: u8,
    pub to: u8,
}

impl Move {
    pub const NULL: Move = Move { from: 0, to: 0 };
    pub fn new(from: usize, to: usize) -> Move {
        Move {
            from: from as u8,
            to: to as u8,
        }
    }
    pub fn is_null(self) -> bool {
        self.from == self.to
    }
    /// The move in ICCS: "h2e2".
    pub fn to_line(&self) -> String {
        format!(
            "{}{}",
            point_name(self.from as usize),
            point_name(self.to as usize)
        )
    }
    /// A move from ICCS ("h2e2", any case), checked only for shape: [`Game::line`] checks it against the
    /// position.
    pub fn parse(s: &str) -> Option<Move> {
        let b = s.trim().as_bytes();
        if b.len() != 4 {
            return None;
        }
        let from = point_of(b[0], b[1])?;
        let to = point_of(b[2], b[3])?;
        (from != to).then(|| Move::new(from, to))
    }
}

/// A point's ICCS name: "e0".
pub fn point_name(p: usize) -> String {
    let f = (b'a' + (p % FILES) as u8) as char;
    format!("{f}{}", p / FILES)
}

fn point_of(f: u8, r: u8) -> Option<usize> {
    let f = f.to_ascii_lowercase();
    if !(b'a'..=b'i').contains(&f) || !r.is_ascii_digit() {
        return None;
    }
    Some((r - b'0') as usize * FILES + (f - b'a') as usize)
}

pub fn file(p: usize) -> usize {
    p % FILES
}
pub fn rank(p: usize) -> usize {
    p / FILES
}
pub fn at(file: i32, rank: i32) -> Option<usize> {
    ((0..FILES as i32).contains(&file) && (0..RANKS as i32).contains(&rank))
        .then(|| rank as usize * FILES + file as usize)
}
/// Whether a point is on this side's half (before the river).
pub fn own_half(p: usize, side: Side) -> bool {
    match side {
        Side::Red => rank(p) <= 4,
        Side::Black => rank(p) >= 5,
    }
}
/// Whether a point is in this side's palace (files d to f, its first three ranks).
pub fn in_palace(p: usize, side: Side) -> bool {
    let (f, r) = (file(p), rank(p));
    (3..=5).contains(&f)
        && match side {
            Side::Red => r <= 2,
            Side::Black => r >= 7,
        }
}

const fn splitmix(mut x: u64) -> (u64, u64) {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x, z ^ (z >> 31))
}

const fn keys() -> [[u64; POINTS]; 14] {
    let mut out = [[0u64; POINTS]; 14];
    let mut s = 0x05EE_D0FC_4E55_u64;
    let mut i = 0;
    while i < 14 {
        let mut p = 0;
        while p < POINTS {
            let (n, k) = splitmix(s);
            s = n;
            out[i][p] = k;
            p += 1;
        }
        i += 1;
    }
    out
}

/// Zobrist keys: a piece on a point, and Black to move.
static KEYS: [[u64; POINTS]; 14] = keys();
const BLACK_KEY: u64 = 0xD1B5_4A32_D192_ED03;

/// What a move took, to take it back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Undo {
    pub captured: Piece,
}

/// A position: the points, who moves, the laws in force, and its hash.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Position {
    pub board: [Piece; POINTS],
    pub side: Side,
    pub laws: Laws,
    pub hash: u64,
    /// Where each side's general stands (Red, Black).
    pub generals: [u8; 2],
}

/// The opening position in FEN.
pub const START: &str = "rheakaehr/9/1c5c1/p1p1p1p1p/9/9/P1P1P1P1P/1C5C1/9/RHEAKAEHR w";

impl Position {
    pub fn start() -> Position {
        Position::from_fen(START).expect("the opening parses")
    }

    /// A position from FEN (ranks from Black's back rank down; `w` or `r` for Red to move, `b` for Black).
    /// None for anything that isn't a whole board with one general a side, each in its palace.
    pub fn from_fen(fen: &str) -> Option<Position> {
        let mut parts = fen.split_whitespace();
        let rows: Vec<&str> = parts.next()?.split('/').collect();
        if rows.len() != RANKS {
            return None;
        }
        let mut board = [Piece::NONE; POINTS];
        for (i, row) in rows.iter().enumerate() {
            let r = RANKS - 1 - i;
            let mut f = 0usize;
            for c in row.chars() {
                if let Some(d) = c.to_digit(10) {
                    f += d as usize;
                    continue;
                }
                let side = if c.is_ascii_uppercase() {
                    Side::Red
                } else {
                    Side::Black
                };
                let kind = *Kind::ALL
                    .iter()
                    .find(|k| k.letter() == c.to_ascii_lowercase())
                    .or(match c.to_ascii_lowercase() {
                        'n' => Some(&Kind::Horse),
                        'b' => Some(&Kind::Elephant),
                        _ => None,
                    })?;
                if f >= FILES {
                    return None;
                }
                board[r * FILES + f] = Piece::new(side, kind);
                f += 1;
            }
            if f != FILES {
                return None;
            }
        }
        let side = match parts.next().unwrap_or("w") {
            "w" | "r" => Side::Red,
            "b" => Side::Black,
            _ => return None,
        };
        Position::of(board, side, Laws::default())
    }

    /// A position from its points, checked: one general a side, each in its palace.
    pub fn of(board: [Piece; POINTS], side: Side, laws: Laws) -> Option<Position> {
        let mut generals = [u8::MAX; 2];
        for s in [Side::Red, Side::Black] {
            let g: Vec<usize> = (0..POINTS)
                .filter(|&p| board[p].is(s, Kind::General))
                .collect();
            if g.len() != 1 || !in_palace(g[0], s) {
                return None;
            }
            generals[s.index()] = g[0] as u8;
        }
        let mut pos = Position {
            board,
            side,
            laws,
            hash: 0,
            generals,
        };
        pos.hash = pos.hash_now();
        Some(pos)
    }

    fn hash_now(&self) -> u64 {
        let mut h = if self.side == Side::Black {
            BLACK_KEY
        } else {
            0
        };
        for (p, &pc) in self.board.iter().enumerate() {
            if !pc.is_none() {
                h ^= KEYS[pc.slot()][p];
            }
        }
        h
    }

    pub fn get(&self, p: usize) -> Piece {
        self.board[p]
    }

    pub fn general(&self, side: Side) -> usize {
        self.generals[side.index()] as usize
    }

    /// Plays a move (it must be pseudo-legal: [`movegen`]); what it took comes back to take it back.
    pub fn make(&mut self, m: Move) -> Undo {
        let (f, t) = (m.from as usize, m.to as usize);
        let pc = self.board[f];
        let captured = self.board[t];
        self.hash ^= KEYS[pc.slot()][f] ^ KEYS[pc.slot()][t] ^ BLACK_KEY;
        if !captured.is_none() {
            self.hash ^= KEYS[captured.slot()][t];
        }
        self.board[t] = pc;
        self.board[f] = Piece::NONE;
        if pc.kind() == Some(Kind::General) {
            self.generals[self.side.index()] = m.to;
        }
        self.side = self.side.other();
        Undo { captured }
    }

    pub fn unmake(&mut self, m: Move, u: Undo) {
        let (f, t) = (m.from as usize, m.to as usize);
        self.side = self.side.other();
        let pc = self.board[t];
        self.board[f] = pc;
        self.board[t] = u.captured;
        self.hash ^= KEYS[pc.slot()][f] ^ KEYS[pc.slot()][t] ^ BLACK_KEY;
        if !u.captured.is_none() {
            self.hash ^= KEYS[u.captured.slot()][t];
        }
        if pc.kind() == Some(Kind::General) {
            self.generals[self.side.index()] = m.from;
        }
    }

    /// The board in FEN, Red to move as `w`.
    pub fn fen(&self) -> String {
        let mut out = String::new();
        for r in (0..RANKS).rev() {
            let mut gap = 0;
            for f in 0..FILES {
                let pc = self.board[r * FILES + f];
                match (pc.kind(), pc.side()) {
                    (Some(k), Some(s)) => {
                        if gap > 0 {
                            out.push_str(&gap.to_string());
                            gap = 0;
                        }
                        let c = k.letter();
                        out.push(if s == Side::Red {
                            c.to_ascii_uppercase()
                        } else {
                            c
                        });
                    }
                    _ => gap += 1,
                }
            }
            if gap > 0 {
                out.push_str(&gap.to_string());
            }
            if r > 0 {
                out.push('/');
            }
        }
        out.push_str(if self.side == Side::Red { " w" } else { " b" });
        out
    }
}

#[cfg(test)]
mod tests;
