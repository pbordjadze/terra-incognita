//! The board, on the 0x88 layout the Chess Programming Wiki describes: 128 squares, a rank to each 16,
//! so a square `s` is `rank * 16 + file` and any step off the board lands on a square with a bit of 0x88
//! set. One test (`t & 0x88 != 0`) catches every move off an edge, which keeps the move generator plain.
//! Each piece is a byte: its colour (0 White, 8 Black) or'd with its kind (1 pawn to 6 king).
//!
//! The board makes and unmakes moves in place (`make` gives back an `Undo`) and keeps a Zobrist hash of
//! the position as it goes, for the engine's table and the game's repetitions.

pub const WHITE: u8 = 0;
pub const BLACK: u8 = 8;
pub const PAWN: u8 = 1;
pub const KNIGHT: u8 = 2;
pub const BISHOP: u8 = 3;
pub const ROOK: u8 = 4;
pub const QUEEN: u8 = 5;
pub const KING: u8 = 6;

/// No square (an off-board 0x88 square).
pub const NO_SQ: u8 = 0x80;

/// Castling rights: White's king side, queen side, Black's.
pub const WK: u8 = 1;
pub const WQ: u8 = 2;
pub const BK: u8 = 4;
pub const BQ: u8 = 8;

/// A move's kind.
pub const CAPTURE: u8 = 1;
pub const DOUBLE: u8 = 2;
pub const EN_PASSANT: u8 = 4;
pub const CASTLE: u8 = 8;

pub const fn kind(p: u8) -> u8 {
    p & 7
}

pub const fn colour(p: u8) -> u8 {
    p & 8
}

pub const fn file(s: u8) -> u8 {
    s & 7
}

pub const fn rank(s: u8) -> u8 {
    s >> 4
}

pub const fn square(file: u8, rank: u8) -> u8 {
    rank * 16 + file
}

/// The square as 0 to 63 (a1 = 0, h8 = 63).
pub const fn idx64(s: u8) -> usize {
    ((s + (s & 7)) >> 1) as usize
}

/// A 0 to 63 square on the 0x88 board.
pub const fn from64(i: usize) -> u8 {
    (i + (i & !7)) as u8
}

/// A square's name ("e4").
pub fn name(s: u8) -> String {
    let f = (b'a' + file(s)) as char;
    let r = (b'1' + rank(s)) as char;
    format!("{f}{r}")
}

/// A square from its name.
pub fn parse_square(s: &str) -> Option<u8> {
    let b = s.as_bytes();
    if b.len() != 2 || !(b'a'..=b'h').contains(&b[0]) || !(b'1'..=b'8').contains(&b[1]) {
        return None;
    }
    Some(square(b[0] - b'a', b[1] - b'1'))
}

/// A move: from, to, the kind a pawn becomes (0 for none) and its flags. `Move::default()` is no move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promo: u8,
    pub flag: u8,
}

impl Move {
    pub const NONE: Move = Move {
        from: 0,
        to: 0,
        promo: 0,
        flag: 0,
    };

    pub fn is_none(&self) -> bool {
        self.from == self.to
    }

    pub fn is_capture(&self) -> bool {
        self.flag & CAPTURE != 0
    }

    /// The move as the line between two phones carries it: from, to and a promotion's letter, as UCI
    /// writes moves ("e2e4", "e7e8q", castling "e1g1").
    pub fn to_line(&self) -> String {
        let mut s = format!("{}{}", name(self.from), name(self.to));
        if self.promo != 0 {
            s.push(b" pnbrqk"[self.promo as usize] as char);
        }
        s
    }

    /// The bare shape of a move line (squares and a promotion), not yet checked against any position
    /// (`Game::from_line` does that).
    pub fn parse(line: &str) -> Option<(u8, u8, u8)> {
        let line = line.trim();
        if !line.is_ascii() || !(4..=5).contains(&line.len()) {
            return None;
        }
        let from = parse_square(&line[0..2])?;
        let to = parse_square(&line[2..4])?;
        let promo = match line.get(4..5) {
            None => 0,
            Some("n") => KNIGHT,
            Some("b") => BISHOP,
            Some("r") => ROOK,
            Some("q") => QUEEN,
            Some(_) => return None,
        };
        Some((from, to, promo))
    }
}

/// The rules a reader can switch off (all on is FIDE's Laws).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// A pawn's first move may be two squares (Article 3.7.2).
    pub double_step: bool,
    /// Castling (3.8.2).
    pub castling: bool,
    /// The en passant capture (3.7.3.1).
    pub en_passant: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            double_step: true,
            castling: true,
            en_passant: true,
        }
    }
}

/// What a move changed that it can't undo by itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Undo {
    pub captured: u8,
    castle: u8,
    ep: u8,
    ep_hashed: bool,
    halfmove: u16,
    hash: u64,
}

/// The position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub sq: [u8; 128],
    /// The side to move: WHITE or BLACK.
    pub side: u8,
    pub castle: u8,
    /// The square a pawn passed over in a double step just made (NO_SQ when none).
    pub ep: u8,
    /// Half-moves since the last capture or pawn move.
    pub halfmove: u16,
    pub fullmove: u16,
    pub hash: u64,
    pub kings: [u8; 2],
    pub rules: Rules,
    /// Whether the en passant square is in the hash (only when a pawn stands beside to take it).
    ep_hashed: bool,
}

pub const KNIGHT_STEPS: [i32; 8] = [33, 31, 18, 14, -33, -31, -18, -14];
pub const KING_STEPS: [i32; 8] = [1, -1, 16, -16, 15, 17, -15, -17];
pub const DIAGONALS: [i32; 4] = [15, 17, -15, -17];
pub const LINES: [i32; 4] = [1, -1, 16, -16];

/// What a move from or to each square leaves of the castling rights.
const CASTLE_KEEP: [u8; 128] = {
    let mut m = [15u8; 128];
    m[0x00] = 15 & !WQ;
    m[0x04] = 15 & !(WK | WQ);
    m[0x07] = 15 & !WK;
    m[0x70] = 15 & !BQ;
    m[0x74] = 15 & !(BK | BQ);
    m[0x77] = 15 & !BK;
    m
};

/// The Zobrist keys: a random number for each piece on each square, the side to move, each castling
/// state and each en passant file (Zobrist 1970; the CPW's "Zobrist Hashing").
pub struct Keys {
    pub piece: [[u64; 64]; 16],
    pub side: u64,
    pub castle: [u64; 16],
    pub ep: [u64; 8],
}

const fn splitmix(state: u64) -> (u64, u64) {
    let s = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (s, z ^ (z >> 31))
}

pub const KEYS: Keys = {
    let mut k = Keys {
        piece: [[0; 64]; 16],
        side: 0,
        castle: [0; 16],
        ep: [0; 8],
    };
    let mut s = 0x4C45_5749_5355_4947u64;
    let mut p = 0;
    while p < 16 {
        let mut i = 0;
        while i < 64 {
            let (n, v) = splitmix(s);
            s = n;
            k.piece[p][i] = v;
            i += 1;
        }
        p += 1;
    }
    let (n, v) = splitmix(s);
    s = n;
    k.side = v;
    let mut i = 0;
    while i < 16 {
        let (n, v) = splitmix(s);
        s = n;
        k.castle[i] = v;
        i += 1;
    }
    let mut i = 0;
    while i < 8 {
        let (n, v) = splitmix(s);
        s = n;
        k.ep[i] = v;
        i += 1;
    }
    k
};

pub const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// A FEN piece letter's piece.
fn piece_of(c: char) -> Option<u8> {
    let k = match c.to_ascii_lowercase() {
        'p' => PAWN,
        'n' => KNIGHT,
        'b' => BISHOP,
        'r' => ROOK,
        'q' => QUEEN,
        'k' => KING,
        _ => return None,
    };
    Some(k | if c.is_ascii_uppercase() { WHITE } else { BLACK })
}

/// FEN's castling field.
fn castling_rights(field: &str) -> Option<u8> {
    let mut c = 0;
    for ch in field.chars() {
        c |= match ch {
            'K' => WK,
            'Q' => WQ,
            'k' => BK,
            'q' => BQ,
            '-' => 0,
            _ => return None,
        };
    }
    Some(c)
}

fn on_board(t: i32) -> bool {
    t & 0x88 == 0
}

impl Board {
    pub fn start() -> Board {
        Board::from_fen(START).unwrap_or_else(|| unreachable!("the start position parses"))
    }

    /// A position from Forsyth–Edwards Notation (None for one that isn't a whole, sane position).
    pub fn from_fen(fen: &str) -> Option<Board> {
        let mut parts = fen.split_whitespace();
        let mut b = Board {
            sq: [0; 128],
            side: WHITE,
            castle: 0,
            ep: NO_SQ,
            halfmove: 0,
            fullmove: 1,
            hash: 0,
            kings: [NO_SQ; 2],
            rules: Rules::default(),
            ep_hashed: false,
        };
        b.place(parts.next()?)?;
        b.side = match parts.next().unwrap_or("w") {
            "w" => WHITE,
            "b" => BLACK,
            _ => return None,
        };
        b.castle = castling_rights(parts.next().unwrap_or("-"))?;
        b.ep = match parts.next().unwrap_or("-") {
            "-" => NO_SQ,
            s => parse_square(s)?,
        };
        b.halfmove = parts.next().map_or(Some(0), |s| s.parse().ok())?;
        b.fullmove = parts.next().map_or(Some(1), |s| s.parse().ok())?;
        b.ep_hashed = b.ep != NO_SQ && b.ep_takeable();
        b.hash = b.hash_from_scratch();
        Some(b)
    }

    /// FEN's first field: the pieces, rank 8 first, with one king each.
    fn place(&mut self, placement: &str) -> Option<()> {
        let rows: Vec<&str> = placement.split('/').collect();
        if rows.len() != 8 {
            return None;
        }
        for (i, row) in rows.iter().enumerate() {
            let r = 7 - i as u8;
            let mut f = 0u8;
            for c in row.chars() {
                if let Some(d) = c.to_digit(10) {
                    f = f.checked_add(d as u8)?;
                    continue;
                }
                if f > 7 {
                    return None;
                }
                let p = piece_of(c)?;
                let s = square(f, r);
                self.sq[s as usize] = p;
                if kind(p) == KING {
                    let k = &mut self.kings[(colour(p) >> 3) as usize];
                    if *k != NO_SQ {
                        return None;
                    }
                    *k = s;
                }
                f += 1;
            }
            if f != 8 {
                return None;
            }
        }
        (!self.kings.contains(&NO_SQ)).then_some(())
    }

    /// The position as FEN.
    pub fn fen(&self) -> String {
        let mut s = String::new();
        for r in (0..8u8).rev() {
            let mut empty = 0;
            for f in 0..8u8 {
                let p = self.sq[square(f, r) as usize];
                if p == 0 {
                    empty += 1;
                    continue;
                }
                if empty > 0 {
                    s.push((b'0' + empty) as char);
                    empty = 0;
                }
                let c = b" pnbrqk"[kind(p) as usize] as char;
                s.push(if colour(p) == WHITE {
                    c.to_ascii_uppercase()
                } else {
                    c
                });
            }
            if empty > 0 {
                s.push((b'0' + empty) as char);
            }
            if r > 0 {
                s.push('/');
            }
        }
        s.push_str(if self.side == WHITE { " w " } else { " b " });
        let mut c = String::new();
        for (bit, ch) in [(WK, 'K'), (WQ, 'Q'), (BK, 'k'), (BQ, 'q')] {
            if self.castle & bit != 0 {
                c.push(ch);
            }
        }
        s.push_str(if c.is_empty() { "-" } else { &c });
        s.push(' ');
        s.push_str(&if self.ep == NO_SQ {
            "-".to_string()
        } else {
            name(self.ep)
        });
        s.push_str(&format!(" {} {}", self.halfmove, self.fullmove));
        s
    }

    /// Whether a pawn of the side to move stands beside the pawn that just stepped two (so the en
    /// passant square matters to the position).
    fn ep_takeable(&self) -> bool {
        if self.ep == NO_SQ {
            return false;
        }
        // the pawn that stepped stands just past the square it crossed
        let stepped = if self.side == WHITE {
            self.ep as i32 - 16
        } else {
            self.ep as i32 + 16
        };
        let ours = self.side | PAWN;
        [stepped - 1, stepped + 1].iter().any(|&t| {
            on_board(t) && rank(t as u8) == rank(stepped as u8) && self.sq[t as usize] == ours
        })
    }

    fn piece_key(p: u8, s: u8) -> u64 {
        KEYS.piece[p as usize][idx64(s)]
    }

    pub fn hash_from_scratch(&self) -> u64 {
        let mut h = 0;
        for s in 0..128u8 {
            if on_board(s as i32) && self.sq[s as usize] != 0 {
                h ^= Board::piece_key(self.sq[s as usize], s);
            }
        }
        if self.side == BLACK {
            h ^= KEYS.side;
        }
        h ^= KEYS.castle[self.castle as usize];
        if self.ep_hashed {
            h ^= KEYS.ep[file(self.ep) as usize];
        }
        h
    }

    /// Whether square `s` is attacked by a piece of colour `by`.
    pub fn attacked(&self, s: u8, by: u8) -> bool {
        let s = s as i32;
        let at = |t: i32| -> u8 {
            if on_board(t) {
                self.sq[t as usize]
            } else {
                0
            }
        };
        let pawn = by | PAWN;
        let (a, b) = if by == WHITE {
            (s - 15, s - 17)
        } else {
            (s + 15, s + 17)
        };
        if at(a) == pawn || at(b) == pawn {
            return true;
        }
        if KNIGHT_STEPS.iter().any(|d| at(s + d) == by | KNIGHT) {
            return true;
        }
        if KING_STEPS.iter().any(|d| at(s + d) == by | KING) {
            return true;
        }
        for (rays, slider) in [(&DIAGONALS, BISHOP), (&LINES, ROOK)] {
            for d in rays {
                let mut t = s + d;
                while on_board(t) {
                    let p = self.sq[t as usize];
                    if p != 0 {
                        if p == by | slider || p == by | QUEEN {
                            return true;
                        }
                        break;
                    }
                    t += d;
                }
            }
        }
        false
    }

    /// Whether the side `c`'s king is in check.
    pub fn in_check(&self, c: u8) -> bool {
        self.attacked(self.kings[(c >> 3) as usize], c ^ 8)
    }

    fn put(&mut self, s: u8, p: u8) {
        self.sq[s as usize] = p;
        self.hash ^= Board::piece_key(p, s);
    }

    fn take(&mut self, s: u8) -> u8 {
        let p = self.sq[s as usize];
        if p != 0 {
            self.hash ^= Board::piece_key(p, s);
            self.sq[s as usize] = 0;
        }
        p
    }

    /// Plays a move (pseudo-legal: it may leave the mover's king in check, which `in_check` then says).
    pub fn make(&mut self, m: Move) -> Undo {
        let mut u = Undo {
            captured: 0,
            castle: self.castle,
            ep: self.ep,
            ep_hashed: self.ep_hashed,
            halfmove: self.halfmove,
            hash: self.hash,
        };
        let us = self.side;
        self.hash ^= KEYS.side ^ KEYS.castle[self.castle as usize];
        if self.ep_hashed {
            self.hash ^= KEYS.ep[file(self.ep) as usize];
        }
        self.halfmove = self.halfmove.saturating_add(1);
        if m.flag & EN_PASSANT != 0 {
            u.captured = self.take(m.to ^ 16);
        } else {
            u.captured = self.take(m.to);
        }
        let p = self.take(m.from);
        let placed = if m.promo != 0 { m.promo | us } else { p };
        self.put(m.to, placed);
        if kind(p) == PAWN || u.captured != 0 {
            self.halfmove = 0;
        }
        if kind(p) == KING {
            self.kings[(us >> 3) as usize] = m.to;
            if m.flag & CASTLE != 0 {
                let (rf, rt) = rook_of_castle(m);
                let r = self.take(rf);
                self.put(rt, r);
            }
        }
        self.castle &= CASTLE_KEEP[m.from as usize] & CASTLE_KEEP[m.to as usize];
        self.ep = NO_SQ;
        self.ep_hashed = false;
        self.side ^= 8;
        if m.flag & DOUBLE != 0 {
            self.ep = (m.from + m.to) / 2;
            self.ep_hashed = self.ep_takeable();
            if self.ep_hashed {
                self.hash ^= KEYS.ep[file(self.ep) as usize];
            }
        }
        self.hash ^= KEYS.castle[self.castle as usize];
        if us == BLACK {
            self.fullmove = self.fullmove.saturating_add(1);
        }
        u
    }

    /// Passes: the other side to move, nothing moved (the engine's null move; never a move of the game).
    pub fn make_null(&mut self) -> Undo {
        let u = Undo {
            captured: 0,
            castle: self.castle,
            ep: self.ep,
            ep_hashed: self.ep_hashed,
            halfmove: self.halfmove,
            hash: self.hash,
        };
        self.hash ^= KEYS.side;
        if self.ep_hashed {
            self.hash ^= KEYS.ep[file(self.ep) as usize];
        }
        self.ep = NO_SQ;
        self.ep_hashed = false;
        self.side ^= 8;
        u
    }

    pub fn unmake_null(&mut self, u: &Undo) {
        self.side ^= 8;
        self.ep = u.ep;
        self.ep_hashed = u.ep_hashed;
        self.hash = u.hash;
    }

    /// Takes back the move `m` that `make` gave `u` for.
    pub fn unmake(&mut self, m: Move, u: &Undo) {
        self.side ^= 8;
        let us = self.side;
        if us == BLACK {
            self.fullmove = self.fullmove.saturating_sub(1);
        }
        let p = self.sq[m.to as usize];
        self.sq[m.to as usize] = 0;
        self.sq[m.from as usize] = if m.promo != 0 { us | PAWN } else { p };
        if u.captured != 0 {
            let at = if m.flag & EN_PASSANT != 0 {
                m.to ^ 16
            } else {
                m.to
            };
            self.sq[at as usize] = u.captured;
        }
        if kind(p) == KING {
            self.kings[(us >> 3) as usize] = m.from;
            if m.flag & CASTLE != 0 {
                let (rf, rt) = rook_of_castle(m);
                self.sq[rf as usize] = self.sq[rt as usize];
                self.sq[rt as usize] = 0;
            }
        }
        self.castle = u.castle;
        self.ep = u.ep;
        self.ep_hashed = u.ep_hashed;
        self.halfmove = u.halfmove;
        self.hash = u.hash;
    }

    /// Whether the en passant square is in the hash.
    pub fn ep_in_hash(&self) -> bool {
        self.ep_hashed
    }

    /// Every piece on the board, with its square.
    pub fn pieces(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        (0..64).filter_map(|i| {
            let s = from64(i);
            let p = self.sq[s as usize];
            (p != 0).then_some((s, p))
        })
    }
}

/// The rook's from and to squares in a castling move.
pub fn rook_of_castle(m: Move) -> (u8, u8) {
    if m.to > m.from {
        (m.from + 3, m.from + 1)
    } else {
        (m.from - 4, m.from - 1)
    }
}
