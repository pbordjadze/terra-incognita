//! The duel's own rules over the floor (`game.rs`), with no GPU, so a test can play whole matches: who
//! plays which bird, the toy's own round before anyone plays, the bell and the female's choice.
//!
//! - Before the first touch both birds play themselves, keenly, a round after round of their own.
//! - A touch starts a match. A seat a finger has landed in is that player's for the rest of the match: a
//!   lifted thumb leaves the bird at home on his court (guarding it), never to the toy. A seat no finger has
//!   landed in plays itself, as a weaker bird, so one player alone can play the toy and win with effort.
//!   After the match, both go back to the toy.
//! - At the bell (eighteen seconds) she visits the court with more blue. Courts level: she waits at the
//!   middle and the first court to lead wins (a rosella lets a feather go over the very middle for it); if
//!   eight seconds more go by level, she goes by everything on the courts, blue or not, and last by her own
//!   fancy, so every round has a winner.

use crate::game::{Game, FEMALE_IN, ROUND};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::{Phase, PointerEvent};

/// How long she waits at the middle for one court to lead, after the bell.
pub const SUDDEN: f64 = 8.0;
/// Before anyone plays: how long her visit stands after the birds' own round.
const SELF_VISIT: f64 = 3.5;

pub struct Duel {
    pub game: Game,
    pub m: Match,
    /// the finger steering each seat's bird, and where it is
    pub fingers: [Option<(u64, [f64; 2])>; 2],
    /// before anyone plays: the birds' own round's clock, and when her visit began
    pub self_t: f64,
    self_chose: Option<f64>,
    pub t: f64,
}

/// A duel, first to three, each round's result standing long enough for her visit to be seen.
pub fn rules() -> Rules {
    Rules {
        point_pause: 4.4,
        ..Rules::duel()
    }
}

impl Duel {
    /// A floor of `points`, its layouts drawn from `seed`; it opens a few seconds into the birds' own round,
    /// both already out fetching.
    pub fn new(points: [f64; 2], seed: u64) -> Duel {
        let mut game = Game::new(points);
        game.seed = seed;
        game.reset(0);
        for k in 0..240 {
            game.run(1.0 / 60.0, k as f64 / 60.0, true);
        }
        game.opening();
        game.take_events();
        let t = game.t;
        Duel {
            game,
            m: Match::new(rules()),
            fingers: [None; 2],
            self_t: t,
            self_chose: None,
            t,
        }
    }

    /// A finger. A touch that starts a match makes the seat it landed in that player's (and the other the
    /// toy's, until a finger lands there).
    pub fn pointer(&mut self, e: &PointerEvent) {
        let seat = self.game.seats.finger(e);
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        if e.phase == Phase::Down {
            let before = self.m.stage();
            let fresh = matches!(before, Stage::Ready | Stage::Won { .. });
            if self.m.touch(e.t) && fresh && self.m.stage() != before {
                for b in &mut self.game.birds {
                    b.played = false;
                }
            }
        }
        let Some(s) = seat.filter(|&s| s < 2) else {
            return;
        };
        let playing = self.m.playing();
        match e.phase {
            Phase::Down => {
                self.fingers[s] = Some((e.id, p));
                if self.m.stage() != Stage::Ready {
                    self.game.birds[s].played = true;
                }
                self.game.birds[s].touched = e.t;
                if playing {
                    self.game.steer(s, Some(p), e.t);
                }
            }
            Phase::Move => {
                if self.fingers[s].is_some_and(|(id, _)| id == e.id) {
                    self.fingers[s] = Some((e.id, p));
                    if playing {
                        self.game.steer(s, Some(p), e.t);
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.fingers[s].is_some_and(|(id, _)| id == e.id) {
                    self.fingers[s] = None;
                    if playing {
                        self.game.steer(s, None, e.t);
                    }
                }
            }
        }
    }

    /// The screen changed size.
    pub fn resize(&mut self, points: [f64; 2]) {
        self.game.resize(points);
        self.game.seats.lift_all();
        self.fingers = [None; 2];
    }

    /// The bell, `for_s` into a round: None while the round goes on, else how it came out.
    fn bell(&mut self, for_s: f64) -> Option<Option<usize>> {
        if for_s >= ROUND - FEMALE_IN {
            self.game.bring_female();
        }
        if for_s < ROUND || self.game.female.is_some_and(|f| f.visiting.is_some()) {
            return None;
        }
        let level = self.game.count(0) == self.game.count(1);
        if !level {
            return Some(self.game.choose());
        }
        if for_s < ROUND + SUDDEN {
            self.game.wait();
            return None;
        }
        Some(self.game.choose_at_last())
    }

    /// Before the first touch the two birds play a round by themselves, over and over.
    fn play_itself(&mut self, dt: f64) {
        for b in &mut self.game.birds {
            b.played = false;
        }
        self.game.alone = true;
        self.self_t += dt;
        if self.self_chose.is_none() && self.bell(self.self_t).is_some() {
            self.self_chose = Some(self.self_t);
        }
        if let Some(at) = self.self_chose {
            if self.self_t >= at + SELF_VISIT {
                self.self_t = 0.0;
                self.self_chose = None;
                let r = self.game.t as u32;
                self.game.reset(r % 97 + 1);
            }
        }
        let playing = self.self_chose.is_none();
        self.game.run(dt, self.t, playing);
    }

    /// The match's events that change the floor, handled; all of them returned, for the sound.
    fn match_events(&mut self) -> Vec<Event> {
        let events = self.m.take_events();
        for e in &events {
            match *e {
                Event::Started(r) => self.game.reset(r),
                Event::Go => {
                    // a finger already down takes its bird at once
                    for s in 0..2 {
                        if let Some((_, p)) = self.fingers[s] {
                            self.game.steer(s, Some(p), self.t);
                        }
                    }
                }
                _ => {}
            }
        }
        events
    }

    /// The clock moves on: returns the match's events (the floor's are `game.take_events()`).
    pub fn update(&mut self, t: f64, dt: f64) -> Vec<Event> {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.m.update(t);
        let events = self.match_events();
        match self.m.stage() {
            Stage::Ready => self.play_itself(dt),
            Stage::Playing { for_s } => {
                self.game.alone = false;
                if let Some(w) = self.bell(for_s) {
                    self.m.point(w.map_or(Outcome::Draw, Outcome::Seat));
                }
                let held = [self.fingers[0].is_some(), self.fingers[1].is_some()];
                self.game.held(t, held);
                self.game.run(dt, t, self.m.playing());
            }
            _ => self.game.run(dt, t, false),
        }
        self.game.sane();
        events
    }

    /// Restored from a save: the match, and the floor of its round.
    pub fn restore(&mut self, saved: &str) {
        if let Some(m) = Match::restored(saved).filter(|m| m.players() == 2) {
            self.m = m;
            self.game.reset(self.m.round());
        }
    }
}
