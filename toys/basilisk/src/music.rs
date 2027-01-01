//! What the run plays on the marimba (`sound.rs`): every step a bar. The left foot is the bass player,
//! the root and the fifth of the chord in turn; the right is the melody, a step up the scale for each
//! sweet step in a row, so a streak is heard climbing, struck with two mallets a third apart once it is
//! going. The chord moves every eight steps, I–IV–V–I, as a son guanacasteco's might; the tune is ours.

use crate::run::{Event, Quality};
use crate::sound::{Hit, Sound};

/// The major scale in semitones.
const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
/// The bass's roots through the chords (semitones above the tonic): I, IV, V, I.
const CHORDS: [i32; 4] = [0, 5, 7, 0];
/// The tonic: G3 (Hz).
const TONIC: f32 = 196.0;

fn hz(semis: i32) -> f32 {
    TONIC * 2f32.powf(semis as f32 / 12.0)
}

/// The melody's note for the n-th scale step above the tonic's octave.
fn degree(n: i32) -> i32 {
    let o = n.div_euclid(7);
    SCALE[n.rem_euclid(7) as usize] + 12 * o + 12
}

#[derive(Default)]
pub struct Music {
    steps: u32,
}

impl Music {
    pub fn reset(&mut self) {
        self.steps = 0;
    }

    pub fn play(&mut self, sound: &Sound, events: &[Event]) {
        for e in events {
            match *e {
                Event::Step { foot, q, streak } => self.step(sound, foot, q, streak),
                Event::Stumble { foot } => {
                    sound.hit(Hit::Knock { pan: pan(foot) });
                    sound.hit(Hit::Slap {
                        vel: 0.6,
                        pan: pan(foot),
                    });
                }
                Event::Caught { foot } => {
                    // the water holds the foot: a glug, and the player's mallets land on a sour pair
                    sound.hit(Hit::Glug { vel: 0.9 });
                    for n in [-13, -12] {
                        sound.hit(Hit::Bar {
                            freq: hz(n),
                            vel: 0.7,
                            pan: pan(foot),
                            after: 0.0,
                        });
                    }
                }
                Event::Sink { .. } => {
                    sound.hit(Hit::Glug { vel: 1.3 });
                    // the melody runs down to the tonic
                    for (i, n) in [9, 7, 5, 4, 2, 0].iter().enumerate() {
                        let v = 0.55 - 0.07 * i as f32;
                        sound.hit(Hit::Bar {
                            freq: hz(degree(*n)),
                            vel: v,
                            pan: 0.3,
                            after: 0.09 * i as f32,
                        });
                    }
                }
                Event::Home => {
                    for n in 0..8 {
                        sound.hit(Hit::Bar {
                            freq: hz(degree(n + 2)),
                            vel: 0.5 + 0.06 * n as f32,
                            pan: 0.3,
                            after: 0.07 * n as f32,
                        });
                    }
                    sound.hit(Hit::Bar {
                        freq: hz(0),
                        vel: 1.0,
                        pan: -0.3,
                        after: 0.6,
                    });
                }
            }
        }
    }

    fn step(&mut self, sound: &Sound, foot: usize, q: Quality, streak: u32) {
        self.steps += 1;
        let chord = CHORDS[((self.steps / 8) % 4) as usize];
        sound.hit(Hit::Slap {
            vel: if q == Quality::Soon { 0.5 } else { 0.9 },
            pan: pan(foot),
        });
        if q == Quality::Soon {
            sound.hit(Hit::Knock { pan: pan(foot) });
            return;
        }
        let vel = if q == Quality::Sweet { 1.0 } else { 0.55 };
        if q == Quality::Sweet {
            // a sweet step's own sound, at once: a drop leaping off the water
            sound.hit(Hit::Plip {
                vel: 0.9 + 0.02 * streak.min(10) as f32,
                pan: pan(foot),
            });
        }
        if q == Quality::Sweet && streak > 0 && streak.is_multiple_of(5) {
            // every fifth sweet step in a row, the melody player strikes the top bars, an octave up
            for (i, d) in [7, 9, 11].iter().enumerate() {
                sound.hit(Hit::Bar {
                    freq: hz(degree(d + (streak / 5 % 3) as i32)),
                    vel: 0.7,
                    pan: 0.3,
                    after: 0.05 * i as f32,
                });
            }
        }
        if foot == 0 {
            // the bass: root, then fifth, an octave below the tonic
            let fifth = (self.steps / 2) % 2 == 1;
            let n = chord + if fifth { 7 } else { 0 } - 12;
            sound.hit(Hit::Bar {
                freq: hz(n),
                vel,
                pan: -0.3,
                after: 0.0,
            });
        } else {
            // the melody climbs with the streak, from the chord's root, and folds back after two octaves
            let up = (streak % 15) as i32;
            let base = SCALE.iter().position(|&s| s == chord % 12).unwrap_or(0) as i32;
            let n = degree(base + up);
            sound.hit(Hit::Bar {
                freq: hz(n),
                vel,
                pan: 0.3,
                after: 0.0,
            });
            if q == Quality::Sweet && streak >= 4 {
                sound.hit(Hit::Bar {
                    freq: hz(degree(base + up - 2)),
                    vel: vel * 0.6,
                    pan: 0.3,
                    after: 0.0,
                });
            }
        }
    }
}

fn pan(foot: usize) -> f32 {
    if foot == 0 {
        -0.4
    } else {
        0.4
    }
}
