//! The lesson as it runs in a taiko dōjō: the shime-daiko keeps the ji (the base rhythm, "do ko do ko"),
//! the sensei calls a phrase on the big drum for one bar and the student answers it the next, and each
//! clean answer the phrase grows by a stroke and the pace quickens a little. Three answers gone wrong and
//! the sensei closes with an oroshi (strokes falling faster and faster) and the go is over; a touch begins
//! the next at once.
//!
//! Two can play: one answers on the ō-daiko, one keeps the ji on the shime (it falls silent under a
//! friend's hands, and their misses count). Whoever isn't there, the toy plays: alone, the ji keeps
//! itself; before anyone touches, a student answers by itself (and slips, the longer the phrase), so the
//! card on the globe is always playing.
//!
//! Every time here is the toy's clock (`update`'s `t`, a finger's `e.t`): a stroke is judged at the
//! moment the finger came down, not the frame that brought it.

use crate::drums::{Drum, Kind};

/// Eighth notes a bar (4/4).
pub const SLOTS: usize = 8;
/// Answers gone wrong that end a go.
pub const LIVES: u32 = 3;
/// The pace (beats a minute) a go starts at, and the fastest it gets.
const BPM0: f64 = 92.0;
const BPM_MAX: f64 = 150.0;
/// The window round a stroke's time that counts it (s): generous at first, tightening.
const WIN0: f64 = 0.125;
const WIN_MIN: f64 = 0.06;

/// Who struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// a finger on the ō-daiko
    You,
    /// a finger on the shime
    Friend,
    /// the sensei's call
    Sensei,
    /// the toy keeping the ji
    Ji,
    /// the student answering by itself (before anyone plays)
    Ghost,
}

/// A stroke as the picture and the sound take it.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub at: f64,
    pub drum: Drum,
    pub kind: Kind,
    pub vel: f32,
    pub who: Who,
    /// pressed dead (a stroke where none was asked)
    pub dead: bool,
    /// which hand (0 right, 1 left): the bachi that moves
    pub hand: u8,
    /// where on the head, in the drum's own frame (-1..1 each way)
    pub spot: [f32; 2],
}

/// What a bar is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// the ji alone, to count in
    Count,
    /// the sensei plays the phrase
    Call,
    /// the student plays it back
    Answer,
    /// the closing roll
    Oroshi,
    /// between goes: the ji alone, waiting for a touch
    Rest,
}

#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub start: f64,
    pub len: f64,
    pub part: Part,
}

impl Bar {
    pub fn slot(&self) -> f64 {
        self.len / SLOTS as f64
    }
    pub fn end(&self) -> f64 {
        self.start + self.len
    }
    pub fn at(&self, i: usize) -> f64 {
        self.start + i as f64 * self.slot()
    }
}

/// How each slot of the answer went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mark {
    #[default]
    Open,
    Hit,
    /// the wrong part of the drum
    Wrong,
    /// nothing came
    Missed,
}

/// The switches the lesson itself has.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// the shime keeps the ji
    pub ji: bool,
    /// the phrase grows with each clean answer
    pub grows: bool,
}

/// A tiny seeded random source (the go's choices are the same each run of a plan).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub struct Lesson {
    pub bar: Bar,
    /// the next bar, planned as soon as this one is judged, so its strokes go out ahead
    next: Option<Bar>,
    pub bpm: f64,
    pub phrase: [Option<Kind>; SLOTS],
    pub marks: [Mark; SLOTS],
    pub extras: u32,
    /// clean answers this go (the score)
    pub score: u32,
    /// answers gone wrong this go
    pub wrong: u32,
    /// the last go's score, kept on the page until the next go
    pub last: u32,
    /// a finger on the ō-daiko this go
    pub you: bool,
    /// a finger keeping the ji, until then
    pub friend_until: f64,
    /// the ji strokes a friend missed this bar
    ji_missed: u32,
    ji_hit: [bool; SLOTS],
    /// A friend's stroke a little before the next bar's downbeat, carried over the bar's change.
    ji_early: bool,
    pub rules: Rules,
    rng: Rng,
    /// strokes planned for the sound (the toy sends them, then clears)
    pub out: Vec<Stroke>,
    /// every stroke, for the picture (the latest last; trimmed)
    pub seen: Vec<Stroke>,
    /// the moment the last answer was judged, and whether clean (for the page's seal or blot)
    pub judged: Option<(f64, bool)>,
    /// a go just ended (score) or began (for the playtest's note)
    pub ended: Option<u32>,
    pub began: bool,
    /// a go was begun afresh: what was planned for the old one is to be dropped
    pub fresh: bool,
    hand: u8,
    ji_hand: u8,
    /// how the student answering by itself will do, slot by slot
    ghost: [Mark; SLOTS],
    /// bars waited since a go of yours ended
    rests: u32,
}

impl Lesson {
    pub fn new(t: f64, seed: u64) -> Lesson {
        let mut l = Lesson {
            bar: Bar {
                start: t,
                len: 240.0 / BPM0,
                part: Part::Count,
            },
            next: None,
            bpm: BPM0,
            phrase: [None; SLOTS],
            marks: [Mark::Open; SLOTS],
            extras: 0,
            score: 0,
            wrong: 0,
            last: 0,
            you: false,
            friend_until: -1.0,
            ji_missed: 0,
            ji_hit: [false; SLOTS],
            ji_early: false,
            rules: Rules {
                ji: true,
                grows: true,
            },
            rng: Rng(seed | 1),
            out: Vec::with_capacity(48),
            seen: Vec::with_capacity(64),
            judged: None,
            ended: None,
            began: false,
            fresh: false,
            hand: 0,
            ji_hand: 0,
            ghost: [Mark::Open; SLOTS],
            rests: 0,
        };
        l.fresh_phrase();
        l.plan_bar(l.bar);
        l
    }

    /// The window now: generous at first, tighter as the phrase grows and the pace quickens.
    pub fn window(&self) -> f64 {
        (WIN0 - 0.007 * self.score as f64).max(WIN_MIN)
    }

    pub fn length(&self) -> usize {
        self.phrase.iter().flatten().count()
    }

    fn fresh_phrase(&mut self) {
        self.phrase = [None; SLOTS];
        self.phrase[0] = Some(Kind::Don);
        self.phrase[4] = Some(Kind::Don);
    }

    /// One stroke more: on a beat while the beats have room, then between them; a rim now and then.
    fn grow(&mut self) {
        let order: [usize; 7] = [2, 6, 3, 7, 1, 5, 4];
        let empty: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| self.phrase[i].is_none())
            .collect();
        if empty.is_empty() {
            // a full bar: a stroke turns to the rim, or back
            let i = 1 + (self.rng.f() * 7.0) as usize % 7;
            self.phrase[i] = Some(match self.phrase[i] {
                Some(Kind::Don) => Kind::Ka,
                _ => Kind::Don,
            });
            return;
        }
        let pick = if empty.len() > 1 && self.rng.f() < 0.35 {
            empty[1]
        } else {
            empty[0]
        };
        let ka = self.length() >= 3 && self.rng.f() < 0.35;
        self.phrase[pick] = Some(if ka { Kind::Ka } else { Kind::Don });
    }

    fn bar_len(&self) -> f64 {
        240.0 / self.bpm
    }

    /// Plans a bar's strokes for the sound: the ji under it, and the call (or the ghost's answer, or the
    /// oroshi).
    fn plan_bar(&mut self, bar: Bar) {
        let slot = bar.slot();
        if self.rules.ji {
            for i in 0..SLOTS {
                let at = bar.at(i);
                // do (accent, on the beat) ko (off it)
                let vel = if i % 2 == 0 { 0.72 } else { 0.42 };
                self.ji_hand ^= 1;
                self.out.push(Stroke {
                    at,
                    drum: Drum::Shime,
                    kind: Kind::Don,
                    vel,
                    who: Who::Ji,
                    dead: false,
                    hand: self.ji_hand,
                    spot: [0.0, 0.0],
                });
            }
        }
        match bar.part {
            Part::Call => {
                for i in 0..SLOTS {
                    if let Some(k) = self.phrase[i] {
                        let vel = if i % 4 == 0 { 0.95 } else { 0.78 };
                        let s = self.stroke(bar.at(i), k, vel, Who::Sensei);
                        self.out.push(s);
                    }
                }
            }
            Part::Answer if !self.you => {
                // the student answering by itself: steady at first, slipping as the phrase grows
                let slip = 0.04 * self.score as f64;
                for i in 0..SLOTS {
                    if let Some(k) = self.phrase[i] {
                        let miss = self.rng.f() < slip;
                        self.ghost[i] = if miss { Mark::Missed } else { Mark::Hit };
                        let at = bar.at(i) + (self.rng.f() - 0.5) * 0.03;
                        let at = if miss { at + slot * 0.45 } else { at };
                        let s = self.stroke(at, k, 0.8, Who::Ghost);
                        self.out.push(s);
                    }
                }
            }
            Part::Oroshi => {
                // strokes falling faster and faster to a last big one
                let mut at = bar.start;
                let mut gap = slot * 1.6;
                while at < bar.start + bar.len * 0.8 {
                    let s = self.stroke(at, Kind::Don, 0.7, Who::Sensei);
                    self.out.push(s);
                    at += gap;
                    gap = (gap * 0.8).max(0.06);
                }
                let s = self.stroke(bar.start + bar.len * 0.86, Kind::Don, 1.0, Who::Sensei);
                self.out.push(s);
            }
            _ => {}
        }
    }

    fn stroke(&mut self, at: f64, kind: Kind, vel: f32, who: Who) -> Stroke {
        self.hand ^= 1;
        let (a, r) = match kind {
            Kind::Don => (
                self.rng.f() * std::f64::consts::TAU,
                0.12 + 0.18 * self.rng.f(),
            ),
            // the rim at the drum's far shoulders, on the striking hand's side, where カ is cut
            Kind::Ka => {
                let side = if self.hand == 0 { -1.0 } else { 1.0 };
                (
                    std::f64::consts::FRAC_PI_2 + side * (0.75 + 0.6 * self.rng.f()),
                    0.97,
                )
            }
        };
        Stroke {
            at,
            drum: Drum::Odaiko,
            kind,
            vel,
            who,
            dead: false,
            hand: self.hand,
            spot: [(a.cos() * r) as f32, (a.sin() * r) as f32],
        }
    }

    /// The bar after this one, as the go stands now.
    fn following(&mut self) -> Bar {
        let start = self.bar.end();
        let part = match self.bar.part {
            Part::Count => Part::Call,
            Part::Call => Part::Answer,
            Part::Answer if self.wrong >= LIVES => Part::Oroshi,
            Part::Answer => Part::Call,
            Part::Oroshi | Part::Rest => Part::Rest,
        };
        // nobody playing (or nobody back for a while): the student begins again by itself
        let part = if part == Part::Rest && (!self.you || self.rests >= 3) {
            self.reset_go(false);
            Part::Count
        } else {
            part
        };
        Bar {
            start,
            len: self.bar_len(),
            part,
        }
    }

    /// Judges the answer: every stroke asked for came, on the right part of the drum, with at most one
    /// stray; and a friend's ji held.
    fn judge(&mut self, t: f64) {
        for i in 0..SLOTS {
            if self.phrase[i].is_some() && self.marks[i] == Mark::Open {
                self.marks[i] = Mark::Missed;
            }
        }
        let clean = self
            .marks
            .iter()
            .all(|m| matches!(m, Mark::Open | Mark::Hit))
            && self.extras <= 1
            && self.ji_missed < 3;
        if clean {
            self.score += 1;
            if self.rules.grows {
                self.grow();
            }
            self.bpm = (self.bpm + 3.0).min(BPM_MAX);
        } else {
            self.wrong += 1;
        }
        self.judged = Some((t, clean));
    }

    fn reset_go(&mut self, you: bool) {
        self.last = self.score;
        self.score = 0;
        self.wrong = 0;
        self.bpm = BPM0;
        self.fresh_phrase();
        self.marks = [Mark::Open; SLOTS];
        self.ghost = [Mark::Open; SLOTS];
        self.extras = 0;
        self.you = you;
        self.rests = 0;
        self.judged = None;
    }

    /// Starts a go at once (a touch), counting in from the next beat.
    pub fn begin(&mut self, t: f64, you: bool) {
        self.reset_go(you);
        // the sound already sent for the old bar plays on; the new count starts a beat from now
        self.bar = Bar {
            start: t + 0.05,
            len: self.bar_len(),
            part: Part::Count,
        };
        self.next = None;
        self.ji_early = false;
        self.out.clear();
        self.fresh = true;
        self.plan_bar(self.bar);
        self.began = you;
    }

    pub fn update(&mut self, t: f64) {
        // the judging, near the bar's end (after the last slot's window, before the next bar is planned)
        let judge_at = self.bar.start + self.bar.len * 15.0 / 16.0;
        if self.next.is_none() && t >= judge_at {
            if self.bar.part == Part::Answer {
                self.judge(t);
            }
            if self.bar.part == Part::Oroshi {
                self.ended = Some(self.score);
            }
            let nb = self.following();
            if nb.part == Part::Answer {
                // the answer's slate is wiped as its bar is planned, so a stroke a little early counts
                self.marks = [Mark::Open; SLOTS];
                self.extras = 0;
            }
            self.plan_bar(nb);
            self.next = Some(nb);
        }
        if let Some(nb) = self.next.filter(|nb| t >= nb.start) {
            self.bar = nb;
            self.next = None;
            self.ji_missed = 0;
            self.ji_hit = [false; SLOTS];
            self.ji_hit[0] = std::mem::take(&mut self.ji_early);
            if nb.part == Part::Rest {
                self.rests += 1;
            }
        }
        // the student answering by itself: each slot marked as its stroke lands
        if !self.you && self.bar.part == Part::Answer {
            for i in 0..SLOTS {
                if self.marks[i] == Mark::Open && t >= self.bar.at(i) + 0.02 {
                    self.marks[i] = self.ghost[i];
                }
            }
        }
        // a friend's ji: a slot passed with no stroke near it is a miss
        if t < self.friend_until {
            let w = self.window();
            for i in 0..SLOTS {
                let at = self.bar.at(i);
                if !self.ji_hit[i] && t > at + w && t - at < self.bar.slot() {
                    self.ji_hit[i] = true;
                    self.ji_missed += 1;
                }
            }
        }
        self.seen.retain(|s| t - s.at < 2.0);
    }

    /// A finger's stroke on the ō-daiko at `t`: judged against the answer, returned for the sound and the
    /// picture.
    pub fn strike(&mut self, t: f64, kind: Kind, spot: [f32; 2], vel: f32) -> Stroke {
        let mut dead = false;
        if !self.you || self.bar.part == Part::Rest {
            // the first touch takes the drum (or starts the next go): a new go for you, this stroke heard
            // as it is
            self.begin(t, true);
        } else if let Some(i) = self.answer_slot(t) {
            match self.phrase[i] {
                Some(k) if k == kind => self.marks[i] = Mark::Hit,
                Some(_) => self.marks[i] = Mark::Wrong,
                None => {}
            }
        } else if self.answering(t) {
            self.extras += 1;
            dead = self.extras > 1;
        }
        self.hand ^= 1;
        Stroke {
            at: t,
            drum: Drum::Odaiko,
            kind,
            vel,
            who: Who::You,
            dead,
            hand: self.hand,
            spot,
        }
    }

    /// Whether `t` falls in the answer bar (with the window before its first slot).
    fn answering(&self, t: f64) -> bool {
        let w = self.window();
        let (bar, ok) = match self.next {
            Some(nb) if nb.part == Part::Answer && t >= nb.start - w => (nb, true),
            _ => (self.bar, self.bar.part == Part::Answer),
        };
        ok && t >= bar.start - w && t < bar.end()
    }

    /// The asked-for, unanswered slot of the answer nearest `t`, within the window.
    fn answer_slot(&self, t: f64) -> Option<usize> {
        let w = self.window();
        let bar = match self.next {
            Some(nb) if nb.part == Part::Answer && t >= nb.start - w => nb,
            _ if self.bar.part == Part::Answer => self.bar,
            _ => return None,
        };
        (0..SLOTS)
            .filter(|&i| self.phrase[i].is_some() && self.marks[i] == Mark::Open)
            .map(|i| (i, (t - bar.at(i)).abs()))
            .filter(|&(_, d)| d <= w)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// A friend's stroke on the shime at `t`: it keeps the ji from now (the toy's ji falls silent).
    pub fn keep_ji(&mut self, t: f64, kind: Kind, spot: [f32; 2], vel: f32) -> Stroke {
        self.friend_until = t + self.bar.len * 2.0;
        let w = self.window();
        for i in 0..SLOTS {
            if (t - self.bar.at(i)).abs() <= w {
                self.ji_hit[i] = true;
            }
        }
        // a downbeat struck a little early belongs to the next bar, already planned
        if self.next.is_some_and(|nb| (t - nb.at(0)).abs() <= w) {
            self.ji_early = true;
        }
        self.ji_hand ^= 1;
        Stroke {
            at: t,
            drum: Drum::Shime,
            kind,
            vel,
            who: Who::Friend,
            dead: false,
            hand: self.ji_hand,
            spot,
        }
    }

    /// Whether the toy's own ji should sound now (not under a friend's hands, not switched off).
    pub fn toy_ji(&self, t: f64) -> bool {
        self.rules.ji && t >= self.friend_until
    }

    /// The bar a slot's figure belongs to on the page: during the call the call, else the answer.
    pub fn now_slot(&self, t: f64) -> Option<usize> {
        if !matches!(self.bar.part, Part::Call | Part::Answer) {
            return None;
        }
        let k = ((t - self.bar.start) / self.bar.slot()).floor();
        (0.0..SLOTS as f64).contains(&k).then_some(k as usize)
    }

    pub fn next_bar(&self) -> Option<Bar> {
        self.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to(l: &mut Lesson, from: f64, to: f64) {
        let mut t = from;
        while t < to {
            l.update(t);
            t += 1.0 / 60.0;
        }
    }

    #[test]
    fn a_clean_answer_grows_the_phrase() {
        let mut l = Lesson::new(0.0, 3);
        l.strike(0.0, Kind::Don, [0.0; 2], 0.8);
        let start = l.bar.start;
        let len = l.bar.len;
        // count in, call: then answer the phrase on time
        run_to(&mut l, 0.0, start + 2.0 * len + 0.05);
        assert_eq!(l.bar.part, Part::Answer);
        let bar = l.bar;
        for i in 0..SLOTS {
            if let Some(k) = l.phrase[i] {
                l.strike(bar.at(i) + 0.01, k, [0.0; 2], 0.8);
            }
        }
        run_to(&mut l, bar.start, bar.end() + 0.05);
        assert_eq!(l.score, 1);
        assert_eq!(l.length(), 3);
    }

    #[test]
    fn a_friend_a_little_early_on_every_beat_misses_none() {
        let mut l = Lesson::new(0.0, 3);
        l.strike(0.0, Kind::Don, [0.0; 2], 0.8);
        let mut struck: Vec<i64> = Vec::new();
        let mut most = 0;
        let mut t = 0.0;
        while t < 20.0 {
            for bar in [Some(l.bar), l.next].into_iter().flatten() {
                for i in 0..SLOTS {
                    let at = bar.at(i) - 0.02;
                    let key = (at * 1000.0).round() as i64;
                    if t >= at && !struck.contains(&key) {
                        struck.push(key);
                        l.keep_ji(at, Kind::Don, [0.0; 2], 0.6);
                    }
                }
            }
            l.update(t);
            most = most.max(l.ji_missed);
            t += 1.0 / 60.0;
        }
        assert_eq!(most, 0);
    }

    #[test]
    fn doing_nothing_ends_the_go() {
        let mut l = Lesson::new(0.0, 5);
        l.strike(0.0, Kind::Don, [0.0; 2], 0.8);
        run_to(&mut l, 0.0, 24.0);
        assert_eq!(l.ended, Some(0));
        assert_eq!(l.bar.part, Part::Rest);
    }
}

#[cfg(test)]
mod plan_tests {
    use super::*;

    /// Prints a perfect player's taps for the start plan (its first touch at 9 s): `cargo test -p taiko
    /// --lib perfect_taps -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn perfect_taps() {
        let mut l = Lesson::new(0.0, 0x5AD0);
        l.bar.start = -l.bar.len * 0.6;
        let mut t = 0.0;
        let mut done = 0;
        let mut first = true;
        while t < 30.0 {
            l.update(t);
            if first && t >= 9.0 {
                l.strike(9.0, Kind::Don, [0.0; 2], 0.9);
                first = false;
            }
            if !first && l.bar.part == Part::Answer && l.bar.start > done as f64 {
                let bar = l.bar;
                for i in 0..SLOTS {
                    if let Some(k) = l.phrase[i] {
                        let at = bar.at(i) + 0.012;
                        println!("{at:.3} {}", if k == Kind::Don { "don" } else { "ka" });
                        l.strike(at, k, [0.0; 2], 0.9);
                    }
                }
                done = bar.end() as i64;
            }
            t += 1.0 / 120.0;
        }
    }
}
