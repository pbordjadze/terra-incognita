//! The laws of carrom, as the International Carrom Federation writes them (SOURCES.md quotes each law by its
//! number), with no drawing and no physics in it: what a stroke that pocketed these carrommen means for the
//! turn, the dues, the queen and the score. The board's own physics (`board.rs`) says what fell; this says
//! what comes back out, whose turn it is, and who won the board.
//!
//! Singles: two players opposite each other. Doubles: four, partners opposite (law 28), the turn passing to
//! the right (49b). The breaker has the whites (43), the break alternating board by board (49a). A game is 25
//! points or eight boards (56a); the queen is worth 3 to a player who wins the board having covered her,
//! until 22 points (52–54); at most 12 a board (55).

use serde::{Deserialize, Serialize};

/// A side's carrommen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Colour {
    White,
    Black,
}

impl Colour {
    pub fn other(self) -> Colour {
        match self {
            Colour::White => Colour::Black,
            Colour::Black => Colour::White,
        }
    }
}

/// Where the queen is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Queen {
    OnBoard,
    /// Pocketed by this team, to be covered in this stroke's turn or the next stroke (law 15).
    Pending(usize),
    Covered(usize),
}

/// The real rules a reader can switch off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Laws {
    /// The queen must be covered by a carromman of your own (laws 15, 92, 95–97); off, she is yours once she
    /// falls.
    pub cover: bool,
    /// Pocketing the striker is a due (law 72): one of your carrommen comes back out; off, it costs nothing.
    pub striker_due: bool,
}

impl Default for Laws {
    fn default() -> Laws {
        Laws {
            cover: true,
            striker_due: true,
        }
    }
}

/// What one stroke did: what fell (counted), and whether the striker touched a carromman.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stroke {
    pub whites: u8,
    pub blacks: u8,
    pub queen: bool,
    pub striker: bool,
    pub touched: bool,
}

impl Stroke {
    fn of(&self, c: Colour) -> u8 {
        match c {
            Colour::White => self.whites,
            Colour::Black => self.blacks,
        }
    }
}

/// What the table does after a stroke: what comes back out onto the board, whose turn it is, and whether the
/// board is over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    /// Carrommen to put back inside the outer circle (pocketed by mistake, dues, penalties).
    pub back_white: u8,
    pub back_black: u8,
    /// The queen back to the centre circle.
    pub back_queen: bool,
    /// The striker was pocketed and it cost a due.
    pub due: bool,
    /// The queen was covered by this stroke.
    pub covered: bool,
    /// The turn stays with the striker's player.
    pub again: bool,
    /// The board was won: by this team, for these points.
    pub won: Option<(usize, u32)>,
}

/// The state of a game: the board's count of carrommen, the queen, dues, the turn and the score.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub seats: usize,
    pub laws: Laws,
    /// Carrommen of each colour on the board.
    pub on_white: u8,
    pub on_black: u8,
    pub queen: Queen,
    /// Dues and penalties owed by each team, waiting for one of its carrommen to be pocketed (law 72c).
    pub owed: [u8; 2],
    /// Whose turn (a seat), who broke this board, and whether the break is still to be made.
    pub turn: usize,
    pub breaker: usize,
    pub breaking: bool,
    /// Chances taken at the break without touching a carromman (law 45).
    pub tries: u8,
    pub points: [u32; 2],
    /// Boards finished in this game.
    pub boards: u32,
    /// The game is over: this team won it.
    pub winner: Option<usize>,
}

/// A game's length (law 56a).
pub const GAME_POINTS: u32 = 25;
pub const GAME_BOARDS: u32 = 8;
/// The queen's worth, and the score from which it is no longer credited (laws 52, 54).
pub const QUEEN_POINTS: u32 = 3;
pub const QUEEN_UNTIL: u32 = 22;
/// The most a board can score (law 55).
pub const BOARD_MOST: u32 = 12;

impl Game {
    /// A game for 2 (singles) or 4 (doubles) seats, seat 0 to break.
    pub fn new(seats: usize, laws: Laws) -> Game {
        Game {
            seats: if seats >= 4 { 4 } else { 2 },
            laws,
            on_white: 9,
            on_black: 9,
            queen: Queen::OnBoard,
            owed: [0; 2],
            turn: 0,
            breaker: 0,
            breaking: true,
            tries: 0,
            points: [0; 2],
            boards: 0,
            winner: None,
        }
    }

    /// A seat's team: in singles each seat is its own; in doubles partners sit opposite.
    pub fn team(&self, seat: usize) -> usize {
        seat % 2
    }

    /// The colour a team plays this board: the breaker's team has the whites.
    pub fn colour(&self, team: usize) -> Colour {
        if team == self.team(self.breaker) {
            Colour::White
        } else {
            Colour::Black
        }
    }

    /// The team playing `c` this board.
    pub fn team_of(&self, c: Colour) -> usize {
        let t = self.team(self.breaker);
        if c == Colour::White {
            t
        } else {
            1 - t
        }
    }

    pub fn on(&self, c: Colour) -> u8 {
        match c {
            Colour::White => self.on_white,
            Colour::Black => self.on_black,
        }
    }

    fn on_mut(&mut self, c: Colour) -> &mut u8 {
        match c {
            Colour::White => &mut self.on_white,
            Colour::Black => &mut self.on_black,
        }
    }

    /// The seat after `s` (the turn passes to the right in doubles).
    pub fn next(&self, s: usize) -> usize {
        (s + 1) % self.seats
    }

    /// Whether the team at turn may go for the queen now (law 92): it has pocketed one of its own, and owes
    /// nothing (95b); or all nine of its own are on the board after a due was recovered (95c).
    pub fn may_take_queen(&self) -> bool {
        let t = self.team(self.turn);
        self.owed[t] == 0 && self.on(self.colour(t)) < 9
    }

    /// A stroke by the seat at turn came out so. Changes the game and says what the table must do.
    pub fn stroke(&mut self, s: Stroke) -> Verdict {
        if self.winner.is_some() {
            return Verdict::default();
        }
        if self.breaking {
            if let Some(v) = self.break_missed(&s) {
                return v;
            }
        }
        self.breaking = false;
        let seat = self.turn;
        let team = self.team(seat);
        let mine = self.colour(team);
        let theirs = mine.other();
        let (own, opp) = (s.of(mine), s.of(theirs));
        *self.on_mut(mine) = self.on(mine).saturating_sub(own);
        *self.on_mut(theirs) = self.on(theirs).saturating_sub(opp);
        let mut v = Verdict::default();
        let mut back_own = 0u8;
        let mut again = own > 0 || s.queen;
        let striker = s.striker && self.laws.striker_due;
        let had_own_before = self.on(mine) + own < 9;

        // the striker pocketed: what of yours fell comes back, with a due (laws 72–75)
        if striker {
            v.due = true;
            back_own = own;
            self.owed[team] = self.owed[team].saturating_add(1);
            again = own > 0;
        }
        self.queen_rules(&s, team, own, striker, had_own_before, &mut v, &mut again);

        if let Some(won) = self.board_over(team, &s, striker) {
            v.won = Some(won);
            self.finish(won);
            v.again = false;
            return v;
        }
        self.pay_back(team, back_own, again, &mut v);
        v
    }

    /// The queen (laws 92–101): back to the centre, waiting for a cover, or covered.
    #[allow(clippy::too_many_arguments)] // the stroke's facts, each a law's condition
    fn queen_rules(
        &mut self,
        s: &Stroke,
        team: usize,
        own: u8,
        striker: bool,
        had_own_before: bool,
        v: &mut Verdict,
        again: &mut bool,
    ) {
        let pending = self.queen == Queen::Pending(team);
        if s.queen {
            // (law 99, the striker in with her, holds whether or not she must be covered)
            let ok = !striker
                && (!self.laws.cover || (self.owed[team] == 0 && (had_own_before || own > 0)));
            if !ok {
                v.back_queen = true;
                if striker {
                    // law 99a: the queen out, a due, and the turn goes on
                    *again = true;
                } else {
                    *again = own > 0;
                }
            } else if !self.laws.cover {
                self.queen = Queen::Covered(team);
                v.covered = true;
            } else if own >= 2 || (own == 1 && had_own_before) {
                // pocketed with one of yours in the same stroke (97a; at the break or with all nine on the
                // board, one of yours with her still has to be covered, two or more cover her: 97b)
                self.queen = Queen::Covered(team);
                v.covered = true;
            } else {
                self.queen = Queen::Pending(team);
            }
        } else if pending {
            if own > 0 && !striker {
                self.queen = Queen::Covered(team);
                v.covered = true;
            } else if striker && own > 0 {
                // law 101a: covered by the next stroke, or out
            } else {
                // not covered: she goes back to the centre (96, 100)
                self.queen = Queen::OnBoard;
                v.back_queen = true;
            }
        } else if matches!(self.queen, Queen::Pending(t) if t != team) {
            self.queen = Queen::OnBoard;
            v.back_queen = true;
        }
    }

    /// What comes back out: this stroke's own carrommen if the striker fell, then anything owed, as far as
    /// the team has carrommen pocketed (72c, 78a); and the turn.
    fn pay_back(&mut self, team: usize, back_own: u8, again: bool, v: &mut Verdict) {
        let mine = self.colour(team);
        let seat = self.turn;
        *self.on_mut(mine) += back_own;
        let pocketed = 9 - self.on(mine);
        let pay = self.owed[team].min(pocketed);
        self.owed[team] -= pay;
        *self.on_mut(mine) += pay;
        let back = back_own + pay;
        match mine {
            Colour::White => v.back_white = back,
            Colour::Black => v.back_black = back,
        }
        v.again = again;
        if !again {
            if matches!(self.queen, Queen::Pending(t) if t == team) {
                self.queen = Queen::OnBoard;
                v.back_queen = true;
            }
            self.turn = self.next(seat);
        }
    }

    /// A break that touched nothing (law 45): two more chances, then the turn passes, the break still to make.
    fn break_missed(&mut self, s: &Stroke) -> Option<Verdict> {
        if s.touched {
            return None;
        }
        self.tries += 1;
        let mut v = Verdict::default();
        if self.tries >= 3 || s.striker {
            // (45c: a striker pocketed at the break without touching loses the turn, with no due)
            self.tries = 0;
            self.turn = self.next(self.turn);
        } else {
            v.again = true;
        }
        Some(v)
    }

    /// Whether the board is over after this stroke (laws 52, 102–112), and to whom, for how much. `team`
    /// struck; the carrommen that fell are already off the count.
    fn board_over(&mut self, team: usize, s: &Stroke, striker: bool) -> Option<(usize, u32)> {
        let mine = self.colour(team);
        let (own_left, opp_left) = (self.on(mine), self.on(mine.other()));
        let other = 1 - team;
        let own_fell = s.of(mine) > 0;
        if striker && own_fell {
            // the striker with your own: they come back (73), so the board can only end if you sank their last
            if opp_left == 0 {
                // (110a: by 1 if you had covered her, 112a: by 3 if they had; one more for the striker)
                let q = match self.queen {
                    Queen::Covered(t) if t == team => 1,
                    _ => QUEEN_POINTS,
                };
                return Some((other, (self.cap_q(other, 0, q) + 1).min(BOARD_MOST)));
            }
            return None;
        }
        if opp_left == 0 && own_left > 0 {
            // you pocketed their last: they win by what you have left, with the queen unless you covered her
            // (103, 106, 111)
            let q = match self.queen {
                Queen::Covered(t) if t == team => 0,
                _ => QUEEN_POINTS,
            };
            let extra = u32::from(striker);
            return Some((
                other,
                (self.cap_q(other, own_left as u32, q) + extra).min(BOARD_MOST),
            ));
        }
        if own_left == 0 {
            let covered_by = match self.queen {
                Queen::Covered(t) => Some(t),
                _ => None,
            };
            if opp_left == 0 {
                // both last together (102a, 104a, 105a, 112a)
                return Some(match covered_by {
                    Some(t) if t == team => (team, self.cap_q(team, 0, QUEEN_POINTS)),
                    _ => (
                        other,
                        (self.cap_q(other, 0, QUEEN_POINTS) + u32::from(striker)).min(BOARD_MOST),
                    ),
                });
            }
            return Some(match covered_by {
                // the queen still out: you lose the board by 3 (107a, 108a)
                None => (
                    other,
                    (self.cap_q(other, 0, QUEEN_POINTS) + u32::from(striker)).min(BOARD_MOST),
                ),
                Some(t) => {
                    let q = if t == team { QUEEN_POINTS } else { 0 };
                    (team, self.cap_q(team, opp_left as u32, q))
                }
            });
        }
        None
    }

    /// `n` carrommen and the queen's `q`, the queen counted only below 22 (54); at most 12 (55). A queen
    /// that can't count is worth 1 on its own (as in 102–112's "by 1 point").
    fn cap_q(&self, team: usize, n: u32, q: u32) -> u32 {
        let q = if q > 0 && self.points[team] >= QUEEN_UNTIL {
            if n == 0 {
                1
            } else {
                0
            }
        } else {
            q
        };
        (n + q).min(BOARD_MOST)
    }

    /// The board is won: the points go on, the next board is set up (the break alternating), or the game is
    /// over at 25 points or after eight boards with someone ahead (56a).
    fn finish(&mut self, (team, pts): (usize, u32)) {
        self.points[team] += pts;
        self.boards += 1;
        let [a, b] = self.points;
        if a >= GAME_POINTS || b >= GAME_POINTS || (self.boards >= GAME_BOARDS && a != b) {
            self.winner = Some(if a > b { 0 } else { 1 });
            return;
        }
        self.breaker = self.next(self.breaker);
        self.turn = self.breaker;
        self.breaking = true;
        self.tries = 0;
        self.on_white = 9;
        self.on_black = 9;
        self.queen = Queen::OnBoard;
        self.owed = [0; 2];
    }

    /// The queen as the screen reader says the score ("12 to 9").
    pub fn say(&self) -> String {
        format!("{} to {}", self.points[0], self.points[1])
    }

    /// Whether a restored game is whole.
    pub fn whole(&self) -> bool {
        (self.seats == 2 || self.seats == 4)
            && self.turn < self.seats
            && self.breaker < self.seats
            && self.on_white <= 9
            && self.on_black <= 9
            && self.owed.iter().all(|&o| o <= 9)
            && self.tries < 3
            && self.points.iter().all(|&p| p <= GAME_POINTS + BOARD_MOST)
            && self.boards <= 64
            && self.winner.is_none_or(|w| w < 2)
            && match self.queen {
                Queen::OnBoard => true,
                Queen::Pending(t) | Queen::Covered(t) => t < 2,
            }
    }
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
