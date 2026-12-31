//! The round: a call and its answer, as the bells' players might have taught a phrase. Two painted players
//! strike a phrase on the bells (the call, one bar of four beats, the drum on its first), and the next bar is
//! yours: strike the same bells at the same points in the same time. Each answer held paints a yellow ring on
//! the beam and the next phrase is a note longer and the window narrower; a wrong bell, a wrong point or a
//! note missed ends the go, the players still the bells by hand, and the phrase starts short again.
//!
//! Two tiers, two parts: the middle tier carries the melody, the bottom tier the bass. Whoever plays a tier
//! answers its part; a tier no one has touched lately is answered by its painted player, so one person alone
//! plays the melody over a bass that answers itself, or two play both. Before anyone touches, the players
//! call and answer each other, so the card is alive and the game shows itself.

use crate::bells::{self, MIDDLE};

/// Beats a minute, and beats a bar.
pub const BPM: f64 = 76.0;
pub const BAR: f64 = 4.0;
/// A tier untouched this long is played by its painted player again.
const MANNED_S: f64 = 14.0;
/// The longest phrase.
const MOST: usize = 9;

pub fn beat_s() -> f64 {
    60.0 / BPM
}

/// One note of a phrase: on which beat of the bar (halves allowed), which bell, centre or side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub beat: f64,
    pub bell: usize,
    pub side: bool,
}

impl Note {
    pub fn x(&self) -> f32 {
        if self.side {
            // the players strike the side toward the middle of the rack
            let left = self.bell < MIDDLE.len() && self.bell >= MIDDLE.len() / 2
                || self.bell >= MIDDLE.len() + 2;
            if left {
                -bells::SIDE_AT
            } else {
                bells::SIDE_AT
            }
        } else {
            0.0
        }
    }
    pub fn tier(&self) -> usize {
        bells::bell(self.bell).tier
    }
}

/// What the round asks the toy to do: strike for a painted player, or show a result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// a painted player strikes this note at time `at`
    Strike { at: f64, note: Note },
    /// the drum at `at`, this hard
    Drum { at: f64, force: f32 },
    /// the answer was held: the score is now this
    Held(u32),
    /// the go is over (its score), the bells stilled
    Ended(u32),
}

/// The struck notes of an answer being judged.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    hit: bool,
    wrong: bool,
}

pub struct Round {
    seed: u32,
    /// the phrase, and how many notes of it
    phrase: [Note; MOST],
    len: usize,
    /// when the current exchange's call began (the answer begins a bar later)
    start: f64,
    /// how far the painted players have been asked for (notes of the call, of the answer)
    called: usize,
    answered: usize,
    drummed: u8,
    marks: [Mark; MOST],
    /// whether anyone touched this answer's bar, and when each tier was last touched
    touched: bool,
    last: [f64; 2],
    pub score: u32,
    /// whether a go is under way (for the playtest's notes)
    going: bool,
    /// the time now
    now: f64,
    pub asks: Vec<Ask>,
}

impl Round {
    pub fn new(seed: u32) -> Round {
        let mut r = Round {
            seed: seed | 1,
            phrase: [Note {
                beat: 0.0,
                bell: 0,
                side: false,
            }; MOST],
            len: 0,
            // the first call's downbeat at once: the card sounds from its first frame
            start: 0.02,
            called: 0,
            answered: 0,
            drummed: 0,
            marks: [Mark::default(); MOST],
            touched: false,
            last: [f64::NEG_INFINITY; 2],
            score: 0,
            going: false,
            now: 0.0,
            asks: Vec::with_capacity(16),
        };
        r.compose();
        r
    }

    fn rand(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    /// How many notes the next phrase has: two to start, one more each answer held.
    fn length(&self) -> usize {
        (3 + self.score as usize).min(MOST)
    }

    /// The timing window either side of a note (seconds): generous at first, narrowing.
    pub fn window(&self) -> f64 {
        (0.22 - 0.014 * self.score as f64).max(0.10)
    }

    /// Whether the hints (where the call struck) still show: for the first few answers.
    pub fn hints(&self) -> f32 {
        (1.0 - self.score as f32 / 5.0).clamp(0.0, 1.0)
    }

    /// A new phrase: a bass note on the downbeat, a melody that walks the pentatonic by steps and small
    /// leaps, side tones (the thirds) only once the phrase is long enough to want colour.
    fn compose(&mut self) {
        let n = self.length();
        let mut beats = [0.0f64; MOST];
        // the bass on beat 1; the melody's notes on the bar's halves after it, in order, spread
        let slots = [0.0, 1.0, 1.5, 2.0, 2.5, 3.0, 0.5, 3.5];
        let mut pick = [false; 8];
        pick[0] = true;
        let mut got = 1;
        let order = [3, 1, 5, 2, 4, 6, 7];
        for &k in order.iter() {
            if got >= n.saturating_sub(if n > 6 { 1 } else { 0 }) {
                break;
            }
            if !self.rand().is_multiple_of(5) || got < 3 {
                pick[k] = true;
                got += 1;
            }
        }
        let mut m = 0;
        for (k, &s) in slots.iter().enumerate() {
            if pick[k] {
                beats[m] = s;
                m += 1;
            }
        }
        beats[..m].sort_by(|a, b| a.total_cmp(b));
        let bass = MIDDLE.len() + (self.rand() % 4) as usize;
        let mut at = (self.rand() % MIDDLE.len() as u32) as usize;
        let mut k = 0;
        for &b in beats[..m].iter() {
            let note = if k == 0 {
                Note {
                    beat: b,
                    bell: bass,
                    side: false,
                }
            } else {
                let step = [-2i32, -1, 1, 1, 2, -1][(self.rand() % 6) as usize];
                at = (at as i32 + step).clamp(0, MIDDLE.len() as i32 - 1) as usize;
                Note {
                    beat: b,
                    bell: at,
                    side: self.score >= 2 && self.rand().is_multiple_of(4),
                }
            };
            self.phrase[k] = note;
            k += 1;
        }
        // a long phrase answers its bass on the third beat too
        if n > 6 && k < MOST {
            self.phrase[k] = Note {
                beat: 2.0,
                bell: MIDDLE.len() + (self.rand() % 4) as usize,
                side: self.rand().is_multiple_of(3),
            };
            k += 1;
            self.phrase[..k].sort_by(|a, b| a.beat.total_cmp(&b.beat));
        }
        self.len = k;
        self.marks = [Mark::default(); MOST];
    }

    pub fn phrase(&self) -> &[Note] {
        &self.phrase[..self.len]
    }

    /// When the current call begins, and its answer.
    pub fn call_at(&self) -> f64 {
        self.start
    }
    pub fn answer_at(&self) -> f64 {
        self.start + BAR * beat_s()
    }
    /// Whether the answer's bar is on now.
    pub fn answering(&self) -> bool {
        self.now >= self.answer_at() - self.window() && self.now < self.answer_at() + BAR * beat_s()
    }

    /// Whether a person holds this tier now.
    pub fn manned(&self, tier: usize) -> bool {
        self.now - self.last[tier.min(1)] < MANNED_S
    }

    /// A person struck bell `bell` at `x` at time `t` (the touch's own time). Returns whether it was a note
    /// of the answer struck right (for the picture's landing), Some(false) for a wrong one, None for neither.
    pub fn struck(&mut self, bell: usize, x: f32, t: f64) -> Option<bool> {
        let tier = bells::bell(bell).tier;
        self.last[tier] = t;
        let win = self.window();
        let a0 = self.answer_at();
        if !(t >= a0 - win && t < a0 + BAR * beat_s() + win) {
            return None;
        }
        if !self.touched {
            self.touched = true;
            if !self.going {
                self.going = true;
                toy_kit::watch::note("start", 0.0);
            }
        }
        let side = bells::is_side(x);
        // the nearest note of this tier not yet struck, within the window
        let mut best: Option<(usize, f64)> = None;
        for (k, n) in self.phrase[..self.len].iter().enumerate() {
            if n.tier() != tier || self.marks[k].hit {
                continue;
            }
            let d = (a0 + n.beat * beat_s() - t).abs();
            if d <= win && best.map(|b| d < b.1).unwrap_or(true) {
                best = Some((k, d));
            }
        }
        let (k, _) = best?;
        let n = self.phrase[k];
        if n.bell == bell && n.side == side {
            self.marks[k].hit = true;
            Some(true)
        } else {
            self.marks[k].wrong = true;
            Some(false)
        }
    }

    /// The round moves on to `t`: the painted players' strikes asked a little ahead, the answer judged at
    /// its bar's end. Its asks are in `asks`.
    pub fn update(&mut self, t: f64, ahead: f64) {
        if !t.is_finite() {
            return;
        }
        // a clock that jumped (a restore, a long pause) starts the exchange again from now
        if t < self.start - 30.0 || t > self.start + 60.0 {
            self.start = t + 0.5;
            self.called = 0;
            self.answered = 0;
            self.drummed = 0;
            self.touched = false;
        }
        self.now = t;
        let spb = beat_s();
        let a0 = self.answer_at();
        // the drum keeps the beat through both bars and the breath after them: the downbeats full, the
        // others a light touch, the breath a little more (the turn passing is heard)
        while self.drummed <= 2 * BAR as u8 {
            let at = self.start + self.drummed as f64 * spb;
            if t + ahead < at {
                break;
            }
            let force = match self.drummed {
                0 => 0.9,
                4 => 0.55,
                8 => 0.32,
                _ => 0.16,
            };
            self.asks.push(Ask::Drum { at, force });
            self.drummed += 1;
        }
        while self.called < self.len {
            let n = self.phrase[self.called];
            let at = self.start + n.beat * spb;
            if t + ahead < at {
                break;
            }
            self.asks.push(Ask::Strike { at, note: n });
            self.called += 1;
        }
        // the answer: a tier no one holds is answered by its painted player
        while self.answered < self.len {
            let n = self.phrase[self.answered];
            let at = a0 + n.beat * spb;
            if t + ahead < at {
                break;
            }
            if !self.manned(n.tier()) {
                self.asks.push(Ask::Strike { at, note: n });
            }
            self.answered += 1;
        }
        let end = a0 + BAR * spb + self.window();
        if t >= end {
            self.judge();
            // the next call a beat after the answer's bar (a breath)
            self.start = a0 + (BAR + 1.0) * spb;
            self.called = 0;
            self.answered = 0;
            self.drummed = 0;
            self.touched = false;
        }
    }

    fn judge(&mut self) {
        let any = (0..2).any(|tier| self.manned(tier));
        if !(any && self.touched) {
            // no one answered: the painted players did, and nothing is scored
            self.compose();
            return;
        }
        let mut held = true;
        for (k, n) in self.phrase[..self.len].iter().enumerate() {
            if self.manned(n.tier()) && (!self.marks[k].hit || self.marks[k].wrong) {
                held = false;
            }
        }
        if held {
            self.score += 1;
            self.asks.push(Ask::Held(self.score));
        } else {
            self.asks.push(Ask::Ended(self.score));
            toy_kit::watch::note("end", self.score as f64);
            self.going = false;
            self.score = 0;
        }
        self.compose();
    }

    /// The marks of the answer so far, for the picture: (note, struck right, struck wrong or let pass
    /// unstruck by the person who holds its tier).
    pub fn marks(&self) -> impl Iterator<Item = (Note, bool, bool)> + '_ {
        let (a0, spb, win) = (self.answer_at(), beat_s(), self.window());
        self.phrase[..self.len]
            .iter()
            .zip(self.marks.iter())
            .map(move |(n, m)| {
                let passed = self.touched
                    && !m.hit
                    && self.manned(n.tier())
                    && self.now > a0 + n.beat * spb + win;
                (*n, m.hit, m.wrong || passed)
            })
    }

    /// Where the beat is now: which bar (0 the call, 1 the answer, 2 the breath between), which beat of it,
    /// and how far past that beat (0..1).
    pub fn beat(&self) -> (usize, usize, f64) {
        let b = ((self.now - self.start) / beat_s()).max(0.0);
        let k = b.floor();
        let bar = ((k / BAR) as usize).min(2);
        (bar, (k as usize) % BAR as usize, b - k)
    }

    /// For the save: the score.
    pub fn restore(&mut self, score: u32) {
        self.score = score.min(40);
        self.going = false;
        self.compose();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(r: &mut Round, to: f64) {
        let mut t = r.now;
        while t < to {
            t += 1.0 / 60.0;
            r.update(t, 0.15);
        }
    }

    #[test]
    fn idle_scores_nothing_and_the_players_play() {
        let mut r = Round::new(7);
        run(&mut r, 60.0);
        assert_eq!(r.score, 0);
        assert!(r.asks.iter().any(|a| matches!(a, Ask::Strike { .. })));
    }

    #[test]
    fn a_right_answer_is_held() {
        let mut r = Round::new(3);
        let a = r.answer_at() - 0.3;
        run(&mut r, a);
        let a0 = r.answer_at();
        let notes: Vec<Note> = r.phrase().to_vec();
        // one person takes the melody; the bass is answered by its painted player
        let mut t = r.now;
        let mut k = 0;
        while k < notes.len() {
            t += 1.0 / 60.0;
            r.update(t, 0.15);
            let n = notes[k];
            if n.tier() == 1 {
                k += 1;
                continue;
            }
            let at = a0 + n.beat * beat_s();
            if t >= at {
                assert_eq!(r.struck(n.bell, n.x(), at + 0.02), Some(true));
                k += 1;
            }
        }
        run(&mut r, a0 + 5.0 * beat_s() + 0.5);
        assert_eq!(r.score, 1);
    }
}
