//! A game: its moves from the opening, and how it ends. Mate and stalemate both lose (the side with no legal
//! move loses). A position come round a third time ends it by the repetition laws, simplified (SOURCES.md):
//! over the moves between, a side whose every move gave check loses (perpetual check); one whose every move
//! gave check or chased loses (perpetual chase: a new attack on an unprotected piece that isn't the general
//! or a soldier still at home, or on a chariot by a horse or cannon even protected, the general's and
//! soldiers' own attacks and same-kind exchanges excepted); when both sides did the same, or neither, it is
//! drawn. A hundred and twenty moves without a capture is drawn too (this toy's limit).

use super::movegen::{self, attacked_by, in_check, piece_moves};
use super::{own_half, Kind, Move, Position, Side, POINTS};

/// Moves (plies) without a capture after which the game is drawn.
pub const QUIET_LIMIT: usize = 120;

/// How a game ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    /// The loser's general is in check and nothing saves it.
    Mate { winner: Side },
    /// The loser has no legal move, not in check: in xiangqi that loses too.
    Stalemate { winner: Side },
    /// The loser repeated by checking every move.
    PerpetualCheck { winner: Side },
    /// The loser repeated by chasing (or checking and chasing) every move.
    PerpetualChase { winner: Side },
    /// Repeated three times, neither side breaking a law (or both alike).
    Repetition,
    /// [`QUIET_LIMIT`] moves without a capture.
    Quiet,
}

impl End {
    pub fn winner(self) -> Option<Side> {
        match self {
            End::Mate { winner }
            | End::Stalemate { winner }
            | End::PerpetualCheck { winner }
            | End::PerpetualChase { winner } => Some(winner),
            End::Repetition | End::Quiet => None,
        }
    }
}

/// Why a move was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Not a move written as ICCS ("h2e2").
    Unreadable,
    /// The game is over.
    Over,
    /// Not a legal move here.
    Illegal,
}

/// What one ply did, for the repetition laws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ply {
    pub mv: Move,
    /// The hash of the position after it.
    pub hash: u64,
    pub check: bool,
    pub chase: bool,
    pub captured: bool,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub pos: Position,
    pub plies: Vec<Ply>,
    pub end: Option<End>,
    start_hash: u64,
}

impl Default for Game {
    fn default() -> Game {
        Game::new(super::Laws::default())
    }
}

impl Game {
    pub fn new(laws: super::Laws) -> Game {
        let mut pos = Position::start();
        Game::from_position_with(&mut pos, laws)
    }

    fn from_position_with(pos: &mut Position, laws: super::Laws) -> Game {
        pos.laws = laws;
        let pos = Position::of(pos.board, pos.side, laws).expect("a whole position");
        Game {
            start_hash: pos.hash,
            pos,
            plies: Vec::new(),
            end: None,
        }
    }

    /// A game from any whole position (tests and puzzles).
    pub fn from_position(pos: Position) -> Game {
        let laws = pos.laws;
        let mut p = pos;
        Game::from_position_with(&mut p, laws)
    }

    /// The game again from its move list ("h2e2 h9g7 ..."), or None if any is refused.
    pub fn from_lines(laws: super::Laws, lines: &str) -> Option<Game> {
        let mut g = Game::new(laws);
        for l in lines.split_whitespace() {
            g.line(l).ok()?;
        }
        Some(g)
    }

    /// The hash of the position the game began from.
    pub fn start_hash(&self) -> u64 {
        self.start_hash
    }

    /// The moves so far as ICCS, space-separated.
    pub fn lines(&self) -> String {
        let v: Vec<String> = self.plies.iter().map(|p| p.mv.to_line()).collect();
        v.join(" ")
    }

    /// A move given as ICCS, checked against the position and played.
    pub fn line(&mut self, s: &str) -> Result<Ply, Refused> {
        let m = Move::parse(s).ok_or(Refused::Unreadable)?;
        self.play(m)
    }

    pub fn legal(&self) -> Vec<Move> {
        movegen::legal(&self.pos)
    }

    pub fn is_legal(&self, m: Move) -> bool {
        (m.from as usize) < POINTS
            && (m.to as usize) < POINTS
            && movegen::legal_from(&self.pos, m.from as usize).contains(&m)
    }

    /// Plays a legal move and judges the game.
    pub fn play(&mut self, m: Move) -> Result<Ply, Refused> {
        if self.end.is_some() {
            return Err(Refused::Over);
        }
        if !self.is_legal(m) {
            return Err(Refused::Illegal);
        }
        let mover = self.pos.side;
        let before = attacked_set(&self.pos, mover);
        let u = self.pos.make(m);
        let check = in_check(&self.pos, mover.other());
        let chase = !check && chases(&self.pos, mover, m, &before);
        let ply = Ply {
            mv: m,
            hash: self.pos.hash,
            check,
            chase,
            captured: !u.captured.is_none(),
        };
        self.plies.push(ply);
        self.end = self.judge();
        Ok(ply)
    }

    fn judge(&self) -> Option<End> {
        let to_move = self.pos.side;
        if !movegen::any_legal(&self.pos) {
            let winner = to_move.other();
            return Some(if in_check(&self.pos, to_move) {
                End::Mate { winner }
            } else {
                End::Stalemate { winner }
            });
        }
        if let Some(e) = self.repetition() {
            return Some(e);
        }
        let quiet = self.plies.iter().rev().take_while(|p| !p.captured).count();
        (quiet >= QUIET_LIMIT).then_some(End::Quiet)
    }

    /// The position after ply `i` (from 1; 0 the start)'s hash.
    fn hash_after(&self, i: usize) -> u64 {
        if i == 0 {
            self.start_hash
        } else {
            self.plies[i - 1].hash
        }
    }

    /// The third time the position now stands (same side to move), judged by the laws above.
    fn repetition(&self) -> Option<End> {
        let n = self.plies.len();
        let now = self.pos.hash;
        // back to the last capture: nothing before one can come round again
        let quiet = self.plies.iter().rev().take_while(|p| !p.captured).count();
        let first = n - quiet;
        let seen: Vec<usize> = (2..=n - first)
            .step_by(2)
            .map(|k| n - k)
            .filter(|&i| self.hash_after(i) == now)
            .collect();
        if seen.len() < 2 {
            return None;
        }
        // the cycle: from the earliest of the three to now
        let from = *seen.last().expect("two seen");
        Some(verdict(&self.plies[from..n], self.pos.side))
    }
}

/// The repetition laws over one cycle of plies, `to_move` the side to move after it.
pub fn verdict(cycle: &[Ply], to_move: Side) -> End {
    // the cycle's last ply was the other side's; plies alternate back from there
    let level = |side: Side| {
        let mine: Vec<&Ply> = cycle
            .iter()
            .rev()
            .enumerate()
            .filter(|(k, _)| (k % 2 == 0) == (side != to_move))
            .map(|(_, p)| p)
            .collect();
        if mine.is_empty() {
            0
        } else if mine.iter().all(|p| p.check) {
            2
        } else if mine.iter().all(|p| p.check || p.chase) {
            1
        } else {
            0
        }
    };
    let (red, black) = (level(Side::Red), level(Side::Black));
    let lose = |loser: Side, lvl: i32| {
        if lvl == 2 {
            End::PerpetualCheck {
                winner: loser.other(),
            }
        } else {
            End::PerpetualChase {
                winner: loser.other(),
            }
        }
    };
    match red.cmp(&black) {
        std::cmp::Ordering::Greater => lose(Side::Red, red),
        std::cmp::Ordering::Less => lose(Side::Black, black),
        std::cmp::Ordering::Equal => End::Repetition,
    }
}

/// For each point, whether `by` attacks the enemy piece on it, and with which of its points (a bit set of
/// attackers is too much here: the attacking piece's point, or `u8::MAX`).
pub type Attacks = [[u8; 4]; POINTS];

/// Which enemy pieces `by` attacks, and from where (up to four attackers a point).
pub fn attacked_set(pos: &Position, by: Side) -> Attacks {
    let mut out = [[u8::MAX; 4]; POINTS];
    let mut ms = Vec::with_capacity(48);
    for p in 0..POINTS {
        if pos.board[p].side() == Some(by) {
            ms.clear();
            piece_moves(pos, p, true, &mut ms);
            for m in &ms {
                let slot = &mut out[m.to as usize];
                if let Some(s) = slot.iter_mut().find(|s| **s == u8::MAX) {
                    *s = m.from;
                }
            }
        }
    }
    out
}

/// Whether `mover`'s move `m` (just made in `pos`) chases: a new attack, by a piece that isn't its general
/// or a soldier, on a chaseable enemy piece.
fn chases(pos: &Position, mover: Side, m: Move, before: &Attacks) -> bool {
    let now = attacked_set(pos, mover);
    let foe = mover.other();
    for t in 0..POINTS {
        let target = pos.board[t];
        let Some(tk) = target.kind() else { continue };
        if target.side() != Some(foe) || tk == Kind::General {
            continue;
        }
        if tk == Kind::Soldier && own_half(t, foe) {
            continue;
        }
        for &a in now[t].iter().filter(|&&a| a != u8::MAX) {
            let ak = pos.board[a as usize].kind();
            if matches!(ak, Some(Kind::General | Kind::Soldier)) {
                continue;
            }
            // new: the attacker moved, or this point wasn't attacked from there before
            let old = before[t].contains(&a) && a != m.to;
            if old {
                continue;
            }
            // an offer to exchange like for like isn't a chase
            if ak == Some(tk) && attacked_by_from(pos, a as usize, t) {
                continue;
            }
            let heavy = tk == Kind::Chariot && matches!(ak, Some(Kind::Horse | Kind::Cannon));
            if heavy || !protected_after(pos, a as usize, t) {
                return true;
            }
        }
    }
    false
}

/// Whether the piece on `from` could capture on `to` (pseudo-legally).
fn attacked_by_from(pos: &Position, to: usize, from: usize) -> bool {
    let mut ms = Vec::with_capacity(17);
    piece_moves(pos, from, true, &mut ms);
    ms.iter().any(|m| m.to as usize == to)
}

/// Whether, if the piece on `a` took the one on `t`, the taken side could take back on `t`.
fn protected_after(pos: &Position, a: usize, t: usize) -> bool {
    let mut p = pos.clone();
    let owner = p.board[t].side().expect("a piece");
    p.board[t] = p.board[a];
    p.board[a] = super::Piece::NONE;
    attacked_by(&p, t, owner)
}
