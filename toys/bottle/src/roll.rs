//! The photoplayer's roll: what it plays by itself while nobody touches it, as the picture palaces' rolls played
//! on under a film. A barcarolle in six-eight, the boat song's rocking time: the left hand's bass on the first
//! and fourth eighths, the chord broken between, a chord to each two bars; and a tune over it read off the sea,
//! each of its notes the height on the screen of the next of the sea's bottles in turn (higher up the screen,
//! higher up the keys), so the tune changes as the bottles drift. It plays softer while a note is out, so the
//! reader's own marks are heard over it.

use crate::sound::{step_hz, Hit, Sound, CHORDS};

/// One eighth note (seconds), and eighths to the bar.
const EIGHTH: f64 = 0.42;
const BAR: u64 = 6;

#[derive(Default)]
pub struct Roll {
    next: f64,
    n: u64,
}

impl Roll {
    /// The chord the roll is on (an index into `CHORDS`).
    pub fn chord(&self) -> usize {
        ((self.n / (BAR * 2)) % CHORDS.len() as u64) as usize
    }

    /// Plays what falls due by `t`. `heights` gives the sea's bottles' heights on the screen (0 the top, 1 the
    /// foot), one asked for each tune note; `soft` scales it all (a note out, the close view).
    pub fn play(
        &mut self,
        t: f64,
        sound: &Sound,
        soft: f32,
        mut height: impl FnMut(u64) -> Option<f64>,
    ) {
        if t < self.next - 1.0 || t > self.next + 2.0 {
            // a jump in time (a pause, the first frame): start again from now
            self.next = t;
        }
        while t >= self.next {
            let beat = self.n % BAR;
            let chord = CHORDS[self.chord()];
            let amp = soft;
            match beat {
                0 => sound.hit(Hit::Piano, chord[0] * 0.5, 0.30 * amp),
                3 => sound.hit(Hit::Piano, chord[1] * 0.5, 0.22 * amp),
                1 | 4 => sound.hit(Hit::Piano, chord[1], 0.10 * amp),
                _ => sound.hit(Hit::Piano, chord[2], 0.09 * amp),
            }
            // the tune: on the first and fourth eighths, and now and then the sixth
            let tune = beat == 0 || beat == 3 || (beat == 5 && self.n % 4 == 1);
            if tune {
                if let Some(h) = height(self.n) {
                    let step = 13 - (h.clamp(0.0, 1.0) * 8.0).round() as i32;
                    sound.hit(Hit::Piano, step_hz(step), 0.26 * amp);
                }
            }
            self.n += 1;
            self.next += EIGHTH;
        }
    }
}
