//! Who plays which otter, and the match round the duel, with no pictures and no fingers' places: what the
//! toy and its headless bots (`bots.rs`) both drive.
//!
//! - Before a match (Ready) both otters play themselves, well: the show, and Terra's card.
//! - A touch in a half starts the match and makes that half a person's. Once a finger has played a half in a
//!   match, the otter never plays itself again until the match is over: a player who lifts their thumb
//!   stops knocking, and loses for it.
//! - A half no finger has touched in the match is the toy's side, an easy one (`Game::play_itself`), until
//!   a finger lands in it: one person alone can play it and win by knocking in time.
//! - The match's winner stands; a touch plays again, and left alone a while the two go back to the show.

use crate::game::{Ev, Game, Mode};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};

/// A match's winner left standing this long goes back to the show.
pub const BACK_S: f64 = 20.0;

pub struct Duel {
    pub game: Game,
    pub m: Match,
    /// Each half played by a finger in this match.
    pub played: [bool; 2],
    /// Each half has reached across in this match (the glove stops showing it how).
    pub reached: [bool; 2],
    /// When each half was last touched (the clock).
    pub touched: [f64; 2],
    /// Seconds since each half was last touched.
    pub quiet: [f64; 2],
}

impl Duel {
    pub fn new(seed: u32) -> Duel {
        Duel {
            game: Game::new(seed),
            m: Match::new(Rules {
                // the round's winner stands long enough to be seen holding its shell up
                point_pause: 3.0,
                won_pause: 3.0,
                ..Rules::duel()
            }),
            played: [false; 2],
            reached: [false; 2],
            touched: [-1e9; 2],
            quiet: [1e3; 2],
        }
    }

    pub fn mode(&self) -> Mode {
        match self.m.stage() {
            Stage::Ready => Mode::Show,
            Stage::Playing { .. } => Mode::Play,
            _ => Mode::Hold,
        }
    }

    /// A finger down in half `s` at `t` (a ghost's, the demo's, plays without taking the half or starting
    /// anything). True when the match took it (a start, a count-in, a result standing).
    pub fn down(&mut self, s: usize, t: f64, ghost: bool) -> bool {
        if s > 1 {
            return true;
        }
        let took = if ghost {
            false
        } else {
            self.touched[s] = t;
            self.quiet[s] = 0.0;
            self.played[s] = true;
            self.game.otters[s].alone = false;
            self.m.touch(t)
        };
        if !took {
            self.game.mode = self.mode();
            self.game.tap(s);
        }
        took
    }

    /// A swipe toward the middle from half `s`.
    pub fn swipe(&mut self, s: usize, t: f64) {
        if s > 1 {
            return;
        }
        self.touched[s] = t;
        self.quiet[s] = 0.0;
        self.game.mode = self.mode();
        self.game.swipe(s);
    }

    /// The match's events since the last step, for the sound and the pictures; `out` gets them.
    fn events(&mut self, out: &mut Vec<Event>) {
        for e in self.m.take_events() {
            match e {
                Event::Started(n) => {
                    // the round set up as the count-in will see it, so both start level
                    self.game.mode = Mode::Hold;
                    self.game.new_round();
                    if n == 1 {
                        self.reached = [false; 2];
                        self.game.teach = true;
                    }
                }
                Event::Go => self.game.go(),
                Event::Won(_) => {
                    // the next match: each half plays itself again until touched
                    for o in &mut self.game.otters {
                        o.alone = true;
                    }
                    self.played = [false; 2];
                    self.game.teach = false;
                }
                _ => {}
            }
            if out.len() < 32 {
                out.push(e);
            }
        }
    }

    /// The clock moves on to `t` (`dt` since the last).
    pub fn step(&mut self, t: f64, dt: f64, out: &mut Vec<Event>) {
        self.m.update(t);
        for q in &mut self.quiet {
            *q = (*q + dt.max(0.0)).min(1e3);
        }
        if let Stage::Won { for_s, .. } = self.m.stage() {
            if for_s > BACK_S {
                self.m.restart();
                self.game.mode = Mode::Show;
                self.game.new_round();
            }
        }
        self.events(out);
        self.game.mode = self.mode();
        self.game.step(dt);
        for e in &self.game.events {
            if let Ev::Reach { who } = *e {
                if let Some(r) = self.reached.get_mut(who) {
                    *r = true;
                }
            }
        }
        if self.game.mode == Mode::Play {
            if let Some(r) = self.game.result() {
                self.m.point(match r {
                    Some(i) => Outcome::Seat(i),
                    None => Outcome::Draw,
                });
                self.events(out);
            }
        }
    }
}
