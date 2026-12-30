//! The playing: the notes the horn has sounded (the reader's and the boatman's), each a train of sound
//! going out across the lake at the speed of sound and, from the wall, coming back; the boatman's own
//! echo call when the reader leaves him be; and how he stands to play.
//!
//! The horn is one horn: the newest finger plays, and lifting it goes back to a finger still held (a
//! slur, as a bugler's lips move from one partial to the next without stopping the air).

use crate::horn::PARTIALS;
use crate::lake;
use crate::sound::{Cue, Sound};

/// A note the horn sounded: its partial, when it began and ended (s), and whose it was.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub k: u8,
    pub on: f64,
    pub off: Option<f64>,
    pub vel: f32,
}

/// How far the answering rock is, as the sound hears it (m): half the way the strongest return travels in
/// its delay. (`lake::WALL_M` is the single nearest piece of it; the rock's return, summed over its face,
/// comes back later, and the picture keeps to what is heard.)
pub const ECHO_M: f64 = lake::TAPS[0].0 * lake::SOUND / 2.0;

/// The most notes kept in flight (the picture's rows).
pub const MAX_NOTES: usize = 24;

/// The boatman's echo call: phrases of (partial index, beats), a rest after each long enough for the wall
/// to answer it. Made for the toy in the manner of the calls blown to the wall (a horn's open notes,
/// a phrase, a pause), not a transcription.
const CALL: [&[(usize, f64)]; 4] = [
    &[(1, 0.5), (2, 0.5), (3, 0.5), (4, 1.5)],
    &[(5, 0.75), (4, 0.25), (3, 0.5), (4, 0.5), (2, 1.5)],
    &[
        (3, 0.5),
        (3, 0.25),
        (4, 0.25),
        (3, 0.5),
        (2, 0.5),
        (1, 0.5),
        (2, 1.5),
    ],
    &[(2, 0.5), (4, 0.5), (5, 1.0), (4, 0.5), (3, 0.5), (2, 2.0)],
];
/// The call's beat (s).
const BEAT: f64 = 0.36;
/// The reader's silence after which the boatman plays again (s).
const IDLE: f64 = 6.0;

/// A finger on the horn: its id and the partial it holds.
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    k: usize,
    y: f64,
}

#[derive(Default)]
pub struct Play {
    pub notes: Vec<Note>,
    fingers: Vec<Finger>,
    /// the boatman's call: which phrase, the next note in it, and when that note starts
    phrase: usize,
    step: usize,
    next_at: f64,
    /// when the reader last let go of the horn
    pub last_reader: f64,
    pub reader_played: bool,
    /// the speed of sound now (m/s; switched off, as good as infinite)
    pub speed_on: bool,
    pub t: f64,
}

/// The partial a height on screen means (0 low .. 5 high), with some hysteresis round the one held.
pub fn partial_at(y01: f64, held: Option<usize>) -> usize {
    let n = PARTIALS.len() as f64;
    let raw = ((1.0 - y01.clamp(0.0, 1.0)) * n).clamp(0.0, n - 1e-6);
    let i = raw.floor() as usize;
    if let Some(h) = held {
        // stay unless the finger is well into the next band
        let centre = h as f64 + 0.5;
        if (raw - centre).abs() < 0.68 {
            return h;
        }
    }
    i
}

impl Play {
    pub fn new() -> Play {
        Play {
            notes: Vec::with_capacity(MAX_NOTES + 1),
            fingers: Vec::with_capacity(10),
            next_at: 0.12,
            last_reader: -100.0,
            speed_on: true,
            ..Default::default()
        }
    }

    fn end_sounding(&mut self, t: f64) {
        if let Some(n) = self.notes.last_mut() {
            if n.off.is_none() {
                n.off = Some(t);
            }
        }
    }

    fn start(&mut self, k: usize, t: f64, vel: f32) {
        self.end_sounding(t);
        if self.notes.len() >= MAX_NOTES {
            self.notes.remove(0);
        }
        self.notes.push(Note {
            k: PARTIALS[k.min(PARTIALS.len() - 1)],
            on: t,
            off: None,
            vel,
        });
    }

    /// Whether the horn is sounding now.
    pub fn sounding(&self) -> bool {
        self.notes.last().is_some_and(|n| n.off.is_none())
    }

    /// The reader's finger comes down at height `y01` (0 top .. 1 bottom of the screen) at `t`.
    pub fn down(&mut self, sound: &Sound, id: u64, y01: f64, t: f64) {
        let k = partial_at(y01, None);
        let vel = 0.65;
        // whatever the boatman had cued ahead is dropped: the reader has the horn
        sound.cue(Cue::Cancel, 0.0);
        let kk = PARTIALS[k];
        if self.sounding() {
            sound.cue(Cue::Tongue { k: kk, vel }, 0.0);
        } else {
            sound.cue(Cue::Blow { k: kk, vel }, 0.0);
        }
        self.fingers.retain(|f| f.id != id);
        self.fingers.push(Finger { id, k, y: y01 });
        self.start(k, t, vel);
        self.reader_played = true;
        // the boatman's own call stops for the reader
        self.step = 0;
    }

    /// A held finger moves: a slur if it crosses into another partial's band.
    pub fn moved(&mut self, sound: &Sound, id: u64, y01: f64, t: f64) {
        let newest = self.fingers.last().map(|f| f.id);
        let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) else {
            return;
        };
        f.y = y01;
        let k = partial_at(y01, Some(f.k));
        if k == f.k {
            return;
        }
        f.k = k;
        if newest == Some(id) {
            sound.cue(
                Cue::Blow {
                    k: PARTIALS[k],
                    vel: 0.65,
                },
                0.0,
            );
            self.start(k, t, 0.65);
        }
    }

    /// A finger lifts: back to one still held, or the air stops.
    pub fn up(&mut self, sound: &Sound, id: u64, t: f64) {
        let was_newest = self.fingers.last().map(|f| f.id) == Some(id);
        self.fingers.retain(|f| f.id != id);
        if !was_newest {
            return;
        }
        if let Some(f) = self.fingers.last().copied() {
            sound.cue(
                Cue::Blow {
                    k: PARTIALS[f.k],
                    vel: 0.65,
                },
                0.0,
            );
            self.start(f.k, t, 0.65);
        } else {
            sound.cue(Cue::Stop, 0.0);
            self.end_sounding(t);
            self.last_reader = t;
        }
    }

    /// Every finger gone at once (a cancel, the app going away).
    pub fn release_all(&mut self, sound: &Sound, t: f64) {
        if !self.fingers.is_empty() {
            self.fingers.clear();
            sound.cue(Cue::Stop, 0.0);
            self.end_sounding(t);
            self.last_reader = t;
        }
    }

    /// The boatman plays when the reader doesn't: each note cued a little ahead so the sound plays it at
    /// its own sample, and drawn from the same time.
    fn boatman(&mut self, sound: &Sound, t: f64) {
        if !self.fingers.is_empty() || t - self.last_reader < IDLE {
            self.step = 0;
            self.next_at = if self.fingers.is_empty() {
                self.last_reader + IDLE
            } else {
                t + IDLE
            };
            return;
        }
        // (never a pile of late notes at once after a pause)
        self.next_at = self.next_at.max(t - 0.02);
        let phrase = CALL[self.phrase % CALL.len()];
        // cue what is due within the next 60 ms
        while self.next_at < t + 0.06 {
            let lead = (self.next_at - t).max(0.0);
            if self.step < phrase.len() {
                let (k, beats) = phrase[self.step];
                let kk = PARTIALS[k];
                let cue = if self.step == 0 {
                    Cue::Blow { k: kk, vel: 0.6 }
                } else {
                    Cue::Tongue { k: kk, vel: 0.6 }
                };
                sound.cue(cue, lead);
                self.start(k, self.next_at, 0.6);
                self.next_at += beats * BEAT;
                self.step += 1;
            } else {
                // the phrase ends, and he waits while the wall gives it back (its last note comes back 1.7 s
                // after it), and a breath more
                sound.cue(Cue::Stop, lead);
                self.end_sounding(self.next_at);
                let wait = lake::TAPS[0].0 + 1.0;
                self.next_at += wait;
                self.step = 0;
                self.phrase += 1;
            }
        }
    }

    pub fn update(&mut self, sound: &Sound, t: f64) {
        self.t = t;
        self.boatman(sound, t);
        // a note is let go once its sound has crossed the lake, come back and passed the boat
        let gone = 2.0 * ECHO_M / lake::SOUND + 1.5;
        self.notes
            .retain(|n| n.off.is_none_or(|off| t - off < gone));
    }

    /// Fronts of note `n` now: how far its first and last sound have gone (m).
    pub fn reach(&self, n: &Note) -> (f64, f64) {
        if !self.speed_on {
            // sound that took no time is everywhere at once while it lasts
            return if n.off.is_some_and(|o| o < self.t) {
                (0.0, 0.0)
            } else {
                (1.0e4, 0.0)
            };
        }
        let front = (self.t - n.on).max(0.0) * lake::SOUND;
        let back = n.off.map_or(0.0, |o| (self.t - o).max(0.0) * lake::SOUND);
        (front, back)
    }

    /// When the wall's answer to the newest note reaches the boat, or None (s from now; negative once it has).
    pub fn answer(&self) -> Option<f64> {
        let n = self.notes.last()?;
        Some(n.on + 2.0 * ECHO_M / lake::SOUND - self.t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_choose_partials_low_to_high() {
        assert_eq!(partial_at(0.99, None), 0);
        assert_eq!(partial_at(0.01, None), 5);
        // held near a border it stays
        assert_eq!(partial_at(0.5 - 0.01, Some(2)), 2);
    }

    #[test]
    fn the_boatman_plays_and_waits_for_the_wall() {
        let s = Sound::default();
        let mut p = Play::new();
        let mut t = 0.0;
        let mut started = 0;
        while t < 20.0 {
            p.update(&s, t);
            started = started.max(p.notes.len());
            t += 1.0 / 60.0;
        }
        assert!(started >= 4, "he played {started} notes");
    }
}
