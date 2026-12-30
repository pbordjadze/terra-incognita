//! Rounds and scores for a toy that is a game: a duel on one phone, a party round an iPad, the whole table
//! playing together. A [`Match`] is a few rounds to a score: one touch starts it from [`Stage::Ready`], a
//! short count-in, the round, its result, the next round, and at the end the winner, after which one touch
//! plays again. The toy runs the round itself and tells the match how it came out ([`Match::point`]); the
//! match keeps the scores and says what happened ([`Match::take_events`]) so the toy can sound and feel it.
//!
//! No words on the screen: a score is marks the toy draws in its own style, where [`tally`] puts them, along
//! each player's edge ([`crate::seats`]). [`Match::say`] is the score for the screen reader.
//!
//! Times are the toy's clock (`Toy::update`'s `t`, a finger's `e.t`). A saved match keeps how far into a
//! stage it was, not the clock, so a toy restored after a relaunch (whose clock starts again) carries on.

use serde::{Deserialize, Serialize};

/// How the players play.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Play {
    /// Each for themselves, at the same time: a round is won by one seat (or drawn).
    #[default]
    Against,
    /// In turn, one seat at a time ([`Match::turn`], [`Match::pass`]), each for themselves.
    Turns,
    /// All for one result: a round is held or lost by the whole table.
    Together,
}

/// The shape of a match.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rules {
    /// How many seats play (1 to [`MOST`]).
    pub players: usize,
    pub play: Play,
    /// Rounds a seat must win to win the match (Against, Turns), or the table must hold in a row (Together).
    /// 1 is a match of one round.
    pub first_to: u32,
    /// The count-in before each round (seconds; 0 for none): beats of a second, the last one "go".
    pub countdown: f64,
    /// How long a round's result stands before the next round's count-in (seconds).
    pub point_pause: f64,
    /// How long the match's winner stands before a touch may start another (seconds): long enough that a
    /// finger still hammering at the end doesn't throw it away at once.
    pub won_pause: f64,
}

impl Rules {
    /// Two players against each other, first to three, a three-beat count-in.
    pub fn duel() -> Rules {
        Rules {
            players: 2,
            play: Play::Against,
            first_to: 3,
            countdown: 3.0,
            point_pause: 1.6,
            won_pause: 1.2,
        }
    }

    /// The whole table together, `players` of them, for as many rounds in a row as they can hold.
    pub fn together(players: usize, first_to: u32) -> Rules {
        Rules {
            players,
            play: Play::Together,
            first_to,
            ..Rules::duel()
        }
    }
}

/// How a round came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Won by this seat.
    Seat(usize),
    /// No one's.
    Draw,
    /// The whole table's: held, or lost (Together).
    Table { held: bool },
}

/// Where a match is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Stage {
    /// Before the first round: the toy alive, waiting for a touch.
    Ready,
    /// Counting in to a round; `left` seconds to go.
    Countdown { left: f64 },
    /// A round being played, `for_s` seconds in.
    Playing { for_s: f64 },
    /// A round's result standing, `left` seconds before the next.
    Point { outcome: Outcome, left: f64 },
    /// The match over (a seat's win, or the table's result), `for_s` seconds ago.
    Won { outcome: Outcome, for_s: f64 },
}

/// What happened, for the toy's sound and haptics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A round's count-in began (round number from 1).
    Started(u32),
    /// A beat of the count-in, beats still to come after it (the last before "go" is 1).
    Beat(u32),
    /// The round is on.
    Go,
    /// It's this seat's turn (Turns).
    Turn(usize),
    /// A round came out.
    Point(Outcome),
    /// A seat is out of the match.
    Out(usize),
    /// A seat joined, at this index.
    Joined(usize),
    /// The match is over.
    Won(Outcome),
}

/// The most seats a match keeps.
pub const MOST: usize = crate::seats::MOST;

/// A match: its rules, the scores and where it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Match {
    rules: Rules,
    stage: Stage,
    scores: Vec<u32>,
    /// Seats out of this match.
    out: Vec<bool>,
    /// The round being played or last played (from 1; 0 before the first).
    round: u32,
    /// Whose turn (Turns).
    turn: usize,
    /// Together: rounds held in a row now, and the most ever held in a row.
    held: u32,
    best: u32,
    /// The clock at the last update (None until the first, and after a restore).
    #[serde(skip)]
    now: Option<f64>,
    #[serde(skip)]
    events: Vec<Event>,
}

impl Match {
    pub fn new(rules: Rules) -> Match {
        let rules = Rules {
            players: rules.players.clamp(1, MOST),
            first_to: rules.first_to.max(1),
            countdown: finite_or(rules.countdown, 0.0).clamp(0.0, 10.0),
            point_pause: finite_or(rules.point_pause, 1.0).clamp(0.0, 10.0),
            won_pause: finite_or(rules.won_pause, 1.0).clamp(0.0, 10.0),
            ..rules
        };
        Match {
            rules,
            stage: Stage::Ready,
            scores: vec![0; rules.players],
            out: vec![false; rules.players],
            round: 0,
            turn: 0,
            held: 0,
            best: 0,
            now: None,
            events: Vec::new(),
        }
    }

    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Whether a round is being played: the toy's fingers are play.
    pub fn playing(&self) -> bool {
        matches!(self.stage, Stage::Playing { .. })
    }

    /// Seconds into the round being played (0 when none is).
    pub fn round_time(&self) -> f64 {
        match self.stage {
            Stage::Playing { for_s } => for_s,
            _ => 0.0,
        }
    }

    /// The round being played or last played, from 1 (0 before the first).
    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn scores(&self) -> &[u32] {
        &self.scores
    }

    /// How many seats.
    pub fn players(&self) -> usize {
        self.rules.players
    }

    /// Whether seat `i` is still in the match.
    pub fn is_in(&self, i: usize) -> bool {
        i < self.out.len() && !self.out[i]
    }

    /// Whose turn it is (Turns; None for the others).
    pub fn turn(&self) -> Option<usize> {
        (self.rules.play == Play::Turns).then_some(self.turn)
    }

    /// Together: rounds held in a row now, and the most held in a row since the toy opened.
    pub fn held(&self) -> (u32, u32) {
        (self.held, self.best)
    }

    /// The seat with the most rounds, if one has more than every other.
    pub fn leader(&self) -> Option<usize> {
        let top = *self.scores.iter().max()?;
        let mut at = self.scores.iter().enumerate().filter(|(_, &s)| s == top);
        let (i, _) = at.next()?;
        at.next().is_none().then_some(i)
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// A touch at `t` (any finger, any seat): true if the match took it, false if it is the toy's to play.
    /// From Ready it starts the match; once the winner has stood `won_pause` it starts another. A touch while
    /// counting in, or while a result stands, is the match's too (nothing happens), so no one plays early.
    pub fn touch(&mut self, t: f64) -> bool {
        self.update(t);
        let took = match self.stage {
            Stage::Playing { .. } => false,
            Stage::Ready => {
                self.begin();
                true
            }
            Stage::Won { for_s, .. } => {
                if for_s >= self.rules.won_pause {
                    self.restart();
                    self.begin();
                }
                true
            }
            Stage::Countdown { .. } | Stage::Point { .. } => true,
        };
        watch::saw(self);
        took
    }

    /// Back to Ready, the scores cleared (Together keeps its best).
    pub fn restart(&mut self) {
        self.stage = Stage::Ready;
        self.scores.iter_mut().for_each(|s| *s = 0);
        self.out.iter_mut().for_each(|o| *o = false);
        self.round = 0;
        self.turn = 0;
        self.held = 0;
    }

    /// The clock moves on to `t`.
    pub fn update(&mut self, t: f64) {
        if !t.is_finite() {
            return;
        }
        let dt = match self.now {
            // (a jump of the clock is a long wait, not forever)
            Some(n) => (t - n).clamp(0.0, 1e6),
            None => 0.0,
        };
        self.now = Some(t);
        self.step(dt);
        // a toy that never takes its events doesn't keep every one
        if self.events.len() > 64 {
            self.events.drain(..self.events.len() - 64);
        }
        watch::saw(self);
    }

    fn step(&mut self, dt: f64) {
        match self.stage {
            Stage::Ready => {}
            Stage::Countdown { left } => {
                let next = left - dt;
                // a beat each whole second crossed, the last at 1 s ("go" at 0)
                let beats = |x: f64| x.max(0.0).ceil() as u32;
                for b in (beats(next)..beats(left).min(11)).rev() {
                    if b > 0 {
                        self.events.push(Event::Beat(b));
                    }
                }
                if next <= 0.0 {
                    self.go();
                } else {
                    self.stage = Stage::Countdown { left: next };
                }
            }
            Stage::Playing { for_s } => self.stage = Stage::Playing { for_s: for_s + dt },
            Stage::Point { outcome, left } => {
                if left - dt <= 0.0 {
                    self.begin();
                } else {
                    self.stage = Stage::Point {
                        outcome,
                        left: left - dt,
                    };
                }
            }
            Stage::Won { outcome, for_s } => {
                self.stage = Stage::Won {
                    outcome,
                    for_s: for_s + dt,
                }
            }
        }
    }

    /// The next round's count-in (or the round at once with no count-in).
    fn begin(&mut self) {
        self.round = self.round.saturating_add(1);
        self.events.push(Event::Started(self.round));
        if self.rules.countdown > 0.0 {
            self.stage = Stage::Countdown {
                left: self.rules.countdown,
            };
            self.events
                .push(Event::Beat(self.rules.countdown.ceil() as u32));
        } else {
            self.go();
        }
    }

    fn go(&mut self) {
        self.stage = Stage::Playing { for_s: 0.0 };
        self.events.push(Event::Go);
        if self.rules.play == Play::Turns {
            self.turn = self.next_in(self.turn, true);
            self.events.push(Event::Turn(self.turn));
        }
    }

    /// The first seat still in from `from` (itself included when `this`), going round.
    fn next_in(&self, from: usize, this: bool) -> usize {
        let n = self.rules.players;
        let start = if this { 0 } else { 1 };
        (start..n + start)
            .map(|k| (from + k) % n)
            .find(|&i| !self.out[i])
            .unwrap_or(from % n)
    }

    /// The round being played came out so (ignored when none is being played, and for a seat that isn't in
    /// the match). A seat's win scores it; first to `first_to` wins the match. Together, a held round adds to
    /// the table's run and `first_to` held in a row wins; a lost one ends the match.
    pub fn point(&mut self, outcome: Outcome) {
        if !self.playing() {
            return;
        }
        let over = match outcome {
            Outcome::Seat(i) if !self.is_in(i) => return,
            Outcome::Seat(i) => {
                self.scores[i] = self.scores[i].saturating_add(1);
                self.scores[i] >= self.rules.first_to
            }
            Outcome::Draw => false,
            Outcome::Table { held } => {
                if held {
                    self.held = self.held.saturating_add(1);
                    self.best = self.best.max(self.held);
                }
                !held || self.held >= self.rules.first_to
            }
        };
        self.events.push(Event::Point(outcome));
        if over {
            self.win(outcome);
        } else {
            self.stage = Stage::Point {
                outcome,
                left: self.rules.point_pause,
            };
            if self.rules.play == Play::Turns {
                self.turn = self.next_in(self.turn, false);
            }
        }
        watch::saw(self);
    }

    fn win(&mut self, outcome: Outcome) {
        self.stage = Stage::Won {
            outcome,
            for_s: 0.0,
        };
        self.events.push(Event::Won(outcome));
    }

    /// Turns: the turn passes to the next seat still in, in the same round.
    pub fn pass(&mut self) {
        if self.rules.play == Play::Turns && self.playing() {
            self.turn = self.next_in(self.turn, false);
            self.events.push(Event::Turn(self.turn));
        }
    }

    /// Seat `i` is out of the match; when only one is left in, it wins.
    pub fn out(&mut self, i: usize) {
        if !self.is_in(i) || matches!(self.stage, Stage::Won { .. }) {
            return;
        }
        self.out[i] = true;
        self.events.push(Event::Out(i));
        let left: Vec<usize> = (0..self.rules.players).filter(|&s| !self.out[s]).collect();
        if self.rules.play == Play::Together {
            // the table plays together to the last of them
            if left.is_empty() {
                self.win(Outcome::Table { held: false });
            }
        } else if let [last] = left[..] {
            self.win(Outcome::Seat(last));
        } else if left.is_empty() {
            self.win(Outcome::Draw);
        } else if self.rules.play == Play::Turns && self.turn == i {
            self.turn = self.next_in(i, false);
            if self.playing() {
                self.events.push(Event::Turn(self.turn));
            }
        }
        watch::saw(self);
    }

    /// Someone sat down: one more seat, from now, with no rounds yet (none past [`MOST`]). Its index.
    pub fn join(&mut self) -> Option<usize> {
        if self.rules.players >= MOST {
            return None;
        }
        let i = self.rules.players;
        self.rules.players += 1;
        self.scores.push(0);
        self.out.push(false);
        self.events.push(Event::Joined(i));
        Some(i)
    }

    /// The score for the screen reader: "2 to 1", "2, 0 and 1", "3 held, best 5"; "ready" before a match.
    pub fn say(&self) -> String {
        if self.round == 0 {
            return "ready".into();
        }
        if self.rules.play == Play::Together {
            return format!("{} held, best {}", self.held, self.best);
        }
        let s: Vec<String> = self.scores.iter().map(|s| s.to_string()).collect();
        match &s[..] {
            [a] => a.clone(),
            [a, b] => format!("{a} to {b}"),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
            [] => String::new(),
        }
    }

    /// A match given back from a save, or None for one that isn't whole (the toy keeps its own).
    pub fn restored(saved: &str) -> Option<Match> {
        let m: Match = serde_json::from_str(saved).ok()?;
        let n = m.rules.players;
        let whole = (1..=MOST).contains(&n)
            && m.scores.len() == n
            && m.out.len() == n
            && m.turn < n
            && m.rules.first_to >= 1
            && [m.rules.countdown, m.rules.point_pause, m.rules.won_pause]
                .iter()
                .all(|x| x.is_finite() && (0.0..=10.0).contains(x))
            && m.scores.iter().all(|&s| s <= m.rules.first_to)
            && m.held <= m.rules.first_to
            && m.round < 1_000_000
            && stage_whole(&m.stage, &m.rules);
        whole.then_some(m)
    }

    /// The match as a save (`Match::restored` gives it back).
    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

fn stage_whole(s: &Stage, r: &Rules) -> bool {
    let ok = |x: f64, most: f64| x.is_finite() && (0.0..=most).contains(&x);
    let seat = |o: &Outcome| !matches!(o, Outcome::Seat(i) if *i >= r.players);
    match s {
        Stage::Ready => true,
        Stage::Countdown { left } => ok(*left, r.countdown),
        Stage::Playing { for_s } => ok(*for_s, 1e7),
        Stage::Point { outcome, left } => ok(*left, r.point_pause) && seat(outcome),
        Stage::Won { outcome, for_s } => ok(*for_s, 1e7) && seat(outcome),
    }
}

fn finite_or(x: f64, or: f64) -> f64 {
    if x.is_finite() {
        x
    } else {
        or
    }
}

/// One mark of a score: where it goes (screen points), the angle that turns it upright for its player
/// ([`crate::seats::Edge::angle`]), and whether it is won yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tally {
    pub at: [f64; 2],
    pub angle: f64,
    pub won: bool,
}

/// Where a seat's score goes: `first_to` marks in a row along its edge, `inset` points in from the edge
/// and `gap` apart, centred, the first `score` of them won. The toy draws them, in its own style.
pub fn tally(
    seat: &crate::seats::Seat,
    score: u32,
    first_to: u32,
    inset: f64,
    gap: f64,
) -> Vec<Tally> {
    let n = first_to.clamp(1, 64);
    let across = seat.size()[0];
    let gap = finite_or(gap, 12.0).min(across / n as f64);
    let start = across * 0.5 - gap * (n as f64 - 1.0) * 0.5;
    (0..n)
        .map(|k| Tally {
            at: seat.to_screen([start + gap * k as f64, finite_or(inset, 16.0)]),
            angle: seat.angle(),
            won: k < score,
        })
        .collect()
}

#[path = "rounds_watch.rs"]
pub mod watch; // (what a check sees of a toy's matches: off unless a check turns it on)

#[cfg(test)]
#[path = "rounds_tests.rs"]
mod tests;
