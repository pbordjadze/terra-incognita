//! The rounds: one ride down the run is a round. Whoever holds the phone rides; the next round is the next
//! player's, told apart by the colour of the sand their toboggan is drawn in, and each round's time (or its
//! flight out at Shuttlecock) stays as a mark on the board at the finish. Left alone, a rider who knows the
//! run rides (`run::pilot`), and leaves no mark.
//!
//! The phone is the rider's body: rolled to a side it leans that way; its top pulled back toward you it
//! drags the rakes. Both are measured from how the phone was held just before the move that started the
//! round (people hold a phone tipped well back, not flat): on the board and while the toy rides itself
//! the rest follows the phone within a second or two, so only a plain lean starts a round; from then on
//! it eases slowly, so a long hold doesn't drift.
//! A finger does the same: down on a side of the screen it leans that way (the further out, the harder),
//! down in the middle (or pulled down) it rakes; a tap does either a moment.

use crate::run::{
    pilot, Course, Events, Hands, Ride, CORNERS, LENGTH, SHUTTLECOCK, SHUTTLECOCK_HOLDS,
};
use serde::{Deserialize, Serialize};

/// The players' sands, as the light comes through them (rust, ultramarine, ochre, green).
pub const TINTS: [[f32; 3]; 4] = [
    [0.86, 0.36, 0.26],
    [0.30, 0.44, 0.86],
    [0.90, 0.70, 0.22],
    [0.36, 0.70, 0.42],
];
pub const PLAYERS: usize = 4;
/// How far along a run its line is kept (m between samples).
pub const LINE_EVERY: f64 = 4.0;
const LINE_N: usize = (LENGTH / LINE_EVERY) as usize + 1;
/// A finger's pull down that rakes fully (points).
const FINGER: f64 = 60.0;
/// How long a tap's lean lasts (s).
const NUDGE: f64 = 0.45;
/// A roll (the sine of it) that leans fully, and a pull back (radians) past a small rest that rakes fully.
const ROLL: f64 = 0.2;
const PULL_REST: f64 = 0.06;
const PULL: f64 = 0.2;
/// How long after the round is over before the board (s): a finish, a flight into the hay.
const AFTER_FINISH: f64 = 1.2;
pub const AFTER_OUT: f64 = 6.0;
/// The board left alone this long, and the toy rides a round of its own (s).
const IDLE: f64 = 10.0;
/// How quickly the rest follows the phone before the dive (on the board, the toy's own ride, the run-up)
/// and after it (s).
const REST_QUICK: f64 = 1.2;
const REST_SLOW: f64 = 20.0;
/// A round the toy began itself is still yours to take over until this far in (s); after, a lean starts
/// a round of your own.
const TAKE_OVER: f64 = 4.0;

/// A round's mark: whose, its time (None: out at Shuttlecock) and its line across the run.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Mark {
    pub player: u8,
    pub time: Option<f64>,
    pub line: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// riding (or the run-up)
    Ride,
    /// over: seconds since
    After(f64),
    /// the board shown: seconds since
    Board(f64),
}

/// A finger on the screen: which side of it (-1 the left edge .. 1 the right), and how far it has been
/// pulled down since it came down (points).
#[derive(Clone, Copy, Debug, Default)]
pub struct Finger {
    pub side: f64,
    pub pull: f64,
}

/// What the reader gives this frame: the phone's tilt, and a finger.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub gravity: Option<[f64; 3]>,
    pub finger: Option<Finger>,
    /// a finger came down since the last frame, on this side (-1..1)
    pub touched: Option<f64>,
}

/// The middle of the screen, where a finger rakes (its half width, as a side).
const MIDDLE: f64 = 0.15;

/// A finger's side as a lean: none in the middle, a good lean anywhere off it, full halfway out.
pub fn side_lean(side: f64) -> f64 {
    let a = side.abs();
    if a < MIDDLE {
        0.0
    } else {
        side.signum() * (0.45 + (a - MIDDLE) * 1.4).min(1.0)
    }
}

/// A finger's side as the rakes: full in the middle.
fn side_rake(side: f64) -> f64 {
    if side.abs() < MIDDLE {
        1.0
    } else {
        0.0
    }
}

pub struct Game {
    pub ride: Ride,
    pub stage: Stage,
    /// whose round (None: the toy's own)
    pub player: Option<u8>,
    /// the next round's player
    pub next: u8,
    pub marks: Vec<Mark>,
    /// this round's line so far
    pub line: Vec<f32>,
    /// the phone at rest: followed quickly until a round of ours starts, slowly after
    rest: Option<[f64; 3]>,
    pub hands: Hands,
    /// a round's mark just made (for the board to write)
    pub fresh: Option<usize>,
    /// the watchers at Shuttlecock waving the rider down: coming in faster than it holds (0..1, eased)
    pub warn: f32,
    /// a tap's lean and rakes, and how long they have left (s)
    nudge: (f64, f64, f64),
    acc: f64,
}

fn pitch(g: [f64; 3]) -> f64 {
    (-g[1]).atan2(-g[2])
}

/// An angle's difference brought into -π..π (a phone tipped past its back doesn't jump a whole turn).
fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

fn ease(a: &mut Option<[f64; 3]>, g: [f64; 3], k: f64) {
    let r = a.get_or_insert(g);
    for i in 0..3 {
        r[i] += (g[i] - r[i]) * k;
    }
}

impl Game {
    pub fn new() -> Game {
        Game {
            ride: Ride::new(),
            stage: Stage::Ride,
            player: None,
            next: 0,
            marks: Vec::new(),
            line: Vec::with_capacity(LINE_N),
            rest: None,
            hands: Hands::default(),
            fresh: None,
            warn: 0.0,
            nudge: (0.0, 0.0, 0.0),
            acc: 0.0,
        }
    }

    /// The hands the reader gives: the phone's lean and pull from its rest, and a finger.
    fn read(&self, i: &Input) -> Hands {
        let mut h = Hands::default();
        if let (Some(g), Some(r)) = (i.gravity, self.rest) {
            h.lean = (g[0] - r[0]) / ROLL;
            h.rake = (wrap(pitch(g) - pitch(r)) - PULL_REST) / PULL;
        }
        if let Some(f) = i.finger {
            h.lean += side_lean(f.side);
            h.rake = h.rake.max(f.pull / FINGER).max(side_rake(f.side));
        } else if self.nudge.2 > 0.0 {
            h.lean += self.nudge.0;
            h.rake = h.rake.max(self.nudge.1);
        }
        Hands {
            lean: h.lean.clamp(-1.0, 1.0),
            rake: h.rake.clamp(0.0, 1.0),
        }
    }

    /// Whether the reader is plainly doing something: a finger down, or the phone leant or pulled well
    /// past its rest.
    fn acting(&self, i: &Input, h: Hands) -> bool {
        i.touched.is_some() || i.finger.is_some() || h.lean.abs() > 0.4 || h.rake > 0.4
    }

    /// A new round from the start (`run::START`): `player`'s, or the toy's own. The rest is as the
    /// phone was held before.
    pub fn start(&mut self, player: Option<u8>) {
        self.ride = Ride::new();
        self.stage = Stage::Ride;
        self.player = player;
        if let Some(p) = player {
            self.next = (p + 1) % PLAYERS as u8;
        }
        self.line.clear();
        self.acc = 0.0;
    }

    /// The best time and the flights out of each player who has ridden.
    pub fn board(&self) -> [(usize, Option<f64>, usize); PLAYERS] {
        let mut b = [(0, None, 0); PLAYERS];
        for m in &self.marks {
            let r = &mut b[m.player as usize % PLAYERS];
            r.0 += 1;
            match m.time {
                Some(t) => r.1 = Some(r.1.map_or(t, |b: f64| b.min(t))),
                None => r.2 += 1,
            }
        }
        b
    }

    /// One frame: the reader's input, `dt` seconds. The events of the ride's steps, gathered.
    pub fn update(&mut self, c: &Course, i: &Input, dt: f64) -> Events {
        let dt = dt.clamp(0.0, 0.1);
        self.nudge.2 -= dt;
        if let Some(side) = i.touched {
            self.nudge = (side_lean(side), side_rake(side), NUDGE);
        }
        let h = self.read(i);
        let acting = self.acting(i, h);
        if let Some(g) = i.gravity {
            // on the board and whenever the toy rides itself the rest follows the phone within a second
            // or so; from the move that starts a round, over about twenty
            let ours = self.player.is_some() && matches!(self.stage, Stage::Ride);
            let tau = if ours { REST_SLOW } else { REST_QUICK };
            ease(&mut self.rest, g, 1.0 - (-dt / tau).exp());
        }
        let mut ev = Events::default();
        match self.stage {
            Stage::Ride => {
                if self.player.is_none() && acting {
                    if self.ride.age < TAKE_OVER {
                        self.player = Some(self.next);
                        self.next = (self.next + 1) % PLAYERS as u8;
                    } else {
                        self.start(Some(self.next));
                    }
                }
                self.hands = if self.player.is_some() {
                    h
                } else {
                    pilot(c, &self.ride)
                };
                ev = self.ride_on(c, dt);
                let r = &self.ride;
                let before = CORNERS[SHUTTLECOCK].1 + 12.0 - r.s;
                let fast =
                    r.out.is_none() && (0.0..170.0).contains(&before) && r.v > SHUTTLECOCK_HOLDS;
                let k = (1.0 - (-dt / 0.35).exp()) as f32;
                self.warn += (f32::from(u8::from(fast)) - self.warn) * k;
            }
            Stage::After(a) => {
                self.warn *= 0.9;
                self.ride.step(c, dt, Hands::default());
                let wait = if self.ride.out.is_some() {
                    AFTER_OUT
                } else {
                    AFTER_FINISH
                };
                self.stage = if a + dt >= wait {
                    self.keep();
                    Stage::Board(0.0)
                } else {
                    Stage::After(a + dt)
                };
            }
            Stage::Board(b) => {
                // the next rider at the top answers the phone (or the finger) before setting off
                self.hands = h;
                self.warn = 0.0;
                self.stage = Stage::Board(b + dt);
                if b > 1.2 && acting {
                    self.start(Some(self.next));
                } else if b > IDLE {
                    self.start(None);
                }
            }
        }
        ev
    }

    /// The ride's steps for this frame, at 240 a second.
    fn ride_on(&mut self, c: &Course, dt: f64) -> Events {
        let mut ev = Events::default();
        self.acc += dt * 240.0;
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            let e = self.ride.step(c, 1.0 / 240.0, self.hands);
            ev.bang = ev.bang.max(e.bang);
            ev.landed |= e.landed;
            ev.out |= e.out;
            ev.finished |= e.finished;
            let want = (self.ride.s.max(0.0) / LINE_EVERY) as usize;
            while self.line.len() <= want && self.line.len() < LINE_N && self.ride.s >= 0.0 {
                self.line.push(self.ride.u as f32);
            }
        }
        if !self.ride.going() {
            self.stage = Stage::After(0.0);
        }
        ev
    }

    /// The round's mark, if it was someone's.
    fn keep(&mut self) {
        self.fresh = None;
        let Some(p) = self.player else {
            return;
        };
        self.marks.push(Mark {
            player: p,
            time: self.ride.time,
            line: self.line.clone(),
        });
        // the board keeps the last dozen rounds
        if self.marks.len() > 12 {
            self.marks.remove(0);
        }
        self.fresh = Some(self.marks.len() - 1);
    }

    /// The marks as saved (`Toy::save`), and given back (garbage leaves them as they are).
    pub fn save(&self) -> String {
        // (JSON has no NaN: a non-finite number would be written as null, and the whole save refused)
        let marks: Vec<Mark> = self
            .marks
            .iter()
            .map(|m| Mark {
                player: m.player,
                time: m.time.filter(|t| t.is_finite()),
                line: m
                    .line
                    .iter()
                    .map(|u| if u.is_finite() { *u } else { 0.0 })
                    .collect(),
            })
            .collect();
        serde_json::to_string(&(&marks, self.next)).unwrap_or_default()
    }

    pub fn restore(&mut self, s: &str) {
        if let Ok((marks, next)) = serde_json::from_str::<(Vec<Mark>, u8)>(s) {
            self.marks = marks
                .into_iter()
                .filter(|m| {
                    (m.player as usize) < PLAYERS
                        && m.time.is_none_or(|t| t.is_finite() && t > 0.0 && t < 1e4)
                        && m.line.len() <= LINE_N
                        && m.line.iter().all(|u| u.is_finite() && u.abs() < 10.0)
                })
                .take(12)
                .collect();
            self.next = next % PLAYERS as u8;
            self.fresh = None;
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

/// A mark's line at `s` (m across), between its samples.
pub fn line_at(line: &[f32], s: f64) -> Option<f64> {
    let f = s / LINE_EVERY;
    if f < 0.0 || line.len() < 2 {
        return None;
    }
    let i = f.floor() as usize;
    if i + 1 >= line.len() {
        return None;
    }
    let k = (f - i as f64) as f32;
    Some((line[i] + (line[i + 1] - line[i]) * k) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(g: [f64; 3]) -> Input {
        Input {
            gravity: Some(g),
            ..Input::default()
        }
    }

    #[test]
    fn a_phone_held_its_own_way_neither_starts_nor_leans_a_round() {
        let c = Course::new();
        let mut game = Game::new();
        // tipped back, then laid flat slowly over five seconds while the toy rides: no round of ours
        for k in 0..600 {
            let f = (k as f64 / 300.0).min(1.0);
            let g = [0.0, -0.57 * (1.0 - f), -0.82 - 0.18 * f];
            game.update(&c, &input(g), 1.0 / 60.0);
        }
        assert!(game.player.is_none(), "a slow change took over");
        // a plain lean takes over, and once the rider is on, the rest is how the phone is held
        let lean = [0.3, 0.0, -0.95];
        for _ in 0..240 {
            game.update(&c, &input(lean), 1.0 / 60.0);
        }
        assert!(game.player.is_some());
        let back = [0.0, 0.0, -1.0];
        for _ in 0..30 {
            game.update(&c, &input(back), 1.0 / 60.0);
        }
        assert!(game.hands.rake < 0.5, "rake {}", game.hands.rake);
    }

    #[test]
    fn the_board_waits_for_a_plain_move() {
        let c = Course::new();
        let mut game = Game::new();
        game.update(&c, &input([0.0, -0.57, -0.82]), 1.0 / 60.0);
        game.stage = Stage::Board(0.0);
        // held another way for good: the board follows it and doesn't start
        for _ in 0..300 {
            game.update(&c, &input([0.0, -0.2, -0.98]), 1.0 / 60.0);
        }
        assert!(matches!(game.stage, Stage::Board(_)));
        game.update(&c, &input([0.35, -0.2, -0.92]), 0.1);
        assert!(matches!(game.stage, Stage::Ride));
    }

    #[test]
    fn raking_hard_all_the_way_still_reaches_the_finish_or_slides_on() {
        let c = Course::new();
        let mut r = Ride::new();
        let h = Hands {
            lean: 0.0,
            rake: 1.0,
        };
        for _ in 0..(240 * 200) {
            r.step(&c, 1.0 / 240.0, h);
            if !r.going() {
                break;
            }
        }
        assert!(r.time.is_some() || r.out.is_some(), "stalled at {} m", r.s);
    }

    #[test]
    fn a_tap_answers_at_once_and_a_held_middle_rakes() {
        let c = Course::new();
        let mut game = Game::new();
        let tap = Input {
            touched: Some(-0.6),
            ..Input::default()
        };
        game.update(&c, &tap, 1.0 / 60.0);
        assert!(game.player.is_some(), "a tap takes the round");
        assert!(game.hands.lean < -0.5, "lean {}", game.hands.lean);
        // a moment later, the finger long gone, the lean has let go
        for _ in 0..60 {
            game.update(&c, &Input::default(), 1.0 / 60.0);
        }
        assert_eq!(game.hands.lean, 0.0);
        let hold = Input {
            finger: Some(Finger {
                side: 0.0,
                pull: 0.0,
            }),
            ..Input::default()
        };
        game.update(&c, &hold, 1.0 / 60.0);
        assert_eq!(game.hands.rake, 1.0);
    }

    #[test]
    fn a_save_with_a_nan_still_restores() {
        let mut game = Game::new();
        game.marks.push(Mark {
            player: 1,
            time: Some(52.0),
            line: vec![0.0, f32::NAN, 0.1],
        });
        let s = game.save();
        let mut back = Game::new();
        back.restore(&s);
        assert_eq!(back.marks.len(), 1);
    }
}
