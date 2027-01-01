//! The table: the bucket in the middle, a hand at each seat round it, the match (`toy_kit::rounds`) and the
//! round being played on the canvas. Before anyone touches it the toy plays itself, its hands winding and
//! throwing round after round, so it is alive from the first frame; a touch starts a match with that seat
//! a person's and the others the toy's, and a finger in another seat takes it over.

use crate::ai::{Planner, LEVELS};
use crate::game::{Game, Outcome, Round, Throw};
use crate::hands::{Hand, Place};
use crate::physics::{self, Event, Physics};
use toy_kit::rounds::{self, Match, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// What happened, for the sound and the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Canvas(Event),
    /// A beat of the call (3, 2, 1), then the call's last word.
    Beat(u32),
    Go,
    Thrown(usize),
    /// A whole wrap of cord wound in this seat.
    Wrap(usize),
    /// A toy's hand changed its strength.
    Level(usize),
    Point(Option<usize>),
    Won(Option<usize>),
}

/// The simulation steps the toy's planners may spend in one frame (a few milliseconds).
pub const THINK: u64 = 1200;
/// A person's seat left this long without throwing gives up the round, and the toy takes it back.
const GIVE_UP: f64 = 9.0;
/// Playing itself: a round's result stands this long (the loser's top carried off), and a match's.
const ALONE_PAUSE: f64 = 2.2;
const ALONE_ENDING: f64 = 8.0;
/// How far (points) a finger on a toy's hand may move and still be a tap.
const TAP_SLOP: f64 = 12.0;
/// The toy's hand winds this many wraps a second.
const WINDING: f64 = 2.6;

pub struct Table {
    pub seats: Seats,
    pub size: [f64; 2],
    pub hands: Vec<Hand>,
    pub places: Vec<Place>,
    pub m: Match,
    pub game: Game,
    pub round: Round,
    pub rules: Physics,
    pub keeps: bool,
    /// The canvas's middle and rim (points).
    pub centre: [f64; 2],
    pub rim: f64,
    /// The toy's clock, and when the round on the canvas ended.
    pub clock: f64,
    pub ended: Option<f64>,
    acc: f64,
    seed: u64,
    rounds_played: u64,
    pub cues: Vec<Cue>,
    /// A finger down on a toy's hand to change its strength: (finger, seat).
    level_tap: Option<(u64, usize, [f64; 2])>,
    /// Simulation steps the toy's planners have spent (for the check's measure).
    pub planned: u64,
    /// A match won: whose, and when (the toy's clock), for its ending; the toy playing itself plays its
    /// own matches to three too.
    pub champion: Option<(usize, f64)>,
}

/// How many seats round a screen of this size (points): two facing on a phone, four on a tablet.
pub fn seats_for(size: [f64; 2]) -> usize {
    if size[0].min(size[1]) >= 600.0 {
        4
    } else {
        2
    }
}

fn match_rules(players: usize) -> Rules {
    Rules {
        players,
        first_to: 3,
        countdown: 3.0,
        point_pause: 3.0,
        won_pause: 1.5,
        ..Rules::duel()
    }
}

impl Table {
    pub fn new(size: [f64; 2], seed: u64) -> Table {
        let n = seats_for(size);
        let rules = Physics::default();
        let mut t = Table {
            seats: Seats::facing(n, size),
            size,
            hands: (0..n).map(|s| Hand::new([1, 0, 2, 1][s % 4])).collect(),
            places: Vec::new(),
            m: Match::new(match_rules(n)),
            game: Game::new(n, rules, true),
            round: Round::new(n, seed, rules),
            rules,
            keeps: true,
            centre: [0.0; 2],
            rim: 1.0,
            clock: 0.0,
            ended: None,
            acc: 0.0,
            seed,
            rounds_played: 0,
            cues: Vec::with_capacity(64),
            level_tap: None,
            planned: 0,
            champion: None,
        };
        t.lay();
        t
    }

    /// The canvas's place and each seat's, for the screen as it is.
    pub fn lay(&mut self) {
        let [w, h] = self.size;
        let n = self.seats.len();
        self.centre = [w * 0.5, h * 0.5];
        let short = w.min(h).max(1.0);
        let long = w.max(h).max(1.0);
        // the tub as big as the table allows, the hands still clear of it
        self.rim = if n <= 2 {
            (short * 0.47).min(long * 0.26)
        } else {
            short * 0.31
        };
        self.places = (0..n)
            .map(|s| Place::of(self.seats.seat(s), self.centre, self.rim))
            .collect();
    }

    pub fn resize(&mut self, size: [f64; 2]) {
        self.size = size;
        let n = seats_for(size);
        if n != self.seats.len() {
            // a different table: the match begins again round it
            *self = Table {
                keeps: self.keeps,
                rules: self.rules,
                ..Table::new(size, self.seed.wrapping_add(1))
            };
            self.game = Game::new(n, self.rules, self.keeps);
            self.round = Round::new(n, self.seed, self.rules);
            return;
        }
        self.seats.resize(size);
        self.lay();
    }

    /// Points per metre on the canvas.
    pub fn scale(&self) -> f64 {
        self.rim / physics::R
    }

    /// A place on the canvas (m, the upright screen's frame) on the screen (points).
    pub fn to_screen(&self, p: [f64; 2]) -> [f64; 2] {
        let k = self.scale();
        let [x, y] = p;
        // on its side the table turns with the seats (the kit's layout turned a quarter)
        let (x, y) = if self.size[0] > self.size[1] {
            (y, -x)
        } else {
            (x, y)
        };
        [self.centre[0] + k * x, self.centre[1] + k * y]
    }

    /// Whether the toy is playing itself (no match on).
    pub fn alone(&self) -> bool {
        self.m.stage() == Stage::Ready
    }

    /// Rounds won by each seat in the match on (the toy's own, while it plays itself).
    pub fn scores(&self) -> Vec<u32> {
        if self.alone() {
            self.game.wins()
        } else {
            self.m.scores().to_vec()
        }
    }

    /// Whether seat `s` is still to throw this round: its hand holds its top, wound or winding (its side
    /// lit, the hand lifted); at a match's end, only the winner's.
    pub fn to_throw(&self, s: usize) -> bool {
        if let Some((w, _)) = self.champion {
            return w == s;
        }
        let on =
            self.alone() || self.m.playing() || matches!(self.m.stage(), Stage::Countdown { .. });
        on && self.round.may_throw(s) && self.hands.get(s).is_some_and(|h| h.holding())
    }

    fn round_seed(&self) -> u64 {
        self.seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.rounds_played.wrapping_mul(1_442_695_040_888_963_407))
    }

    /// A new round on a clear canvas, every hand with a fresh top.
    pub fn new_round(&mut self) {
        self.rounds_played = self.rounds_played.wrapping_add(1);
        self.round = Round::new(self.seats.len(), self.round_seed(), self.rules);
        self.ended = None;
        self.acc = 0.0;
        for h in &mut self.hands {
            h.reset();
        }
    }

    /// The seat whose (toy's) hand is under `p`, for a tap that changes its strength.
    fn toy_hand_at(&self, p: [f64; 2]) -> Option<usize> {
        (0..self.hands.len()).find(|&s| {
            let h = self.places[s].hand;
            !self.hands[s].human && (p[0] - h[0]).hypot(p[1] - h[1]) < 44.0
        })
    }

    pub fn pointer(&mut self, e: PointerEvent) {
        let seat = self.seats.finger(&e);
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => self.down(seat, e, p),
            Phase::Move => {
                // a finger come down on a toy's hand that sets off circling is sitting down to play
                if let Some((id, _, from)) = self.level_tap {
                    if id == e.id && (p[0] - from[0]).hypot(p[1] - from[1]) > TAP_SLOP {
                        self.level_tap = None;
                        self.sit(seat, e, from);
                    }
                }
                if let Some(s) = seat.filter(|&s| s < self.hands.len()) {
                    if self.hands[s].moved(e.id, e.t, p).is_some() {
                        self.cues.push(Cue::Wrap(s));
                    }
                }
            }
            Phase::Up | Phase::Cancel => self.up(seat, e),
        }
    }

    fn down(&mut self, seat: Option<usize>, e: PointerEvent, p: [f64; 2]) {
        if seat.filter(|&s| s < self.hands.len()).is_none() {
            return;
        }
        let between = matches!(self.m.stage(), Stage::Ready | Stage::Won { .. });
        if between {
            if let Some(h) = self.toy_hand_at(p) {
                // a tap there changes its strength; if the finger sets off circling, it sits down
                self.level_tap = Some((e.id, h, p));
                return;
            }
        }
        self.sit(seat, e, p);
    }

    /// A finger down in a seat: between matches it starts one with that seat taken (if the match's end
    /// has stood long enough to be touched away); in one, it holds that seat's cord.
    fn sit(&mut self, seat: Option<usize>, e: PointerEvent, p: [f64; 2]) {
        let Some(s) = seat.filter(|&s| s < self.hands.len()) else {
            return;
        };
        if matches!(self.m.stage(), Stage::Ready | Stage::Won { .. }) {
            self.m.touch(e.t);
            if matches!(self.m.stage(), Stage::Ready | Stage::Won { .. }) {
                // (too soon after a match won: the ending stands)
                return;
            }
            self.start_match(s);
        } else if !self.m.playing() {
            self.m.touch(e.t);
        }
        if !self.alone() {
            self.hands[s].human = true;
            self.hands[s].planner = None;
            self.hands[s].down(e.id, e.t, p);
        }
    }

    fn up(&mut self, seat: Option<usize>, e: PointerEvent) {
        if let Some((id, s, _)) = self.level_tap {
            if id == e.id {
                self.level_tap = None;
                if e.phase == Phase::Up {
                    let h = &mut self.hands[s];
                    h.level = (h.level + 1) % LEVELS.len();
                    h.planner = None;
                    self.cues.push(Cue::Level(s));
                }
                return;
            }
        }
        let Some(s) = seat.filter(|&s| s < self.hands.len()) else {
            return;
        };
        let at = self.round.t();
        let place = self.places[s];
        let Some(t) = self.hands[s].up(e.id, e.t, &place, s, at) else {
            return;
        };
        if e.phase != Phase::Up {
            return;
        }
        match self.m.stage() {
            Stage::Countdown { .. } => self.hands[s].queued = Some(t),
            Stage::Playing { .. } if self.round.may_throw(s) => self.let_go(s, t),
            _ => {}
        }
    }

    fn start_match(&mut self, seat: usize) {
        self.game = Game::new(self.seats.len(), self.rules, self.keeps);
        self.champion = None;
        for (k, h) in self.hands.iter_mut().enumerate() {
            h.human = k == seat;
        }
        self.cues.clear();
    }

    fn let_go(&mut self, s: usize, t: Throw) {
        let t = Throw {
            at: self.round.t(),
            ..t
        };
        if self.round.throw(t) {
            self.hands[s].thrown = Some(self.clock);
            self.hands[s].queued = None;
            self.hands[s].wraps = 0.0;
            self.cues.push(Cue::Thrown(s));
        }
    }

    pub fn update(&mut self, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.clock += dt;
        self.m.update(self.clock);
        for ev in self.m.take_events() {
            self.matched(ev);
        }
        if self.alone() {
            self.play_alone();
        } else if let Stage::Won { for_s, .. } = self.m.stage() {
            // a finished match left alone goes back to the toy playing itself
            if for_s > 14.0 {
                self.m.restart();
                for h in &mut self.hands {
                    h.human = false;
                }
                self.game = Game::new(self.seats.len(), self.rules, self.keeps);
                self.champion = None;
                self.new_round();
            }
        }
        let live = self.m.playing() || self.alone();
        if live {
            self.toys_throw(dt);
            if self.m.playing() {
                self.people_wait(dt);
            }
        }
        self.wind_toys(dt);
        self.acc = (self.acc + dt).min(0.25);
        while self.acc >= physics::DT {
            self.acc -= physics::DT;
            if self.round.outcome.is_some() && self.ended.is_some() {
                // the round is over: the canvas still runs down, its tops lying where they stopped
                self.round.canvas.step();
            } else if !self.round.throws.is_empty() {
                self.round.step();
            }
            for e in self.round.canvas.events.drain(..) {
                self.cues.push(Cue::Canvas(e));
            }
        }
        self.judge();
        if self.cues.len() > 256 {
            self.cues.drain(..self.cues.len() - 256);
        }
    }

    fn matched(&mut self, ev: rounds::Event) {
        match ev {
            rounds::Event::Started(_) => self.new_round(),
            rounds::Event::Beat(b) => self.cues.push(Cue::Beat(b)),
            rounds::Event::Go => {
                self.cues.push(Cue::Go);
                for s in 0..self.hands.len() {
                    if let Some(t) = self.hands[s].queued {
                        self.let_go(s, t);
                    }
                }
            }
            rounds::Event::Point(o) => self.cues.push(Cue::Point(seat_of(o))),
            rounds::Event::Won(o) => {
                if let Some(w) = seat_of(o) {
                    self.champion = Some((w, self.clock));
                }
                self.cues.push(Cue::Won(seat_of(o)));
            }
            _ => {}
        }
    }

    /// The toy playing itself: a round, the loser's top carried to the winner's heap, the next; first to
    /// three wins its match, which stands a moment and begins again.
    fn play_alone(&mut self) {
        if let Some((_, at)) = self.champion {
            if self.clock - at > ALONE_ENDING {
                self.game = Game::new(self.seats.len(), self.rules, self.keeps);
                self.champion = None;
                self.new_round();
            }
            return;
        }
        if let Some(end) = self.ended {
            if self.clock - end > ALONE_PAUSE {
                let first_to = self.m.rules().first_to;
                match self.game.wins().iter().position(|&w| w >= first_to) {
                    Some(w) => {
                        self.champion = Some((w, self.clock));
                        self.cues.push(Cue::Won(Some(w)));
                    }
                    None => self.new_round(),
                }
            }
        }
    }

    /// The toy's hands think and throw: on the call, or once a person has thrown (they throw together).
    fn toys_throw(&mut self, _dt: f64) {
        let people_waiting = (0..self.hands.len()).any(|s| {
            self.hands[s].human && self.round.may_throw(s) && self.hands[s].queued.is_none()
        });
        let anyone_threw = !self.round.throws.is_empty();
        let mut budget = THINK;
        for s in 0..self.hands.len() {
            if self.hands[s].human || !self.round.may_throw(s) || budget == 0 {
                continue;
            }
            let at = self.round.t();
            if self.hands[s].planner.is_none() {
                let seed = self.round.seed ^ (s as u64 + 1).wrapping_mul(0x2545_F491_4F6C_DD1D);
                self.hands[s].planner =
                    Some(Planner::new(&self.round, s, self.hands[s].level, seed, at));
            }
            let Some(p) = self.hands[s].planner.as_mut() else {
                continue;
            };
            let before = p.spent;
            let choice = p.think(budget, at);
            budget = budget.saturating_sub(p.spent - before);
            self.planned += p.spent - before;
            // (it winds while it thinks; it throws with the others, not before a person is ready)
            let wound = self.hands[s].circling > 2.5;
            if let Some(t) = choice.filter(|_| wound && (!people_waiting || anyone_threw)) {
                self.let_go(s, t);
            }
        }
    }

    /// A person's seat that hasn't thrown: after a while it gives up the round and the toy takes the seat.
    fn people_wait(&mut self, dt: f64) {
        for s in 0..self.hands.len() {
            let h = &mut self.hands[s];
            let late = self.round.t() > crate::game::LATEST;
            if !h.human || !self.round.may_throw(s) || h.queued.is_some() {
                continue;
            }
            // (a finger still winding holds the seat, until the round is past the latest throw)
            if late {
                self.round.give_up(s);
                h.human = false;
                h.finger = None;
                continue;
            }
            if h.finger.is_some() {
                continue;
            }
            h.idle += dt;
            if h.idle > GIVE_UP {
                self.round.give_up(s);
                h.human = false;
            }
        }
    }

    /// The toy's hands circle as they wind.
    fn wind_toys(&mut self, dt: f64) {
        for (s, h) in self.hands.iter_mut().enumerate() {
            if h.human || !h.holding() {
                continue;
            }
            let goal = LEVELS[h.level].wraps;
            if h.circling < goal {
                let before = h.circling;
                h.circling += dt * WINDING;
                h.wraps = h.circling.min(goal);
                if h.circling.trunc() != before.trunc() {
                    self.cues.push(Cue::Wrap(s));
                }
            }
        }
    }

    fn judge(&mut self) {
        let Some(o) = self.round.outcome else {
            return;
        };
        if self.ended.is_some() {
            return;
        }
        self.ended = Some(self.clock);
        self.game.finish(&self.round);
        if self.alone() {
            return;
        }
        self.m.point(match o {
            Outcome::Won(s) => rounds::Outcome::Seat(s),
            Outcome::Drawn => rounds::Outcome::Draw,
        });
        for ev in self.m.take_events() {
            self.matched(ev);
        }
    }
}

fn seat_of(o: rounds::Outcome) -> Option<usize> {
    match o {
        rounds::Outcome::Seat(s) => Some(s),
        _ => None,
    }
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
