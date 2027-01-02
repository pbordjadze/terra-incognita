//! Moves and positions as text, in the Universal Shogi Interface's notation: a square is its file (1 to 9,
//! counted from Black's right) and rank (a to i, from White's side), "7g"; a move is "7g7f", "8h2b+" or a
//! drop "P*5e"; a position is SFEN. A move read is checked against the position: junk, or a move the rules
//! don't allow there, is refused.

use super::{sq_at, xy, Color, From, Kind, Move, Piece, Position, Rules, HAND};

/// The starting position (平手) in SFEN.
pub const START_SFEN: &str = "lnsgkgsnl/1r5b1/ppppppppp/9/9/9/PPPPPPPPP/1B5R1/LNSGKGSNL b - 1";

/// A square's USI name, "7g".
pub fn square_name(sq: u8) -> String {
    let (x, y) = xy(sq);
    format!("{}{}", 9 - x, (b'a' + y as u8) as char)
}

fn square(file: u8, rank: u8) -> Option<u8> {
    if !(b'1'..=b'9').contains(&file) || !(b'a'..=b'i').contains(&rank) {
        return None;
    }
    sq_at(9 - (file - b'0') as i32, (rank - b'a') as i32)
}

impl Move {
    /// The move as USI text: "7g7f", "8h2b+", "P*5e".
    pub fn to_line(&self) -> String {
        match self.from {
            From::Hand(k) => format!("{}*{}", k.letter(), square_name(self.to)),
            From::Board(f) => format!(
                "{}{}{}",
                square_name(f),
                square_name(self.to),
                if self.promote { "+" } else { "" }
            ),
        }
    }

    /// A move read from USI text, if it is well formed and allowed in this position (None otherwise).
    pub fn from_line(pos: &mut Position, s: &str) -> Option<Move> {
        let m = Move::parse(s.trim())?;
        pos.legal_moves().into_iter().find(|&l| l == m)
    }

    /// The text's move, unchecked against any position.
    fn parse(s: &str) -> Option<Move> {
        let b = s.as_bytes();
        if b.len() == 4 && b[1] == b'*' {
            let k = Kind::from_letter(b[0] as char).filter(|k| k.hand_index().is_some())?;
            if !b[0].is_ascii_uppercase() {
                return None;
            }
            return Some(Move {
                from: From::Hand(k),
                to: square(b[2], b[3])?,
                promote: false,
            });
        }
        let promote = match b.len() {
            4 => false,
            5 if b[4] == b'+' => true,
            _ => return None,
        };
        Some(Move {
            from: From::Board(square(b[0], b[1])?),
            to: square(b[2], b[3])?,
            promote,
        })
    }
}

fn piece_char(p: Piece) -> String {
    let c = p.kind.letter();
    let c = match p.color {
        Color::Black => c,
        Color::White => c.to_ascii_lowercase(),
    };
    if p.kind.is_promoted() {
        format!("+{c}")
    } else {
        c.to_string()
    }
}

fn color_of(c: char) -> Color {
    if c.is_ascii_uppercase() {
        Color::Black
    } else {
        Color::White
    }
}

/// One rank of an SFEN board onto row `y`; None for junk.
fn sfen_row(p: &mut Position, y: i32, row: &str) -> Option<()> {
    let mut x = 0i32;
    let mut plus = false;
    for c in row.chars() {
        if let Some(d) = c.to_digit(10) {
            if plus || d == 0 {
                return None;
            }
            x += d as i32;
            continue;
        }
        if c == '+' {
            plus = true;
            continue;
        }
        let mut kind = Kind::from_letter(c)?;
        if plus {
            kind = kind.promoted()?;
            plus = false;
        }
        let color = color_of(c);
        if p.king(color).is_some() && kind == Kind::King {
            return None;
        }
        p.put(sq_at(x, y)?, Some(Piece::new(kind, color)));
        x += 1;
    }
    (x == 9 && !plus).then_some(())
}

/// An SFEN hand ("RG2p" or "-"); None for junk.
fn sfen_hands(p: &mut Position, hands: &str) -> Option<()> {
    if hands == "-" {
        return Some(());
    }
    let mut n = 0u32;
    for c in hands.chars() {
        if let Some(d) = c.to_digit(10) {
            n = n * 10 + d;
            if n > 18 {
                return None;
            }
            continue;
        }
        let i = Kind::from_letter(c)?.hand_index()?;
        let color = color_of(c);
        let have = p.hands[color.index()][i];
        p.set_hand(color, i, have.saturating_add(n.max(1) as u8));
        n = 0;
    }
    Some(())
}

/// A position from SFEN (board, side, hands; the move number is read and ignored), None for junk.
pub fn parse_sfen(s: &str) -> Option<Position> {
    let mut parts = s.split_whitespace();
    let (board, side, hands) = (parts.next()?, parts.next()?, parts.next()?);
    let mut p = Position::empty(Rules::default());
    let rows: Vec<&str> = board.split('/').collect();
    if rows.len() != 9 {
        return None;
    }
    for (y, row) in rows.iter().enumerate() {
        sfen_row(&mut p, y as i32, row)?;
    }
    p.set_side(match side {
        "b" => Color::Black,
        "w" => Color::White,
        _ => return None,
    });
    sfen_hands(&mut p, hands)?;
    Some(p)
}

impl Position {
    /// The position as SFEN, with move number 1.
    pub fn sfen(&self) -> String {
        let mut s = String::new();
        for y in 0..9 {
            let mut gap = 0;
            for x in 0..9 {
                match sq_at(x, y).and_then(|q| self.at(q)) {
                    None => gap += 1,
                    Some(p) => {
                        if gap > 0 {
                            s.push_str(&gap.to_string());
                            gap = 0;
                        }
                        s.push_str(&piece_char(p));
                    }
                }
            }
            if gap > 0 {
                s.push_str(&gap.to_string());
            }
            if y < 8 {
                s.push('/');
            }
        }
        s.push_str(match self.side {
            Color::Black => " b ",
            Color::White => " w ",
        });
        let mut h = String::new();
        // SFEN's hand order: rook, bishop, gold, silver, knight, lance, pawn; Black's first
        for color in [Color::Black, Color::White] {
            for i in (0..7).rev() {
                let n = self.hands[color.index()][i];
                if n == 0 {
                    continue;
                }
                if n > 1 {
                    h.push_str(&n.to_string());
                }
                h.push_str(&piece_char(Piece::new(HAND[i], color)));
            }
        }
        s.push_str(if h.is_empty() { "-" } else { &h });
        s.push_str(" 1");
        s
    }
}
