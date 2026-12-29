//! The table: the game as it is played on it, without drawing. Thirty-two cut-out cards (one for each
//! piece), where each lies (a square, or beside the board among the pieces its taker has won), and where it
//! is drawn now as it is pushed bit by bit to its place; who plays each side (a person, or the toy at a
//! candle's strength); a lifted card and its legal squares; a pawn's choice of piece; and, before anyone
//! touches it, the Opera Game played to itself.
//!
//! Places are in squares: a1's middle is (0.5, 0.5), the board 0 to 8 each way, White's edge below 0 and
//! Black's above 8 (`layout.rs` puts them on the screen).

use crate::engine::{Engine, Strength};
use crate::game::board::*;
use crate::game::{Game, Outcome, Rules};

/// Who plays a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Person,
    Toy,
}

/// Where a card lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Square(u8),
    /// Taken by the side `by` (WHITE or BLACK), its `slot`th prize.
    Taken {
        by: u8,
        slot: usize,
    },
}

/// One cut-out piece.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    /// Its piece as it is now (a pawn promoted is the new piece's card).
    pub piece: u8,
    pub place: Place,
    /// Where it is drawn, squares.
    pub pos: [f64; 2],
    /// Its turn on the table (radians, small), set anew each time a hand places it.
    pub tilt: f64,
    /// Lying on its side (a king tipped over: the game is lost).
    pub down: bool,
}

/// Where a side's `slot`th prize lies: laid on the sand beside its player, in two rows of eight (the
/// first eight behind, the rest in front, nearer the player's edge), overlapping a little as cards laid
/// down in a line do. `row` is the first card's x, the step between cards, the back row's y and how
/// far the front row lies in front of it (squares, for White; `Layout::prize_row`).
pub fn prize_at(by: u8, slot: usize, row: [f64; 4]) -> [f64; 2] {
    let slot = slot.min(15);
    let p = [
        row[0] + (slot % 8) as f64 * row[1],
        row[2] - (slot / 8) as f64 * row[3],
    ];
    if by == WHITE {
        p
    } else {
        [8.0 - p[0], 8.0 - p[1]]
    }
}

/// The prizes' rows before the screen's layout is known.
pub const PRIZE_ROW: [f64; 4] = [2.9, 0.3, -4.0, 0.45];

pub fn square_middle(s: u8) -> [f64; 2] {
    [file(s) as f64 + 0.5, rank(s) as f64 + 0.5]
}

impl Card {
    pub fn target(&self, row: [f64; 4]) -> [f64; 2] {
        match self.place {
            Place::Square(s) => square_middle(s),
            Place::Taken { by, slot } => prize_at(by, slot, row),
        }
    }
}

/// A card in a hand.
#[derive(Clone, Debug)]
pub struct Lift {
    pub card: usize,
    pub finger: Option<u64>,
    pub from: u8,
    /// Its legal moves.
    pub moves: Vec<Move>,
    /// Whether the finger has dragged it (a drop ends it) or only touched it (a second touch moves it).
    pub dragged: bool,
    pub down_at: [f64; 2],
}

/// A pawn on its last rank, waiting for its player's choice of piece.
#[derive(Clone, Debug)]
pub struct Choice {
    pub card: usize,
    pub from: u8,
    pub to: u8,
    pub capture: bool,
}

/// The four pieces a pawn may become, in the order they are offered.
pub const CHOICES: [u8; 4] = [QUEEN, ROOK, BISHOP, KNIGHT];

/// Where choice `i` of a promotion on `to` lies, squares: a column from the square back toward the
/// middle.
pub fn choice_at(to: u8, i: usize) -> [f64; 2] {
    let m = square_middle(to);
    let inward = if rank(to) == 7 { -1.0 } else { 1.0 };
    [m[0], m[1] + inward * i as f64]
}

/// What happened, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    /// A card lifted off the table.
    Lift {
        piece: u8,
    },
    /// A card set down on a square (`x` across the board, 0 to 1).
    Set {
        piece: u8,
        x: f32,
    },
    /// A piece taken and laid aside.
    Take {
        piece: u8,
        x: f32,
    },
    Castle,
    Promote,
    Check,
    /// The game over: mate (`winner`), or drawn.
    Over {
        winner: Option<u8>,
    },
    /// A move refused: the card slides back.
    Refused,
    /// A card touched that can't move now.
    NotYours,
    /// The cards gathered and set out again for a new game.
    NewGame,
    /// A candle relit at another length (the toy's strength).
    Candle {
        side: u8,
        strength: usize,
    },
    /// The toy thinking: a tick of its clock.
    Tick {
        side: u8,
    },
}

/// Seconds the toy thinks at least, before it moves (so its move can be seen coming).
const LEAST_THOUGHT: f64 = 0.9;
/// Seconds between the Opera Game's moves, the toy playing itself.
const OPERA_PACE: f64 = 1.6;
/// Seconds after a game ends before a touch plays again, and before the Opera Game begins again alone.
pub const END_PAUSE: f64 = 1.5;
const OPERA_AGAIN: f64 = 6.0;
/// Seconds with no touch before the table goes back to playing itself.
const IDLE: f64 = 300.0;

pub struct Table {
    pub game: Game,
    pub rules: Rules,
    pub who: [Who; 2],
    pub strength: [Strength; 2],
    pub cards: Vec<Card>,
    /// Where the prizes lie (`prize_at`), set from the screen's layout.
    pub prize_row: [f64; 4],
    /// Playing the Opera Game to itself, at this ply (None once it has left the game's moves).
    pub opera: Option<usize>,
    /// Before anyone has touched it, or after a long while alone.
    pub alone: bool,
    pub lift: Option<Lift>,
    pub choice: Option<Choice>,
    pub engine: Engine,
    /// The toy's move, decided, waiting for its least thought to pass.
    pub(crate) pending: Option<Move>,
    /// When the side to move began its turn, and when the game ended.
    turn_since: f64,
    pub ended: Option<f64>,
    pub wins: [u32; 2],
    pub events: Vec<Ev>,
    pub t: f64,
    pub(crate) last_touch: f64,
    next_tick: f64,
    seed: u64,
}

fn side_index(c: u8) -> usize {
    (c >> 3) as usize
}

impl Table {
    pub fn new(rules: Rules) -> Table {
        let mut t = Table {
            game: Game::new(rules),
            rules,
            who: [Who::Toy, Who::Toy],
            strength: [Strength::Club, Strength::Club],
            cards: Vec::with_capacity(32),
            opera: Some(0),
            alone: true,
            lift: None,
            choice: None,
            engine: Engine::new(),
            pending: None,
            // the first of the Opera Game's moves comes in the first second
            turn_since: 0.5 - OPERA_PACE,
            ended: None,
            wins: [0, 0],
            events: Vec::new(),
            t: 0.0,
            last_touch: 0.0,
            next_tick: 0.0,
            seed: 1,
            prize_row: PRIZE_ROW,
        };
        t.deal();
        for c in &mut t.cards {
            c.pos = c.target(PRIZE_ROW);
        }
        t
    }

    /// Cards for the game's position as it is now, each on its square (for a game put on the table).
    pub fn rebuild_cards(&mut self) {
        self.cards.clear();
        self.deal();
        let row = self.prize_row;
        for c in &mut self.cards {
            c.pos = c.target(row);
        }
    }

    /// Every card at its place at once, and nothing to hear of it (a table restored).
    pub fn settle(&mut self) {
        for i in 0..self.cards.len() {
            self.cards[i].pos = self.goal(i);
        }
        self.events.clear();
    }

    /// The cards set out for the game's start position (each card kept, so they slide home from wherever
    /// they lay).
    fn deal(&mut self) {
        let b = self.game.board.clone();
        let mut old: Vec<Card> = std::mem::take(&mut self.cards);
        let mut fresh = Vec::with_capacity(32);
        for (s, p) in b.pieces() {
            // the nearest old card of the same colour (any kind: a card is turned over for its new piece)
            let target = square_middle(s);
            let pick = old
                .iter()
                .enumerate()
                .filter(|(_, c)| colour(c.piece) == colour(p))
                .min_by(|a, b| {
                    let same = |c: &Card| if c.piece == p { 0.0 } else { 4.0 };
                    let d = |c: &Card| (c.pos[0] - target[0]).hypot(c.pos[1] - target[1]) + same(c);
                    d(a.1).total_cmp(&d(b.1))
                })
                .map(|(i, _)| i);
            let pos = pick.map_or(target, |i| old.swap_remove(i).pos);
            fresh.push(Card {
                piece: p,
                place: Place::Square(s),
                pos,
                tilt: 0.0,
                down: false,
            });
        }
        self.cards = fresh;
    }

    pub fn card_at(&self, s: u8) -> Option<usize> {
        self.cards.iter().position(|c| c.place == Place::Square(s))
    }

    fn prizes(&self, by: u8) -> usize {
        self.cards
            .iter()
            .filter(|c| matches!(c.place, Place::Taken { by: b, .. } if b == by))
            .count()
    }

    /// A new game, the cards gathered and set out again. `who` is who plays each side.
    pub fn new_game(&mut self, who: [Who; 2]) {
        self.game = Game::new(self.rules);
        self.who = who;
        self.lift = None;
        self.choice = None;
        self.engine.stop();
        self.pending = None;
        self.ended = None;
        self.turn_since = self.t;
        self.deal();
        self.events.push(Ev::NewGame);
    }

    /// The switches changed: the game goes on under the new rules.
    pub fn set_rules(&mut self, r: Rules) {
        self.rules = r;
        self.game.set_rules(r);
        self.engine.stop();
        self.pending = None;
        if let Some(l) = &mut self.lift {
            let from = l.from;
            l.moves = self
                .game
                .legal()
                .into_iter()
                .filter(|m| m.from == from)
                .collect();
        }
        if self.game.outcome().is_some() && self.ended.is_none() {
            self.finish();
        }
    }

    /// Plays a legal move on the table: the game, and the cards (the taken one aside, a castling's rook,
    /// a promoted pawn's card turned over).
    pub fn apply(&mut self, m: Move) -> bool {
        let mover = self.game.side();
        let Some(ci) = self.card_at(m.from) else {
            return false;
        };
        if !self.game.play(m) {
            return false;
        }
        let x = (file(m.to) as f32 + 0.5) / 8.0;
        if m.is_capture() {
            let at = if m.flag & EN_PASSANT != 0 {
                m.to ^ 16
            } else {
                m.to
            };
            if let Some(ti) = self.card_at(at) {
                let slot = self.prizes(mover);
                let piece = self.cards[ti].piece;
                self.cards[ti].place = Place::Taken { by: mover, slot };
                self.events.push(Ev::Take { piece, x });
            }
        }
        let c = &mut self.cards[ci];
        c.place = Place::Square(m.to);
        if m.promo != 0 {
            c.piece = m.promo | mover;
            self.events.push(Ev::Promote);
        }
        self.events.push(Ev::Set { piece: c.piece, x });
        if m.flag & CASTLE != 0 {
            let (rf, rt) = rook_of_castle(m);
            if let Some(ri) = self.card_at(rf) {
                self.cards[ri].place = Place::Square(rt);
            }
            self.events.push(Ev::Castle);
        }
        self.turn_since = self.t;
        self.engine.stop();
        self.pending = None;
        if self.game.outcome().is_some() {
            self.finish();
        } else if self.game.in_check() {
            self.events.push(Ev::Check);
        }
        true
    }

    fn finish(&mut self) {
        let o = self.game.outcome();
        let winner = o.and_then(|o| o.winner());
        self.ended = Some(self.t);
        self.lift = None;
        self.choice = None;
        if let Some(w) = winner {
            if !self.alone {
                self.wins[side_index(w)] += 1;
            }
            // the loser's king tipped over
            let k = self.game.board.kings[side_index(w ^ 8)];
            if let Some(ki) = self.card_at(k) {
                self.cards[ki].down = true;
            }
        }
        self.events.push(Ev::Over { winner });
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.game.outcome()
    }

    /// The clock moves on: the toy thinks or moves, and the cards are pushed on a step a drawing.
    pub fn update(&mut self, t: f64, nodes: u64) {
        self.t = t;
        if !self.alone && t - self.last_touch > IDLE && self.lift.is_none() {
            self.play_alone();
        }
        if let Some(end) = self.ended {
            if self.alone && t - end > OPERA_AGAIN {
                self.play_alone();
            }
            return;
        }
        let side = self.game.side();
        if self.who[side_index(side)] != Who::Toy || self.choice.is_some() {
            return;
        }
        if self.alone {
            if let Some(m) = self.opera_move() {
                if t - self.turn_since >= OPERA_PACE {
                    self.apply(m);
                    self.opera = self.opera.map(|p| p + 1);
                }
                return;
            }
            self.opera = None;
        }
        if !self.engine.thinking() && self.pending.is_none() {
            self.seed = self
                .seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let strength = self.strength[side_index(side)];
            self.engine.begin(&self.game, strength, self.seed >> 33);
        }
        if let Some(m) = self.engine.think(nodes) {
            self.pending = Some(m);
        }
        if t >= self.next_tick {
            self.next_tick = t + 0.5;
            self.events.push(Ev::Tick { side });
        }
        if t - self.turn_since >= LEAST_THOUGHT {
            if let Some(m) = self.pending.take() {
                self.apply(m);
            }
        }
    }
}
