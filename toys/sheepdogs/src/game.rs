//! The match: two seats on one screen, each a handler whose finger is their dog, one flock, first to three
//! rounds. A round is won by the first to pen more than half the flock, or, when the whistle goes, by the
//! pen holding more; level at the whistle, the next sheep penned wins, and at the last whistle the dog
//! that worked its sheep longer. Before the first touch (and in Terra's card) both dogs work by themselves. In a match,
//! a seat a finger has touched is that player's to the match's end: lifted, their dog lies down and their
//! gate is shut. A seat no finger has touched in the match is the toy's young dog, slower than a player's.

use crate::flock::{Event as FlockEvent, Field, Flock, LAST, MAJORITY, WHISTLE};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// How long a handler holds his gate open after his player's finger lifts (s).
const HOLD_GATE: f64 = 1.0;
/// Before a match, how long a decided round stands before the flock is let out again (s).
const READY_PAUSE: f64 = 2.5;

/// The kit's duel, its round's result standing a little longer: the pen's gate shut, the handler's cap in
/// the air, the rosette pinned.
pub fn rules() -> Rules {
    Rules {
        point_pause: 2.8,
        ..Rules::duel()
    }
}

/// The field on the screen: seat 0's frame carries it, metres to points.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// seat 0's frame: its across and the whole screen's depth from its edge (points)
    pub across: f64,
    pub deep: f64,
    /// points a metre
    pub s: f64,
    pub seat0: toy_kit::seats::Seat,
}

impl Place {
    pub fn new(seats: &Seats) -> Place {
        let seat0 = *seats.seat(0);
        let [across, half] = seat0.size();
        let (across, deep) = (across.max(1.0), (half * 2.0).max(1.0));
        let s = (across / 16.0).min(deep / 34.0).max(1e-3);
        Place {
            across,
            deep,
            s,
            seat0,
        }
    }
    pub fn field(&self) -> Field {
        Field {
            hw: self.across / (2.0 * self.s),
            hl: self.deep / (2.0 * self.s),
        }
    }
    /// A field point (m) on the screen (points).
    pub fn pt(&self, p: [f64; 2]) -> [f64; 2] {
        self.seat0.to_screen([
            self.across * 0.5 + p[0] * self.s,
            self.deep * 0.5 + p[1] * self.s,
        ])
    }
    /// A screen point (points) on the field (m).
    pub fn field_of(&self, pt: [f64; 2]) -> [f64; 2] {
        let q = self.seat0.to_local(pt);
        [
            (q[0] - self.across * 0.5) / self.s,
            (q[1] - self.deep * 0.5) / self.s,
        ]
    }
}

fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// What the toy hears from a step of the game (beyond the match's own events).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Match(Event),
    Flock(FlockEvent),
    /// a finger took a dog (seat), or let it go to lie down
    Took(usize),
    Lie(usize),
    /// the whistle went on a level round: the next sheep penned wins
    Sudden,
}

pub struct Game {
    pub flock: Flock,
    pub seats: Seats,
    pub m: Match,
    pub place: Place,
    /// each seat's finger on its dog now: its id and where (m)
    pub finger: [Option<(u64, [f64; 2])>; 2],
    /// when each seat was last touched (the toy's clock)
    pub touched: [f64; 2],
    /// each seat a finger has played in this match (its player's until the match ends)
    pub played: [bool; 2],
    /// before a match: when the last round was decided, to let the flock out again
    decided: Option<f64>,
    ready_for: f64,
    pub t: f64,
    pub cues: Vec<Cue>,
}

impl Game {
    pub fn new(points: [f64; 2]) -> Game {
        Game::seeded(points, 1925)
    }

    /// A game whose flock is let out by `seed` (the tests' many matches).
    pub fn seeded(points: [f64; 2], seed: u64) -> Game {
        let seats = Seats::facing(2, points);
        let place = Place::new(&seats);
        Game {
            flock: Flock::new(place.field(), seed),
            seats,
            m: Match::new(rules()),
            place,
            finger: [None, None],
            touched: [f64::NEG_INFINITY; 2],
            played: [false; 2],
            decided: None,
            ready_for: 0.0,
            t: 0.0,
            cues: Vec::with_capacity(32),
        }
    }

    pub fn resize(&mut self, points: [f64; 2]) {
        self.seats.resize(points);
        self.place = Place::new(&self.seats);
        self.flock.refield(self.place.field());
    }

    /// Whether seat k's dog is its player's now (else it works by itself).
    pub fn mine(&self, k: usize) -> bool {
        self.m.stage() != Stage::Ready && self.played[k]
    }

    /// Whether seat k's gate is held open: always by a dog's own handler, and by a player's while their
    /// finger is on their dog (and a moment after).
    pub fn open(&self, k: usize) -> bool {
        !self.mine(k) || self.finger[k].is_some() || self.t - self.touched[k] < HOLD_GATE
    }

    pub fn pointer(&mut self, e: &PointerEvent) {
        let Some(k) = self.seats.finger(e) else {
            return;
        };
        let at = self.place.field_of([e.x, e.y]);
        let lift = matches!(e.phase, Phase::Up | Phase::Cancel);
        let at = if at[0].is_finite() && at[1].is_finite() {
            at
        } else if lift {
            // a lift at a point off the field still lets go (its seat is the one it came down in)
            [0.0, 0.0]
        } else {
            return;
        };
        match e.phase {
            Phase::Down => {
                self.touched[k] = e.t;
                let was = self.m.stage();
                let took = self.m.touch(e.t);
                let now = self.m.stage();
                if matches!(was, Stage::Ready | Stage::Won { .. }) && now != was {
                    // a new match: no one has played a seat in it yet
                    self.played = [false; 2];
                }
                if now != Stage::Ready {
                    self.played[k] = true;
                }
                if took {
                    return;
                }
                self.finger[k] = Some((e.id, at));
                self.cues.push(Cue::Took(k));
            }
            Phase::Move => match self.finger[k] {
                Some((id, _)) if id == e.id => self.finger[k] = Some((id, at)),
                // a finger held down through the count-in takes its dog at "go"
                None if self.m.playing() => {
                    self.touched[k] = e.t;
                    self.finger[k] = Some((e.id, at));
                    self.cues.push(Cue::Took(k));
                }
                _ => {}
            },
            Phase::Up | Phase::Cancel => {
                if matches!(self.finger[k], Some((id, _)) if id == e.id) {
                    self.finger[k] = None;
                    self.touched[k] = e.t;
                    self.cues.push(Cue::Lie(k));
                }
            }
        }
    }

    /// Every finger lifted (the toy put away or paused).
    pub fn lift_all(&mut self) {
        self.seats.lift_all();
        self.finger = [None, None];
    }

    pub fn update(&mut self, t: f64, dt: f64) {
        self.t = t;
        self.m.update(t);
        for ev in self.m.take_events() {
            if let Event::Started(_) = ev {
                self.flock.gather();
            }
            self.cues.push(Cue::Match(ev));
        }
        let stage = self.m.stage();
        let free = matches!(stage, Stage::Ready | Stage::Playing { .. });
        let fingers = [0, 1].map(|k| self.finger[k].map(|(_, p)| p));
        let mine = [self.mine(0), self.mine(1)];
        let in_match = stage != Stage::Ready;
        self.flock.young = [0, 1].map(|k| in_match && !mine[k]);
        self.flock.open = [0, 1].map(|k| self.open(k));
        let dt = dt.clamp(0.0, 0.25);
        let n = (dt / (1.0 / 60.0)).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.flock.step(dt / n as f64, fingers, mine, free);
        }
        for ev in self.flock.events.drain(..) {
            self.cues.push(Cue::Flock(ev));
        }
        match stage {
            Stage::Playing { for_s } => {
                let p = [self.flock.penned(0), self.flock.penned(1)];
                if for_s >= WHISTLE && for_s - dt < WHISTLE && p[0] == p[1] {
                    self.cues.push(Cue::Sudden);
                }
                self.judge(for_s)
            }
            Stage::Ready => self.ready(t, dt),
            _ => {}
        }
        if self.cues.len() > 64 {
            self.cues.drain(..self.cues.len() - 64);
        }
    }

    /// A round being played: the first to more than half the flock, or at the whistle the pen holding more;
    /// level, the next sheep penned; and at the last whistle, the dog that has worked its sheep longer.
    fn judge(&mut self, for_s: f64) {
        let p = [self.flock.penned(0), self.flock.penned(1)];
        if p[0] >= MAJORITY || p[1] >= MAJORITY {
            self.m
                .point(Outcome::Seat(if p[0] >= MAJORITY { 0 } else { 1 }));
        } else if for_s >= WHISTLE && p[0] != p[1] {
            self.m.point(Outcome::Seat(usize::from(p[1] > p[0])));
        } else if for_s >= LAST {
            // the judge's points: the dog that has worked its sheep longer
            let w = self.flock.worked;
            self.m.point(if w[0] > w[1] {
                Outcome::Seat(0)
            } else if w[1] > w[0] {
                Outcome::Seat(1)
            } else {
                // (neither has worked: the dog nearer the flock)
                let m = self.flock.middle().map_or([0.0, 0.0], |(m, _)| m);
                let d = [0, 1].map(|k| crate::flock::len_of(sub2(self.flock.dogs[k].p, m)));
                if d[0] < d[1] {
                    Outcome::Seat(0)
                } else if d[1] < d[0] {
                    Outcome::Seat(1)
                } else {
                    Outcome::Draw
                }
            });
        }
    }

    /// Whether the round being played is past its whistle, level: the next sheep penned wins.
    pub fn sudden(&self) -> bool {
        matches!(self.m.stage(), Stage::Playing { for_s } if for_s >= WHISTLE)
    }

    /// Before a match, the two dogs work by themselves, round after round.
    fn ready(&mut self, t: f64, dt: f64) {
        self.ready_for += dt;
        let p = [self.flock.penned(0), self.flock.penned(1)];
        match self.decided {
            None if p[0] >= MAJORITY || p[1] >= MAJORITY || self.ready_for > WHISTLE => {
                self.decided = Some(t);
            }
            Some(at) if t - at > READY_PAUSE || t < at => {
                self.decided = None;
                self.ready_for = 0.0;
                self.flock.gather();
            }
            _ => {}
        }
    }

    /// Who won the round standing, or the match, if anyone.
    pub fn winner(&self) -> Option<usize> {
        match self.m.stage() {
            Stage::Point {
                outcome: Outcome::Seat(k),
                ..
            }
            | Stage::Won {
                outcome: Outcome::Seat(k),
                ..
            } => Some(k),
            Stage::Ready if self.decided.is_some() => {
                let p = [self.flock.penned(0), self.flock.penned(1)];
                (p[0] != p[1]).then_some(usize::from(p[1] > p[0]))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "duel_tests.rs"]
mod duel_tests;
