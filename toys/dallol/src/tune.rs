//! What the program plays on the beeper for what happens in the field: every sound is BEEP (a
//! duration and a pitch in semitones), a FOR loop of BEEPs, or the bit flipped at random.
//!
//! - a bubble bursting: one short BEEP, lower for a bigger bubble;
//! - a spring opening: a FOR loop falling from high to low;
//! - a cone rising a pixel: a tick, high;
//! - a spring heated by a finger: a FOR loop climbing as it heats, then the noise of the boil;
//! - a geyser: noise, then a fall; a spring going dry: two low notes;
//! - the guide's steps and the camels' feet: clicks; a crust breaking: a burst of noise.

use crate::beeper::Beeper;
use crate::brine::Event;

pub struct Tune {
    grow_wait: f32,
    heat_wait: f32,
}

impl Default for Tune {
    fn default() -> Self {
        Tune::new()
    }
}

impl Tune {
    pub fn new() -> Tune {
        Tune {
            grow_wait: 0.0,
            heat_wait: 0.0,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.grow_wait -= dt;
        self.heat_wait -= dt;
    }

    pub fn hear(&mut self, b: &mut Beeper, e: &Event) {
        match *e {
            Event::Pop { x, size, .. } => {
                // left to right a little higher, as the dome falls away (a choice, for the ear)
                let semis = (22.0 - 20.0 * size + x / 256.0 * 5.0).round();
                b.beep(0.018 + 0.035 * size, semis, size >= 1.0);
            }
            Event::Open { .. } => {
                let mut p = 34.0;
                while p >= 4.0 {
                    b.beep(0.014, p, p >= 34.0);
                    p -= 3.0;
                }
            }
            Event::Grow { .. } if self.grow_wait <= 0.0 => {
                self.grow_wait = 0.12;
                b.beep(0.006, 43.0, false);
            }
            Event::Grow { .. } => {}
            Event::Dry { .. } => {
                b.beep(0.07, -10.0, false);
                b.beep(0.11, -15.0, false);
            }
            Event::Geyser { .. } => {
                b.noise(0.4, 7000.0, true);
                let mut p = 24.0;
                while p >= -12.0 {
                    b.beep(0.012, p, false);
                    p -= 2.0;
                }
            }
            Event::Crunch { .. } => b.noise(0.07, 2500.0, true),
        }
    }

    /// A spring under a finger, at `heat` (0..1): the climbing loop, every so often.
    pub fn heating(&mut self, b: &mut Beeper, heat: f32) {
        if self.heat_wait > 0.0 {
            return;
        }
        if heat > 0.97 {
            self.heat_wait = 0.07;
            b.noise(0.05, 1800.0 + 3000.0 * heat, true);
        } else {
            self.heat_wait = 0.09;
            let base = (-6.0 + 36.0 * heat).round();
            b.beep(0.022, base, true);
            b.beep(0.022, base + 4.0, false);
        }
    }

    /// A foot coming down: a click.
    pub fn step(&mut self, b: &mut Beeper, low: bool) {
        if low {
            b.beep(0.004, -28.0, false);
        } else {
            b.beep(0.004, -18.0, false);
        }
    }
}
