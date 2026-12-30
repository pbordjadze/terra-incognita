//! The game of chess by FIDE's Laws of Chess (in force from 1 January 2023), with no drawing in it: the
//! board and its moves (`board.rs`, `moves.rs`), and here the game as it is played: the moves made, and
//! how it ends (Article 5: checkmate, stalemate, a dead position; Article 9: the same position three
//! times, fifty moves with no capture or pawn move). Where the Laws leave a draw to a player's claim
//! (9.2, 9.3), the toy claims it for them at once.
//!
//! A move travels as a line of text (`Move::to_line`, "e2e4", "e7e8q") and comes back only as a move
//! legal in the position (`Game::from_line`); a whole game restores from its list of moves.

pub mod board;
pub mod moves;
#[cfg(test)]
mod tests;

use board::*;
pub use board::{Board, Move, Rules};

/// How a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Article 5.1.1: the side `winner` (WHITE or BLACK) has checkmated.
    Mate { winner: u8 },
    /// 5.2.1: no legal move, not in check.
    Stalemate,
    /// 5.2.2, as far as material shows it: neither side can ever mate.
    Dead,
    /// 9.2: the same position the third time.
    Repetition,
    /// 9.3: fifty moves each with no capture and no pawn moved.
    Fifty,
}

impl Outcome {
    pub fn winner(&self) -> Option<u8> {
        match self {
            Outcome::Mate { winner } => Some(*winner),
            _ => None,
        }
    }
}

/// The game: where it began, the moves since, and each position's key for repetitions.
#[derive(Clone, Debug)]
pub struct Game {
    pub board: Board,
    start: Board,
    pub moves: Vec<Move>,
    /// Each position since the start (the start's included), as 9.2.3 counts positions the same.
    keys: Vec<u64>,
    /// The board's hashes over the same positions (the engine's repetitions).
    hashes: Vec<u64>,
    outcome: Option<Outcome>,
}

impl Game {
    pub fn new(rules: Rules) -> Game {
        let mut b = Board::start();
        b.rules = rules;
        Game::from_board(b)
    }

    pub fn from_fen(fen: &str, rules: Rules) -> Option<Game> {
        let mut b = Board::from_fen(fen)?;
        b.rules = rules;
        Some(Game::from_board(b))
    }

    fn from_board(b: Board) -> Game {
        let mut g = Game {
            start: b.clone(),
            board: b,
            moves: Vec::new(),
            keys: Vec::new(),
            hashes: Vec::new(),
            outcome: None,
        };
        let k = g.position_key();
        g.keys.push(k);
        g.hashes.push(g.board.hash);
        g.outcome = g.judge();
        g
    }

    pub fn rules(&self) -> Rules {
        self.board.rules
    }

    /// The rules changed (a switch): the game goes on from where it is under them.
    pub fn set_rules(&mut self, r: Rules) {
        self.board.rules = r;
        self.start.rules = r;
        if self.outcome.is_none() {
            self.outcome = self.judge();
        }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    pub fn side(&self) -> u8 {
        self.board.side
    }

    pub fn in_check(&self) -> bool {
        self.board.in_check(self.board.side)
    }

    pub fn last(&self) -> Option<Move> {
        self.moves.last().copied()
    }

    /// The legal moves (none once the game is over).
    pub fn legal(&mut self) -> Vec<Move> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        self.board.legal()
    }

    /// The legal move from `from` to `to` (a promotion's kind `promo`, 0 for none), if there is one.
    pub fn find(&mut self, from: u8, to: u8, promo: u8) -> Option<Move> {
        self.legal()
            .into_iter()
            .find(|m| m.from == from && m.to == to && m.promo == promo)
    }

    /// A move line read and checked against this position: None if it isn't a legal move here.
    pub fn from_line(&mut self, line: &str) -> Option<Move> {
        let (from, to, promo) = Move::parse(line)?;
        self.find(from, to, promo)
    }

    /// Plays a legal move (false, and nothing changes, for one that isn't).
    pub fn play(&mut self, m: Move) -> bool {
        let Some(m) = self.find(m.from, m.to, m.promo) else {
            return false;
        };
        self.board.make(m);
        self.moves.push(m);
        if self.board.halfmove == 0 {
            // a capture or a pawn move: no earlier position can come again (9.2 counts from here)
            self.keys.clear();
            self.hashes.clear();
        }
        let k = self.position_key();
        self.keys.push(k);
        self.hashes.push(self.board.hash);
        self.outcome = self.judge();
        true
    }

    /// The moves as lines, separated by spaces (the game's save).
    pub fn line(&self) -> String {
        self.moves
            .iter()
            .map(Move::to_line)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A game from the start position and its moves' lines; None if any line isn't legal where it falls.
    pub fn restore(lines: &str, rules: Rules) -> Option<Game> {
        let mut g = Game::new(rules);
        for l in lines.split_whitespace() {
            let m = g.from_line(l)?;
            g.play(m);
        }
        Some(g)
    }

    /// The position's key as Article 9.2.3 counts positions the same: the same side to move, the same
    /// pieces on the same squares, the same castling rights, and an en passant capture counted only when
    /// one could legally be made.
    fn position_key(&mut self) -> u64 {
        let b = &mut self.board;
        let mut k = b.hash;
        // the board hashes the square whenever a pawn stands beside it; out again if none can legally take
        if b.ep_in_hash() && !b.legal().iter().any(|m| m.flag & EN_PASSANT != 0) {
            k ^= KEYS.ep[file(b.ep) as usize];
        }
        k
    }

    /// How the game stands after the last move: over, or not.
    fn judge(&mut self) -> Option<Outcome> {
        let b = &mut self.board;
        if !b.any_legal() {
            return Some(if b.in_check(b.side) {
                Outcome::Mate { winner: b.side ^ 8 }
            } else {
                Outcome::Stalemate
            });
        }
        if dead(b) {
            return Some(Outcome::Dead);
        }
        let now = self.keys.last().copied().unwrap_or(0);
        if self.keys.iter().filter(|&&k| k == now).count() >= 3 {
            return Some(Outcome::Repetition);
        }
        if self.board.halfmove >= 100 {
            return Some(Outcome::Fifty);
        }
        None
    }

    /// The board's hashes since the last capture or pawn move, the position now last.
    pub fn hashes(&self) -> &[u64] {
        &self.hashes
    }

    /// The game's start position (the board before the first move).
    pub fn start(&self) -> &Board {
        &self.start
    }
}

/// Whether neither side has the material ever to mate (the dead positions of 5.2.2 that material alone
/// shows): king against king, a king and one knight or bishop against a king, or kings and bishops all on
/// squares of one colour.
pub fn dead(b: &Board) -> bool {
    let mut knights = 0;
    let mut bishops = [0u32; 2];
    for (s, p) in b.pieces() {
        match kind(p) {
            KING => {}
            KNIGHT => knights += 1,
            BISHOP => bishops[((file(s) + rank(s)) & 1) as usize] += 1,
            _ => return false,
        }
    }
    let all_bishops = bishops[0] + bishops[1];
    match (knights, all_bishops) {
        (0, 0) | (1, 0) | (0, 1) => true,
        (0, _) => bishops[0] == 0 || bishops[1] == 0,
        _ => false,
    }
}
