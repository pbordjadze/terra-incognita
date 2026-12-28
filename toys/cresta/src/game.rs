//! The rounds: one ride down the run is a round. Whoever holds the phone rides; the next round is the next
//! player's, told apart by the colour of the sand their toboggan is drawn in, and each round's time (or its
//! flight out at Shuttlecock) stays as a mark on the board at the finish. Left alone, a rider who knows the
//! run rides (`run::pilot`), and leaves no mark.
//!
//! The phone is the rider's body: rolled to a side it leans that way; its top pulled back toward you it
//! drags the rakes. Both are measured from how the phone was held when the round started (people hold a
//! phone tipped well back, not flat), and that rest eases slowly after, so a long hold doesn't drift.
//! A finger does the same: dragged sideways it leans, pulled down it rakes.

use crate::run::{pilot, Course, Events, Hands, Ride, LENGTH};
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
/// A finger's drag that leans or rakes fully (points).
const FINGER: f64 = 60.0;
/// A roll (the sine of it) that leans fully, and a pull back (radians) past a small rest that rakes fully.
const ROLL: f64 = 0.2;
const PULL_REST: f64 = 0.06;
const PULL: f64 = 0.2;
/// How long after the round is over before the board (s): a finish, a flight into the hay.
const AFTER_FINISH: f64 = 1.2;
pub const AFTER_OUT: f64 = 4.2;
/// The board left alone this long, and the toy rides a round of its own (s).
const IDLE: f64 = 10.0;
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

/// What the reader gives this frame: the phone's tilt, and a finger's drag from where it came down.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub gravity: Option<[f64; 3]>,
    pub drag: Option<[f64; 2]>,
    /// a finger came down since the last frame
    pub touched: bool,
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
    /// the phone at rest: as held when the round started, eased slowly after
    rest: Option<[f64; 3]>,
    /// the phone eased quickly (the board's sense of how it is held now)
    held: Option<[f64; 3]>,
    pub hands: Hands,
    /// a round's mark just made (for the board to write)
    pub fresh: Option<usize>,
    acc: f64,
}

fn pitch(g: [f64; 3]) -> f64 {
    (-g[1]).atan2(-g[2])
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
            held: None,
            hands: Hands::default(),
            fresh: None,
            acc: 0.0,
        }
    }

    /// The hands the reader gives: the phone's lean and pull from its rest, and a finger's drag.
    fn read(&self, i: &Input) -> Hands {
        let mut h = Hands::default();
        if let (Some(g), Some(r)) = (i.gravity, self.rest) {
            h.lean = (g[0] - r[0]) / ROLL;
            h.rake = (pitch(g) - pitch(r) - PULL_REST) / PULL;
        }
        if let Some(d) = i.drag {
            h.lean += d[0] / FINGER;
            h.rake = h.rake.max(d[1] / FINGER);
        }
        Hands {
            lean: h.lean.clamp(-1.0, 1.0),
            rake: h.rake.clamp(0.0, 1.0),
        }
    }

    /// Whether the reader is plainly doing something: a finger down, or the phone leant or pulled well
    /// past its rest.
    fn acting(&self, i: &Input, h: Hands) -> bool {
        i.touched || i.drag.is_some() || h.lean.abs() > 0.4 || h.rake > 0.4
    }

    /// A new round from Top: `player`'s, or the toy's own. The rest is how the phone was held before.
    pub fn start(&mut self, player: Option<u8>) {
        self.ride = Ride::new();
        self.stage = Stage::Ride;
        self.player = player;
        if let Some(p) = player {
            self.next = (p + 1) % PLAYERS as u8;
        }
        self.line.clear();
        self.rest = self.held;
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
        if let Some(g) = i.gravity {
            ease(&mut self.held, g, 1.0 - (-dt / 0.6).exp());
            if self.rest.is_none() {
                self.rest = Some(g);
            }
        }
        let h = self.read(i);
        let acting = self.acting(i, h);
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
                if let (Some(g), Some(_)) = (i.gravity, self.player) {
                    // the rest follows the phone over about twenty seconds
                    ease(&mut self.rest, g, 1.0 - (-dt / 20.0).exp());
                }
                self.hands = if self.player.is_some() {
                    h
                } else {
                    pilot(c, &self.ride)
                };
                ev = self.ride_on(c, dt);
            }
            Stage::After(a) => {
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
        serde_json::to_string(&(&self.marks, self.next)).unwrap_or_default()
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
