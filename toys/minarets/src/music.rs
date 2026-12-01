//! What the towers play: each turn at the end of a swing is a mezrab's stroke on the santur (`sound.rs`).
//! The tower swaying more carries the tune, a phrase of Avaz-e Esfahan on C walked a note every few
//! strokes; the other strikes the same note an octave down, as softly as it sways.

use crate::sound::{Hit, Sound};
use crate::towers::Event;

/// Avaz-e Esfahan on C, in cents above the C below middle C's octave: C D E♭ F G A-koron (a quarter tone
/// above A♭) B C. The phrase rises from G to the high C through the koron and comes back down to rest on C.
const PHRASE: [f32; 18] = [
    700.0, 850.0, 1100.0, 1200.0, 1100.0, 850.0, 700.0, 500.0, 300.0, 200.0, 0.0, 200.0, 300.0,
    500.0, 700.0, 850.0, 700.0, 500.0,
];
/// Middle C (Hz).
const C4: f32 = 261.63;
/// Strokes on one note before the tune moves on.
const RIZ: u32 = 4;

#[derive(Default)]
pub struct Music {
    step: usize,
    strokes: u32,
}

impl Music {
    /// Plays what the towers did; `amp` is each tower's sway now (m).
    pub fn play(&mut self, sound: &Sound, events: &[Event], amp: [f64; 2]) {
        for e in events {
            match *e {
                Event::Turn { tower, amp: a } => {
                    let vel = ((a / 0.05).powf(0.8)).min(1.3) as f32;
                    let pan = if tower == 0 { -0.55 } else { 0.55 };
                    let leads = amp[tower] >= amp[1 - tower];
                    let cents = PHRASE[self.step % PHRASE.len()];
                    let freq = C4 * 2f32.powf(cents / 1200.0);
                    if leads {
                        self.strokes += 1;
                        if self.strokes >= RIZ {
                            self.strokes = 0;
                            self.step += 1;
                        }
                        sound.hit(Hit::Santur { freq, vel, pan });
                    } else {
                        sound.hit(Hit::Santur {
                            freq: freq * 0.5,
                            vel: vel * 1.2,
                            pan,
                        });
                    }
                    if a > 0.03 {
                        sound.hit(Hit::Creak {
                            vel: ((a - 0.03) / 0.04) as f32,
                            pan,
                        });
                    }
                }
                Event::Bell { speed } => sound.hit(Hit::Bell {
                    vel: (speed / 2.0).min(1.0) as f32,
                }),
            }
        }
    }
}
