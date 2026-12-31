//! The toc de castells, as the gralles and the timbal play it while the tower is built: it starts as the
//! levels go up and plays as long as the loading takes; when the enxaneta reaches the top a trill on D and
//! E calls attention, and the G sounds as the arm goes up (the aleta); the coming down begins on three
//! falling notes, G, F, E; and when the tower is down whole a short closing tune, the sortida. So everyone
//! inside the tower, who can't see, hears how far it has got. In the mixolydian mode, in bars of two and
//! three beats run together.
//!
//! What is attested is that shape, those notes and the mode (`SOURCES.md`); the phrases between are ours,
//! written in the mode and the metre, not the tune any colla plays.

use crate::sound::{Hit, Sound};

/// Semitones above the G (392 Hz) and eighths; bars of 2 + 3 eighths.
type Phrase = &'static [(i8, u8)];

const LOADING: [Phrase; 4] = [
    &[
        (7, 2),
        (9, 1),
        (7, 1),
        (5, 1),
        (4, 2),
        (5, 1),
        (7, 2),
        (9, 2),
        (10, 1),
        (9, 1),
        (7, 1),
    ],
    &[
        (12, 2),
        (10, 1),
        (9, 1),
        (7, 1),
        (9, 2),
        (7, 1),
        (5, 1),
        (4, 1),
        (5, 2),
        (4, 1),
        (2, 2),
    ],
    &[
        (4, 2),
        (7, 3),
        (9, 1),
        (10, 1),
        (12, 3),
        (10, 2),
        (9, 1),
        (7, 2),
    ],
    &[(5, 2), (4, 1), (2, 1), (0, 1), (2, 2), (4, 3), (0, 5)],
];
const UNLOADING: [Phrase; 2] = [
    &[
        (-3, 2),
        (0, 1),
        (2, 1),
        (4, 1),
        (5, 2),
        (4, 1),
        (2, 2),
        (0, 2),
        (-2, 1),
        (-3, 2),
    ],
    &[
        (2, 2),
        (4, 1),
        (5, 1),
        (7, 1),
        (5, 2),
        (4, 1),
        (2, 2),
        (0, 5),
    ],
];
/// the three falling notes the descent begins on
const DOWN: Phrase = &[(0, 3), (-2, 3), (-3, 4)];
const SORTIDA: Phrase = &[
    (7, 1),
    (9, 1),
    (10, 1),
    (12, 2),
    (10, 1),
    (9, 1),
    (7, 3),
    (12, 5),
];

/// One eighth (s): a bar of five is 1 s, a phrase of three bars a level's climb.
const EIGHTH: f64 = 0.2;
const G: f64 = 392.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Quiet,
    Loading,
    Trill,
    Aleta,
    Unloading,
    Sortida,
}

pub struct Toc {
    pub part: Part,
    /// the phrase in its part, the note in the phrase, and when that note began (s)
    phrase: usize,
    note: usize,
    at: f64,
    /// the trill's turn and the timbal's eighth count
    flip: u32,
    eighths: u32,
    first: bool,
}

impl Default for Toc {
    fn default() -> Self {
        Toc {
            part: Part::Quiet,
            phrase: 0,
            note: 0,
            at: 0.0,
            flip: 0,
            eighths: 0,
            first: true,
        }
    }
}

fn hz(semi: i8) -> f32 {
    (G * 2f64.powf(semi as f64 / 12.0)) as f32
}

impl Toc {
    /// Moves to `part` at `t`, at once.
    pub fn set(&mut self, part: Part, t: f64, sound: &Sound) {
        if self.part == part {
            return;
        }
        self.part = part;
        self.phrase = 0;
        self.note = 0;
        self.at = t;
        self.flip = 0;
        self.first = true;
        match part {
            Part::Quiet => sound.hit(Hit::Gralla { hz: 0.0, vel: 0.0 }),
            Part::Aleta => {
                sound.hit(Hit::Gralla {
                    hz: hz(0),
                    vel: 1.0,
                });
                sound.hit(Hit::Timbal { vel: 1.0 });
            }
            _ => {}
        }
    }

    fn phrase(&self) -> Phrase {
        match self.part {
            Part::Loading => LOADING[self.phrase % LOADING.len()],
            Part::Unloading if self.phrase == 0 => DOWN,
            Part::Unloading => UNLOADING[(self.phrase - 1) % UNLOADING.len()],
            Part::Sortida => SORTIDA,
            _ => &[],
        }
    }

    /// Plays on to `t`. `ragged`: no one keeping time, the notes stretch and hurry.
    pub fn play(&mut self, t: f64, sound: &Sound, pace: f64) {
        match self.part {
            Part::Quiet => {}
            Part::Aleta => {
                if t - self.at > 1.6 {
                    // the G held, then a breath
                    sound.hit(Hit::Gralla { hz: 0.0, vel: 0.0 });
                    self.part = Part::Quiet;
                }
            }
            Part::Trill => {
                // a trill on D and E, quick
                while t >= self.at {
                    let semi = if self.flip.is_multiple_of(2) { -5 } else { -3 };
                    sound.hit(Hit::Gralla {
                        hz: hz(semi),
                        vel: 0.95,
                    });
                    if self.flip.is_multiple_of(4) {
                        sound.hit(Hit::Timbal { vel: 0.35 });
                    }
                    self.flip += 1;
                    self.at += 0.07;
                }
            }
            _ => self.melody(t, sound, pace),
        }
    }

    fn melody(&mut self, t: f64, sound: &Sound, pace: f64) {
        let mut guard = 0;
        while t >= self.at && guard < 8 {
            guard += 1;
            let p = self.phrase();
            if self.note >= p.len() {
                self.note = 0;
                self.phrase += 1;
                if self.part == Part::Sortida {
                    sound.hit(Hit::Gralla { hz: 0.0, vel: 0.0 });
                    self.part = Part::Quiet;
                    return;
                }
                continue;
            }
            let (semi, len) = p[self.note];
            let vel = if self.first { 1.0 } else { 0.85 };
            self.first = false;
            sound.hit(Hit::Gralla { hz: hz(semi), vel });
            // the timbal on the bar's two strong beats
            for k in 0..len {
                let e = self.eighths + k as u32;
                if e.is_multiple_of(5) || e % 5 == 2 {
                    sound.hit(Hit::Timbal {
                        vel: if e.is_multiple_of(5) { 0.8 } else { 0.5 },
                    });
                    break;
                }
            }
            self.eighths += len as u32;
            self.at += EIGHTH * len as f64 * pace;
            self.note += 1;
        }
        if t - self.at > 1.0 {
            // left far behind (a pause in the frames): pick up from now, don't race through
            self.at = t;
        }
    }
}
