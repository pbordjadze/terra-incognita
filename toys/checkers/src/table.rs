//! The table: the game being played on it, who plays each side (the toy or a person), the move being played
//! out (a cap sliding, hopping over the caps it takes, the taken ones swept to the taker's pile, a crowned
//! man stacked with a second cap), the match, and what happened for the sound. No drawing here: `print.rs`
//! cuts the block from what this says is where.

use crate::engine::{Strength, Thinker, SLICE};
use crate::game::board::Side;
use crate::game::{End, Game, Move, Position, Rules};
use crate::layout::Layout;
use toy_kit::rounds::{self, Match, Outcome};

/// Who plays a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Who {
    Toy,
    Person,
}

/// What happened, for the sound and the hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// A cap picked up off the board.
    Lift,
    /// A cap put down: how hard (0 to 1), whether it landed over a jump, whose it is and the square the
    /// move lands on (or, a jump half made, the stop it waits on).
    Slap {
        hard: f32,
        jump: bool,
        side: Side,
        at: usize,
    },
    /// A taken cap swept into the taker's pile.
    Taken,
    /// A second cap stacked on a crowned man.
    Crown,
    /// A cap put down where it can't go, sliding back.
    Back,
    /// One of the winner's taken caps counted out after the game.
    Counted,
    /// The game is won by a side, or drawn.
    Won(Side),
    Drawn,
    /// The soda bottles: how many now.
    Bottles(usize),
}

/// The seat that plays a side: White faces the first seat's edge.
pub fn seat_of(side: Side) -> usize {
    match side {
        Side::White => 0,
        Side::Black => 1,
    }
}

fn side_of_seat(i: usize) -> Side {
    if i == 0 {
        Side::White
    } else {
        Side::Black
    }
}

/// Seconds a quiet move slides, a jump hops, a taken cap flies, a crown stacks.
pub const SLIDE: f64 = 0.3;
pub const HOP: f64 = 0.26;
pub const SWEEP: f64 = 0.32;
pub const STACK: f64 = 0.4;
/// The toy's least pause before it moves, so a person can see it think.
const PAUSE: f64 = 0.55;
/// Seconds the toy's player takes to reach for the cap he chose.
pub const REACH: f64 = 0.32;
/// A person's side left this long on its turn goes back to the toy.
pub const IDLE: f64 = 45.0;
/// A game the toy finished alone stands this long before the next.
const REST: f64 = 7.2;

/// A move being played out.
#[derive(Clone, Debug)]
pub struct Showing {
    /// The position before it.
    pub before: Position,
    pub mv: Move,
    pub side: Side,
    pub t0: f64,
    /// The taken caps' squares, in the order the jump took them.
    pub order: Vec<usize>,
    /// The pile places the taken caps fly to (one a man, two a king), and the cap the crown comes from.
    pub pile_from: [usize; 2],
    pub crown_from: Option<usize>,
    /// How hard it is put down (a toy's sure move is slapped).
    pub hard: f32,
}

impl Showing {
    pub fn hops(&self) -> usize {
        self.mv.len as usize - 1
    }
    fn hop_time(&self) -> f64 {
        if self.mv.is_capture() {
            HOP
        } else {
            SLIDE
        }
    }
    /// When the cap's last hop lands, the sweep ends, and it is all done.
    pub fn landed(&self) -> f64 {
        self.t0 + self.hops() as f64 * self.hop_time()
    }
    pub fn swept(&self) -> f64 {
        self.landed()
            + self.order.len() as f64 * 0.12
            + if self.order.is_empty() { 0.0 } else { SWEEP }
    }
    pub fn done(&self) -> f64 {
        self.swept() + if self.mv.crowns { STACK } else { 0.0 }
    }
    /// Where the moving cap is at `t` (the board's frame) and how high it is lifted (0 to 1).
    pub fn cap_at(&self, t: f64) -> ([f64; 2], f64) {
        let st = self.mv.stops();
        let ht = self.hop_time();
        let u = ((t - self.t0) / ht).max(0.0);
        let k = (u.floor() as usize).min(st.len() - 2);
        let f = (u - k as f64).clamp(0.0, 1.0);
        let a = Layout::square_b(st[k] as usize);
        let b = Layout::square_b(st[k + 1] as usize);
        // eased: a hand speeds up and slows to set it down
        let e = f * f * (3.0 - 2.0 * f);
        let p = [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e];
        let lift = if self.mv.is_capture() {
            (std::f64::consts::PI * f).sin()
        } else {
            0.35 * (std::f64::consts::PI * f).sin()
        };
        let lift = if t >= self.landed() { 0.0 } else { lift };
        (p, lift)
    }
    /// How far (0 to 1) taken cap `i` has flown to its pile at `t`.
    pub fn sweep_at(&self, i: usize, t: f64) -> f64 {
        let s = self.landed() + i as f64 * 0.12;
        ((t - s) / SWEEP).clamp(0.0, 1.0)
    }
    /// How far (0 to 1) the crown's cap has come at `t`.
    pub fn crown_at(&self, t: f64) -> f64 {
        ((t - self.swept()) / STACK).clamp(0.0, 1.0)
    }
}

/// A person holding a cap.
#[derive(Clone, Debug)]
pub struct Hold {
    pub id: u64,
    /// The stops chosen so far (the first is where the cap was).
    pub chosen: Vec<u8>,
    /// Where the finger is (screen points), and where it came down.
    pub at: [f64; 2],
    pub down: [f64; 2],
    pub moved: bool,
    /// The finger is up and the cap waits, chosen, for a tap on where it goes.
    pub waiting: bool,
}

/// A cap put down where it couldn't go, sliding back to its square.
#[derive(Clone, Copy, Debug)]
pub struct Return {
    pub from: [f64; 2],
    pub to: usize,
    pub t0: f64,
}

pub struct Table {
    pub game: Game,
    pub who: [Who; 2],
    pub strength: Strength,
    pub thinker: Thinker,
    pub showing: Option<Showing>,
    pub hold: Option<Hold>,
    pub back: Option<Return>,
    /// Caps in each side's pile: each a man of the other side's colour (a taken king is two).
    pub piles: [usize; 2],
    pub matched: Match,
    pub heard: Vec<Heard>,
    /// When the turn began, a game ended, a person last touched.
    turn_t: f64,
    ended_t: Option<f64>,
    touched_t: f64,
    pub t: f64,
    /// A count of games, for a new game's randomness.
    games: u64,
    last_update: f64,
    /// The toy's chosen move, waiting out its pause, and when it was chosen.
    pub pending: Option<Move>,
    pub pending_t: f64,
    /// When each side last changed hands (the toy's player sitting down or getting up).
    pub seat_t: [f64; 2],
    /// How many of the winner's caps have been counted out after a game.
    counted: usize,
    /// When the bottles were last tapped, and how many stood before.
    pub bottles_t: f64,
    pub bottles_was: usize,
}

fn match_rules() -> rounds::Rules {
    rounds::Rules {
        players: 2,
        play: rounds::Play::Turns,
        first_to: 1,
        countdown: 0.0,
        point_pause: 4.0,
        won_pause: 1.5,
    }
}

impl Table {
    pub fn new(rules: Rules) -> Table {
        Table {
            game: Game::new(rules),
            who: [Who::Toy; 2],
            strength: Strength::Porch,
            thinker: Thinker::new(0x5EED),
            showing: None,
            hold: None,
            back: None,
            piles: [0; 2],
            matched: Match::new(match_rules()),
            heard: Vec::new(),
            turn_t: 0.0,
            ended_t: None,
            touched_t: 0.0,
            t: 0.0,
            games: 0,
            last_update: 0.0,
            pending: None,
            pending_t: 0.0,
            seat_t: [-100.0; 2],
            counted: 0,
            bottles_t: -100.0,
            bottles_was: 1,
        }
    }

    /// Whether a person plays now (the match is on).
    pub fn anyone(&self) -> bool {
        self.who.contains(&Who::Person)
    }

    /// A fresh game under the same rules, the same people.
    pub fn new_game(&mut self) {
        let rules = self.game.rules;
        self.game = Game::new(rules);
        self.showing = None;
        self.hold = None;
        self.back = None;
        self.piles = [0; 2];
        self.thinker.forget();
        self.pending = None;
        self.ended_t = None;
        self.counted = 0;
        self.turn_t = self.t;
        self.games += 1;
    }

    pub fn set_rules(&mut self, rules: Rules) {
        self.settle();
        self.game.set_rules(rules);
        // what the toy remembered of positions was scored under the old rules
        self.thinker.forget();
        self.pending = None;
        self.hold = None;
        if self.game.end.is_none() {
            self.ended_t = None;
        }
    }

    /// Finish the move being shown at once (the rules changed, a restore).
    fn settle(&mut self) {
        if let Some(s) = self.showing.take() {
            self.land(&s);
        }
    }

    fn land(&mut self, s: &Showing) {
        let me = s.side.index();
        self.piles[me] = s.pile_from[1];
        if s.crown_from.is_some() {
            let other = 1 - me;
            self.piles[other] = self.piles[other].saturating_sub(1);
        }
    }

    /// Starts showing `m`, already checked legal, and plays it in the game.
    fn begin_move(&mut self, m: Move, hard: f32) {
        let before = self.game.pos;
        let side = before.to_move;
        if !self.game.play(&m) {
            return;
        }
        let order = taken_order(&before, &m);
        let me = side.index();
        let caps: usize = order
            .iter()
            .map(|&s| 1 + usize::from(before.is_king(s)))
            .sum();
        // a crowned man is stacked with one of its own caps the other side took, if they have one
        let crown_from = (m.crowns && self.piles[1 - me] > 0).then(|| self.piles[1 - me] - 1);
        self.showing = Some(Showing {
            before,
            mv: m,
            side,
            t0: self.t,
            order,
            pile_from: [self.piles[me], self.piles[me] + caps],
            crown_from,
            hard,
        });
        self.thinker.cancel();
        self.pending = None;
    }

    /// The clock moves on: moves land, the toy thinks, the match keeps up.
    pub fn update(&mut self, t: f64) {
        self.t = t;
        let prev = self.last_update.min(t);
        self.last_update = t;
        self.matched.update(t);
        self.match_events();
        self.play_out(prev, t);
        if self.showing.is_some() || self.back.is_some_and(|b| t - b.t0 < 0.25) {
            return;
        }
        self.back = None;
        if let Some(end) = self.game.end {
            self.ended(end, t);
            return;
        }
        let side = self.game.pos.to_move;
        match self.who[side.index()] {
            Who::Toy => self.toy_turn(t),
            Who::Person => {
                let carried = self.hold.as_ref().is_some_and(|h| !h.waiting);
                if t - self.touched_t.max(self.turn_t) > IDLE && !carried {
                    self.hold = None;
                    self.sit(side, Who::Toy, t);
                    if !self.anyone() {
                        self.matched.restart();
                    }
                }
            }
        }
    }

    fn play_out(&mut self, prev: f64, t: f64) {
        let Some(s) = self.showing.as_ref() else {
            return;
        };
        let s = s.clone();
        // each landing slaps; each taken cap clinks into the pile; the crown clicks on
        let ht = if s.mv.is_capture() { HOP } else { SLIDE };
        for k in 1..=s.hops() {
            let at = s.t0 + k as f64 * ht;
            if prev < at && t >= at {
                let last = k == s.hops();
                self.heard.push(Heard::Slap {
                    hard: if last { s.hard } else { 0.55 },
                    jump: s.mv.is_capture(),
                    side: s.side,
                    at: s.mv.to(),
                });
            }
        }
        for i in 0..s.order.len() {
            let at = s.landed() + i as f64 * 0.12 + SWEEP;
            if prev < at && t >= at {
                self.heard.push(Heard::Taken);
            }
        }
        if s.mv.crowns && prev < s.done() && t >= s.done() {
            self.heard.push(Heard::Crown);
        }
        if t >= s.done() {
            self.showing = None;
            self.land(&s);
            self.turn_t = t;
            if self.matched.playing() && self.game.end.is_none() {
                self.matched.pass();
            }
        }
    }

    fn toy_turn(&mut self, t: f64) {
        if self.pending.is_none() {
            self.pending = self.thinker.step(&self.game, self.strength, SLICE);
            if self.pending.is_some() {
                self.pending_t = t;
            }
        }
        if let Some(m) = self.pending {
            // chosen, but held a moment, so a person sees the other side think
            if t - self.turn_t >= PAUSE && t - self.pending_t >= REACH {
                self.pending = None;
                self.begin_move(m, 0.9);
            }
        }
    }

    fn ended(&mut self, end: End, t: f64) {
        if self.ended_t.is_none() {
            self.ended_t = Some(t);
            self.heard.push(match end {
                End::Won(s) => Heard::Won(s),
                End::Drawn(_) => Heard::Drawn,
            });
            if self.matched.playing() {
                self.matched.point(match end {
                    End::Won(s) => Outcome::Seat(seat_of(s)),
                    End::Drawn(_) => Outcome::Draw,
                });
            }
        }
        let since = t - self.ended_t.unwrap_or(t);
        // the winner's caps counted out into rows, a clink each
        let pile = match end {
            End::Won(s) => self.piles[s.index()],
            End::Drawn(_) => 0,
        };
        while self.counted < pile && since >= count_at(self.counted) {
            self.counted += 1;
            self.heard.push(Heard::Counted);
        }
        if !self.anyone() && since > REST {
            self.new_game();
        } else if self.anyone() && since > IDLE {
            // left at the end: the toy plays on alone
            self.sit(Side::White, Who::Toy, t);
            self.sit(Side::Black, Who::Toy, t);
            self.matched.restart();
            self.new_game();
        }
    }

    fn match_events(&mut self) {
        for e in self.matched.take_events() {
            match e {
                // the next round, or a new match after a game won: a fresh board
                rounds::Event::Started(n) if n > 1 || self.game.end.is_some() => self.new_game(),
                rounds::Event::Go => self.sync_turn(),
                _ => {}
            }
        }
    }

    /// The match's turn is the game's side to move.
    fn sync_turn(&mut self) {
        let want = seat_of(self.game.pos.to_move);
        if self.matched.turn() != Some(want) {
            self.matched.pass();
        }
    }

    /// A person touched a side: it is theirs from now on, and the match begins if it hasn't.
    pub fn take(&mut self, side: Side, t: f64) {
        self.touched_t = t;
        if self.who[side.index()] == Who::Person {
            return;
        }
        self.sit(side, Who::Person, t);
        if side == self.game.pos.to_move {
            self.thinker.cancel();
            self.pending = None;
            self.turn_t = t;
        }
        if matches!(self.matched.stage(), rounds::Stage::Ready) {
            self.matched.touch(t);
            self.match_events();
        }
    }

    /// The toy's next move already chosen and its hand on the cap as the toy opens, so it moves at once.
    pub fn open_with(&mut self, line: &str) {
        if let Some(m) = self.game.from_line(line) {
            self.pending = Some(m);
            self.pending_t = self.t - REACH;
            self.turn_t = self.t - PAUSE;
        }
    }

    /// Who plays `side` from `t`.
    fn sit(&mut self, side: Side, who: Who, t: f64) {
        if self.who[side.index()] != who {
            self.who[side.index()] = who;
            self.seat_t[side.index()] = t;
        }
    }

    /// Whether `side` may be moved by a person now.
    pub fn may_move(&self, side: Side) -> bool {
        self.game.end.is_none()
            && self.showing.is_none()
            && self.game.pos.to_move == side
            && self.who[side.index()] == Who::Person
    }

    /// The moves that go on from the stops chosen so far.
    pub fn going_on<'a>(&'a self, chosen: &'a [u8]) -> impl Iterator<Item = &'a Move> + 'a {
        self.game
            .legal()
            .iter()
            .filter(move |m| m.stops().len() > chosen.len() && m.stops().starts_with(chosen))
    }

    /// A person put the held cap down on square `s`: the move it makes (played), a stop on the way (the
    /// cap waits there for the rest of the jump), or nowhere (it slides back). True if it went.
    pub fn put(&mut self, s: usize, t: f64) -> bool {
        let Some(mut h) = self.hold.take() else {
            return false;
        };
        let here = *h.chosen.last().unwrap_or(&0) as usize;
        let cands: Vec<Move> = self
            .going_on(&h.chosen)
            .filter(|m| m.stops()[h.chosen.len()..].contains(&(s as u8)))
            .copied()
            .collect();
        // jumps ending here by different routes (a flying king's): the route is the player's, so the cap
        // goes back to be carried by a stop on the way
        let mut ends = cands.iter().filter(|m| m.to() == s);
        let first = ends.next().copied();
        let ambiguous = first.is_some_and(|f| ends.any(|m| m.taken != f.taken));
        if cands.is_empty() || ambiguous {
            if s != here {
                self.back = Some(Return {
                    from: [h.at[0], h.at[1]],
                    to: here,
                    t0: t,
                });
                self.heard.push(Heard::Back);
            }
            // put back where it was: still chosen in a jump, or let go
            if h.chosen.len() > 1 {
                h.waiting = true;
                self.hold = Some(h);
            }
            return false;
        }
        if let Some(m) = first {
            self.begin_move(m, 0.75);
            return true;
        }
        // a landing on the way: the cap waits there, the jump half made
        let m = cands[0];
        let k = m.stops().iter().position(|&x| x as usize == s).unwrap_or(1);
        h.chosen = m.stops()[..=k].to_vec();
        h.waiting = true;
        self.hold = Some(h);
        self.heard.push(Heard::Slap {
            hard: 0.5,
            jump: true,
            side: self.game.pos.to_move,
            at: s,
        });
        false
    }

    /// The end the soda bottles stand at: the toy's (Black's, the top's, while it plays both), none when
    /// people play both sides.
    pub fn bottle_side(&self) -> Option<Side> {
        [Side::Black, Side::White]
            .into_iter()
            .find(|s| self.who[s.index()] == Who::Toy)
    }

    /// The bottles were tapped: one more, or back to one.
    pub fn bottles(&mut self) {
        self.bottles_was = self.strength.index() + 1;
        self.bottles_t = self.t;
        self.strength = Strength::from_index((self.strength.index() + 1) % 3);
        self.thinker.cancel();
        self.pending = None;
        self.heard.push(Heard::Bottles(self.strength.index() + 1));
    }

    /// Seconds since the game ended (0 while it goes on).
    pub fn ended_for(&self, t: f64) -> f64 {
        self.ended_t.map(|e| t - e).unwrap_or(0.0)
    }

    /// When the turn now began.
    pub fn turn_began(&self) -> f64 {
        self.turn_t
    }

    /// The side a seat plays.
    pub fn side_of(&self, seat: usize) -> Side {
        side_of_seat(seat)
    }
}

/// Seconds after a game's end that the winner's `k`th taken cap is counted out.
pub fn count_at(k: usize) -> f64 {
    0.8 + k as f64 * 0.16
}

/// The squares a move takes, in the order it takes them (along its stops).
pub fn taken_order(before: &Position, m: &Move) -> Vec<usize> {
    let mut out = Vec::new();
    let st = m.stops();
    for w in st.windows(2) {
        let (a, b) = (w[0] as usize, w[1] as usize);
        let (ar, ac) = (
            crate::game::board::row(a) as i32,
            crate::game::board::col(a) as i32,
        );
        let (br, bc) = (
            crate::game::board::row(b) as i32,
            crate::game::board::col(b) as i32,
        );
        let (dr, dc) = ((br - ar).signum(), (bc - ac).signum());
        let (mut r, mut c) = (ar + dr, ac + dc);
        while (r, c) != (br, bc) {
            let s = crate::game::board::at(r, c);
            if s != crate::game::board::NONE && m.taken & (1 << s) != 0 {
                out.push(s as usize);
            }
            r += dr;
            c += dc;
        }
    }
    let _ = before;
    out
}

impl Table {
    /// The game given back from its moves under `rules`, the piles counted again; false (nothing changed)
    /// if the moves aren't a legal game.
    pub fn restore_game(&mut self, rules: Rules, lines: &[String]) -> bool {
        self.restore_switched(rules, lines, &[])
    }

    /// The same, with the switches made during the game (`Game::restore_with`).
    pub fn restore_switched(
        &mut self,
        rules: Rules,
        lines: &[String],
        changes: &[(usize, Rules)],
    ) -> bool {
        let Some(g) = Game::restore_with(rules, lines, changes) else {
            return false;
        };
        let mut piles = [0usize; 2];
        let mut pos = Position::start();
        for m in &g.played {
            let me = pos.to_move.index();
            let caps: usize = taken_order(&pos, m)
                .iter()
                .map(|&s| 1 + usize::from(pos.is_king(s)))
                .sum();
            piles[me] += caps;
            if m.crowns && piles[1 - me] > 0 {
                piles[1 - me] -= 1;
            }
            pos = crate::game::moves::apply(&pos, m);
        }
        self.new_game();
        self.game = g;
        self.piles = piles;
        true
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
