//! The two seats at the board and the match between them: whose turn, who is a person and who the toy's
//! own little scratched player, the toy's moves (thought about, then reached for), and the rounds
//! (`rounds::Match`, turns, first to three). Before anyone touches, the two little players play each other
//! for no score; a touch anywhere starts a match with the toucher in the seat their finger came down in,
//! and a finger landing on the other side, off the board, takes that seat from the toy.
//!
//! A person's turn left untouched for `STAND_IN` seconds is played for them by their own little player, at
//! its weakest (and the toy doesn't ease off for a round the person didn't play): nobody wins by walking
//! away, and a match left alone plays out and gives the board back.

use crate::rules::{End, Game, Move, Variant};
use crate::solve::{choose, Dice, Tables, STRONGEST};
use serde::{Deserialize, Serialize};
use toy_kit::rounds::{Event, Match, Outcome, Play, Rules, Stage};

/// A person's turn untouched this long (s) is played for them, weakly, by their little player.
pub const STAND_IN: f64 = 6.0;
/// A finished match left alone this long (s) goes back to the little players' own game.
const WON_REST: f64 = 14.0;
/// The little players' strength playing each other.
const DEMO: u8 = 1;
/// How long a little player's hand takes to reach the board (s).
pub const REACH: f64 = 0.38;

/// Something that happened at the board, for the picture and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happen {
    /// A mark or pebble laid by `seat` at a point.
    Laid { seat: usize, at: u8 },
    /// A pebble slid.
    Slid { seat: usize, from: u8, to: u8 },
    /// A game ended: the line (if any) and the seat it went to (None for a draw).
    Ended {
        line: Option<[u8; 3]>,
        to: Option<usize>,
    },
    /// The board cleared for a new game.
    Wiped,
    /// A person sat down in a seat.
    Sat(usize),
    /// A pebble taken up to move (a person's touch), or put down again.
    Lifted(u8),
    /// A touch that couldn't be played there.
    Refused,
    /// The match's own: a beat of the count-in, a round's point, the match won.
    Round(Event),
}

/// A toy's move on its way: decided, its hand reaching, played at `due`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reach {
    pub seat: usize,
    pub mv: Move,
    pub from: f64,
    pub due: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contest {
    pub m: Match,
    pub humans: [bool; 2],
    pub game: Game,
    /// The seat that is side 1 (began) this game.
    pub first: usize,
    /// How strong the toy plays each seat against a person, moved by how the rounds go.
    pub strength: [u8; 2],
    /// (The clock's: none of these is saved, as a relaunch's clock starts again.)
    #[serde(skip)]
    pub reach: Option<Reach>,
    /// When the turn began (for a person's idle turn), and when the game ended.
    #[serde(skip)]
    pub turn_since: f64,
    #[serde(skip)]
    pub ended_at: Option<f64>,
    #[serde(skip)]
    pub won_at: Option<f64>,
    /// Whether each person has moved in this game themselves (the toy learns only from games they played).
    #[serde(skip)]
    pub moved: [bool; 2],
    dice: Dice,
    #[serde(skip)]
    pub out: Vec<Happen>,
    #[serde(skip)]
    tables: Tables,
}

fn rules() -> Rules {
    Rules {
        players: 2,
        play: Play::Turns,
        first_to: 3,
        countdown: 1.0,
        point_pause: 2.4,
        won_pause: 2.0,
    }
}

impl Contest {
    pub fn new(variant: Variant, seed: u64) -> Contest {
        let mut c = Contest {
            m: Match::new(rules()),
            humans: [false; 2],
            game: Game::new(variant),
            first: 0,
            strength: [1; 2],
            reach: None,
            turn_since: 0.0,
            ended_at: None,
            won_at: None,
            moved: [false; 2],
            dice: Dice(seed | 1),
            out: Vec::new(),
            tables: Tables::default(),
        };
        c.tables.get(variant);
        c
    }

    pub fn variant(&self) -> Variant {
        self.game.variant
    }

    /// The seat whose turn it is in the game on the board.
    pub fn seat_to_move(&self) -> usize {
        self.seat_of(self.game.to_move)
    }

    /// The seat playing side `side` (1 or 2).
    pub fn seat_of(&self, side: u8) -> usize {
        if side == 1 {
            self.first
        } else {
            1 - self.first
        }
    }

    /// Side 1 or 2 of a seat.
    pub fn side_of(&self, seat: usize) -> u8 {
        if seat == self.first {
            1
        } else {
            2
        }
    }

    /// Whether the board takes a person's move now.
    pub fn persons_turn(&self) -> bool {
        self.m.playing()
            && self.game.end.is_none()
            && self.reach.is_none()
            && self.humans[self.seat_to_move()]
    }

    /// A new game on the board (`first` begins).
    fn fresh(&mut self, first: usize, t: f64) {
        self.game = Game::new(self.game.variant);
        self.first = first;
        self.reach = None;
        self.ended_at = None;
        self.turn_since = t;
        self.moved = [false; 2];
        self.out.push(Happen::Wiped);
    }

    /// The switches changed the rules: the game on the board starts again under them (no point to anyone).
    /// Solves the rule sets ahead of play, one a call (the toy's warming slices): true once all are.
    pub fn warm(&mut self) -> bool {
        self.tables.warm_one()
    }

    pub fn set_variant(&mut self, v: Variant, t: f64) {
        if v == self.game.variant {
            return;
        }
        self.tables.get(v);
        self.game.variant = v;
        let first = self.first;
        self.fresh(first, t);
    }

    /// A finger came down at `t` in `seat`, `on_board` or off it. True if the board should take it as play.
    pub fn touch(&mut self, t: f64, seat: Option<usize>, on_board: bool) -> bool {
        let before = self.m.stage();
        let took = self.m.touch(t);
        self.take_events(t);
        if let Some(s) = seat {
            let sit = match before {
                Stage::Ready => true,
                Stage::Won { .. } => false,
                _ => !on_board,
            };
            if sit && !self.humans[s] {
                self.humans[s] = true;
                self.out.push(Happen::Sat(s));
                if self.reach.is_some_and(|r| r.seat == s) {
                    // the little player takes its hand back
                    self.reach = None;
                }
                self.turn_since = t;
            }
        }
        if matches!(before, Stage::Won { .. }) && !matches!(self.m.stage(), Stage::Won { .. }) {
            self.won_at = None;
        }
        !took
    }

    /// A person's move (true if it was legal and played).
    pub fn person(&mut self, mv: Move, t: f64) -> bool {
        if !self.persons_turn() || !self.game.legal(mv) {
            self.out.push(Happen::Refused);
            return false;
        }
        let seat = self.seat_to_move();
        self.moved[seat] = true;
        self.play(seat, mv, t);
        true
    }

    fn play(&mut self, seat: usize, mv: Move, t: f64) {
        if !self.game.play(mv) {
            return;
        }
        self.turn_since = t;
        self.out.push(match mv {
            Move::Place(at) => Happen::Laid { seat, at },
            Move::Slide(from, to) => Happen::Slid { seat, from, to },
        });
        let Some(end) = self.game.end else {
            if self.m.playing() {
                self.m.pass();
            }
            return;
        };
        self.ended_at = Some(t);
        let (line, to) = match end {
            End::Won { side, line } => ((line[0] < 9).then_some(line), Some(self.seat_of(side))),
            End::Drawn => (None, None),
        };
        self.out.push(Happen::Ended { line, to });
        if self.m.playing() {
            self.m.point(to.map_or(Outcome::Draw, Outcome::Seat));
            self.learn(to);
        }
    }

    /// The toy plays a person a little harder after they win a round, a little easier after it does.
    fn learn(&mut self, to: Option<usize>) {
        if !(0..2).any(|s| self.humans[s] && self.moved[s]) {
            return;
        }
        for s in 0..2 {
            let toy = !self.humans[s] && self.humans[1 - s];
            match to {
                Some(w) if toy && w == s => self.strength[s] = self.strength[s].saturating_sub(1),
                Some(_) if toy => self.strength[s] = (self.strength[s] + 1).min(STRONGEST),
                _ => {}
            }
        }
    }

    fn take_events(&mut self, t: f64) {
        for e in self.m.take_events() {
            match e {
                Event::Started(_) => {
                    // the round's first seat, as the match keeps it
                    let first = self.m.turn().unwrap_or(0);
                    self.fresh(first, t);
                }
                Event::Go | Event::Turn(_) => self.turn_since = t,
                Event::Won(_) => self.won_at = Some(t),
                _ => {}
            }
            self.out.push(Happen::Round(e));
        }
    }

    /// The clock moves on: the match, the little players' moves, a person's idle turn.
    pub fn update(&mut self, t: f64) {
        self.m.update(t);
        self.take_events(t);
        match self.m.stage() {
            Stage::Ready => self.demo(t),
            Stage::Playing { .. } => self.round(t),
            Stage::Won { .. } => {
                let w = *self.won_at.get_or_insert(t);
                if t - w > WON_REST {
                    self.home(t);
                }
            }
            _ => {}
        }
        if let Some(r) = self.reach.filter(|r| t >= r.due) {
            self.reach = None;
            if self.game.end.is_none() && self.seat_to_move() == r.seat && self.game.legal(r.mv) {
                self.play(r.seat, r.mv, t);
            }
        }
    }

    /// Back to the little players' own game, nobody sitting.
    fn home(&mut self, t: f64) {
        self.m.restart();
        self.humans = [false; 2];
        self.won_at = None;
        let first = 1 - self.first;
        self.fresh(first, t);
    }

    fn demo(&mut self, t: f64) {
        if let Some(e) = self.ended_at {
            if t - e > 2.2 {
                let first = 1 - self.first;
                self.fresh(first, t);
            }
            return;
        }
        self.think(t, DEMO);
    }

    fn round(&mut self, t: f64) {
        if self.game.end.is_some() {
            return;
        }
        let seat = self.seat_to_move();
        if self.humans[seat] {
            if t - self.turn_since > STAND_IN {
                // nobody's playing this turn: their little player moves for them, at its weakest
                self.think(t, 0);
            }
            return;
        }
        let s = if self.humans[1 - seat] {
            self.strength[seat]
        } else {
            DEMO
        };
        self.think(t, s);
    }

    /// The little player whose turn it is decides, and starts to reach.
    fn think(&mut self, t: f64, strength: u8) {
        if self.reach.is_some() || self.game.end.is_some() {
            return;
        }
        let seat = self.seat_to_move();
        let table = self.tables.get(self.game.variant);
        if let Some(mv) = choose(table, &self.game, strength, &mut self.dice) {
            let wait = 0.35 + 0.45 * self.dice.unit();
            self.reach = Some(Reach {
                seat,
                mv,
                from: t + wait,
                due: t + wait + REACH,
            });
        }
    }

    /// The contest as a save.
    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// A contest given back from a save, if whole; its clock starts again at `t`.
    pub fn restored(s: &str, t: f64) -> Option<Contest> {
        let mut c: Contest = serde_json::from_str(s).ok()?;
        let m = Match::restored(&c.m.save())?;
        if !c.game.whole() || c.first > 1 || c.strength.iter().any(|&s| s > STRONGEST) {
            return None;
        }
        c.m = m;
        c.reach = None;
        c.turn_since = t;
        c.ended_at = c.game.end.map(|_| t);
        c.won_at = None;
        c.tables.get(c.game.variant);
        Some(c)
    }
}

#[cfg(test)]
#[path = "contest_tests.rs"]
mod tests;
