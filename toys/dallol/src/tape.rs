//! A shake is LOAD "": the field is read in again from tape, new. The ROM's loader hears the pilot
//! tone (half-waves of 2168 T-states, about 807 Hz), then the sync, then the data, a 0 as two
//! half-waves of 855 T-states and a 1 as two of 1710; the picture arrives as a SCREEN$ does, its
//! bitmap byte by byte in the display file's own order (a third of the screen at a time, each
//! character row's top lines first) in black on white, then its attributes. The real thing took
//! some twenty seconds for a screen; this one takes three.

use crate::beeper::Beeper;
use crate::screen::{Screen, BITMAP, SIZE};

const T: f32 = 1.0 / 3_500_000.0;
const PILOT_S: f32 = 0.9;
const DATA_S: f32 = 1.8;
const ATTR_S: f32 = 0.35;
pub const LENGTH: f32 = PILOT_S + DATA_S + ATTR_S;

pub struct Tape {
    pub t: f32,
    /// The screen as LOAD "" leaves it: cleared, white paper, black ink.
    old: Vec<u8>,
}

impl Tape {
    pub fn new() -> Tape {
        let mut cls = Screen::new();
        cls.cls(crate::screen::attr(0, 7, false, false));
        Tape {
            t: 0.0,
            old: cls.bytes,
        }
    }

    pub fn done(&self) -> bool {
        self.t >= LENGTH
    }

    /// Runs on; the tape's sound goes into the beeper when it starts: the pilot tone, the sync, and the
    /// data (drawn as the bit flipped at random at the data's mean rate, not real bytes).
    pub fn run(&mut self, b: &mut Beeper, dt: f32) {
        if self.t == 0.0 {
            b.cut();
            b.tone(PILOT_S, 1.0 / (2.0 * 2168.0 * T));
            b.tone((667.0 + 735.0) * T, 1.0 / ((667.0 + 735.0) * T));
            // a 0 flips the bit every 855 T-states, a 1 every 1710: about 3000 flips a second
            b.flips(DATA_S, 3000.0);
        }
        self.t += dt;
    }

    /// The display file as the loading has it now: the new picture's bitmap so far over the cleared
    /// screen's white paper, then its attributes.
    pub fn show(&self, new: &Screen, out: &mut Screen) {
        out.bytes.copy_from_slice(&self.old);
        if self.t < PILOT_S {
            return;
        }
        let k = ((self.t - PILOT_S) / DATA_S).clamp(0.0, 1.0);
        let n = (k * BITMAP as f32) as usize;
        out.bytes[..n].copy_from_slice(&new.bytes[..n]);
        if k >= 1.0 {
            let a = ((self.t - PILOT_S - DATA_S) / ATTR_S).clamp(0.0, 1.0);
            let m = BITMAP + (a * (SIZE - BITMAP) as f32) as usize;
            out.bytes[BITMAP..m].copy_from_slice(&new.bytes[BITMAP..m]);
        }
    }
}

impl Default for Tape {
    fn default() -> Self {
        Tape::new()
    }
}
