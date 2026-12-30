//! The match around the contest, with no drawing and no sound in it: the two seats, whose finger is in
//! which, the kit's rounds, and who plays each stag. `lib.rs` draws it and sounds it from the cues it
//! leaves; the bots in `tests/bots.rs` play it headless.
//!
//! Who plays a stag: before a match (and once its winner has stood a while), both stags play themselves as
//! well as they can, so the card is a real contest. In a match, a seat a finger has played is that
//! player's until the match ends (the toy never takes it back mid-match, so lifting a thumb is not a
//! move), unless it has gone untouched for `GONE` between rounds; a seat no finger has played is the toy's
//! side, which plays only half-heartedly, so one person alone can beat it with a steady thumb.

use crate::duel::{Duel, Ev, Phase as DPhase};
use crate::sound::Hit;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// A played seat untouched this long (s) between rounds is handed back to the toy.
pub const GONE: f64 = 20.0;

/// The match: the kit's duel, with a round's result standing long enough to see the loser go and the
/// hind walk over.
pub fn rules() -> Rules {
    Rules {
        point_pause: 2.8,
        ..Rules::duel()
    }
}

/// What the toy should sound or feel.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Hit(Hit),
    Haptic,
}

/// A finger down: its seat.
#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    seat: usize,
}

pub struct Game {
    pub seats: Seats,
    pub m: Match,
    pub duel: Duel,
    /// a seat a finger has played this match: its stag is the player's, not self-played
    pub human: [bool; 2],
    /// when a finger last came down in each seat
    touched: [f64; 2],
    fingers: Vec<Finger>,
    /// whether the round being played has been scored
    scored: bool,
    /// the clock when a self-played contest ended (for the next)
    rest_t: f64,
    /// when each seat last won a hind (it walks over to its bed)
    pub hind_t: [f64; 2],
    pub t: f64,
    pub cues: Vec<Cue>,
    /// Each round played in a match, as it came out: its winner and how long it took (s). The tests read
    /// it; it keeps the last 64.
    pub played: Vec<(Option<usize>, f64)>,
}

impl Game {
    pub fn new(points: [f64; 2], seed: u64) -> Game {
        let mut duel = Duel::new(seed);
        // it opens with the roaring already under way
        duel.begin();
        for _ in 0..120 {
            duel.run(0.01);
        }
        duel.events.clear();
        Game {
            seats: Seats::facing(2, points),
            m: Match::new(rules()),
            duel,
            human: [false; 2],
            touched: [0.0; 2],
            fingers: Vec::with_capacity(16),
            scored: false,
            rest_t: -10.0,
            hind_t: [-100.0; 2],
            t: 0.0,
            cues: Vec::with_capacity(32),
            played: Vec::with_capacity(64),
        }
    }

    /// Whether the stags are playing themselves (no match on).
    pub fn alone(&self) -> bool {
        match self.m.stage() {
            Stage::Ready => true,
            Stage::Won { for_s, .. } => for_s > 4.0,
            _ => false,
        }
    }

    pub fn pointer(&mut self, e: &PointerEvent) {
        let seat = self.seats.finger(e);
        match e.phase {
            Phase::Down => {
                let Some(s) = seat.map(|s| s.min(1)) else {
                    return;
                };
                let took = self.m.touch(e.t);
                self.touched[s] = e.t;
                if self.fingers.len() < 16 {
                    self.fingers.push(Finger { id: e.id, seat: s });
                }
                // a finger in a seat, the one that starts the match too: the seat is its player's for the
                // match (else the starter's stag played itself, and an idle starter won the toy's coin flips)
                self.human[s] = true;
                self.duel.own[s] = false;
                if !took {
                    self.duel.tap(s);
                }
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => self.fingers.retain(|f| f.id != e.id),
        }
    }

    pub fn update(&mut self, t: f64, dt: f64) {
        self.t = t;
        self.m.update(t);
        self.match_events();
        if self.alone() {
            self.human = [false; 2];
            self.self_play(t);
        } else {
            let between = matches!(
                self.m.stage(),
                Stage::Countdown { .. } | Stage::Point { .. }
            );
            for i in 0..2 {
                let held = self.fingers.iter().any(|f| f.seat == i);
                if between && self.human[i] && !held && t - self.touched[i] > GONE {
                    self.human[i] = false;
                }
                self.duel.own[i] = !self.human[i];
                self.duel.weak[i] = true;
            }
        }
        self.duel.run(dt);
        if self.m.playing() && !self.scored {
            if let Some(w) = self.duel.result() {
                self.scored = true;
                if self.played.len() >= 64 {
                    self.played.remove(0);
                }
                self.played.push((w, self.m.round_time()));
                self.m.point(match w {
                    Some(i) => Outcome::Seat(i),
                    None => Outcome::Draw,
                });
            }
        }
        self.match_events();
        self.duel_events();
    }

    /// The stags play themselves, as well as they can: a contest, a rest, the next.
    fn self_play(&mut self, t: f64) {
        self.duel.own = [true, true];
        self.duel.weak = [false, false];
        match self.duel.phase {
            DPhase::Wait if t - self.rest_t > 1.2 => self.duel.begin(),
            DPhase::Run { .. } if self.duel.phase_t > 3.2 => {
                self.duel.reset();
                self.rest_t = t;
            }
            _ => {}
        }
    }

    fn match_events(&mut self) {
        for e in self.m.take_events() {
            match e {
                Event::Started(_) => {
                    self.duel.reset();
                    self.scored = false;
                    self.hind_t = [-100.0; 2];
                }
                Event::Beat(_) => self.cues.push(Cue::Hit(Hit::Beat { last: false })),
                Event::Go => {
                    self.cues.push(Cue::Hit(Hit::Beat { last: true }));
                    self.duel.begin();
                    self.scored = false;
                }
                Event::Point(Outcome::Seat(i)) => {
                    self.cues.push(Cue::Hit(Hit::Point { i }));
                    self.hind_t[i.min(1)] = self.t;
                    self.cues.push(Cue::Haptic);
                }
                Event::Won(o) => {
                    if let Outcome::Seat(i) = o {
                        self.duel.crown = Some(i.min(1));
                    }
                    self.cues.push(Cue::Haptic);
                }
                _ => {}
            }
        }
    }

    fn duel_events(&mut self) {
        for e in self.duel.events.drain(..) {
            let hit = match e {
                Ev::Roar { i, strength } => Hit::Roar {
                    i,
                    strength: strength as f32,
                },
                Ev::Choke { i } => Hit::Choke { i },
                Ev::Clash { hard } => {
                    self.cues.push(Cue::Haptic);
                    Hit::Clash { hard: hard as f32 }
                }
                Ev::Shove { i, hard } => Hit::Shove {
                    i,
                    hard: hard as f32,
                },
                Ev::Slip { i } => Hit::Slip { i },
                Ev::Step { i, hard } => Hit::Step {
                    i,
                    hard: hard as f32,
                },
                Ev::Broke { .. } => continue,
            };
            self.cues.push(Cue::Hit(hit));
        }
        if self.cues.len() > 256 {
            self.cues.drain(..self.cues.len() - 256);
        }
    }

    /// Back to a fresh contest after a restore.
    pub fn restored(&mut self, m: Match) {
        self.m = m;
        self.duel.reset();
        if self.m.playing() {
            self.duel.begin();
        }
    }
}
