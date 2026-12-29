//! The game without its pictures: the sky, the match, the two halves and who flies each kite. No GPU, so the
//! bots in `tests/bots.rs` play whole matches on it headless.
//!
//! Who flies a kite:
//! - a thumb on its half (the demo's ghost thumbs too, outside a match);
//! - outside a match (before the first touch, a result standing), the full pilot (the toy alive);
//! - in a match, a half whose player has touched it is theirs until the match ends: with their thumb off it the line goes slack, and a slack line is the one the
//!   glass takes. The toy never flies it for them (a match is a minute or two: it ends soon enough).
//! - in a match, a half no one has touched is the toy's side, a weaker pilot, so one person alone can beat it.
//!
//! A round has a winner: past `SUDDEN` the wind rises and draws the kites together and the glass bites
//! harder; at `ROUND_MAX` the more worn line parts.

use crate::pilot::Pilot;
use crate::sky::{self, Event, Sky, World};
use toy_kit::rounds::{self, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{Phase, PointerEvent};

/// How far ahead of the thumb its kite flies (a share of the whole depth).
pub const LEAD: f64 = 0.16;
/// The kit's demo plays its ghost fingers as touches with ids from here up (toy-kit info.rs).
const GHOST: u64 = 1 << 48;

/// A finger on a half: its id and where it is (points).
#[derive(Clone, Copy, Debug)]
pub struct Finger {
    pub id: u64,
    pub at: [f64; 2],
    /// the demo's ghost thumb: it flies the kite without starting a match
    pub ghost: bool,
}

/// What happened this step, for the pictures and the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    Match(rounds::Event),
    Cross,
    /// This seat's line parted.
    Cut(usize),
}

pub struct Game {
    pub sky: Sky,
    pilots: [Pilot; 2],
    weak: [Pilot; 2],
    pub m: Match,
    pub seats: Seats,
    pub fingers: [Option<Finger>; 2],
    /// when someone last touched each half (s; none yet: -inf)
    pub touched: [f64; 2],
    /// each half played by a person in this match
    pub played: [bool; 2],
    /// a kite cut outside a match goes up again then
    again: [Option<f64>; 2],
    pub happened: Vec<Happened>,
}

pub fn world_of(seats: &Seats) -> World {
    let s = seats.seat(0).size();
    World {
        across: s[0].max(1.0),
        deep: (s[1] * 2.0).max(1.0),
    }
}

impl Game {
    /// A game on a screen of `pts` points, the fight already on (run a few seconds ahead).
    pub fn new(pts: [f64; 2]) -> Game {
        let seats = Seats::facing(2, pts);
        let mut sky = Sky::new(world_of(&seats));
        let mut pilots = [Pilot::new(1), Pilot::new(2)];
        for n in 0..260 {
            for i in 0..2 {
                sky.k[i].want = pilots[i].aim(&sky, i, n as f64 * 0.02);
            }
            sky.run(0.02, n > 150);
        }
        sky.events.clear();
        for k in &mut sky.k {
            k.line.wear = [0.0; 192];
        }
        Game {
            sky,
            pilots,
            weak: [Pilot::weak(11), Pilot::weak(12)],
            m: Match::new(Rules::duel()),
            seats,
            fingers: [None; 2],
            touched: [f64::NEG_INFINITY; 2],
            played: [false; 2],
            again: [None; 2],
            happened: Vec::new(),
        }
    }

    pub fn world(&self) -> World {
        self.sky.w
    }

    pub fn resize(&mut self, pts: [f64; 2]) {
        self.seats.resize(pts);
        self.sky.resize(world_of(&self.seats));
    }

    /// Where a finger in seat `i` at screen point `p` sends that seat's kite: straight ahead of the thumb,
    /// a short way out from it toward the other roof (`LEAD`), so the kite flies just beyond the thumb.
    pub fn aim_of(&self, i: usize, p: [f64; 2]) -> [f64; 2] {
        let seat = self.seats.seat(i);
        let q = seat.to_local(p);
        let across = seat.size()[0];
        let w = self.world();
        let y = (q[1] / w.deep + LEAD).clamp(0.24, 0.76);
        let x = q[0].clamp(0.0, across);
        w.of_seat(i, [x, w.deep * y])
    }

    /// Whether a match is on (from its count-in to its last result; not Ready, not won).
    fn in_match(&self) -> bool {
        !matches!(self.m.stage(), Stage::Ready | Stage::Won { .. })
    }

    pub fn pointer(&mut self, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let seat = self.seats.finger(&e).map(|s| s.min(1));
        match e.phase {
            Phase::Down => {
                let ghost = e.id >= GHOST;
                if !ghost {
                    self.m.touch(e.t);
                }
                if let Some(s) = seat {
                    if !ghost && self.in_match() {
                        self.played[s] = true;
                    }
                    self.touched[s] = e.t;
                    if self.fingers[s].is_none() {
                        self.fingers[s] = Some(Finger {
                            id: e.id,
                            at: [e.x, e.y],
                            ghost,
                        });
                    }
                }
            }
            Phase::Move => {
                for (s, f) in self.fingers.iter_mut().enumerate() {
                    if let Some(f) = f.as_mut().filter(|f| f.id == e.id) {
                        f.at = [e.x, e.y];
                        self.touched[s] = e.t;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                for (s, f) in self.fingers.iter_mut().enumerate() {
                    if f.is_some_and(|f| f.id == e.id) {
                        *f = None;
                        self.touched[s] = e.t;
                    }
                }
            }
        }
    }

    /// The clock moves on to `t` (`dt` since the last step).
    pub fn update(&mut self, t: f64, dt: f64) {
        self.m.update(t);
        for e in self.m.take_events() {
            match e {
                rounds::Event::Started(_) => {
                    self.sky.relaunch(true);
                    self.again = [None; 2];
                }
                rounds::Event::Won(_) => self.played = [false; 2],
                _ => {}
            }
            self.happened.push(Happened::Match(e));
        }
        self.steer(t);
        let fight = self.m.playing() || self.m.stage() == Stage::Ready;
        self.sky.storm = if self.m.playing() {
            ((self.m.round_time() - sky::SUDDEN) / (sky::ROUND_MAX - sky::SUDDEN)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.sky.run(dt, fight);
        if self.m.playing() && self.m.round_time() >= sky::ROUND_MAX {
            self.sky.settle();
        }
        self.sky.trail(dt);
        self.on_sky(t);
    }

    /// Who flies each kite now: a finger, a pilot, or no one (a slack line).
    fn steer(&mut self, t: f64) {
        let stage = self.m.stage();
        let counting = matches!(stage, Stage::Countdown { .. });
        let playing = self.m.playing();
        for i in 0..2 {
            let finger = self.fingers[i].filter(|f| f.ghost || playing);
            let want = if counting {
                None
            } else if let Some(f) = finger {
                Some(self.aim_of(i, f.at))
            } else if playing && self.played[i] {
                // the player's own half, their thumb off it: the line slack
                None
            } else if playing {
                self.weak[i].aim(&self.sky, i, t)
            } else {
                // outside a match: the toy alive
                self.pilots[i].aim(&self.sky, i, t)
            };
            if self.sky.k[i].free.is_none() {
                self.sky.k[i].want = want;
            }
        }
    }

    fn on_sky(&mut self, t: f64) {
        let mut cut = [false; 2];
        for e in std::mem::take(&mut self.sky.events) {
            match e {
                Event::Cross => self.happened.push(Happened::Cross),
                Event::Cut(i) => {
                    cut[i] = true;
                    self.happened.push(Happened::Cut(i));
                }
            }
        }
        if self.m.playing() {
            match cut {
                [true, true] => self.m.point(Outcome::Draw),
                [true, false] => self.m.point(Outcome::Seat(1)),
                [false, true] => self.m.point(Outcome::Seat(0)),
                // (settle parts a line from the cap on; only two lines flown exactly alike come here)
                _ if self.m.round_time() > sky::ROUND_MAX + 3.0 => self.m.point(Outcome::Draw),
                _ => {}
            }
        } else {
            for i in 0..2 {
                if cut[i] {
                    self.again[i] = Some(t + 2.6);
                }
                if self.again[i].is_some_and(|at| t >= at) && self.m.stage() == Stage::Ready {
                    self.again[i] = None;
                    self.sky.relaunch_one(i);
                }
            }
        }
    }
}
