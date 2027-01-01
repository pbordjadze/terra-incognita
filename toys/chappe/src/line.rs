//! The line: eight stations from Lille to Paris (the real line had about fifteen between them, SOURCES.md),
//! each copying the finished signal of the one before it. Station 0 is Lille's director, who sends the
//! dispatch; station 7 is Paris's, who writes it down. The others are kept by their stationnaires
//! (`ai.rs`), or by a reader on a phone.
//!
//! What a station passes on is its `carry`: which signal of the dispatch it is repeating, and the arms it
//! repeated it with, right or wrong (a stationnaire copies what he sees; he cannot read the code). A
//! station is finished copying when its carry is its upstream's.
//!
//! The keeper (alone, or the lowest seat in a room) runs the stations no reader keeps, the director's
//! dispatch and the day (`step`); a reader's own station is run by that reader's phone (`step_mine`); the
//! others only move their arms toward what they were told (`animate`), which every phone does alike.

use crate::ai::{self, Ai};
use crate::sig::{self, Arms, Sig, H, OBLIQUE_R, V};
use crate::sky;
use std::f32::consts::{PI, TAU};

pub const TOWERS: usize = 8;
pub const LILLE: usize = 0;
pub const PARIS: usize = TOWERS - 1;
/// Signals a dispatch: each a page or a line of the code book.
pub const LEN: usize = 6;
/// How long the line salutes a dispatch that came whole, and waits after one that did not (seconds).
pub const PAYOFF: f64 = 9.0;
/// The most the line is asked to repeat one dispatch before the director sends the next.
pub const REPEATS: u8 = 1;
/// The most events a step can make (sound and haptics read them; more are dropped).
pub const MAX_EVENTS: usize = 64;
/// The line's clock when a reader finds it: the morning's work begun.
pub const START: f64 = 6.0;
/// The rules a reader can switch off (`Toy::switches`).
pub const RULES: [&str; 3] = [
    "Mist hides the towers",
    "Wait to be copied",
    "The beam finishes it",
];
pub const MIST: usize = 0;
pub const WAIT: usize = 1;
pub const BEAM: usize = 2;

/// How fast the arms turn (radians a second): a stationnaire's on the ropes, and a reader's (whose model of
/// the arms, the manipulator, moves "du bout des doigts").
pub const TURN_AI: f32 = 2.6;
pub const TURN_HAND: f32 = 7.0;

/// The line runs in steps of this many seconds, whatever the frame rate, so two phones drawing at different
/// rates run the same line (the keeper's is the truth; the others follow it).
pub const TICK: f64 = 1.0 / 60.0;
/// The most steps one frame may take (a long stall is not caught up all at once).
const MOST_TICKS: f64 = 8.0;

/// Time owed to the line between frames: how many whole steps a frame of `dt` seconds runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ticker {
    owed: f64,
}

impl Ticker {
    pub fn ticks(&mut self, dt: f64) -> u32 {
        self.owed = (self.owed + dt.max(0.0)).min(TICK * MOST_TICKS);
        let n = (self.owed / TICK + 1e-9).floor();
        self.owed = (self.owed - n * TICK).max(0.0);
        n as u32
    }
}

/// Who keeps a station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// Its own stationnaire (or a director).
    Itself,
    /// A reader, by their seat in the room (0 when alone).
    Seat(u8),
}

/// What a step did, for the sound, the haptics and the marks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// An arm of a station passed a 45-degree notch.
    Notch {
        tower: usize,
    },
    /// A station finished a signal (its beam came level or upright).
    Finished {
        tower: usize,
        sig: Sig,
    },
    /// Paris has the whole dispatch: `whole` if every signal came as Lille sent it.
    Arrived {
        whole: bool,
    },
    /// The director in Lille begins a dispatch.
    Begun,
    /// The day ended with a dispatch on the line, stored where it stands.
    Nightfall,
    Dawn,
}

#[derive(Clone, Debug)]
pub struct Tower {
    /// Where its arms are being moved to, and where they are (radians: the beam, the left wing, the right).
    pub want: Arms,
    pub ang: [f32; 3],
    pub carry: Option<(u8, Sig)>,
    /// How many signals it has finished (a phone that sees this go up shows the mark and plays the notes).
    pub finishes: u32,
    pub keep: Keep,
    pub ai: Ai,
    /// When a reader took it and when one left it (the line's clock; far in the past for never).
    pub came: f64,
    pub went: f64,
    /// When it last finished a signal (the line's clock), and its arms before a reader last moved one.
    pub finished_at: f64,
    /// Whether the last signal it finished was the one its upstream showed (a copy made right).
    pub right: bool,
    pub was: [f32; 3],
    pub moved_at: f64,
}

impl Tower {
    fn new(want: Arms) -> Tower {
        Tower {
            want,
            ang: want.angles(),
            carry: None,
            finishes: 0,
            keep: Keep::Itself,
            ai: Ai::default(),
            came: -1e6,
            went: -1e6,
            finished_at: -1e6,
            right: false,
            was: want.angles(),
            moved_at: -1e6,
        }
    }

    /// Whether its arms stand where they were sent.
    pub fn settled(&self) -> bool {
        let t = self.want.angles();
        sig::turn(self.ang[0], t[0], PI).abs() < 0.01
            && sig::turn(self.ang[1], t[1], TAU).abs() < 0.01
            && sig::turn(self.ang[2], t[2], TAU).abs() < 0.01
    }

    /// Its signal as it stands, if it is a finished one at rest.
    pub fn shows(&self) -> Option<Sig> {
        (self.want.finished() && self.settled()).then_some(self.want)
    }
}

pub struct World {
    pub seed: u32,
    /// The line's clock (seconds since the world began; the keeper's, which the others follow).
    pub clock: f64,
    pub towers: Vec<Tower>,
    /// The dispatch: its number, which try, and its signals; Lille's next signal to send; what Paris wrote.
    pub id: u32,
    pub attempt: u8,
    pub signals: Vec<Sig>,
    pub next: u8,
    pub got: Vec<Option<Sig>>,
    /// The last dispatch to arrive, as Lille sent it and as Paris wrote it (the serinette plays it).
    pub was_signals: Vec<Sig>,
    pub was_got: Vec<Option<Sig>>,
    /// When the last dispatch arrived (the line's clock), and whether it came whole.
    pub arrived_at: f64,
    pub whole: bool,
    /// When the director may begin the next (the line's clock).
    pub begin_at: f64,
    /// Dispatches that came whole today, and the most in a day.
    pub today: u32,
    pub best: u32,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    /// Lille's last sending (the line's clock): a director who does not wait sends on a beat.
    pub sent_at: f64,
    /// Which of the stations this phone runs (alone: all; in a room: the keeper's and its own).
    pub keeper: bool,
    pub mine: usize,
    day: u32,
}

impl World {
    /// The world as a reader finds it: a morning, the director's dispatch already on the line, its first
    /// signal finished at the station before the reader's.
    pub fn new(seed: u32, mine: usize) -> World {
        let signals = sig::dispatch(seed, LEN);
        let mut towers: Vec<Tower> = (0..TOWERS).map(|_| Tower::new(Arms::rest())).collect();
        let first = signals[0];
        for (t, tw) in towers.iter_mut().enumerate() {
            if t < mine {
                *tw = Tower::new(first);
                tw.carry = Some((0, first));
            } else {
                // the wings where the day's first work left them, never where the first signal wants them
                tw.want = Arms {
                    l: (first.l + 2) % sig::POSITIONS + 1,
                    r: (first.r + 3) % sig::POSITIONS + 1,
                    ..Arms::rest()
                }
                .working();
                tw.ang = tw.want.angles();
            }
        }
        towers[mine].keep = Keep::Seat(0);
        World {
            seed,
            clock: START,
            towers,
            id: seed,
            attempt: 0,
            signals,
            next: 1,
            got: vec![None; LEN],
            was_signals: Vec::with_capacity(LEN),
            was_got: Vec::with_capacity(LEN),
            arrived_at: -1e6,
            whole: false,
            begin_at: 0.0,
            today: 0,
            best: 0,
            on: [true; 3],
            events: Vec::with_capacity(MAX_EVENTS),
            sent_at: START,
            keeper: true,
            mine,
            day: 0,
        }
    }

    pub fn event(&mut self, e: Event) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(e);
        }
    }

    /// Whether station `t` can read the one before it now.
    pub fn sees(&self, t: usize) -> bool {
        sky::sees(self.seed, self.clock, t, self.on[MIST])
    }

    /// The light of day (0 to 1).
    pub fn light(&self) -> f32 {
        sky::light(self.clock)
    }

    /// The mist over gap `g`, as it is seen (none when the rule is off).
    pub fn mist(&self, g: usize) -> f32 {
        if self.on[MIST] {
            sky::mist(self.seed, self.clock, g)
        } else {
            0.0
        }
    }

    /// Whether the line is saluting a dispatch that came whole (and how far into it, seconds).
    pub fn saluting(&self) -> Option<f64> {
        let s = self.clock - self.arrived_at;
        (self.whole && (0.0..PAYOFF).contains(&s)).then_some(s)
    }

    /// What a station's arms are set to while the line salutes: the salute, a moment after the station
    /// below it, from Paris back up to Lille.
    pub fn salute_for(&self, t: usize) -> Option<Arms> {
        let s = self.saluting()?;
        let at = (PARIS - t) as f64 * 0.45;
        (s >= at && s < PAYOFF - 1.5).then_some(Arms::salute())
    }

    /// One step of the whole line, on the keeper's phone (or alone).
    pub fn step(&mut self, dt: f64) {
        self.clock += dt;
        self.turn_of_day();
        if self.keeper {
            self.director();
            for t in 1..TOWERS {
                if self.towers[t].keep == Keep::Itself {
                    ai::keep(self, t, dt);
                }
            }
        }
        self.animate(dt as f32);
        if self.keeper {
            self.paris();
        }
    }

    /// On a phone that follows the keeper: only the clock and the arms move (the keeper says the rest).
    pub fn follow(&mut self, dt: f64) {
        self.clock += dt;
        self.animate(dt as f32);
    }

    fn turn_of_day(&mut self) {
        let (day, _) = sky::day_of(self.clock);
        if day != self.day {
            self.day = day;
            self.best = self.best.max(self.today);
            self.today = 0;
            self.event(Event::Dawn);
        }
        let dark = sky::light(self.clock) < sky::READABLE;
        let was = sky::light(self.clock - 0.5) < sky::READABLE;
        if dark && !was && self.next > 0 && self.got.iter().any(|g| g.is_none()) {
            self.event(Event::Nightfall);
        }
    }

    /// Lille's director: sends the dispatch signal by signal, when the station below has repeated the last
    /// (or on a beat, if the line no longer waits), and begins the next once one has arrived.
    fn director(&mut self) {
        if self.clock < self.begin_at || self.light() < sky::READABLE {
            return;
        }
        let n = self.next as usize;
        if n >= LEN {
            return;
        }
        let lille = &self.towers[LILLE];
        let below = &self.towers[LILLE + 1];
        let ready = if self.on[WAIT] {
            n == 0 || below.carry == lille.carry
        } else {
            self.clock - self.sent_at > 6.5
        };
        if !ready || !lille.settled() {
            return;
        }
        if n == 0 && lille.carry.is_none() {
            self.event(Event::Begun);
        }
        let s = self.signals[n];
        let beam = self.on[BEAM];
        let lille = &mut self.towers[LILLE];
        if lille.want == s.working() {
            lille.want = s;
        } else if lille.want != s {
            lille.want = if beam { s.working() } else { s };
        }
    }

    /// Paris writes down what its station finished; when the last signal is in, the dispatch has arrived.
    fn paris(&mut self) {
        let Some((i, s)) = self.towers[PARIS].carry else {
            return;
        };
        let i = i as usize;
        if i >= LEN || self.got[i] == Some(s) {
            return;
        }
        self.got[i] = Some(s);
        if i + 1 == LEN && self.clock - self.arrived_at > PAYOFF {
            let whole = self
                .got
                .iter()
                .zip(&self.signals)
                .all(|(g, s)| *g == Some(*s));
            self.arrived(whole);
        }
    }

    fn arrived(&mut self, whole: bool) {
        self.keep_last();
        self.arrived_at = self.clock;
        self.whole = whole;
        self.event(Event::Arrived { whole });
        if whole {
            self.today = (self.today + 1).min(99);
            self.best = self.best.max(self.today);
        }
        let again = !whole && self.attempt < REPEATS;
        if again {
            self.attempt += 1;
        } else {
            self.id = self.id.wrapping_add(1);
            self.attempt = 0;
            self.signals = sig::dispatch(self.id, LEN);
        }
        self.next = 0;
        self.got = vec![None; LEN];
        self.begin_at = self.clock + PAYOFF;
        for t in &mut self.towers {
            t.carry = None;
            t.ai = Ai::default();
        }
    }

    /// Keeps the dispatch that is arriving, to be played (its lists reused, never grown past the dispatch).
    pub fn keep_last(&mut self) {
        self.was_signals.clear();
        self.was_signals.extend_from_slice(&self.signals);
        self.was_got.clear();
        self.was_got.extend_from_slice(&self.got);
    }

    /// Every station's arms toward where they are sent, at their keeper's speed; a station whose beam
    /// comes to rest level or upright has finished a signal (on the phone that runs it).
    pub fn animate(&mut self, dt: f32) {
        for t in 0..TOWERS {
            let turn = match self.towers[t].keep {
                Keep::Seat(_) => TURN_HAND,
                Keep::Itself => TURN_AI,
            };
            let before = self.towers[t].shows();
            let notches = turn_arms(&mut self.towers[t], turn * dt);
            for _ in 0..notches.min(4) {
                self.event(Event::Notch { tower: t });
            }
            let after = self.towers[t].shows();
            let runs = (self.keeper && self.towers[t].keep == Keep::Itself)
                || (t == self.mine && matches!(self.towers[t].keep, Keep::Seat(_)));
            if runs && after.is_some() && after != before && self.saluting().is_none() {
                self.finish(t);
            }
        }
    }

    /// Station `t` has finished a signal: it passes on the one its upstream carries, as it repeated it.
    pub fn finish(&mut self, t: usize) {
        let Some(s) = self.towers[t].shows() else {
            return;
        };
        let right = t == LILLE || self.towers[t - 1].carry.map(|c| c.1) == Some(s);
        let carry = if t == LILLE {
            let n = self.next as usize;
            if n >= LEN || self.signals[n] != s {
                return;
            }
            self.next += 1;
            self.sent_at = self.clock;
            (n as u8, s)
        } else {
            match self.towers[t - 1].carry {
                Some((i, _)) => (i, s),
                // a machine set when the station above shows nothing passes nothing on
                None => return,
            }
        };
        let tw = &mut self.towers[t];
        tw.carry = Some(carry);
        tw.finishes = tw.finishes.wrapping_add(1);
        tw.finished_at = self.clock;
        tw.right = right;
        self.event(Event::Finished { tower: t, sig: s });
    }

    /// The signal a station should be copying now (its upstream's carry), if it can see it.
    pub fn to_copy(&self, t: usize) -> Option<(u8, Sig)> {
        if t == 0 || !self.sees(t) {
            return None;
        }
        self.towers[t - 1].carry
    }

    /// A reader moved a piece of their own station: `piece` 0 the beam, 1 the left wing, 2 the right.
    pub fn set_piece(&mut self, t: usize, piece: usize, pos: u8) {
        let tw = &mut self.towers[t];
        let mut w = tw.want;
        match piece {
            0 => w.reg = pos.min(sig::OBLIQUE_L),
            1 => w.l = pos.clamp(1, sig::POSITIONS),
            _ => w.r = pos.clamp(1, sig::POSITIONS),
        }
        // a wing moved while the beam is finished goes to work first, as the manipulator's drill has it
        if piece > 0 && w.finished() && self.on[BEAM] {
            w.reg = OBLIQUE_R;
        }
        if w != tw.want {
            tw.was = tw.ang;
            tw.moved_at = self.clock;
            tw.want = w;
        }
    }

    /// The beam tapped: finished, it goes to work; at work, it finishes as the station above shows
    /// (level if the station above shows nothing finished).
    pub fn tap_beam(&mut self, t: usize) {
        let w = self.towers[t].want;
        let reg = if w.finished() {
            OBLIQUE_R
        } else {
            match self.to_copy(t) {
                Some((_, s)) if s.reg == V => V,
                _ => H,
            }
        };
        self.set_piece(t, 0, reg);
    }

    /// How far each station's dispatch has got: the highest signal anywhere on the line (for the plans).
    pub fn front(&self) -> Option<u8> {
        self.towers
            .iter()
            .filter_map(|t| t.carry.map(|c| c.0))
            .max()
    }
}

/// Turns a station's arms toward where they are sent by at most `step` radians each; counts the notches
/// passed (every 45 degrees).
fn turn_arms(t: &mut Tower, step: f32) -> u32 {
    let target = t.want.angles();
    let mut notches = 0;
    for k in 0..3 {
        let p = if k == 0 { PI } else { TAU };
        let d = sig::turn(t.ang[k], target[k], p);
        let mv = d.clamp(-step, step);
        let before = (t.ang[k] / std::f32::consts::FRAC_PI_4).floor();
        t.ang[k] = (t.ang[k] + mv).rem_euclid(p);
        if d.abs() <= step {
            t.ang[k] = target[k].rem_euclid(p);
        }
        let after = (t.ang[k] / std::f32::consts::FRAC_PI_4).floor();
        if before != after && mv.abs() > 1e-6 {
            notches += 1;
        }
    }
    notches
}

#[cfg(test)]
#[path = "line_tests.rs"]
mod tests;
