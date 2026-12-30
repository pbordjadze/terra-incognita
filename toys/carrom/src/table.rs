//! The table: the board, the laws and the players round it, and the run of a game from stroke to stroke. No
//! drawing here and no fingers: the toy (`lib.rs`) turns fingers into `place`, `aim` and `flick`, and draws
//! what this holds. Each seat is the toy's own player until someone sits down there.
//!
//! A game is its list of shots (`shots`): played again from the start, the same shots give the same game
//! exactly (`Table::replay`), which is how a game is saved, and how a game played by link will travel.

use crate::ai::{self, Ai};
use crate::board::{
    self, Board, Hit, COIN_R, OUTER_R, STRIKER, STRIKER_R, STRIKER_U_MAX, STRIKER_V,
};
use crate::game::{Colour, Game, Laws, Queen, Verdict};
use crate::shot::{turn, Shot};

/// Who plays a seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Toy,
    Hand,
}

/// Where the table is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// The seat at turn is placing and aiming (the toy's player thinking, then its hand moving).
    Aim,
    /// The stroke running.
    Roll,
    /// A breath after a stroke before the next is played.
    Pause { left: f64 },
    /// A board won, standing before the next is set up.
    BoardOver { left: f64 },
    /// The game is over.
    Over,
}

/// What happened, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Hit(Hit),
    /// The striker was flicked this hard (0..1).
    Flick(f64),
    /// A carromman (or the queen) was brought back out to this place.
    Back(usize),
    Covered(usize),
    QueenBack,
    Due(usize),
    /// A board was won by a team for these points.
    Board(usize, u32),
    /// The game was won by a team.
    Game(usize),
    /// It's this seat's turn.
    Turn(usize),
}

/// The toy's hand moving to its shot: sliding the striker, drawing back, then the flick.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hand {
    shot: Shot,
    from_u: f64,
    t: f64,
}
/// The toy's hand: sliding the striker, drawing it back, holding before the flick (s); against a person, and
/// (brisker) while the toy plays every seat itself, so its own games move at a stroke every two seconds or so.
const SLIDE: [f64; 2] = [0.45, 0.3];
const DRAW: [f64; 2] = [0.5, 0.34];
const HOLD: [f64; 2] = [0.18, 0.08];
/// The breath after a stroke before the next turn (s), the same two ways.
const BREATH: [f64; 2] = [0.5, 0.3];

pub struct Table {
    pub board: Board,
    pub game: Game,
    pub who: [Who; 4],
    pub phase: Phase,
    /// The toy's strength (0 weak .. 2 strong).
    pub strength: usize,
    /// The striker's place along the seat at turn's base line (m), and the aim being drawn back (angle as a
    /// shot's, power 0..1), if any.
    pub u: f64,
    pub aim: Option<(f64, f64)>,
    pub shots: Vec<String>,
    pub events: Vec<Event>,
    /// Seconds since each disc fell or was brought back (for the picture).
    pub fell_at: [f64; board::N],
    pub back_at: [f64; board::N],
    pub time: f64,
    ai: Ai,
    hand: Option<Hand>,
    acc: f64,
    hits: Vec<Hit>,
    seed: u64,
    won: Option<(usize, u32, f64)>,
    /// When the turn last passed to another seat (the table's clock), and the seat it passed from.
    pub turn_at: f64,
    pub turn_from: usize,
    turn_seen: usize,
    /// Each team's colour in the board just won (the next board's may differ).
    played: [Colour; 2],
    /// Switches turned while a stroke rolls: they take effect (and are written down) once it has come to
    /// rest, so a game played again from its lines plays every stroke under the laws it was played under.
    waiting: Vec<(usize, bool)>,
}

/// How long a won board stands before the next is set up (s): long enough to count its points in.
pub const BOARD_STANDS: f64 = 3.6;

/// The most events kept between takes.
const MOST_EVENTS: usize = 160;
/// The most lines (shots and switches) a game keeps and plays again: far past any game's length.
pub const MOST_LINES: usize = 20_000;

impl Table {
    pub fn new(seats: usize, laws: Laws, powder: bool, seed: u64) -> Table {
        let mut board = Board::new();
        board.powder = powder;
        board.hearing = true;
        let mut t = Table {
            board,
            game: Game::new(seats, laws),
            who: [Who::Toy; 4],
            phase: Phase::Aim,
            strength: 1,
            u: 0.0,
            aim: None,
            shots: Vec::with_capacity(256),
            events: Vec::with_capacity(MOST_EVENTS),
            fell_at: [1e9; board::N],
            back_at: [1e9; board::N],
            time: 0.0,
            ai: Ai::default(),
            hand: None,
            acc: 0.0,
            hits: Vec::with_capacity(128),
            seed,
            won: None,
            turn_at: -10.0,
            turn_from: 0,
            turn_seen: 0,
            played: [Colour::White, Colour::Black],
            waiting: Vec::new(),
        };
        t.begin_turn();
        t
    }

    pub fn seats(&self) -> usize {
        self.game.seats
    }

    /// Quarter turns round the board from seat 0 to a seat.
    pub fn turns(&self, seat: usize) -> usize {
        if self.game.seats == 4 {
            seat
        } else {
            seat * 2
        }
    }

    pub fn laws(&self) -> Laws {
        self.game.laws
    }

    fn say(&mut self, e: Event) {
        if self.events.len() < MOST_EVENTS {
            self.events.push(e);
        }
    }

    /// The seed the toy's choices are drawn from (saved, so a restored game plays on as it would have).
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Whether the toy plays every seat (its own game, played briskly).
    pub fn brisk(&self) -> bool {
        self.who[..self.seats()].iter().all(|w| *w == Who::Toy)
    }

    /// A team's colour: while a won board stands, the colour it played that board in.
    pub fn colour(&self, team: usize) -> Colour {
        if self.won.is_some() {
            self.played[team.min(1)]
        } else {
            self.game.colour(team)
        }
    }

    /// The board that was just won, while it stands: the team, its points, and when (the table's clock).
    pub fn board_won(&self) -> Option<(usize, u32, f64)> {
        self.won
    }

    /// Whether the seat at turn can be played by a finger now.
    pub fn hand_turn(&self) -> bool {
        self.phase == Phase::Aim && self.who[self.game.turn] == Who::Hand
    }

    /// The striker on its base line, where it is waiting (board point).
    pub fn striker_at(&self) -> [f64; 2] {
        turn(self.turns(self.game.turn), [self.u, STRIKER_V])
    }

    fn begin_turn(&mut self) {
        self.aim = None;
        self.hand = None;
        self.ai.stop();
        let seat = self.game.turn;
        if self.turn_seen != seat {
            self.turn_from = self.turn_seen;
            self.turn_seen = seat;
            self.turn_at = self.time;
        }
        self.u = self.clear_u(self.u);
        self.board.d[STRIKER].p = self.striker_at();
        self.board.d[STRIKER].on = false;
        self.phase = Phase::Aim;
        self.say(Event::Turn(seat));
        self.think();
    }

    /// The toy's player, if the seat at turn is his, starts thinking about the table as it stands.
    fn think(&mut self) {
        let seat = self.game.turn;
        if self.who[seat] == Who::Toy && self.game.winner.is_none() {
            let seed = self.seed ^ (self.shots.len() as u64).wrapping_mul(0x5851_F42D);
            self.ai.begin(
                &self.board,
                &self.game,
                self.turns(seat),
                self.strength,
                seed,
            );
        }
    }

    /// The nearest place to `u` on the seat at turn's base line where the striker fits clear of the
    /// carrommen.
    pub fn clear_u(&self, u: f64) -> f64 {
        let turns = self.turns(self.game.turn);
        let u = if u.is_finite() { u } else { 0.0 };
        let u = u.clamp(-STRIKER_U_MAX, STRIKER_U_MAX);
        let fits = |u: f64| {
            self.board
                .clear_at(turn(turns, [u, STRIKER_V]), STRIKER_R, STRIKER)
        };
        if fits(u) {
            return u;
        }
        for k in 1..200 {
            for side in [1.0, -1.0] {
                let v = u + side * k as f64 * 0.002;
                if v.abs() <= STRIKER_U_MAX && fits(v) {
                    return v;
                }
            }
        }
        u
    }

    /// A finger slides the striker along the base line (m along it, from its middle).
    pub fn place(&mut self, u: f64) {
        if self.hand_turn() {
            self.u = self.clear_u(u);
        }
    }

    /// A finger draws the striker back: aiming opposite the pull (angle as a shot's), this hard (0..1); None
    /// lets it go slack.
    pub fn draw_back(&mut self, aim: Option<(f64, f64)>) {
        if self.hand_turn() {
            self.aim = aim.filter(|(a, p)| a.is_finite() && p.is_finite());
        }
    }

    /// The finger lets go: flicked, if it was drawn back far enough.
    pub fn flick(&mut self) {
        if !self.hand_turn() {
            return;
        }
        if let Some((a, p)) = self.aim.take() {
            if p > 0.03 {
                self.play(Shot::new(self.u, a, p));
            }
        }
    }

    /// A seat is taken by a finger (or given back to the toy).
    pub fn sit(&mut self, seat: usize, who: Who) {
        if seat >= 4 || self.who[seat] == who {
            return;
        }
        self.who[seat] = who;
        if seat == self.game.turn && self.phase == Phase::Aim {
            let u = self.u;
            self.begin_turn();
            self.u = u;
            self.events.retain(|e| !matches!(e, Event::Turn(_)));
        }
    }

    /// Plays a shot now (the seat at turn's), if it can be played here.
    pub fn play(&mut self, shot: Shot) -> bool {
        let turns = self.turns(self.game.turn);
        if self.game.winner.is_some() || !shot.playable(&self.board, turns) {
            return false;
        }
        if self.shots.len() >= MOST_LINES {
            return false;
        }
        self.shots.push(shot.to_line());
        let (p, v) = shot.launch(turns);
        self.u = shot.u_m();
        self.board.strike(p, v);
        self.aim = None;
        self.hand = None;
        self.ai.stop();
        self.phase = Phase::Roll;
        self.acc = 0.0;
        self.say(Event::Flick(shot.power_f()));
        true
    }

    /// The clock moves on by `dt` (s): the toy thinks and its hand moves, the stroke runs, the laws are
    /// applied, the next turn comes.
    pub fn update(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.time += dt;
        if self.phase != Phase::Roll && !self.waiting.is_empty() {
            for (i, on) in std::mem::take(&mut self.waiting) {
                self.switch(i, on);
            }
        }
        match self.phase {
            Phase::Aim => self.toy_turn(dt),
            Phase::Roll => self.roll(dt),
            Phase::Pause { left } => {
                if left - dt <= 0.0 {
                    self.begin_turn();
                } else {
                    self.phase = Phase::Pause { left: left - dt };
                }
            }
            Phase::BoardOver { left } => {
                if left - dt <= 0.0 {
                    self.new_board();
                } else {
                    self.phase = Phase::BoardOver { left: left - dt };
                }
            }
            Phase::Over => {}
        }
    }

    fn toy_turn(&mut self, dt: f64) {
        if self.who[self.game.turn] != Who::Toy {
            return;
        }
        if let Some(mut h) = self.hand {
            let b = usize::from(self.brisk());
            let (slide, draw) = (SLIDE[b], DRAW[b]);
            h.t += dt;
            let k = (h.t / slide).min(1.0);
            let k = k * k * (3.0 - 2.0 * k);
            self.u = h.from_u + (h.shot.u_m() - h.from_u) * k;
            let d = ((h.t - slide) / draw).clamp(0.0, 1.0);
            self.aim = (h.t > slide).then_some((h.shot.angle_rad(), h.shot.power_f() * d));
            self.hand = Some(h);
            if h.t >= slide + draw + HOLD[b] {
                let played = self.play(h.shot);
                if !played {
                    // (never stuck: the place became blocked somehow; think again)
                    self.begin_turn();
                }
            }
            return;
        }
        if !self.ai.busy() {
            self.begin_turn();
        }
        if let Some(shot) = self.ai.think(ai::WORK_PER_FRAME) {
            self.hand = Some(Hand {
                shot,
                from_u: self.u,
                t: 0.0,
            });
        }
    }

    fn roll(&mut self, dt: f64) {
        self.acc += dt;
        let mut n = 0;
        while self.acc >= board::TICK && n < 64 {
            self.acc -= board::TICK;
            self.board.tick();
            n += 1;
            if !self.board.moving() || self.board.stroke_t > 25.0 {
                break;
            }
        }
        self.board.take_hits(&mut self.hits);
        for i in 0..self.hits.len() {
            let h = self.hits[i];
            if let Hit::Pocket { a, .. } = h {
                self.fell_at[a] = self.time;
            }
            self.say(Event::Hit(h));
        }
        if !self.board.moving() || self.board.stroke_t > 25.0 {
            self.board.stop();
            self.resolve();
        }
    }

    /// The stroke has come to rest: the laws say what it meant.
    fn resolve(&mut self) {
        let seat = self.game.turn;
        let team = self.game.team(seat);
        let stroke = ai::stroke_of(&self.board);
        let played = [self.game.colour(0), self.game.colour(1)];
        let v = self.game.stroke(stroke);
        self.board.lift(STRIKER);
        if v.due {
            self.say(Event::Due(team));
        }
        if v.covered {
            self.say(Event::Covered(team));
        }
        if let Some((t, pts)) = v.won {
            self.won = Some((t, pts, self.time));
            self.played = played;
            self.say(Event::Board(t, pts));
            if let Some(w) = self.game.winner {
                self.say(Event::Game(w));
                self.phase = Phase::Over;
            } else {
                self.phase = Phase::BoardOver { left: BOARD_STANDS };
            }
            return;
        }
        self.put_back(&v, seat);
        self.phase = Phase::Pause {
            left: BREATH[usize::from(self.brisk())],
        };
    }

    /// Carrommen brought back out, put inside the outer circle away from `seat`, the side that struck (as an
    /// opponent puts a due where it is hardest to take); the queen to the centre circle.
    fn put_back(&mut self, v: &Verdict, seat: usize) {
        if v.back_queen {
            let p = self.board.free_near([0.0, 0.0], OUTER_R, board::QUEEN);
            self.board.place(board::QUEEN, p);
            self.back_at[board::QUEEN] = self.time;
            self.say(Event::QueenBack);
        }
        let far = turn(self.turns(seat), [0.0, 1.0]);
        for (n, range) in [(v.back_white, board::WHITES), (v.back_black, board::BLACKS)] {
            let mut left = n;
            for i in range {
                if left == 0 {
                    break;
                }
                if self.board.d[i].on {
                    continue;
                }
                let want = [far[0] * 0.05, far[1] * 0.05];
                let p = self.board.free_near(want, OUTER_R - COIN_R, i);
                self.board.place(i, p);
                self.back_at[i] = self.time;
                self.fell_at[i] = 1e9;
                self.say(Event::Back(i));
                left -= 1;
            }
        }
    }

    fn new_board(&mut self) {
        self.won = None;
        let powder = self.board.powder;
        self.board = Board::new();
        self.board.powder = powder;
        self.board.hearing = true;
        self.fell_at = [1e9; board::N];
        self.back_at = [self.time; board::N];
        self.u = 0.0;
        self.begin_turn();
    }

    /// Whether the queen is in play for drawing (on the board, or covered by a team).
    pub fn queen(&self) -> Queen {
        self.game.queen
    }

    /// A game played again from its shots, from a fresh table with these laws (None if any shot can't be
    /// played where it falls, or there are more lines than a game keeps). Switches are lines too, those off
    /// from the start first: "law <i> <0|1>".
    pub fn replay(seats: usize, lines: &[String], seed: u64) -> Option<Table> {
        if lines.len() > MOST_LINES {
            return None;
        }
        let mut t = Table::new(seats, Laws::default(), true, seed);
        t.who = [Who::Hand; 4];
        t.ai.stop();
        for line in lines {
            if let Some(rest) = line.strip_prefix("law ") {
                let mut it = rest.split_whitespace();
                let i: usize = it.next()?.parse().ok()?;
                let on = it.next()? == "1";
                t.switch(i, on);
                continue;
            }
            let shot = Shot::from_line(line)?;
            while t.phase != Phase::Aim {
                if t.phase == Phase::Over {
                    return None;
                }
                t.fast_forward();
            }
            if !t.play(shot) {
                return None;
            }
            t.fast_forward();
        }
        while !matches!(t.phase, Phase::Aim | Phase::Over) {
            t.fast_forward();
        }
        t.events.clear();
        Some(t)
    }

    /// Runs whatever is happening to its end at once (a stroke to rest, a pause out).
    fn fast_forward(&mut self) {
        match self.phase {
            Phase::Roll => {
                self.board.settle(25.0);
                self.roll(0.0);
            }
            Phase::Pause { .. } | Phase::BoardOver { .. } => self.update(10.0),
            _ => {}
        }
        self.events.clear();
    }

    /// The game's lines as a save keeps them: its shots and switches, and any switch still waiting for a
    /// stroke to come to rest (it follows that stroke when the game is played again).
    pub fn lines(&self) -> Vec<String> {
        let mut out = self.shots.clone();
        for &(i, on) in &self.waiting {
            out.push(format!("law {i} {}", u8::from(on)));
        }
        out
    }

    /// The rules' switches, in `Carrom::switches`' order: covering the queen, the striker's due, the powder.
    /// One turned while a stroke rolls waits until it has come to rest (only its last turn kept); one turned
    /// while the toy's player aims sets him thinking again under the new laws.
    pub fn switch(&mut self, i: usize, on: bool) {
        if i > 2 {
            return;
        }
        if self.phase == Phase::Roll {
            self.waiting.retain(|w| w.0 != i);
            self.waiting.push((i, on));
            return;
        }
        let mut laws = self.game.laws;
        match i {
            0 => laws.cover = on,
            1 => laws.striker_due = on,
            _ => self.board.powder = on,
        }
        self.game.laws = laws;
        // (always written down: a game past its lines' limit is refused whole on restore, never misread)
        self.shots.push(format!("law {i} {}", u8::from(on)));
        if self.phase == Phase::Aim && (self.ai.busy() || self.hand.is_some()) {
            self.aim = None;
            self.hand = None;
            self.ai.stop();
            self.think();
        }
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
