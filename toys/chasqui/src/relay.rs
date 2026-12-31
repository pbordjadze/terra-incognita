//! The relay: one message carried from Cusco to Quito (or back) stage by stage, runner to runner.
//!
//! What the chroniclers say, and the game made of it (SOURCES.md):
//! - A stage was what a runner "podía correr con ligereza y aliento sin cansarse" (Garcilaso): running
//!   fast spends breath, jogging gets it back, a climb costs more. Hold to run, let go to breathe.
//! - The runner coming in "daba voces llegando a la vista de la choza, para que se apercibiese el que había
//!   de ir" (Garcilaso); Guaman Poma's runner carries a conch, the pututu, "para llamar". Called in time, the
//!   next runner is out on the road and running when you reach him; uncalled, he waits at the hut door.
//! - "En llegando donde le podían entender daba su recaudo, repitiéndolo dos, y tres, y cuatro veces, hasta
//!   que lo entendía": the words are given running side by side. Out of breath, words are changed (the
//!   quipu's cords stand for them here: a changed word is a tangled cord). Given standing at the door, as
//!   Garcilaso says a runner did when he wasn't understood, they arrive whole, but time is lost.
//! - Run out of breath on the road, a runner gasps and loses a word there and then (a cord tangles).
//! - A round is a day: the message should come in before the sun goes down.
//!
//! Every phone runs this. The keeper (the lowest seat, or you alone) decides what happens (`authority`):
//! the call heard, the words given, the stage passed on, the arrival. A runner's own phone moves it; the
//! others follow what it says (`net.rs`), and the road's own runners (`seat: None`) are moved here.

use crate::road::{Rng, Stage, LEN, STAGES};
use serde::{Deserialize, Serialize};

/// The rules, as switches.
pub const RULES: [&str; 3] = [
    "Runners tire",
    "The call gets the next runner ready",
    "Words need breath",
];
pub const TIRE: usize = 0;
pub const CALL: usize = 1;
pub const WORDS: usize = 2;

/// Speeds (figure heights a second): held, let go, and out of breath.
pub const SPRINT: f32 = 2.1;
pub const JOG: f32 = 1.0;
pub const WALK: f32 = 0.55;
/// How far a stride carries (a cycle is two steps).
pub const STRIDE: f32 = 1.15;
/// The call is heard by the next hut from this near.
pub const HEAR: f32 = 11.0;
/// Close enough to be understood.
pub const EAR: f32 = 0.95;
/// How far a called runner may run out before the giver reaches him (then he waits, looking back).
pub const RUN_OUT: f32 = 2.5;
/// The words given running, and standing.
pub const PASS_S: f32 = 1.5;
pub const PASS_STANDING_S: f32 = 2.4;
/// The arrival, held.
pub const ARRIVE_S: f32 = 7.5;
/// The day: sunrise as the round starts, sunset this many seconds on.
pub const DAY_S: f32 = 110.0;
/// The quipu's pendant cords (a word each here).
pub const CORDS: usize = 5;
/// What blowing the conch costs the giver.
const CONCH_BREATH: f32 = 0.06;
/// Rounds remembered (quipus hung at the arrival).
pub const TALLY: usize = 9;

/// One runner on the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Runner {
    /// Who runs it: a friend's (or your) seat, or None for the road's own runner.
    pub seat: Option<u8>,
    /// Along the stage, from the hut it left.
    pub x: f32,
    pub v: f32,
    /// 0 (spent) to 1.
    pub breath: f32,
    /// Out of breath: walking until the breath comes back to a quarter.
    pub spent: bool,
    /// The bridge's swing under him, and seconds left holding the rope after a stumble.
    pub sway: f32,
    pub stumble: f32,
    /// Held (running hard), as last known.
    pub hold: bool,
    /// The running cycle's phase (cycles).
    pub stride: f32,
    /// Has left the hut (a receiver).
    pub out: bool,
}

impl Runner {
    fn fresh(seat: Option<u8>, x: f32) -> Runner {
        Runner {
            seat,
            x,
            breath: 1.0,
            ..Runner::default()
        }
    }

    /// Moves the runner `dt` on the stage, held or not.
    fn run(&mut self, stage: &Stage, dt: f32, hold: bool, on: &[bool; 3]) {
        self.hold = hold;
        let slope = stage.slope(self.x);
        let want = if self.stumble > 0.0 {
            0.0
        } else if self.spent {
            WALK
        } else if hold {
            SPRINT
        } else {
            JOG
        };
        // a climb slows, a descent quickens
        let terrain = if slope > 0.0 {
            1.0 - (slope * 1.1).min(0.5)
        } else {
            1.0 + (-slope * 0.5).min(0.3)
        };
        let want = want * terrain;
        let rate = if want > self.v { 2.6 } else { 4.0 };
        self.v += (want - self.v).clamp(-rate * dt, rate * dt);
        self.breathe(dt, slope, on);
        self.bridge(stage, dt);
        self.x += self.v * dt;
        self.stride = (self.stride + self.v * dt / STRIDE).fract();
    }

    fn breathe(&mut self, dt: f32, slope: f32, on: &[bool; 3]) {
        if !on[TIRE] {
            self.breath = (self.breath + 0.5 * dt).min(1.0);
            self.spent = false;
            return;
        }
        // (running hard spends it; a jog, even quickened downhill, does not)
        if self.hold && self.v > JOG * 1.08 {
            let climb = 1.0 + 2.4 * slope.max(0.0);
            self.breath -= 0.12 * (self.v / SPRINT) * climb * dt;
        } else {
            let rest = if self.v < WALK * 1.1 { 0.17 } else { 0.10 };
            self.breath += rest * dt;
        }
        self.breath = self.breath.clamp(0.0, 1.0);
        if self.breath <= 0.0 {
            self.spent = true;
        } else if self.breath > 0.25 {
            self.spent = false;
        }
    }

    fn bridge(&mut self, stage: &Stage, dt: f32) {
        if stage.on_bridge(self.x) {
            self.sway += ((self.v - 1.2).max(0.0) * 1.5 - self.sway * 0.6) * dt;
        } else {
            self.sway -= self.sway * 1.5 * dt;
        }
        self.sway = self.sway.clamp(0.0, 1.5);
        if self.stumble > 0.0 {
            self.stumble = (self.stumble - dt).max(0.0);
        } else if self.sway > 1.0 {
            self.stumble = 1.2;
            self.v = 0.0;
            self.sway = 0.7;
        }
    }

    /// Walks to a stop (a runner who has given his words).
    fn rest(&mut self, dt: f32) {
        self.v += (0.0 - self.v).clamp(-1.6 * dt, 1.6 * dt);
        self.x += self.v * dt;
        self.stride = (self.stride + self.v * dt / STRIDE).fract();
        self.breath = (self.breath + 0.15 * dt).min(1.0);
        self.hold = false;
    }
}

/// Where the round is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    /// The giver running his stage.
    Run,
    /// The words given (running side by side, or `standing` at the door), `t` seconds in.
    Pass { t: f32, standing: bool },
    /// The message in, `t` seconds in.
    Arrive { t: f32 },
}

/// What happened this step, for the sound, the haptics and the pictures.
#[derive(Clone, Copy, Debug, Default)]
pub struct Happened {
    /// A conch blown, and by whom (seat or the road's); whether it was heard as the call.
    pub conch: Option<(Option<u8>, bool)>,
    pub pass: bool,
    pub passed: bool,
    pub words_lost: u8,
    /// A word changed on the road: the giver ran himself out of breath.
    pub knotted: u8,
    pub stumble: bool,
    pub arrive: bool,
    pub round: bool,
    /// Footfalls: the giver's, the receiver's (their seats with them).
    pub steps: [Option<Option<u8>>; 2],
}

impl Happened {
    /// What happened over two steps.
    pub fn and(mut self, o: Happened) -> Happened {
        self.conch = self.conch.or(o.conch);
        self.pass |= o.pass;
        self.passed |= o.passed;
        self.words_lost += o.words_lost;
        self.knotted += o.knotted;
        self.stumble |= o.stumble;
        self.arrive |= o.arrive;
        self.round |= o.round;
        for (a, b) in self.steps.iter_mut().zip(o.steps) {
            *a = a.or(b);
        }
        self
    }
}

/// The relay's own step (s): every phone steps it the same, whatever its frame rate.
pub const STEP: f32 = 1.0 / 60.0;

/// The round.
#[derive(Clone, Debug)]
pub struct Relay {
    pub round: u32,
    pub seed: u32,
    /// From Cusco (north) or back.
    pub north: bool,
    pub stage_i: usize,
    pub stage: Stage,
    pub phase: Phase,
    /// Seconds since sunrise.
    pub day: f32,
    pub giver: Runner,
    pub receiver: Runner,
    /// The runner who just gave his words, walking to a stop behind.
    pub resting: Option<Runner>,
    /// Whether the next hut heard the call.
    pub called: bool,
    /// The message: knots on each cord, and which words have been changed.
    pub knots: [u8; CORDS],
    pub changed: [bool; CORDS],
    /// Rounds done: bit 0 whole, bit 1 before sunset; the newest last.
    pub tally: Vec<u8>,
    pub on: [bool; 3],
    /// Bumped by every event the keeper decides (a follower takes a world only once).
    pub seq: u32,
    /// The seats here now, and yours (alone: 0).
    pub here: Vec<u8>,
    pub me: u8,
    /// Each seat's finger, as last known (yours now; a friend's as their phone last said).
    pub holds: [bool; 8],
}

/// Words changed when they are given on this breath.
pub fn words_lost(breath: f32) -> u8 {
    if breath >= 0.3 {
        0
    } else if breath >= 0.17 {
        1
    } else if breath >= 0.07 {
        2
    } else {
        3
    }
}

impl Relay {
    pub fn new(round: u32, seed: u32) -> Relay {
        let north = round.is_multiple_of(2);
        let mut r = Relay {
            round,
            seed,
            north,
            stage_i: 0,
            stage: Stage::new(seed as u64, 0, north),
            phase: Phase::Run,
            day: 0.0,
            giver: Runner::fresh(Some(0), 0.0),
            receiver: Runner::fresh(None, LEN),
            resting: None,
            called: false,
            knots: [1; CORDS],
            changed: [false; CORDS],
            tally: Vec::new(),
            on: [true; 3],
            seq: 0,
            here: vec![0],
            me: 0,
            holds: [false; 8],
        };
        r.tie();
        r
    }

    /// The message's knots, from the seed.
    fn tie(&mut self) {
        let mut g = Rng(self.seed as u64 ^ 0x51ab);
        for k in self.knots.iter_mut() {
            *k = 1 + (g.bits() % 7) as u8;
        }
        self.changed = [false; CORDS];
    }

    /// A new round (the way back, or on again), with the tally and switches kept.
    pub fn next_round(&mut self) {
        let mut g = Rng(self.seed as u64 ^ 0x77);
        let seed = (g.bits() & 0xffff_ffff) as u32;
        let giver = self.giver.seat;
        let holds = self.holds;
        let (tally, on, here, me, seq) = (
            std::mem::take(&mut self.tally),
            self.on,
            std::mem::take(&mut self.here),
            self.me,
            self.seq,
        );
        *self = Relay::new(self.round.wrapping_add(1) % 100_000, seed);
        self.tally = tally;
        self.on = on;
        self.here = here;
        self.me = me;
        self.holds = holds;
        self.seq = seq.wrapping_add(1);
        self.giver.seat = giver.filter(|s| self.here.contains(s)).or(Some(self.me));
        self.receiver.seat = self.next_seat(self.giver.seat);
    }

    /// Whether this round's last stage is being run (no hut after it: the city).
    pub fn last(&self) -> bool {
        self.stage_i + 1 >= STAGES
    }

    /// Who runs after `seat`: the next of the others here, in turn; None (the road's own) alone.
    pub fn next_seat(&self, seat: Option<u8>) -> Option<u8> {
        let others: Vec<u8> = self
            .here
            .iter()
            .copied()
            .filter(|s| Some(*s) != seat)
            .collect();
        if others.is_empty() {
            return None;
        }
        let after = seat.unwrap_or(0);
        others
            .iter()
            .copied()
            .find(|s| *s > after)
            .or(others.first().copied())
    }

    /// Who is here: slots of seats gone go to the road's own runners; a slot waiting for someone takes
    /// a newcomer. Returns whether a friend took a slot (they came) and whether one was left (they went).
    pub fn roster(&mut self, me: u8, here: &[u8]) -> (bool, bool) {
        let mut here: Vec<u8> = here.iter().copied().filter(|s| *s < 8).take(8).collect();
        here.sort_unstable();
        here.dedup();
        if here.is_empty() {
            here.push(me);
        }
        let was_mine = |s: Option<u8>| s == Some(self.me);
        let mut went = false;
        if self.me != me && here.first().is_some_and(|k| *k < me) {
            // you joined someone's room: their world comes with its first message; nothing here is yours yet
            self.giver.seat = None;
            self.receiver.seat = None;
            self.me = me;
        } else if self.me != me {
            // your seat changed (a room started, or left): your runners go with you
            if was_mine(self.giver.seat) {
                self.giver.seat = Some(me);
            }
            if was_mine(self.receiver.seat) {
                self.receiver.seat = Some(me);
            }
            self.me = me;
        }
        if self
            .resting
            .is_some_and(|r| r.seat.is_some_and(|s| !here.contains(&s)))
        {
            self.resting = None;
        }
        for r in [&mut self.giver, &mut self.receiver] {
            if r.seat.is_some_and(|s| !here.contains(&s)) {
                r.seat = None;
                went = true;
            }
        }
        for (s, h) in self.holds.iter_mut().enumerate() {
            *h &= here.contains(&(s as u8));
        }
        self.here = here;
        let mut came = false;
        if self.giver.seat.is_none() && self.here.len() == 1 && self.receiver.seat != Some(me) {
            // alone, the runner on the road is yours (unless he is bringing the words to you)
            self.giver.seat = Some(me);
        }
        if self.receiver.seat == self.giver.seat {
            // one runner each: the next hut's is the road's own until it's someone's turn
            self.receiver.seat = None;
        }
        if self.receiver.seat.is_none() && !self.last() && self.phase == Phase::Run {
            let next = self.next_seat(self.giver.seat);
            if next.is_some() {
                self.receiver.seat = next;
                came = true;
            }
        }
        (came, went)
    }

    /// The seats waiting their turn at the next hut (beyond the two running).
    pub fn waiting(&self) -> Vec<u8> {
        self.here
            .iter()
            .copied()
            .filter(|s| Some(*s) != self.giver.seat && Some(*s) != self.receiver.seat)
            .collect()
    }

    /// The conch, blown by `seat`. Returns whether it was heard as the call.
    pub fn conch(&mut self, seat: Option<u8>, x: f32) -> bool {
        let giver = seat == self.giver.seat && self.phase == Phase::Run;
        if giver {
            self.giver.breath =
                (self.giver.breath - CONCH_BREATH * self.on[TIRE] as u8 as f32).max(0.0);
        }
        let heard = giver && !self.last() && LEN - x.clamp(0.0, LEN) <= HEAR;
        if heard && !self.called {
            self.called = true;
            self.seq = self.seq.wrapping_add(1);
        }
        heard
    }

    /// One step: `hold` is your finger (your runner's, whichever it is); `authority` says whether this phone
    /// decides what happens (the keeper).
    pub fn step(&mut self, dt: f32, hold: bool, authority: bool) -> Happened {
        let dt = dt.clamp(0.0, 0.1);
        if let Some(h) = self.holds.get_mut(self.me as usize) {
            *h = hold;
        }
        let mut h = Happened::default();
        let before = [self.giver.stride, self.receiver.stride];
        match self.phase {
            Phase::Arrive { t } => {
                self.giver.rest(dt);
                let t = t + dt;
                self.phase = Phase::Arrive { t };
                if authority && t >= ARRIVE_S {
                    self.next_round();
                    h.round = true;
                }
                return h;
            }
            Phase::Run | Phase::Pass { .. } => self.day += dt,
        }
        let stumbled = self.giver.stumble;
        self.move_giver(dt, authority, &mut h);
        if self.giver.stumble > 0.0 && stumbled == 0.0 {
            h.stumble = true;
        }
        if !self.last() {
            self.move_receiver(dt);
            // never past the one he is bringing the words to (another phone's word on it may be late)
            if self.phase == Phase::Run {
                self.giver.x = self.giver.x.min(self.receiver.x - 0.35);
            }
        }
        if let Some(r) = self.resting.as_mut() {
            r.rest(dt);
            if r.x < self.giver.x - 6.0 || r.v <= 0.0 && self.giver.x - r.x > 4.0 {
                self.resting = None;
            }
        }
        match self.phase {
            Phase::Run if authority => self.maybe_pass(&mut h),
            Phase::Pass { t, standing } => self.passing(dt, t, standing, authority, &mut h),
            _ => {}
        }
        for (i, r) in [&self.giver, &self.receiver].iter().enumerate() {
            if r.v > 0.2 && (r.stride * 2.0).floor() != (before[i] * 2.0).floor() {
                h.steps[i] = Some(r.seat);
            }
        }
        h
    }

    /// The giver runs his stage: moved here if he is yours or the road's, carried on if a friend's.
    fn move_giver(&mut self, dt: f32, authority: bool, h: &mut Happened) {
        if self.phase != Phase::Run {
            return;
        }
        match self.giver.seat {
            Some(s) => {
                let hold = self.held(s);
                let was = self.giver.spent;
                self.giver.run(&self.stage, dt, hold, &self.on);
                if authority && !was && self.giver.spent && self.on[WORDS] {
                    // run out of breath, he gasps and a word goes from him: a cord tangles
                    h.knotted = self.change(1);
                    if h.knotted > 0 {
                        self.seq = self.seq.wrapping_add(1);
                    }
                }
            }
            None => {
                let ai = self.ai_hold();
                self.giver.run(&self.stage, dt, ai, &self.on);
                if authority && !self.called && self.ai_calls() {
                    h.conch = Some((None, self.conch(None, self.giver.x)));
                }
            }
        }
    }

    /// A frame's time `dt`, run in even steps (`owed` carries what is left over to the next frame), so
    /// phones at any frame rate run it alike.
    pub fn advance(&mut self, owed: &mut f32, dt: f32, hold: bool, authority: bool) -> Happened {
        *owed = (*owed + dt.max(0.0)).min(0.1);
        let mut h = Happened::default();
        while *owed >= STEP {
            *owed -= STEP;
            h = h.and(self.step(STEP, hold, authority));
        }
        h
    }

    /// The next runner: out when called (and the giver near), or by his own finger; never far ahead.
    fn move_receiver(&mut self, dt: f32) {
        let gap = self.receiver.x - self.giver.x;
        // someone's runner (yours or a friend's) goes by that one's finger; the road's by the call
        let mine = self.receiver.seat.is_some();
        let hold = self.receiver.seat.is_some_and(|s| self.held(s));
        let passing = matches!(
            self.phase,
            Phase::Pass {
                standing: false,
                ..
            }
        );
        let standing = matches!(self.phase, Phase::Pass { standing: true, .. });
        let go = if standing {
            false
        } else if passing || self.receiver.out {
            true
        } else if mine {
            hold
        } else {
            self.called && self.on[CALL] && gap < 2.6
        };
        if !go {
            self.receiver.rest(dt);
            return;
        }
        self.receiver.out = true;
        // ahead of the giver he goes easy, so the giver closes on him (a finger down, a jog), and only
        // walks once far out: he never stands, so the words are given running
        let far = self.receiver.x > LEN + RUN_OUT && !passing;
        let want = if passing {
            self.giver.v.max(JOG)
        } else if far {
            WALK * 0.6
        } else if mine && hold {
            JOG * 1.1
        } else {
            // easy, so the giver closes on him
            (self.giver.v * 0.5).max(WALK)
        };
        let rate = 2.4;
        let r = &mut self.receiver;
        r.v += (want - r.v).clamp(-rate * dt, rate * dt);
        r.x += r.v * dt;
        r.stride = (r.stride + r.v * dt / STRIDE).fract();
        if mine && self.on[TIRE] && r.v > JOG * 1.08 {
            r.breath = (r.breath - 0.08 * dt).max(0.05);
        } else {
            r.breath = (r.breath + 0.1 * dt).min(1.0);
        }
    }

    /// The road's own runner: hard downhill and on the last stretch while he has breath, easy up.
    fn ai_hold(&self) -> bool {
        let g = &self.giver;
        if self.stage.on_bridge(g.x + 0.5) {
            return false;
        }
        let near = LEN - g.x < 5.0;
        g.breath > 0.55 && self.stage.slope(g.x) < 0.08 || near && g.breath > 0.35
    }

    fn ai_calls(&self) -> bool {
        !self.last() && LEN - self.giver.x < HEAR * 0.75
    }

    /// The keeper: close enough to be understood, the words are given.
    fn maybe_pass(&mut self, h: &mut Happened) {
        let g = self.giver.x;
        if self.last() {
            if g >= LEN - 0.3 {
                self.arrive(h);
            }
            return;
        }
        let r = self.receiver.x;
        if g < r - EAR {
            return;
        }
        let standing = !self.receiver.out;
        let lost = if standing || !self.on[WORDS] {
            0
        } else {
            words_lost(self.giver.breath)
        };
        h.words_lost = self.change(lost);
        h.pass = true;
        self.phase = Phase::Pass { t: 0.0, standing };
        self.seq = self.seq.wrapping_add(1);
    }

    /// Changes `n` words not yet changed (which ones, the same on every phone).
    pub fn change(&mut self, n: u8) -> u8 {
        let mut g = Rng(self.seed as u64 ^ ((self.stage_i as u64 + 1) * 0x2545));
        let mut done = 0;
        for _ in 0..n {
            let free: Vec<usize> = (0..CORDS).filter(|c| !self.changed[*c]).collect();
            if free.is_empty() {
                break;
            }
            let c = free[(g.bits() % free.len() as u64) as usize];
            self.changed[c] = true;
            done += 1;
        }
        done
    }

    fn passing(&mut self, dt: f32, t: f32, standing: bool, authority: bool, h: &mut Happened) {
        let t = t + dt;
        self.phase = Phase::Pass { t, standing };
        if standing {
            self.giver.v = 0.0;
            self.giver.x = self.giver.x.min(self.receiver.x - 0.6);
        } else {
            // side by side: the giver keeps the receiver's pace, just behind him
            let aim = self.receiver.x - 0.35;
            self.giver.x += (aim - self.giver.x) * (dt * 3.0).min(1.0);
            self.giver.v = self.receiver.v;
            self.giver.stride = (self.giver.stride + self.giver.v * dt / STRIDE).fract();
        }
        let long = if standing { PASS_STANDING_S } else { PASS_S };
        if authority && t >= long {
            self.pass_on();
            h.passed = true;
        }
    }

    /// The stage is run: the receiver carries the message from his hut, which begins the next page.
    pub fn pass_on(&mut self) {
        let mut old = self.giver;
        old.x -= LEN;
        old.hold = false;
        let mut next = self.receiver;
        next.x -= LEN;
        next.out = true;
        if next.seat.is_none() {
            next.seat = self.next_seat(old.seat).or(Some(self.me));
            if self.here.len() == 1 {
                next.seat = Some(self.me);
            }
        }
        next.breath = next.breath.max(0.6);
        next.spent = false;
        self.resting = Some(old);
        self.giver = next;
        self.stage_i += 1;
        self.stage = Stage::new(self.seed as u64, self.stage_i, self.north);
        self.called = false;
        let seat = self.next_seat(self.giver.seat);
        self.receiver = Runner::fresh(if self.last() { None } else { seat }, LEN);
        self.phase = Phase::Run;
        self.seq = self.seq.wrapping_add(1);
    }

    fn arrive(&mut self, h: &mut Happened) {
        self.phase = Phase::Arrive { t: 0.0 };
        let whole = self.changed.iter().all(|c| !c);
        let by_day = self.day < DAY_S;
        if self.tally.len() >= TALLY {
            self.tally.remove(0);
        }
        self.tally.push(whole as u8 | (by_day as u8) << 1);
        self.seq = self.seq.wrapping_add(1);
        h.arrive = true;
    }

    /// Whether the message came in whole and in daylight (the last round, during its arrival).
    pub fn result(&self) -> Option<(bool, bool)> {
        match self.phase {
            Phase::Arrive { .. } => self.tally.last().map(|t| (t & 1 != 0, t & 2 != 0)),
            _ => None,
        }
    }

    /// The day's light: 1 at noon's side of the day, falling to 0 after sunset.
    pub fn daylight(&self) -> f32 {
        let s = self.day / DAY_S;
        (1.0 - ((s - 0.92) / 0.16).clamp(0.0, 1.0)).max(0.0)
    }

    /// Whether a seat's finger is down.
    pub fn held(&self, seat: u8) -> bool {
        self.holds.get(seat as usize).copied().unwrap_or(false)
    }

    /// The runner you are, if any.
    pub fn mine(&self) -> Option<&Runner> {
        [&self.giver, &self.receiver]
            .into_iter()
            .find(|r| r.seat == Some(self.me))
    }
}

#[cfg(test)]
#[path = "relay_tests.rs"]
mod tests;
