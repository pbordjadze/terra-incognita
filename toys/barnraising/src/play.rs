//! The game between phones (`toy_kit::together`). The keeper (alone, or the lowest seat) runs the frame on
//! the game's fixed step (`game::STEP`) and says it ten times a second and whenever something happens
//! (`net::State`): everything the steps need, at its step count, and the last things that happened, each
//! numbered. Every other phone takes that word on and runs on from it by the same steps to where the
//! keeper's clock is now (asked now and then, the quickest trip there and back halved: `Msg::Ping`), so the bent stands at the same angle on every phone at
//! the same step; and what happened (a heave, a peg, a bind, a slip, the bell) is shown and sounded from the
//! keeper's list, never from this phone's own steps, so every phone shows the same things. Only the call
//! is each phone's own: it is the step clock's, and a crew heaves to the call it hears.
//!
//! A phone shows its own heave and peg at once and keeps them on top of the keeper's word until the keeper
//! says they are in (`State::a`, the pegs). Who is here, and since when, is kept for the pictures (`Crew`):
//! a friend arrives up the lane in a buggy and leaves the same way, and the neighbours take their side
//! meanwhile. Nothing here waits for anyone.

use crate::game::{side_of, Ev, Game, Rules, NEIGHBOURS, NONE, SEATS, STEP};
use crate::net::{self, Msg, State, MOST_EVENTS};
use std::collections::VecDeque;
use toy_kit::together::{Line, News};

/// How often the keeper says the frame (seconds), and how soon again when something happened.
const SAY: f64 = 0.1;
const SAY_SOON: f64 = 0.04;
/// The most crews drawn coming and going.
const MOST_CREWS: usize = 12;
/// The most steps a phone runs in one frame (a long stall catches up over a few).
const MOST_STEPS: u32 = 40;
/// Steps on from a friend's heave to its lift (a trip to the keeper and back, and the keeper's own wait).
pub const AHEAD: u64 = 26;
/// How often a follower asks the keeper's clock (seconds): often until it has a good answer, then now and
/// then, as trips change.
const ASK_SOON: f64 = 0.25;
const ASK: f64 = 1.0;
/// How fast an old answer about the clock is trusted less (seconds of trip a second of age).
const STALE: f64 = 0.004;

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
    /// the seats playing as the game counts them, lowest first (the keeper's word on a follower)
    pub crews: Vec<u8>,
    /// the seats this phone's line says are here
    here: Vec<u8>,
    /// this phone's seat
    pub me: u8,
    /// crews here or lately gone, for the buggies
    pub yard: Vec<Crew>,
    seq: u32,
    /// my heaves the keeper hasn't said are in: (seq, the step its lift begins, side, lift)
    pending: Vec<(u32, u64, u8, f32)>,
    /// my pegs the keeper hasn't said are in: (day, bent, peg)
    pend_pegs: Vec<(u32, u8, u8)>,
    /// (keeper) each seat's last heave given
    acks: [u32; SEATS],
    said: f64,
    /// (keeper) happenings since the last word
    fresh: bool,
    together: bool,
    keeping: bool,
    /// (keeper) the step's leftover seconds
    acc: f64,
    /// (follower) the keeper's step count as of this phone's time
    base: Option<(u64, f64)>,
    /// (follower) the keeper's clock: this phone's seconds less the keeper's step times `STEP`, from the
    /// quickest trip lately; the trip's seconds; when it was heard
    sync: Option<(f64, f64, f64)>,
    asked: f64,
    /// what to show and sound this frame
    shown: Vec<Ev>,
    /// the keeper's numbered happenings, the newest last; the last number shown
    log: VecDeque<[u32; 4]>,
    next_id: u32,
    seen: Option<u32>,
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
            here: vec![0],
            me: 0,
            yard: vec![Crew {
                seat: 0,
                came: -100.0,
                went: None,
            }],
            seq: 0,
            pending: Vec::with_capacity(16),
            pend_pegs: Vec::with_capacity(8),
            acks: [0; SEATS],
            said: -1.0,
            fresh: false,
            together: false,
            keeping: true,
            acc: 0.0,
            base: None,
            sync: None,
            asked: -1.0,
            shown: Vec::with_capacity(64),
            log: VecDeque::with_capacity(MOST_EVENTS + 1),
            next_id: 1,
            seen: None,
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
        let (me, crews) = Play::seats(line, with, self.me);
        if me != self.me {
            // a new seat: my crew is that seat's now (it doesn't drive away)
            let was = self.me;
            self.yard.retain(|c| c.seat != was);
        }
        if me != self.me || with != self.together {
            // a new seat, or alone again: my own crew stays in the yard under its new colour
            for c in &mut self.yard {
                if c.went.is_none() && !crews.contains(&c.seat) {
                    c.went = Some(t);
                }
            }
            self.pending.clear();
            self.pend_pegs.clear();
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
        self.here = crews;
    }

    /// My seat and the seats playing, lowest first.
    fn seats(line: &Line, with: bool, was: u8) -> (u8, Vec<u8>) {
        let me = if with {
            line.me().and_then(Play::seat).unwrap_or(0)
        } else {
            // alone: the seat I had, so my crew keeps its colour and its side
            was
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

    /// The side my crew holds.
    pub fn my_side(&self) -> u8 {
        side_of(self.me, &self.crews)
    }

    /// What happened since the last frame, to be shown and heard.
    pub fn take_events(&mut self) -> std::vec::Drain<'_, Ev> {
        self.shown.drain(..)
    }

    /// The game run on by `dt`, with what the others said.
    pub fn update(&mut self, line: &mut Line, t: f64, dt: f64) {
        self.t = t;
        self.who(line, t);
        let keeper = line.keeper();
        if keeper != self.keeping {
            self.keeping = keeper;
            self.acc = 0.0;
            self.base = None;
            self.sync = None;
            self.asked = -1.0;
            self.log.clear();
            self.next_id = self.seen.map_or(1, |s| s.wrapping_add(1));
            self.acks = [0; SEATS];
        }
        if keeper {
            self.crews.clone_from(&self.here);
        }
        self.game.follow = !keeper;
        self.read(line, keeper, t);
        if keeper {
            self.acc += if dt.is_finite() {
                dt.clamp(0.0, 0.25)
            } else {
                0.0
            };
            let mut k = 0;
            while self.acc >= STEP && k < MOST_STEPS {
                self.acc -= STEP;
                self.game.tick(&self.crews, self.rules);
                self.collect();
                k += 1;
            }
            self.acc = self.acc.min(STEP * 4.0);
            self.say(line, t);
        } else {
            self.ask_clock(line, t);
            self.run_on(t);
        }
    }

    /// (follower) Asks the keeper's clock, when due.
    fn ask_clock(&mut self, line: &mut Line, t: f64) {
        if !line.with_friends() {
            return;
        }
        let every = if self.sync.is_some_and(|s| s.1 < 0.5) {
            ASK
        } else {
            ASK_SOON
        };
        if self.asked < 0.0 || t - self.asked >= every || t < self.asked {
            self.asked = t;
            line.send(net::text(&Msg::Ping { s: t }));
        }
    }

    /// (follower) The keeper's answer: where its clock was when my question reached it.
    fn heard_clock(&mut self, s: f64, n: f64, t: f64) {
        let trip = t - s;
        if !(0.0..2.0).contains(&trip) {
            return;
        }
        let worse = |c: (f64, f64, f64)| c.1 + (t - c.2).max(0.0) * STALE;
        if self.sync.is_none_or(|c| trip <= worse(c)) {
            self.sync = Some((s + trip * 0.5 - n * STEP, trip, t));
        }
    }

    /// What the others said.
    fn read(&mut self, line: &mut Line, keeper: bool, t: f64) {
        for m in line.take() {
            let Some(from) = Play::seat(m.from) else {
                continue;
            };
            if from == self.me {
                continue;
            }
            match net::parse(&m.text) {
                Some(Msg::Heave { c, d, a, q }) if keeper => self.friend_heave(from, c, d, a, q),
                Some(Msg::Peg { y, b, i, .. }) if keeper => {
                    if y == self.game.day && b == self.game.bent {
                        self.game.peg(from, usize::from(i));
                    }
                    self.collect();
                }
                Some(Msg::Rules { r }) if keeper => self.rules = net::rules_of(r),
                Some(Msg::Ping { s }) if keeper => {
                    let n = self.game.total as f64 + self.acc / STEP;
                    line.send(net::text(&Msg::Pong { to: from, s, n }));
                }
                // the keeper's word, from the keeper alone
                Some(m) if !keeper && Some(from) == line.here().iter().copied().min() => {
                    self.keepers_word(m, t);
                }
                _ => {}
            }
        }
    }

    /// (follower) The keeper's answer about its clock, or its word on the frame.
    fn keepers_word(&mut self, m: Msg, t: f64) {
        match m {
            Msg::Pong { to, s, n } if to == self.me => self.heard_clock(s, n, t),
            Msg::State(s) => self.adopt(&s, t),
            _ => {}
        }
    }

    /// (keeper) A friend's heave: heard and decided, given or not, so the friend stops adding it on top.
    fn friend_heave(&mut self, from: u8, c: i64, d: f32, a: u64, q: u32) {
        self.game.heave_at(from, c, d, &self.crews, self.rules, a);
        let ack = &mut self.acks[usize::from(from)];
        if q.wrapping_sub(*ack) < 1 << 30 {
            *ack = q;
        }
        self.collect();
    }

    /// (keeper) The step's happenings: shown here, and numbered for the others (but the call).
    fn collect(&mut self) {
        for e in self.game.events.drain(..) {
            if let Some(k) = net::code(&e) {
                if self.log.len() >= MOST_EVENTS {
                    self.log.pop_front();
                }
                self.log.push_back([self.next_id, k[0], k[1], k[2]]);
                self.seen = Some(self.next_id);
                self.next_id = self.next_id.wrapping_add(1);
                self.fresh = true;
            }
            if self.shown.len() < 64 {
                self.shown.push(e);
            }
        }
    }

    /// (keeper) The word on the frame, when it is due.
    fn say(&mut self, line: &mut Line, t: f64) {
        if !line.with_friends() {
            self.said = -1.0;
            self.fresh = false;
            return;
        }
        let due = self.said < 0.0
            || t - self.said >= SAY
            || t < self.said
            || (self.fresh && t - self.said >= SAY_SOON);
        if due {
            self.said = t;
            self.fresh = false;
            line.send(net::text(&Msg::State(self.state())));
        }
    }

    /// (follower) Runs on from the keeper's last word to the keeper's step now, as this phone knows it;
    /// of its own steps' happenings it keeps only the call.
    fn run_on(&mut self, t: f64) {
        let Some((n0, t0)) = self.base else {
            return;
        };
        // the keeper's step now: by its clock where it has answered (a word's trip on from when it was
        // said), else as of the word's arrival; never far from the words it has sent
        let heard = n0 as f64 + (t - t0).max(0.0) / STEP;
        let now = self.sync.map_or(heard, |c| {
            ((t - c.0) / STEP).clamp(heard - 30.0, heard + 60.0)
        });
        let want = now.max(0.0) as u64;
        let mut k = 0;
        while self.game.total < want && k < MOST_STEPS {
            self.game.tick(&self.crews, self.rules);
            for e in self.game.events.drain(..) {
                if matches!(e, Ev::Call(_)) && self.shown.len() < 64 {
                    self.shown.push(e);
                }
            }
            k += 1;
        }
    }

    /// (follower) The keeper's word taken on: the frame as it was at its step, my own heaves and pegs not yet
    /// in it put back on top, the steps run on to now, and what happened that this phone hasn't shown.
    fn adopt(&mut self, s: &State, t: f64) {
        // the keeper's clock as this phone knows it: a word that comes sooner than expected moves it on;
        // a later one (a slower trip) only eases it back, so the picture never jumps back
        let now = |b: (u64, f64)| b.0 as f64 + (t - b.1) / STEP;
        self.base = match self.base {
            Some(b) if (now(b) - s.total as f64).abs() < 120.0 => {
                if (s.total as f64) > now(b) {
                    Some((s.total, t))
                } else {
                    let ease = (now(b) - s.total as f64) * 0.1;
                    Some((b.0, b.1 + ease * STEP))
                }
            }
            _ => Some((s.total, t)),
        };
        let day_was = (self.game.day, self.game.bent);
        self.game.adopt(s);
        self.game.events.clear();
        self.rules = net::rules_of(s.r);
        self.crews.clone_from(&s.w);
        let done = s.a[usize::from(self.me)];
        // (one the keeper is well past the start of and hasn't answered was lost on the way)
        self.pending
            .retain(|&(q, at, ..)| q > done && done.wrapping_add(64) > q && at + 30 > s.total);
        for &(_, at, side, lift) in &self.pending {
            self.game.nudge(at, side, lift);
        }
        let g = &mut self.game;
        self.pend_pegs.retain(|&(y, b, i)| {
            y == g.day && b == g.bent && matches!(g.pegs[usize::from(i)], NONE | NEIGHBOURS)
        });
        for &(_, _, i) in &self.pend_pegs {
            g.pegs[usize::from(i)] = self.me;
        }
        if day_was != (self.game.day, self.game.bent) {
            self.pend_pegs.clear();
        }
        self.heard(s);
        self.run_on(t);
    }

    /// (follower) The keeper's happenings not yet shown here, but my own heaves and pegs, shown as I made
    /// them.
    fn heard(&mut self, s: &State) {
        let Some(seen) = self.seen else {
            // just come: only what happens from now on
            self.seen = s.e.iter().map(|e| e[0]).max().or(Some(0));
            return;
        };
        let mut newest = seen;
        for e in &s.e {
            let ahead = e[0].wrapping_sub(seen);
            if ahead == 0 || ahead > 1 << 30 {
                continue;
            }
            if e[0].wrapping_sub(newest) < 1 << 30 {
                newest = e[0];
            }
            let Some(ev) = net::decode([e[1], e[2], e[3]]) else {
                continue;
            };
            let mine = match ev {
                Ev::Heave { by, .. } | Ev::Peg { by, .. } => by == self.me,
                _ => false,
            };
            if !mine && self.shown.len() < 64 {
                self.shown.push(ev);
            }
        }
        self.seen = Some(newest);
    }

    fn state(&self) -> State {
        let mut s = self.game.state();
        s.a = self.acks;
        s.r = net::rules_code(self.rules);
        s.w.clone_from(&self.crews);
        s.e = self.log.iter().copied().collect();
        s
    }

    /// A rule switched here: every phone plays by the keeper's.
    pub fn set_rules(&mut self, line: &mut Line, r: Rules) {
        self.rules = r;
        if line.with_friends() && !line.keeper() {
            line.send(net::text(&Msg::Rules {
                r: net::rules_code(r),
            }));
        }
    }

    /// My crew heaves now (a touch). Whether it was taken, and whether it came with the call.
    pub fn heave(&mut self, line: &mut Line) -> Option<bool> {
        let (c, d) = Game::call_near(self.game.clock);
        if !self.game.can_heave(self.me, c) {
            return None;
        }
        let side = self.my_side();
        // a friend's heave begins far enough on for the word to reach the keeper first
        let at = self.game.total
            + if line.keeper() {
                crate::game::DELAY
            } else {
                AHEAD
            };
        let lift = self
            .game
            .heave_at(self.me, c, d, &self.crews, self.rules, at);
        if lift <= 0.0 {
            return None;
        }
        if line.keeper() {
            self.collect();
        } else {
            // shown at once; a bind it brings is the keeper's to say
            for e in self.game.events.drain(..) {
                if matches!(e, Ev::Heave { .. }) && self.shown.len() < 64 {
                    self.shown.push(e);
                }
            }
        }
        if line.with_friends() {
            self.seq = self.seq.wrapping_add(1);
            if !line.keeper() && self.pending.len() < 16 {
                self.pending.push((self.seq, at, side, lift));
            }
            line.send(net::text(&Msg::Heave {
                c,
                d,
                a: at,
                q: self.seq,
            }));
        }
        Some(Game::lift(d, self.rules).1)
    }

    /// My crew drives peg `i` (a touch). Whether it was driven.
    pub fn peg(&mut self, line: &mut Line, i: usize) -> bool {
        if self.game.pegs.get(i) != Some(&NONE) || !self.game.peg(self.me, i) {
            return false;
        }
        if line.keeper() {
            self.collect();
        } else {
            self.shown.append(&mut self.game.events);
            if self.pend_pegs.len() < 8 {
                self.pend_pegs
                    .push((self.game.day, self.game.bent, i as u8));
            }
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
