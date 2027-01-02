//! Shogi by the Japan Shogi Association's rules (対局規則, `SOURCES.md`): the position, its moves, and the
//! game round it with its endings. Nothing here draws or sounds; the toy and the engine both stand on it.
//!
//! Squares are numbered `x + 9 * y`: `x` from the left as Black (sente, who moves first) sees the board,
//! so file 9 is `x = 0` and file 1 is `x = 8`; `y` from the far side, so rank a is `y = 0` and rank i is
//! `y = 8`. Black starts on ranks g to i and moves toward `y = 0`.

mod gen;
mod record;
mod usi;

#[cfg(test)]
mod tests;

pub use record::{End, Game};
pub use usi::{parse_sfen, square_name, START_SFEN};

/// The two sides. Black (先手, sente) moves first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Color {
    Black,
    White,
}

impl Color {
    pub fn other(self) -> Color {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    /// Which way this side moves along y: -1 for Black, +1 for White.
    pub fn forward(self) -> i32 {
        match self {
            Color::Black => -1,
            Color::White => 1,
        }
    }
}

/// The fourteen kinds of piece: the eight a side starts with and the six promoted ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Pawn,
    Lance,
    Knight,
    Silver,
    Gold,
    Bishop,
    Rook,
    King,
    ProPawn,
    ProLance,
    ProKnight,
    ProSilver,
    Horse,
    Dragon,
}

/// The kinds a hand can hold, in a hand's order.
pub const HAND: [Kind; 7] = [
    Kind::Pawn,
    Kind::Lance,
    Kind::Knight,
    Kind::Silver,
    Kind::Gold,
    Kind::Bishop,
    Kind::Rook,
];

pub const KINDS: [Kind; 14] = [
    Kind::Pawn,
    Kind::Lance,
    Kind::Knight,
    Kind::Silver,
    Kind::Gold,
    Kind::Bishop,
    Kind::Rook,
    Kind::King,
    Kind::ProPawn,
    Kind::ProLance,
    Kind::ProKnight,
    Kind::ProSilver,
    Kind::Horse,
    Kind::Dragon,
];

impl Kind {
    pub fn from_index(i: usize) -> Kind {
        KINDS[i.min(13)]
    }
    /// What it becomes when it promotes (None for gold, king and the promoted).
    pub fn promoted(self) -> Option<Kind> {
        Some(match self {
            Kind::Pawn => Kind::ProPawn,
            Kind::Lance => Kind::ProLance,
            Kind::Knight => Kind::ProKnight,
            Kind::Silver => Kind::ProSilver,
            Kind::Bishop => Kind::Horse,
            Kind::Rook => Kind::Dragon,
            _ => return None,
        })
    }
    /// What it was before promoting: what it goes back to in the captor's hand.
    pub fn unpromoted(self) -> Kind {
        match self {
            Kind::ProPawn => Kind::Pawn,
            Kind::ProLance => Kind::Lance,
            Kind::ProKnight => Kind::Knight,
            Kind::ProSilver => Kind::Silver,
            Kind::Horse => Kind::Bishop,
            Kind::Dragon => Kind::Rook,
            k => k,
        }
    }
    pub fn is_promoted(self) -> bool {
        self as u8 >= Kind::ProPawn as u8
    }
    /// Its place in a hand (None for the king and the promoted).
    pub fn hand_index(self) -> Option<usize> {
        ((self as usize) < 7).then_some(self as usize)
    }
    /// The USI letter of an unpromoted kind.
    pub fn letter(self) -> char {
        match self.unpromoted() {
            Kind::Pawn => 'P',
            Kind::Lance => 'L',
            Kind::Knight => 'N',
            Kind::Silver => 'S',
            Kind::Gold => 'G',
            Kind::Bishop => 'B',
            Kind::Rook => 'R',
            _ => 'K',
        }
    }
    pub fn from_letter(c: char) -> Option<Kind> {
        Some(match c.to_ascii_uppercase() {
            'P' => Kind::Pawn,
            'L' => Kind::Lance,
            'N' => Kind::Knight,
            'S' => Kind::Silver,
            'G' => Kind::Gold,
            'B' => Kind::Bishop,
            'R' => Kind::Rook,
            'K' => Kind::King,
            _ => return None,
        })
    }
}

/// A piece: its kind and side, packed in a byte on the board (0 is an empty square).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: Kind,
    pub color: Color,
}

impl Piece {
    pub fn new(kind: Kind, color: Color) -> Piece {
        Piece { kind, color }
    }
    fn code(self) -> u8 {
        1 + self.kind as u8 + 16 * self.color as u8
    }
    fn decode(c: u8) -> Option<Piece> {
        if c == 0 {
            return None;
        }
        let color = if c >= 16 { Color::White } else { Color::Black };
        Some(Piece {
            kind: Kind::from_index(((c & 15) - 1) as usize),
            color,
        })
    }
}

/// A square's x (from the left as Black sees it) and y (from the far side).
pub fn xy(sq: u8) -> (i32, i32) {
    ((sq % 9) as i32, (sq / 9) as i32)
}

pub fn sq_at(x: i32, y: i32) -> Option<u8> {
    ((0..9).contains(&x) && (0..9).contains(&y)).then(|| (x + 9 * y) as u8)
}

/// How many ranks from this side's far edge a row is (0 is the last rank it can reach).
pub fn depth_from_far(color: Color, y: i32) -> i32 {
    match color {
        Color::Black => y,
        Color::White => 8 - y,
    }
}

/// Whether a row is in this side's promotion zone (敵陣: the far three ranks).
pub fn in_zone(color: Color, y: i32) -> bool {
    depth_from_far(color, y) < 3
}

/// Where a moved piece goes: from a square, or dropped from the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum From {
    Board(u8),
    Hand(Kind),
}

/// One move: a piece moved (promoting or not) or a piece dropped from the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: From,
    pub to: u8,
    pub promote: bool,
}

impl Move {
    pub fn is_drop(&self) -> bool {
        matches!(self.from, From::Hand(_))
    }
}

/// The real rules a reader can switch off (`Toy::switches`), all on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rules {
    /// Captured pieces join the captor's hand and may be dropped (持ち駒). Off: they leave the game.
    pub drops: bool,
    /// No two unpromoted pawns of one side on a file (二歩), and no pawn dropped to give mate (打ち歩詰め).
    pub two_pawns: bool,
    /// A piece that could never move again must promote, and none is dropped there (行き所のない駒).
    pub forced: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            drops: true,
            two_pawns: true,
            forced: true,
        }
    }
}

/// What a move took, to take it back.
#[derive(Clone, Copy, Debug)]
pub struct Undo {
    captured: u8,
    hash: u64,
    banked: bool,
}

/// A position: the board, both hands and the side to move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    board: [u8; 81],
    /// Each side's hand, counted by `HAND` order.
    pub hands: [[u8; 7]; 2],
    pub side: Color,
    pub rules: Rules,
    hash: u64,
    kings: [u8; 2],
}

/// No king on the board (a position from a puzzle).
pub const NO_SQUARE: u8 = 81;

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn key_square(code: u8, sq: u8) -> u64 {
    mix(code as u64 * 97 + sq as u64)
}

fn key_hand(color: Color, i: usize, n: u8) -> u64 {
    mix(0x1_0000 + (color as u64 * 8 + i as u64) * 32 + n as u64)
}

const KEY_SIDE: u64 = 0x005E_ED0F_5E7E_u64;

impl Position {
    /// The starting position (平手).
    pub fn start(rules: Rules) -> Position {
        let mut p = parse_sfen(START_SFEN).expect("the start position parses");
        p.rules = rules;
        p
    }

    /// An empty board, Black to move.
    pub fn empty(rules: Rules) -> Position {
        Position {
            board: [0; 81],
            hands: [[0; 7]; 2],
            side: Color::Black,
            rules,
            hash: 0,
            kings: [NO_SQUARE; 2],
        }
    }

    pub fn at(&self, sq: u8) -> Option<Piece> {
        self.board.get(sq as usize).and_then(|&c| Piece::decode(c))
    }

    pub fn put(&mut self, sq: u8, p: Option<Piece>) {
        let old = self.board[sq as usize];
        if old != 0 {
            self.hash ^= key_square(old, sq);
            if let Some(o) = Piece::decode(old).filter(|o| o.kind == Kind::King) {
                if self.kings[o.color.index()] == sq {
                    self.kings[o.color.index()] = NO_SQUARE;
                }
            }
        }
        let c = p.map_or(0, Piece::code);
        self.board[sq as usize] = c;
        if let Some(p) = p {
            self.hash ^= key_square(c, sq);
            if p.kind == Kind::King {
                self.kings[p.color.index()] = sq;
            }
        }
    }

    pub fn set_hand(&mut self, color: Color, i: usize, n: u8) {
        let n = n.min(18);
        let old = self.hands[color.index()][i];
        self.hash ^= key_hand(color, i, old) ^ key_hand(color, i, n);
        self.hands[color.index()][i] = n;
    }

    pub fn set_side(&mut self, side: Color) {
        if side != self.side {
            self.hash ^= KEY_SIDE;
            self.side = side;
        }
    }

    /// The position's key: the board, both hands and the side to move (the same position, as 千日手 counts).
    pub fn hash(&self) -> u64 {
        self.hash
    }

    pub fn king(&self, color: Color) -> Option<u8> {
        let k = self.kings[color.index()];
        (k != NO_SQUARE).then_some(k)
    }

    /// Every piece on the board with its square.
    pub fn pieces(&self) -> impl Iterator<Item = (u8, Piece)> + '_ {
        self.board
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| Piece::decode(c).map(|p| (i as u8, p)))
    }

    /// Whether the side to move is in check.
    pub fn in_check(&self) -> bool {
        self.king(self.side)
            .is_some_and(|k| self.attacked(k, self.side.other()))
    }

    /// Plays a move (trusting it is legal) and returns what takes it back.
    pub fn make(&mut self, m: Move) -> Undo {
        let us = self.side;
        let hash = self.hash;
        let captured = self.board[m.to as usize];
        let mut banked = false;
        match m.from {
            From::Hand(k) => {
                let i = k.hand_index().unwrap_or(0);
                let n = self.hands[us.index()][i];
                self.set_hand(us, i, n.saturating_sub(1));
                self.put(m.to, Some(Piece::new(k, us)));
            }
            From::Board(f) => {
                let p = self.at(f).unwrap_or(Piece::new(Kind::Pawn, us));
                if let Some(c) = Piece::decode(captured) {
                    if self.rules.drops {
                        if let Some(i) = c.kind.unpromoted().hand_index() {
                            let n = self.hands[us.index()][i];
                            self.set_hand(us, i, n + 1);
                            banked = true;
                        }
                    }
                }
                self.put(f, None);
                let kind = if m.promote {
                    p.kind.promoted().unwrap_or(p.kind)
                } else {
                    p.kind
                };
                self.put(m.to, Some(Piece::new(kind, us)));
            }
        }
        self.set_side(us.other());
        Undo {
            captured,
            hash,
            banked,
        }
    }

    /// Takes back the move `m` made with `u`.
    pub fn unmake(&mut self, m: Move, u: Undo) {
        let us = self.side.other();
        match m.from {
            From::Hand(k) => {
                self.put(m.to, None);
                let i = k.hand_index().unwrap_or(0);
                let n = self.hands[us.index()][i];
                self.set_hand(us, i, n + 1);
            }
            From::Board(f) => {
                let p = self.at(m.to).unwrap_or(Piece::new(Kind::Pawn, us));
                let kind = if m.promote {
                    p.kind.unpromoted()
                } else {
                    p.kind
                };
                self.put(f, Some(Piece::new(kind, us)));
                self.put(m.to, Piece::decode(u.captured));
                if u.banked {
                    if let Some(i) =
                        Piece::decode(u.captured).and_then(|c| c.kind.unpromoted().hand_index())
                    {
                        let n = self.hands[us.index()][i];
                        self.set_hand(us, i, n.saturating_sub(1));
                    }
                }
            }
        }
        self.set_side(us);
        self.hash = u.hash;
    }

    /// Passes the move to the other side without moving (the engine's null move; never a real move).
    pub fn pass(&mut self) {
        self.set_side(self.side.other());
    }

    /// Whether a piece of this kind and side could ever move again from row `y` (行き所).
    pub fn can_move_from(kind: Kind, color: Color, y: i32) -> bool {
        let d = depth_from_far(color, y);
        match kind {
            Kind::Pawn | Kind::Lance => d >= 1,
            Kind::Knight => d >= 2,
            _ => true,
        }
    }

    /// The impasse count (持将棋の点数) of one side: five for each rook or bishop (promoted or not), one for
    /// every other piece but the king; `camp_only` counts only its hand and its pieces in the enemy camp (as a
    /// declaration does).
    pub fn points(&self, color: Color, camp_only: bool) -> u32 {
        let big = |k: Kind| matches!(k.unpromoted(), Kind::Bishop | Kind::Rook);
        let mut n = 0;
        for (sq, p) in self.pieces() {
            if p.color != color || p.kind == Kind::King {
                continue;
            }
            if camp_only && !in_zone(color, xy(sq).1) {
                continue;
            }
            n += if big(p.kind) { 5 } else { 1 };
        }
        for (i, &c) in self.hands[color.index()].iter().enumerate() {
            n += c as u32 * if big(HAND[i]) { 5 } else { 1 };
        }
        n
    }
}
