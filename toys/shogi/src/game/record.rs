//! A game: the moves played from the start and how it ended (対局規則 第2条, 第8条, 第9条, 第10条). The game
//! is its moves: it restores from their USI lines, each checked as it is played again.

use super::{in_zone, xy, Color, Kind, Move, Position, Rules};

/// The longest a game goes before it is an impasse (持将棋, 第9条6項).
pub const LONGEST: usize = 500;

/// A declaration's least count to win (入玉宣言法, 第9条5項).
pub const DECLARE_POINTS: u32 = 31;

/// How a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The side to move had no allowed move: mated (詰み).
    Mate { winner: Color },
    /// The same position a fourth time (千日手): no result; the game is played again, sides swapped.
    Repetition,
    /// The fourth time came of one side checking on every move (連続王手の千日手): that side loses.
    PerpetualCheck { winner: Color },
    /// A king in the enemy camp with ten pieces there and 31 points: declared and won (入玉宣言).
    Declared { winner: Color },
    /// Five hundred moves (持将棋): no result.
    Impasse,
}

impl End {
    pub fn winner(&self) -> Option<Color> {
        match *self {
            End::Mate { winner } | End::PerpetualCheck { winner } | End::Declared { winner } => {
                Some(winner)
            }
            End::Repetition | End::Impasse => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub pos: Position,
    moves: Vec<Move>,
    /// The position's key after each move (the start's first).
    seen: Vec<u64>,
    /// Whether each move gave check.
    checks: Vec<bool>,
    end: Option<End>,
    /// The rules the game began under, and each switch since: (the moves played when it came, the rules
    /// from then on). The game is its moves and these: it replays exactly.
    began: Rules,
    switched: Vec<(usize, Rules)>,
}

impl Game {
    pub fn new(rules: Rules) -> Game {
        Game::from_position(Position::start(rules))
    }

    pub fn from_position(pos: Position) -> Game {
        let mut g = Game {
            seen: vec![pos.hash()],
            began: pos.rules,
            pos,
            moves: Vec::new(),
            checks: Vec::new(),
            end: None,
            switched: Vec::new(),
        };
        g.judge();
        g
    }

    /// A game played again from the start by its USI lines; None if any line is junk or not allowed when
    /// it comes, or comes after the end.
    pub fn from_lines<S: AsRef<str>>(rules: Rules, lines: &[S]) -> Option<Game> {
        Game::from_record(rules, &[], lines)
    }

    /// A game played again from the start by its USI lines, the rules switched where they were
    /// (`switched`, as `switches` gives them); None if any line is junk or not allowed when it comes, or
    /// comes after the end, or a switch is out of order or past the moves.
    pub fn from_record<S: AsRef<str>>(
        began: Rules,
        switched: &[(usize, Rules)],
        lines: &[S],
    ) -> Option<Game> {
        let mut g = Game::new(began);
        let mut next = switched.iter().peekable();
        for (i, l) in lines.iter().enumerate() {
            while let Some(&&(at, r)) = next.peek() {
                if at > i {
                    break;
                }
                if at < i || g.end.is_some() {
                    return None;
                }
                g.set_rules(r);
                next.next();
            }
            if g.end.is_some() {
                return None;
            }
            let m = Move::from_line(&mut g.pos, l.as_ref())?;
            g.play(m);
        }
        for &(at, r) in next {
            if at != lines.len() || g.end.is_some() {
                return None;
            }
            g.set_rules(r);
        }
        Some(g)
    }

    /// The rules the game began under.
    pub fn began(&self) -> Rules {
        self.began
    }

    /// Each switch of the rules since the start: (the moves played when it came, the rules after).
    pub fn switches(&self) -> &[(usize, Rules)] {
        &self.switched
    }

    pub fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// Every move as USI text.
    pub fn lines(&self) -> Vec<String> {
        self.moves.iter().map(Move::to_line).collect()
    }

    pub fn end(&self) -> Option<End> {
        self.end
    }

    /// Plays a move if it is allowed and the game isn't over; false (and nothing changes) if not.
    pub fn play(&mut self, m: Move) -> bool {
        if self.end.is_some() || !self.pos.legal_moves().contains(&m) {
            return false;
        }
        self.play_trusted(m);
        true
    }

    /// Each position's key from the start's to now's, and whether each move gave check (for the engine,
    /// which judges a repetition as the game will).
    pub fn past(&self) -> (&[u64], &[bool]) {
        (&self.seen, &self.checks)
    }

    /// Plays a move already known to be allowed (from `legal_moves` of this very position).
    pub fn play_trusted(&mut self, m: Move) {
        self.pos.make(m);
        self.moves.push(m);
        self.seen.push(self.pos.hash());
        self.checks.push(self.pos.in_check());
        self.judge();
    }

    /// The rules change mid-game (a switch): the game goes on under the new ones.
    pub fn set_rules(&mut self, rules: Rules) {
        if rules == self.pos.rules || self.end.is_some() {
            self.pos.rules = rules;
            return;
        }
        self.pos.rules = rules;
        let at = self.moves.len();
        if at == 0 {
            // before the first move the game simply begins under them
            self.began = rules;
            self.switched.clear();
        } else {
            // two switches between the same moves are one (and none, if they put the rules back)
            if self.switched.last().is_some_and(|s| s.0 == at) {
                self.switched.pop();
            }
            let before = self.switched.last().map_or(self.began, |s| s.1);
            if before != rules {
                self.switched.push((at, rules));
            }
        }
        self.judge();
    }

    /// Whether the side to move could declare a win now (入玉宣言法: its king in the enemy camp and not in
    /// check, ten more of its pieces there, and 31 points counting its hand and its pieces there).
    pub fn can_declare(&self) -> bool {
        let p = &self.pos;
        let us = p.side;
        let Some(k) = p.king(us) else { return false };
        if !in_zone(us, xy(k).1) || p.in_check() {
            return false;
        }
        let there = p
            .pieces()
            .filter(|&(s, q)| q.color == us && q.kind != Kind::King && in_zone(us, xy(s).1))
            .count();
        there >= 10 && p.points(us, true) >= DECLARE_POINTS
    }

    /// Whether the same position has come up a fourth time; and if so who lost by checking all the way.
    fn repetition(&self) -> Option<End> {
        let now = *self.seen.last()?;
        if self.seen.iter().filter(|&&h| h == now).count() < 4 {
            return None;
        }
        let first = self.seen.iter().position(|&h| h == now)?;
        let start_side = if self.moves.len().is_multiple_of(2) {
            self.pos.side
        } else {
            self.pos.side.other()
        };
        // move j (making seen[j + 1]) was played by the start's side when j is even
        let mover = |j: usize| {
            if j.is_multiple_of(2) {
                start_side
            } else {
                start_side.other()
            }
        };
        for side in [Color::Black, Color::White] {
            let mut theirs = (first..self.moves.len())
                .filter(|&j| mover(j) == side)
                .peekable();
            if theirs.peek().is_some() && theirs.all(|j| self.checks[j]) {
                return Some(End::PerpetualCheck {
                    winner: side.other(),
                });
            }
        }
        Some(End::Repetition)
    }

    fn judge(&mut self) {
        let side = self.pos.side;
        self.end = if !self.pos.has_move_allowed() {
            Some(End::Mate {
                winner: side.other(),
            })
        } else if let Some(r) = self.repetition() {
            Some(r)
        } else if self.can_declare() {
            Some(End::Declared { winner: side })
        } else if self.moves.len() >= LONGEST && !self.pos.in_check() {
            Some(End::Impasse)
        } else {
            None
        };
    }
}

impl Position {
    /// Whether the side to move has any allowed move at all (pawn-drop mate included).
    pub fn has_move_allowed(&mut self) -> bool {
        let mut ms = Vec::with_capacity(128);
        self.pseudo(&mut ms, false);
        ms.into_iter().any(|m| self.legal(m))
    }
}
