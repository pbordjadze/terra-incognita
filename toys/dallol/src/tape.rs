//! A shake is LOAD "": the field is read in again from tape, new. The ROM's loader hears the pilot
//! tone (half-waves of 2168 T-states, about 807 Hz), then the sync, then the data, a 0 as two
//! half-waves of 855 T-states and a 1 as two of 1710; the picture arrives as a SCREEN$ does, its
//! bitmap byte by byte in the display file's own order (a third of the screen at a time, each
//! character row's top lines first) in black on white, then its attributes. The real thing took
//! some twenty seconds for a screen; this one takes under three. The loader's messages are drawn in
//! letters of the toy's own.

use crate::beeper::Beeper;
use crate::screen::{Screen, BITMAP, SIZE};

const T: f32 = 1.0 / 3_500_000.0;
const PILOT_S: f32 = 0.6;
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
        // what the loader prints as it finds the program's header, and the screen's
        print(&mut cls, 0, 0, "Program: dallol");
        print(&mut cls, 0, 1, "Bytes: dallol");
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

/// The letters the loader prints, drawn here in the 8×8 cell (not the ROM's own font).
const GLYPHS: [(char, [u8; 8]); 14] = [
    ('P', [0x00, 0x7C, 0x42, 0x42, 0x7C, 0x40, 0x40, 0x00]),
    ('B', [0x00, 0x7C, 0x42, 0x7C, 0x42, 0x42, 0x7C, 0x00]),
    ('r', [0x00, 0x00, 0x2C, 0x30, 0x20, 0x20, 0x20, 0x00]),
    ('o', [0x00, 0x00, 0x3C, 0x42, 0x42, 0x42, 0x3C, 0x00]),
    ('g', [0x00, 0x00, 0x3E, 0x42, 0x42, 0x3E, 0x02, 0x3C]),
    ('a', [0x00, 0x00, 0x38, 0x04, 0x3C, 0x44, 0x3C, 0x00]),
    ('m', [0x00, 0x00, 0x6C, 0x52, 0x52, 0x52, 0x52, 0x00]),
    (':', [0x00, 0x00, 0x10, 0x00, 0x00, 0x10, 0x00, 0x00]),
    ('d', [0x00, 0x04, 0x04, 0x3C, 0x44, 0x44, 0x3C, 0x00]),
    ('l', [0x00, 0x20, 0x20, 0x20, 0x20, 0x20, 0x18, 0x00]),
    ('y', [0x00, 0x00, 0x44, 0x44, 0x44, 0x3C, 0x04, 0x38]),
    ('t', [0x00, 0x20, 0x78, 0x20, 0x20, 0x20, 0x18, 0x00]),
    ('e', [0x00, 0x00, 0x38, 0x44, 0x78, 0x40, 0x3C, 0x00]),
    ('s', [0x00, 0x00, 0x3C, 0x40, 0x38, 0x04, 0x78, 0x00]),
];

/// `text` in ink at character cell (cx, cy), a cell a letter, a space left as it is.
fn print(s: &mut Screen, cx: usize, cy: usize, text: &str) {
    for (k, ch) in text.chars().enumerate() {
        if let Some((_, rows)) = GLYPHS.iter().find(|(c, _)| *c == ch) {
            s.set_cell(cx + k, cy, rows);
        }
    }
}

impl Default for Tape {
    fn default() -> Self {
        Tape::new()
    }
}
