//! The moves, by the American Pool Checkers Association's rules of play (quoted in SOURCES.md), with three of
//! them switches: forced captures (Rule 21), kings that fly (Rules 15 and 18) and men that capture backwards
//! (Rule 14). All three on is pool checkers; the last two off is straight checkers, as most families play it.
//!
//! What the rules say, and where it is here:
//! - a man moves one square diagonally forward; it captures forward and (pool) backward (Rule 14);
//! - a king moves any distance along an open diagonal and captures from any distance, landing on any empty
//!   square beyond (pool, Rules 15 and 18), or one square at a time (straight);
//! - every capture is compulsory (Rule 21) and must be the "complete jump", taking every piece the jump can
//!   reach, though which way to jump is the player's (Rule 20: no rule of the most);
//! - captured pieces stay on the board until the jump is done (Rule 19), so a piece is never taken twice and
//!   a taken piece still blocks the way;
//! - a man that jumps onto the king row and must jump on through it goes on as a man, and is crowned only if
//!   its jump ends there (Rules 16, 22, 23). With men that only capture forward, a man on the king row can
//!   never jump on, so its move ends there, as straight checkers has it.

use super::board::{forward, king_row_mask, Position, Side, NEXT, NONE};

/// The rules that are switches: all on is pool checkers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rules {
    /// A capture, when there is one, must be made (APCA Rule 21).
    pub forced: bool,
    /// Kings move and capture any distance along a diagonal (Rules 15, 18).
    pub flying: bool,
    /// Men capture backward as well as forward (Rule 14).
    pub men_back: bool,
}

impl Rules {
    pub const POOL: Rules = Rules {
        forced: true,
        flying: true,
        men_back: true,
    };
    pub const STRAIGHT: Rules = Rules {
        forced: true,
        flying: false,
        men_back: false,
    };
}

impl Default for Rules {
    fn default() -> Rules {
        Rules::POOL
    }
}

/// The most squares a move stops on: twelve captures and where it began.
pub const MOST_STOPS: usize = 14;

/// A move: the squares it stops on (where it starts, each landing of a jump), what it takes, and whether the
/// man is crowned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub stops: [u8; MOST_STOPS],
    pub len: u8,
    /// The pieces it captures.
    pub taken: u32,
    pub crowns: bool,
}

impl Move {
    fn begin(from: usize) -> Move {
        let mut stops = [NONE; MOST_STOPS];
        stops[0] = from as u8;
        Move {
            stops,
            len: 1,
            taken: 0,
            crowns: false,
        }
    }
    pub fn from(&self) -> usize {
        self.stops[0] as usize
    }
    pub fn to(&self) -> usize {
        self.stops[self.len as usize - 1] as usize
    }
    pub fn stops(&self) -> &[u8] {
        &self.stops[..self.len as usize]
    }
    pub fn is_capture(&self) -> bool {
        self.taken != 0
    }
    /// The move as players write it: "11-15", or a jump's every landing, "15x22x29".
    pub fn to_line(&self) -> String {
        let sep = if self.is_capture() { "x" } else { "-" };
        self.stops()
            .iter()
            .map(|s| (s + 1).to_string())
            .collect::<Vec<_>>()
            .join(sep)
    }
    /// The same move by its effect (where from, where to, what it takes): two orders of the same jumps.
    pub fn same_effect(&self, o: &Move) -> bool {
        self.from() == o.from() && self.to() == o.to() && self.taken == o.taken
    }
}

/// Every legal move in `pos` under `rules`, into `out` (cleared first).
pub fn legal(pos: &Position, rules: &Rules, out: &mut Vec<Move>) {
    out.clear();
    captures(pos, rules, out);
    if out.is_empty() || !rules.forced {
        quiet(pos, rules, out);
    }
}

/// Only the captures.
pub fn captures(pos: &Position, rules: &Rules, out: &mut Vec<Move>) {
    let side = pos.to_move;
    let mut mine = pos.pieces[side.index()];
    while mine != 0 {
        let s = mine.trailing_zeros() as usize;
        mine &= mine - 1;
        let j = Jumper {
            rules,
            side,
            king: pos.is_king(s),
            // the moving piece has left its square: a jump may cross it or land on it again
            occupied: (pos.pieces[0] | pos.pieces[1]) & !(1 << s),
            enemy: pos.pieces[side.other().index()],
        };
        let mut m = Move::begin(s);
        j.jump(s, &mut m, out);
    }
}

/// Whether the side to move has a capture (cheaper than listing them).
pub fn can_capture(pos: &Position, rules: &Rules) -> bool {
    let side = pos.to_move;
    let mut mine = pos.pieces[side.index()];
    while mine != 0 {
        let s = mine.trailing_zeros() as usize;
        mine &= mine - 1;
        let j = Jumper {
            rules,
            side,
            king: pos.is_king(s),
            occupied: (pos.pieces[0] | pos.pieces[1]) & !(1 << s),
            enemy: pos.pieces[side.other().index()],
        };
        if j.any_from(s, 0) {
            return true;
        }
    }
    false
}

struct Jumper<'a> {
    rules: &'a Rules,
    side: Side,
    king: bool,
    occupied: u32,
    enemy: u32,
}

impl Jumper<'_> {
    fn dirs(&self) -> &'static [usize] {
        const ALL: [usize; 4] = [0, 1, 2, 3];
        const BLACK: [usize; 2] = [2, 3];
        const WHITE: [usize; 2] = [0, 1];
        if self.king || self.rules.men_back {
            &ALL
        } else if self.side == Side::Black {
            debug_assert_eq!(forward(Side::Black), BLACK);
            &BLACK
        } else {
            &WHITE
        }
    }

    fn flies(&self) -> bool {
        self.king && self.rules.flying
    }

    /// From square `s` in direction `d`: the enemy piece a jump would take, and the first square beyond it
    /// (both `NONE` when there is no jump that way).
    fn over(&self, s: usize, d: usize, taken: u32) -> (u8, u8) {
        let mut a = NEXT[s][d];
        if self.flies() {
            while a != NONE && self.occupied & (1 << a) == 0 {
                a = NEXT[a as usize][d];
            }
        }
        if a == NONE {
            return (NONE, NONE);
        }
        let bit = 1u32 << a;
        if self.enemy & bit == 0 || taken & bit != 0 {
            return (NONE, NONE);
        }
        let b = NEXT[a as usize][d];
        if b == NONE || self.occupied & (1 << b) != 0 {
            return (NONE, NONE);
        }
        (a, b)
    }

    /// Whether there is any jump from `s` with `taken` already taken.
    fn any_from(&self, s: usize, taken: u32) -> bool {
        self.dirs()
            .iter()
            .any(|&d| self.over(s, d, taken).0 != NONE)
    }

    /// Every complete jump going on from `s`, the move so far `m`.
    fn jump(&self, s: usize, m: &mut Move, out: &mut Vec<Move>) {
        let mut went = false;
        for &d in self.dirs() {
            let (a, b) = self.over(s, d, m.taken);
            if a == NONE {
                continue;
            }
            let taken = m.taken | (1 << a);
            // the landings: one square beyond, or (a flying king) any open square beyond; where a landing lets
            // the jump go on, the jump must go on (the complete jump), so only those are taken
            let mut lands = [NONE; 8];
            let mut n = 0;
            let mut l = b;
            while l != NONE && self.occupied & (1 << l) == 0 && n < 8 {
                lands[n] = l;
                n += 1;
                if !self.flies() {
                    break;
                }
                l = NEXT[l as usize][d];
            }
            let mut on = [false; 8];
            for k in 0..n {
                on[k] = self.any_from(lands[k] as usize, taken);
            }
            let any_on = on[..n].iter().any(|&x| x);
            for k in 0..n {
                if any_on && !on[k] {
                    continue;
                }
                went = true;
                let saved = *m;
                m.stops[m.len as usize] = lands[k];
                m.len += 1;
                m.taken = taken;
                if on[k] && (m.len as usize) < MOST_STOPS {
                    self.jump(lands[k] as usize, m, out);
                } else {
                    self.finish(m, out);
                }
                *m = saved;
            }
        }
        if !went && m.len > 1 {
            self.finish(m, out);
        }
    }

    fn finish(&self, m: &mut Move, out: &mut Vec<Move>) {
        let mut done = *m;
        done.crowns = !self.king && king_row_mask(self.side) & (1 << done.to()) != 0;
        if !out.iter().any(|o| o.same_effect(&done)) {
            out.push(done);
        }
    }
}

/// The moves that take nothing.
pub fn quiet(pos: &Position, rules: &Rules, out: &mut Vec<Move>) {
    let side = pos.to_move;
    let empty = pos.empty();
    let mut mine = pos.pieces[side.index()];
    while mine != 0 {
        let s = mine.trailing_zeros() as usize;
        mine &= mine - 1;
        let king = pos.is_king(s);
        let dirs: &[usize] = if king { &[0, 1, 2, 3] } else { &forward(side) };
        for &d in dirs {
            let mut t = NEXT[s][d];
            while t != NONE && empty & (1 << t) != 0 {
                let mut m = Move::begin(s);
                m.stops[1] = t;
                m.len = 2;
                m.crowns = !king && king_row_mask(side) & (1 << t) != 0;
                out.push(m);
                if !(king && rules.flying) {
                    break;
                }
                t = NEXT[t as usize][d];
            }
        }
    }
}

/// The position after `m` (which must be legal in `pos`).
pub fn apply(pos: &Position, m: &Move) -> Position {
    let me = pos.to_move.index();
    let from = 1u32 << m.from();
    let to = 1u32 << m.to();
    let mut p = *pos;
    p.pieces[me] = (p.pieces[me] & !from) | to;
    p.pieces[1 - me] &= !m.taken;
    let was_king = p.kings & from != 0;
    p.kings &= !(from | m.taken);
    if was_king || m.crowns {
        p.kings |= to;
    }
    p.to_move = pos.to_move.other();
    p
}
