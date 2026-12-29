//! The duel's own state, apart from its pictures and its sound, so a headless test can play whole matches
//! (`tests/bots.rs`): the veld (`game.rs`), the match (`toy_kit::rounds`), who plays each seat, and the
//! veld's own game before anyone touches. `lib.rs` draws it and plays what it cues.
//!
//! Who plays a seat: a finger that lands in a half plays it for the rest of the match, even lifted (a
//! lifted beetle rolls on, straight, but which way its dance happened to face). The veld takes the seats
//! back only once a match won has stood untouched for `LEFT_S`. A half no finger has played in a match is
//! played by the veld, gently (`Game::weak`), so one person alone can beat it.

use crate::beetle::Doing;
use crate::game::{self, Game, COAST_S};
use crate::ink::Cheer;
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::{Phase, PointerEvent};

/// How long the veld's own game rests after a round, and after its match (seconds).
const REST_S: f64 = 2.4;
const REST_WON_S: f64 = 4.5;
/// A won match untouched this long goes back to the veld's own game (seconds).
pub const LEFT_S: f64 = 20.0;

/// What a step asks of the sound and the hand, counted since `lib.rs` last took them.
#[derive(Default, Clone, Copy, Debug)]
pub struct Cues {
    pub beat: u32,
    pub pat: u32,
    pub cap: u32,
    pub won: u32,
    pub tick: bool,
    pub thud: bool,
    pub firm: bool,
    /// a fresh plate for a fresh round
    pub fresh: bool,
}

pub struct Duel {
    pub game: Game,
    pub m: Match,
    /// Ready: seconds since a ball came home in the veld's own game, before it starts again
    pub rest: Option<f64>,
    /// the last round's winner, dancing on
    pub dancer: Option<usize>,
    pub round_no: u32,
    /// the round or match just won, for the ink's beat
    pub cheer: Option<Cheer>,
    /// Ready: the veld's own match, kept in the rings as a real one is
    pub veld_score: [u32; 2],
    pub cues: Cues,
    /// The finger steering each seat (the last to land there; lifted, the next of its fingers to move)
    steer: [Option<u64>; 2],
}

impl Duel {
    pub fn new(size: [f64; 2], seed: u64) -> Duel {
        let mut game = Game::new(size, seed);
        game.go();
        Duel {
            game,
            m: Match::new(Rules::duel()),
            rest: None,
            dancer: None,
            round_no: 0,
            cheer: None,
            veld_score: [0, 0],
            cues: Cues::default(),
            steer: [None; 2],
        }
    }

    pub fn take_cues(&mut self) -> Cues {
        std::mem::take(&mut self.cues)
    }

    /// The scores the rings show: the match's, or the veld's own before anyone touches.
    pub fn scores(&self) -> [u32; 2] {
        if matches!(self.m.stage(), Stage::Ready) {
            return self.veld_score;
        }
        let s = self.m.scores();
        [
            s.first().copied().unwrap_or(0),
            s.get(1).copied().unwrap_or(0),
        ]
    }

    pub fn fresh_round(&mut self) {
        self.game.reset();
        self.round_no = self.round_no.wrapping_add(1);
        self.cues.fresh = true;
        self.dancer = None;
        self.cheer = None;
        // a cloud comes over at some point in about half the rounds
        if !self.game.cloud.up {
            self.game.next_cloud = 2.0 + 12.0 * self.game.rand();
        }
    }

    fn events(&mut self) {
        for ev in self.m.take_events() {
            match ev {
                Event::Started(_) => {
                    self.veld_score = [0, 0];
                    self.fresh_round();
                    self.game.weak = true;
                }
                Event::Beat(_) => {
                    self.cues.beat += 1;
                    self.cues.pat += 1;
                }
                Event::Go => {
                    self.game.go();
                    self.cues.cap += 1;
                    self.cues.tick = true;
                }
                Event::Point(o) | Event::Won(o) => {
                    let big = matches!(ev, Event::Won(_));
                    self.cues.cap += 1;
                    self.cues.won += big as u32;
                    if let Outcome::Seat(i) = o {
                        self.dancer = Some(i);
                        self.cheer = Some(Cheer {
                            seat: i,
                            age: 0.0,
                            big,
                        });
                    }
                    self.cues.firm = true;
                }
                _ => {}
            }
        }
    }

    /// The veld's own game before anyone touches: a ball home rests a moment, then a fresh plate.
    fn attract(&mut self, dt: f64) {
        if let Some(r) = self.rest.as_mut() {
            *r += dt;
            let left = *r;
            self.game.idle(dt, self.dancer);
            let won = self
                .veld_score
                .iter()
                .any(|&s| s >= self.m.rules().first_to);
            if left > if won { REST_WON_S } else { REST_S } {
                if won {
                    self.veld_score = [0, 0];
                }
                self.rest = None;
                self.fresh_round();
                self.game.go();
            }
            return;
        }
        if let Some(i) = self.game.step(dt) {
            self.rest = Some(0.0);
            self.dancer = Some(i);
            self.veld_score[i] = (self.veld_score[i] + 1).min(self.m.rules().first_to);
            let big = self.veld_score[i] >= self.m.rules().first_to;
            self.cheer = Some(Cheer {
                seat: i,
                age: 0.0,
                big,
            });
            self.cues.cap += 1;
            self.cues.won += big as u32;
        }
    }

    /// A finger: the seat it came down in plays it, wherever it drags.
    pub fn pointer(&mut self, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            return;
        }
        let Some(i) = self.game.seats.finger(&e) else {
            return;
        };
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                let b = &mut self.game.beetles[i];
                b.human = true;
                b.idle = 0.0;
                self.steer[i] = Some(e.id);
                if self.m.touch(e.t) {
                    self.game.beetles[i].finger = Some(p);
                    self.events();
                    return;
                }
                // in a wrestle a touch is a push; else it steers (a beetle waiting on its ball sets off)
                if self.game.tap(i) {
                    self.cues.tick = true;
                } else {
                    self.game.aim_at(i, p);
                    let b = &mut self.game.beetles[i];
                    b.finger = Some(p);
                    if let Doing::Dancing { left } = b.doing {
                        b.doing = Doing::Dancing {
                            left: left.min(0.12),
                        };
                    }
                }
            }
            Phase::Move => {
                if self.steer[i].is_none() {
                    self.steer[i] = Some(e.id);
                }
                let b = &mut self.game.beetles[i];
                if b.finger.is_some() && self.steer[i] == Some(e.id) {
                    b.finger = Some(p);
                    b.idle = 0.0;
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.steer[i] == Some(e.id) {
                    self.steer[i] = None;
                }
                if self.game.seats.down_in(i) == 0 {
                    let b = &mut self.game.beetles[i];
                    if b.finger.take().is_some() {
                        b.coast = COAST_S;
                    }
                }
            }
        }
    }

    /// The match moves on to `t`; the veld a step of `dt`.
    pub fn update(&mut self, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.m.update(t);
        if let Some(c) = self.cheer.as_mut() {
            c.age = (c.age + dt).min(1e4);
        }
        for b in self.game.beetles.iter_mut() {
            if b.finger.is_none() {
                b.idle = (b.idle + dt).min(1e6);
            }
        }
        self.events();
        match self.m.stage() {
            Stage::Ready => self.attract(dt),
            Stage::Countdown { left } => {
                let total = self.m.rules().countdown.max(0.1);
                self.game.count_in((total - left).max(0.0), dt);
            }
            Stage::Playing { for_s } => {
                if let Some(i) = self.game.step(dt) {
                    self.m.point(Outcome::Seat(i));
                } else if for_s > game::ROUND_S {
                    // time: the ball nearer its home takes the round; a round no one touched at all, the
                    // players have gone, and the veld plays itself again
                    let gone = self.game.beetles.iter().all(|b| b.idle > game::ROUND_S);
                    if gone {
                        self.leave();
                    } else {
                        let o = self.game.leader().map_or(Outcome::Draw, Outcome::Seat);
                        self.m.point(o);
                    }
                }
                self.events();
                if self.game.heard.flung > 0 {
                    self.cues.thud = true;
                }
            }
            Stage::Point { .. } => self.game.idle(dt, self.dancer),
            Stage::Won { for_s, .. } => {
                self.game.idle(dt, self.dancer);
                // a match won and left: the veld plays itself again
                let left = self.game.beetles.iter().all(|b| b.finger.is_none());
                if for_s > LEFT_S && left {
                    self.leave();
                }
            }
        }
    }

    /// The players have gone: back to the veld's own game, both seats its own.
    fn leave(&mut self) {
        self.m.restart();
        for b in self.game.beetles.iter_mut() {
            b.human = false;
            b.finger = None;
        }
        self.game.weak = false;
        self.veld_score = [0, 0];
        self.rest = None;
        self.fresh_round();
        self.game.go();
    }

    /// A restored match: a fresh round on a fresh plate where it was.
    pub fn restored(&mut self, m: Match) {
        self.m = m;
        self.fresh_round();
        self.game.weak = !matches!(self.m.stage(), Stage::Ready);
        if !matches!(self.m.stage(), Stage::Countdown { .. }) {
            self.game.go();
        }
    }

    /// The switch `i` set on or off.
    pub fn set_switch(&mut self, i: usize, on: bool) {
        if let Some(r) = self.game.on.get_mut(i) {
            *r = on;
        }
        if i == game::STEAL && !on {
            self.game.wrestle = None;
            for b in self.game.beetles.iter_mut() {
                if b.doing == Doing::Wrestling {
                    b.doing = if b.ball.is_some() {
                        Doing::Rolling
                    } else {
                        Doing::Running
                    };
                }
            }
        }
    }

    pub fn paused(&mut self) {
        self.steer = [None; 2];
        self.game.seats.lift_all();
        for b in self.game.beetles.iter_mut() {
            b.finger = None;
        }
    }
}
