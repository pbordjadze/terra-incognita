//! The game, with no drawing in it: the board (`board.rs`), the moves (`moves.rs`) and here a game as it is
//! played, move by move, with how it ends: a side with no move left (all taken or all blocked) has lost
//! (APCA Rule 25); and the draws the APCA's rules give, kept by the toy for whoever they favour:
//! - the same position a third time (Rule 26);
//! - thirty moves each with nothing taken and no man crowned (Rule 26's count, which the weaker side may
//!   call; here it is called for them);
//! - three kings against one, all four kings: the lone king not caught within its own thirteen moves (Rule 27).
//!
//! A game is its list of moves: each written as players write it ("11-15", "15x22x29"), read back only when
//! it is legal in the position it is read in, so a game given back from a list or a link is a real game.

pub mod board;
pub mod moves;

pub use board::{Position, Side};
pub use moves::{Move, Rules};

/// Moves each, with nothing taken or crowned, before the count draws (APCA Rule 26).
pub const COUNT_MOVES: u32 = 30;
/// The lone king's moves against three kings before it is a draw (Rule 27).
pub const LONE_MOVES: u32 = 13;
/// The most moves a game keeps (no real game comes near: the counts end it first).
pub const MOST_MOVES: usize = 1000;

/// Why a game was drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Draw {
    /// The same position the third time.
    Repetition,
    /// Thirty moves each with nothing taken and nothing crowned.
    Count,
    /// The lone king held out its thirteen moves against three.
    Thirteen,
}

/// How a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    Won(Side),
    Drawn(Draw),
}

/// A game being played.
#[derive(Clone, Debug)]
pub struct Game {
    pub rules: Rules,
    /// The rules it began under, and each switch since: the plies played when the rules became these.
    /// One change a ply at most, never to the rules already in force, so a game given back from them saves
    /// them the same.
    pub first: Rules,
    pub changes: Vec<(usize, Rules)>,
    pub pos: Position,
    /// The moves so far, in order.
    pub played: Vec<Move>,
    /// Each position's key so far (the start's first), for repetition.
    seen: Vec<u64>,
    /// Plies since a piece was last taken or a man crowned.
    pub quiet: u32,
    /// The lone king's moves so far, while three kings stand against one.
    pub lone: u32,
    pub end: Option<End>,
    legal: Vec<Move>,
}

impl Game {
    pub fn new(rules: Rules) -> Game {
        Game::from_position(rules, Position::start())
    }

    /// A game from a set position (a problem, a test).
    pub fn from_position(rules: Rules, pos: Position) -> Game {
        let mut g = Game {
            rules,
            first: rules,
            changes: Vec::new(),
            pos,
            played: Vec::new(),
            seen: vec![pos.hash()],
            quiet: 0,
            lone: 0,
            end: None,
            legal: Vec::new(),
        };
        g.refresh();
        g
    }

    /// The legal moves now (none once the game is over).
    pub fn legal(&self) -> &[Move] {
        &self.legal
    }

    /// The rules changed mid-game (a switch): the same position, the moves under the new rules.
    pub fn set_rules(&mut self, rules: Rules) {
        let ply = self.played.len();
        if self.changes.last().is_some_and(|c| c.0 == ply) {
            self.changes.pop();
        }
        let before = self.changes.last().map_or(self.first, |c| c.1);
        if rules != before {
            self.changes.push((ply, rules));
        }
        self.rules = rules;
        // a game already decided stays decided (its result is given): the switch is for the next game
        self.refresh();
    }

    fn refresh(&mut self) {
        if self.end.is_some() {
            self.legal.clear();
            return;
        }
        moves::legal(&self.pos, &self.rules, &mut self.legal);
        if self.legal.is_empty() {
            self.end = Some(End::Won(self.pos.to_move.other()));
        }
    }

    /// Plays `m` if it is legal now (by its effect: the same jumps in another order are the same move).
    /// False, and nothing changes, if it isn't.
    pub fn play(&mut self, m: &Move) -> bool {
        let Some(m) = self.legal.iter().find(|l| l.same_effect(m)).copied() else {
            return false;
        };
        let mover = self.pos.to_move;
        let lone_side = self.lone_side();
        self.pos = moves::apply(&self.pos, &m);
        self.played.push(m);
        let h = self.pos.hash();
        self.seen.push(h);
        if m.is_capture() || m.crowns {
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        match (lone_side, self.lone_side()) {
            (Some(l), Some(now)) if l == now && l == mover => self.lone += 1,
            (_, Some(_)) => {}
            (_, None) => self.lone = 0,
        }
        if self.seen.iter().filter(|&&s| s == h).count() >= 3 {
            self.end = Some(End::Drawn(Draw::Repetition));
        } else if self.quiet >= 2 * COUNT_MOVES {
            self.end = Some(End::Drawn(Draw::Count));
        } else if self.lone >= LONE_MOVES {
            self.end = Some(End::Drawn(Draw::Thirteen));
        } else if self.played.len() >= MOST_MOVES {
            self.end = Some(End::Drawn(Draw::Count));
        }
        self.refresh();
        true
    }

    /// The side with one lone king against three, while the board holds only those four kings.
    pub fn lone_side(&self) -> Option<Side> {
        let p = &self.pos;
        let all = p.pieces[0] | p.pieces[1];
        if all.count_ones() != 4 || all & !p.kings != 0 {
            return None;
        }
        match (p.pieces[0].count_ones(), p.pieces[1].count_ones()) {
            (1, 3) => Some(Side::Black),
            (3, 1) => Some(Side::White),
            _ => None,
        }
    }

    /// A move written as players write it, if it is one legal move now: "11-15", "15x22x29", or a jump by
    /// where it starts and ends ("15x29") when only one jump does that. Anything else is refused.
    pub fn from_line(&self, line: &str) -> Option<Move> {
        let line = line.trim();
        if line.is_empty() || line.len() > 64 {
            return None;
        }
        let capture = line.contains(['x', 'X', ':']);
        let mut sq = Vec::new();
        for part in line.split(['-', 'x', 'X', ':']) {
            let n: usize = part.trim().parse().ok()?;
            if !(1..=32).contains(&n) {
                return None;
            }
            sq.push((n - 1) as u8);
        }
        if sq.len() < 2 {
            return None;
        }
        let fits = |m: &&Move| {
            let st = m.stops();
            if st[0] != sq[0] || st[st.len() - 1] != sq[sq.len() - 1] {
                return false;
            }
            if m.is_capture() != capture && !(m.is_capture() && sq.len() == 2) {
                return false;
            }
            // the squares named between must be landings, in order
            let mut k = 1;
            for &s in &sq[1..sq.len() - 1] {
                match st[k..st.len() - 1].iter().position(|&x| x == s) {
                    Some(i) => k += i + 1,
                    None => return false,
                }
            }
            true
        };
        let exact: Vec<&Move> = self.legal.iter().filter(|m| m.stops() == &sq[..]).collect();
        if exact.len() == 1 {
            return Some(*exact[0]);
        }
        let mut c = self.legal.iter().filter(fits);
        let first = *c.next()?;
        if c.any(|m| !m.same_effect(&first)) {
            return None;
        }
        Some(first)
    }

    /// The game given back from its moves, or None if any is not legal where it stands.
    pub fn restore(rules: Rules, lines: &[String]) -> Option<Game> {
        Game::restore_with(rules, lines, &[])
    }

    /// The game given back from the rules it began under, its moves, and the switches made between them
    /// (each at the plies played when it was made), or None if any move is not legal under the rules then,
    /// or a switch is out of order or past the last move.
    pub fn restore_with(
        first: Rules,
        lines: &[String],
        changes: &[(usize, Rules)],
    ) -> Option<Game> {
        if lines.len() > MOST_MOVES || changes.len() > MOST_MOVES {
            return None;
        }
        let mut g = Game::new(first);
        let mut c = 0;
        for i in 0..=lines.len() {
            while changes.get(c).is_some_and(|x| x.0 == i) {
                g.set_rules(changes[c].1);
                c += 1;
            }
            if let Some(l) = lines.get(i) {
                let m = g.from_line(l)?;
                if !g.play(&m) {
                    return None;
                }
            }
        }
        (c == changes.len()).then_some(g)
    }

    /// The moves as lines.
    pub fn lines(&self) -> Vec<String> {
        self.played.iter().map(Move::to_line).collect()
    }

    /// Whether the position now has been seen before in this game (the engine scores a repeat as drawn).
    pub fn seen(&self) -> &[u64] {
        &self.seen
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
