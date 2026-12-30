//! The game between phones (`toy_kit::together`). The keeper (alone, or the lowest seat) runs the frame and
//! says it five times a second (`net::State`); every other phone runs the same rules between those words and
//! takes each one on, so the bent stands at the same angle on every phone. Each phone says its own crew's
//! heaves and pegs as they happen: the keeper gives them, the rest show them and sound them in that crew's
//! colour and voice. A phone shows its own heave at once and keeps it on top of the keeper's word until the
//! keeper says it is in (`State::a`).
//!
//! Who is here, and since when, is kept for the pictures (`Crew`): a friend arrives up the lane in a buggy
//! and leaves the same way, and the neighbours take their side meanwhile. Nothing here waits for anyone.

use crate::game::{side_of, Ev, Game, Rules, Stage, NONE, SEATS};
use crate::net::{self, Msg, State};
use toy_kit::together::{Line, News};

/// How often the keeper says the frame (seconds).
const SAY: f64 = 0.2;
/// The most crews drawn coming and going.
const MOST_CREWS: usize = 12;

/// A crew in the yard: its seat, when it came and when it went.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crew {
    pub seat: u8,
    pub came: f64,
    pub went: Option<f64>,
}

pub struct Play {
    pub game: Game,
    pub rules: Rules,
    /// the seats playing, lowest first (alone: just this phone's)
    pub crews: Vec<u8>,
    /// this phone's seat
    pub me: u8,
    /// crews here or lately gone, for the buggies
    pub yard: Vec<Crew>,
    seq: u32,
    /// my heaves the keeper hasn't said are in: (seq, side, lift)
    pending: Vec<(u32, u8, f32)>,
    /// (keeper) each seat's last heave given
    acks: [u32; SEATS],
    said: f64,
    said_stage: Stage,
    together: bool,
    t: f64,
}

impl Default for Play {
    fn default() -> Play {
        Play::new()
    }
}

impl Play {
    pub fn new() -> Play {
        Play {
            game: Game::new(),
            rules: Rules::default(),
            crews: vec![0],
            me: 0,
            yard: vec![Crew {
                seat: 0,
                came: -100.0,
                went: None,
            }],
            seq: 0,
            pending: Vec::with_capacity(16),
            acks: [0; SEATS],
            said: -1.0,
            said_stage: Stage::Raise,
            together: false,
            t: 0.0,
        }
    }

    fn seat(s: u8) -> Option<u8> {
        (usize::from(s) < SEATS).then_some(s)
    }

    /// Whose crews are here, and the yard's comings and goings.
    fn who(&mut self, line: &mut Line, t: f64) {
        for n in line.take_news() {
            match n {
                News::Came(s) => {
                    if let Some(s) = Play::seat(s) {
                        self.arrive(s, t);
                    }
                }
                News::Went(s) => self.leave(s, t),
                News::Joined(_) | News::Parted => {}
            }
        }
        let with = line.with_friends();
        let (me, crews) = Play::seats(line, with);
        if me != self.me || with != self.together {
            // a new seat, or alone again: my own crew stays in the yard under its new colour
            for c in &mut self.yard {
                if c.went.is_none() && !crews.contains(&c.seat) {
                    c.went = Some(t);
                }
            }
            self.pending.clear();
        }
        for &s in &crews {
            if !self.yard.iter().any(|c| c.seat == s && c.went.is_none()) {
                // my own crew is already in the yard; a friend's comes up the lane
                let came = if s == me { t - 100.0 } else { t };
                self.yard.push(Crew {
                    seat: s,
                    came,
                    went: None,
                });
            }
        }
        for c in &mut self.yard {
            if c.went.is_none() && !crews.contains(&c.seat) {
                c.went = Some(t);
            }
        }
        self.yard.retain(|c| c.went.is_none_or(|w| t - w < 14.0));
        while self.yard.len() > MOST_CREWS {
            self.yard.remove(0);
        }
        self.me = me;
        self.together = with;
        self.crews = crews;
    }

    /// My seat and the seats playing, lowest first.
    fn seats(line: &Line, with: bool) -> (u8, Vec<u8>) {
        let me = if with {
            line.me().and_then(Play::seat).unwrap_or(0)
        } else {
            0
        };
        let mut crews: Vec<u8> = if with {
            line.here().iter().copied().filter_map(Play::seat).collect()
        } else {
            vec![me]
        };
        if !crews.contains(&me) {
            crews.push(me);
        }
        crews.sort_unstable();
        crews.dedup();
        (me, crews)
    }

    fn arrive(&mut self, s: u8, t: f64) {
        if !self.yard.iter().any(|c| c.seat == s && c.went.is_none()) {
            self.yard.push(Crew {
                seat: s,
                came: t,
                went: None,
            });
        }
    }

    fn leave(&mut self, s: u8, t: f64) {
        for c in &mut self.yard {
            if c.seat == s && c.went.is_none() {
                c.went = Some(t);
            }
        }
    }

    pub fn keeper(&self, line: &Line) -> bool {
        line.keeper()
    }

    /// The side my crew holds.
    pub fn my_side(&self) -> u8 {
        side_of(self.me, &self.crews)
    }

    /// The game run on by `dt`, with what the others said.
    pub fn update(&mut self, line: &mut Line, t: f64, dt: f64) {
        self.t = t;
        self.who(line, t);
        let keeper = line.keeper();
        for m in line.take() {
            let Some(from) = Play::seat(m.from) else {
                continue;
            };
            if from == self.me {
                continue;
            }
            match net::parse(&m.text) {
                Some(Msg::Heave { c, d, q }) => self.heard_heave(from, c, d, q, keeper),
                Some(Msg::Peg { y, b, i, .. }) => {
                    if y == self.game.day && b == self.game.bent {
                        self.game.peg(from, usize::from(i));
                    }
                }
                Some(Msg::State(s)) => {
                    let lowest = line.here().iter().copied().min();
                    if !keeper && Some(from) == lowest {
                        self.adopt(&s);
                    }
                }
                None => {}
            }
        }
        self.game.step(dt, &self.crews, self.rules);
        if keeper && line.with_friends() {
            let st = self.game.stage;
            if t - self.said >= SAY || st != self.said_stage || self.said < 0.0 {
                self.said = t;
                self.said_stage = st;
                line.send(net::text(&Msg::State(self.state())));
            }
        } else {
            self.said = -1.0;
        }
    }

    fn heard_heave(&mut self, from: u8, c: i64, d: f32, q: u32, keeper: bool) {
        if keeper {
            let lift = self.game.heave(from, c, d, &self.crews, self.rules);
            if lift > 0.0 {
                self.acks[usize::from(from)] = q;
            }
        } else if self.game.stage == Stage::Raise {
            // shown and heard here; the keeper's word brings the lift
            let side = side_of(from, &self.crews);
            let (_, good) = Game::lift(d, self.rules);
            self.game.note(Ev::Heave {
                by: from,
                side,
                good,
                lift: 0.0,
            });
        }
    }

    fn adopt(&mut self, s: &State) {
        self.game.adopt(s);
        let done = s.a[usize::from(self.me)];
        self.pending.retain(|&(q, ..)| q > done);
        for &(_, side, lift) in &self.pending {
            self.game.nudge(side, lift);
        }
        self.pending.retain(|&(q, ..)| done.wrapping_add(64) > q);
    }

    fn state(&self) -> State {
        let g = &self.game;
        let (push, _) = g.pushing();
        State {
            day: g.day,
            clock: g.clock,
            stage: g.stage.code(),
            since: g.since,
            bent: g.bent,
            th: g.th,
            push,
            pegs: g.pegs,
            slips: g.slips,
            done: g.done_at.unwrap_or(-1.0),
            best: g.best.unwrap_or(-1.0),
            a: self.acks,
        }
    }

    /// My crew heaves now (a touch). Whether it was taken, and whether it came with the call.
    pub fn heave(&mut self, line: &mut Line) -> Option<bool> {
        let (c, d) = Game::call_near(self.game.clock);
        if !self.game.can_heave(self.me, c) {
            return None;
        }
        let side = self.my_side();
        let lift = self.game.heave(self.me, c, d, &self.crews, self.rules);
        if lift <= 0.0 {
            return None;
        }
        if line.with_friends() {
            self.seq = self.seq.wrapping_add(1);
            if !line.keeper() && self.pending.len() < 16 {
                self.pending.push((self.seq, side, lift));
            }
            line.send(net::text(&Msg::Heave { c, d, q: self.seq }));
        }
        Some(Game::lift(d, self.rules).1)
    }

    /// My crew drives peg `i` (a touch). Whether it was driven.
    pub fn peg(&mut self, line: &mut Line, i: usize) -> bool {
        if self.game.pegs.get(i) != Some(&NONE) || !self.game.peg(self.me, i) {
            return false;
        }
        if line.with_friends() {
            self.seq = self.seq.wrapping_add(1);
            line.send(net::text(&Msg::Peg {
                y: self.game.day,
                b: self.game.bent,
                i: i as u8,
                q: self.seq,
            }));
        }
        true
    }
}
