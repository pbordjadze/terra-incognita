//! The Royal Game of Ur as Irving Finkel reads it for the board of the royal cemetery (the British Museum's
//! rules, the ones played today): two players, seven pieces each, four tetrahedral dice, fourteen squares on
//! each player's route. Nothing here draws; the toy, the engine and the tests all play through this module.
//!
//! The route (Finkel 2007, fig. 3.5): a piece enters on its player's own row at the bridge end of the big
//! block, runs four squares to the corner rosette (route squares 1 to 4), comes out into the middle row and
//! runs its whole length, eight squares shared with the other player (5 to 12, the central rosette on 8),
//! then turns back into its own row in the small block for two (13 and 14, a rosette on 14), and is borne
//! off with the throw that takes it exactly one past the end (15). The other player's route is the mirror
//! image across the middle row.
//!
//! The throw: four tetrahedra, two of each one's four corners marked; a throw scores the marked corners
//! that land uppermost, 0 to 4 (1, 4, 6, 4 and 1 chances in 16).
//!
//! The rules (each a switch, `Rules`):
//! - a piece that lands on a rosette throws again (`again`);
//! - a piece on the central rosette can't be knocked off (`safe`); on its own row a piece is always safe,
//!   since the other player never goes there;
//! - a piece leaves the board only with the exact throw (`exact`).
//!
//! Always: a piece landing on an opponent's piece in the middle row knocks it off, back to wait its turn
//! to enter again; two of one player's pieces never share a square; a throw of 0, or a throw no piece can
//! use, passes the turn; a throw that can be used must be (any piece, the player's choice). The first to
//! bear off all seven wins.

use serde::{Deserialize, Serialize};

/// Pieces each player has.
pub const PIECES: u8 = 7;
/// Squares on a player's route.
pub const PATH: u8 = 14;
/// A piece borne off: one past the route's last square.
pub const HOME: u8 = 15;
/// The rosettes on a player's route: the corner of the big block, the central one, the small block's.
pub const ROSETTES: [u8; 3] = [4, 8, 14];
/// The central rosette, the one shared square that can be safe.
pub const MIDDLE: u8 = 8;
/// Chances in 16 of each throw, 0 to 4: four dice, each one marked corner up in two of its four ways.
pub const CHANCES: [u32; 5] = [1, 4, 6, 4, 1];

/// Whether a route square is in the middle row, where both players' pieces meet.
pub fn shared(sq: u8) -> bool {
    (5..=12).contains(&sq)
}

/// Whether a route square is a rosette.
pub fn rosette(sq: u8) -> bool {
    ROSETTES.contains(&sq)
}

/// The rules a reader can switch off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    /// Landing on a rosette throws again.
    pub again: bool,
    /// The central rosette is safe.
    pub safe: bool,
    /// Bearing off takes the exact throw.
    pub exact: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            again: true,
            safe: true,
            exact: true,
        }
    }
}

/// Where the game stands: each player's pieces on the board (bit `k` of `on[p]` for route square `k`, 1 to
/// 14), waiting to enter, and borne off; whose throw it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pos {
    pub on: [u16; 2],
    pub waiting: [u8; 2],
    pub home: [u8; 2],
    pub turn: u8,
}

impl Default for Pos {
    fn default() -> Pos {
        Pos::start()
    }
}

/// A move: the throw, and the route square the piece moves from (0: a new piece enters). `from: None` is
/// a throw that moves nothing (a 0, or no piece could use it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Move {
    pub throw: u8,
    pub from: Option<u8>,
}

/// What a move did, for the toy to show and sound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    /// The square it came to (`HOME` borne off; 0 for a throw that moved nothing).
    pub to: u8,
    /// It knocked an opponent's piece off.
    pub captured: bool,
    /// It landed on a rosette and its player throws again.
    pub again: bool,
    /// It won the game.
    pub won: bool,
}

impl Pos {
    /// The game's opening: every piece waiting, the first player to throw.
    pub fn start() -> Pos {
        Pos {
            on: [0, 0],
            waiting: [PIECES, PIECES],
            home: [0, 0],
            turn: 0,
        }
    }

    /// Whether player `p` has a piece on route square `sq`.
    pub fn has(&self, p: usize, sq: u8) -> bool {
        (1..=PATH).contains(&sq) && self.on[p] & (1 << sq) != 0
    }

    /// The pieces player `p` has on the board.
    pub fn count_on(&self, p: usize) -> u8 {
        self.on[p].count_ones() as u8
    }

    /// The winner, once one player has borne off all seven.
    pub fn winner(&self) -> Option<u8> {
        (0..2u8).find(|&p| self.home[p as usize] >= PIECES)
    }

    /// Whether this is a position the game can reach: seven pieces a side, no square held twice, the
    /// middle row's squares held by one player at most, at most one winner (and then nothing left to play).
    pub fn whole(&self) -> bool {
        let ok_side = |p: usize| {
            self.on[p] & !0x7FFE == 0
                && self.count_on(p) as u32 + self.waiting[p] as u32 + self.home[p] as u32
                    == PIECES as u32
        };
        let mid = 0x1FE0u16; // route squares 5 to 12
        ok_side(0)
            && ok_side(1)
            && self.turn < 2
            && self.on[0] & self.on[1] & mid == 0
            && !(self.home[0] >= PIECES && self.home[1] >= PIECES)
    }

    /// Where the piece moving `from` with `throw` would land, if it may (`HOME` borne off), and whether it
    /// knocks a piece off.
    fn target(&self, rules: &Rules, from: u8, throw: u8) -> Option<(u8, bool)> {
        let p = self.turn as usize;
        let o = 1 - p;
        let mut to = from + throw;
        if to > HOME {
            if rules.exact {
                return None;
            }
            to = HOME;
        }
        if to == HOME {
            return Some((HOME, false));
        }
        if self.has(p, to) {
            return None;
        }
        let hit = shared(to) && self.has(o, to);
        if hit && to == MIDDLE && rules.safe {
            return None;
        }
        Some((to, hit))
    }

    /// The moves a throw allows: each square a piece may move from (0 to enter), in order; empty when the
    /// throw moves nothing. At most eight (one entering, seven on the board).
    pub fn moves(&self, rules: &Rules, throw: u8) -> Moves {
        let mut out = Moves::default();
        if throw == 0 || throw > 4 || self.winner().is_some() {
            return out;
        }
        let p = self.turn as usize;
        if self.waiting[p] > 0 && self.target(rules, 0, throw).is_some() {
            out.push(0);
        }
        for sq in 1..=PATH {
            if self.has(p, sq) && self.target(rules, sq, throw).is_some() {
                out.push(sq);
            }
        }
        out
    }

    /// Plays a move (which the caller has checked is one of `moves`); returns what it did. A move that
    /// isn't legal changes nothing and does nothing.
    pub fn play(&mut self, rules: &Rules, m: Move) -> Done {
        let p = self.turn as usize;
        let o = 1 - p;
        let Some(from) = m.from else {
            self.turn = o as u8;
            return Done::default();
        };
        let Some((to, hit)) = self.target(rules, from, m.throw) else {
            return Done::default();
        };
        if from == 0 {
            if self.waiting[p] == 0 {
                return Done::default();
            }
            self.waiting[p] -= 1;
        } else {
            if !self.has(p, from) {
                return Done::default();
            }
            self.on[p] &= !(1 << from);
        }
        if to == HOME {
            self.home[p] += 1;
        } else {
            self.on[p] |= 1 << to;
        }
        if hit {
            self.on[o] &= !(1 << to);
            self.waiting[o] += 1;
        }
        let won = self.home[p] >= PIECES;
        let again = rules.again && to != HOME && rosette(to) && !won;
        if !again {
            self.turn = o as u8;
        }
        Done {
            to,
            captured: hit,
            again,
            won,
        }
    }
}

/// The moves of one throw, without allocating: the squares they start from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    from: [u8; 8],
    len: u8,
}

impl Moves {
    fn push(&mut self, sq: u8) {
        if (self.len as usize) < self.from.len() {
            self.from[self.len as usize] = sq;
            self.len += 1;
        }
    }
    pub fn len(&self) -> usize {
        self.len as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.from[..self.len as usize]
    }
    pub fn contains(&self, sq: u8) -> bool {
        self.as_slice().contains(&sq)
    }
}

impl Move {
    /// The move as a line of text: the throw, a colon, then the square it moves from ("3:5"; "2:0" enters
    /// a piece) or "-" for a throw that moves nothing ("0:-").
    pub fn to_line(&self) -> String {
        match self.from {
            Some(f) => format!("{}:{}", self.throw, f),
            None => format!("{}:-", self.throw),
        }
    }

    /// A line read back as the move it names, if it is one the position allows: a throw of 0 to 4, and a
    /// square some piece of the player to throw can move from with it, or "-" only when nothing can move.
    /// Anything else (junk, an illegal move, a pass that could have moved) is refused.
    pub fn from_line(line: &str, pos: &Pos, rules: &Rules) -> Option<Move> {
        let (t, f) = line.trim().split_once(':')?;
        let throw: u8 = t.trim().parse().ok().filter(|&t| t <= 4)?;
        let moves = pos.moves(rules, throw);
        if pos.winner().is_some() {
            return None;
        }
        match f.trim() {
            "-" => moves.is_empty().then_some(Move { throw, from: None }),
            s => {
                let from: u8 = s.parse().ok()?;
                moves.contains(from).then_some(Move {
                    throw,
                    from: Some(from),
                })
            }
        }
    }
}

/// One line of a game's record: a move, or the rules changed between moves (a switch turned).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Entry {
    Move(Move),
    Rules(Rules),
}

/// A game: its rules now, where it stands, and everything played since the start (so it restores from
/// its record alone, as a game played by link will).
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub rules: Rules,
    pub pos: Pos,
    pub record: Vec<Entry>,
    /// The rules it started with.
    pub first: Rules,
}

/// The longest record a game keeps (a game has never come near it: about 120 throws is long).
pub const MOST_ENTRIES: usize = 4000;

impl Game {
    pub fn new(rules: Rules) -> Game {
        Game {
            rules,
            pos: Pos::start(),
            record: Vec::new(),
            first: rules,
        }
    }

    pub fn over(&self) -> bool {
        self.pos.winner().is_some()
    }

    /// Plays a move if it is legal now: a throw no piece can use passes; otherwise `from` must be one of
    /// the throw's moves. None (and nothing changes) for an illegal one.
    pub fn play(&mut self, m: Move) -> Option<Done> {
        if self.over() || m.throw > 4 || self.record.len() >= MOST_ENTRIES {
            return None;
        }
        let moves = self.pos.moves(&self.rules, m.throw);
        let legal = match m.from {
            None => moves.is_empty(),
            Some(f) => moves.contains(f),
        };
        if !legal {
            return None;
        }
        let done = self.pos.play(&self.rules, m);
        self.record.push(Entry::Move(m));
        Some(done)
    }

    /// The rules change between moves (a switch turned); the record keeps it.
    pub fn set_rules(&mut self, rules: Rules) {
        if rules != self.rules && self.record.len() < MOST_ENTRIES {
            self.rules = rules;
            self.record.push(Entry::Rules(rules));
        }
    }

    /// A game played again from its first rules and its record, or None if any move in it is illegal.
    pub fn replay(first: Rules, record: &[Entry]) -> Option<Game> {
        if record.len() > MOST_ENTRIES {
            return None;
        }
        let mut g = Game::new(first);
        for e in record {
            match *e {
                Entry::Move(m) => {
                    g.play(m)?;
                }
                Entry::Rules(r) => g.set_rules(r),
            }
        }
        Some(g)
    }

    /// The record as text, one entry a line: moves as `Move::to_line`, a change of rules as "rules" and
    /// three 0/1 digits (again, safe, exact).
    pub fn to_lines(&self) -> String {
        let mut s = format!("rules {}\n", rule_digits(&self.first));
        for e in &self.record {
            match e {
                Entry::Move(m) => s.push_str(&m.to_line()),
                Entry::Rules(r) => {
                    s.push_str("rules ");
                    s.push_str(&rule_digits(r));
                }
            }
            s.push('\n');
        }
        s
    }

    /// A record read back as `to_lines` writes it, each move checked against the position it is played
    /// in; None if any line is junk or illegal.
    pub fn from_lines(text: &str) -> Option<Game> {
        let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
        let first = parse_rules(lines.next()?)?;
        let mut g = Game::new(first);
        for line in lines {
            if g.record.len() >= MOST_ENTRIES {
                return None;
            }
            if let Some(r) = parse_rules(line) {
                g.set_rules(r);
            } else {
                let m = Move::from_line(line, &g.pos, &g.rules)?;
                g.play(m)?;
            }
        }
        Some(g)
    }
}

fn rule_digits(r: &Rules) -> String {
    [r.again, r.safe, r.exact]
        .iter()
        .map(|&b| if b { '1' } else { '0' })
        .collect()
}

fn parse_rules(line: &str) -> Option<Rules> {
    let d = line.strip_prefix("rules ")?.trim().as_bytes();
    let bit = |c: u8| match c {
        b'1' => Some(true),
        b'0' => Some(false),
        _ => None,
    };
    if d.len() != 3 {
        return None;
    }
    Some(Rules {
        again: bit(d[0])?,
        safe: bit(d[1])?,
        exact: bit(d[2])?,
    })
}

/// The physical board: 3 rows by 8 columns, column 0 the far end of the big block, columns 4 and 5 the
/// bridge (its middle square only), 6 and 7 the small block. Row 0 is the player 0's own row, row 1 the
/// middle, row 2 player 1's. Where route square `sq` (1 to 14) of player `p` lies, as (column, row).
pub fn cell(p: usize, sq: u8) -> (u8, u8) {
    let own = if p == 0 { 0 } else { 2 };
    match sq {
        1..=4 => (4 - sq, own),
        5..=12 => (sq - 5, 1),
        13 => (7, own),
        _ => (6, own),
    }
}

/// The route square of player `p` at a board cell, if it is on their route.
pub fn square_at(p: usize, col: u8, row: u8) -> Option<u8> {
    (1..=PATH).find(|&sq| cell(p, sq) == (col, row))
}

/// Whether a board cell has a square (the bridge's outer rows don't).
pub fn is_square(col: u8, row: u8) -> bool {
    col < 8 && row < 3 && (row == 1 || !(4..=5).contains(&col))
}

/// Whether a board cell is a rosette (the five of the board).
pub fn is_rosette(col: u8, row: u8) -> bool {
    matches!((col, row), (0, 0) | (0, 2) | (3, 1) | (6, 0) | (6, 2))
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
