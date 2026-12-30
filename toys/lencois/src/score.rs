//! The score: a choro in G, sixteen bars of two beats, at a walking tempo, and the action set to it as
//! Latini set his: he marked the music's measures in the margins of his sketches and the action fell on
//! them. Here the eggs ready to hatch wait for the next eighth note (`tick`), and what happens in the
//! lagoon plays the band (`play`): each egg that hatches is a note of the flute climbing the chord; the
//! rain plays the pandeiro, the fleas the cavaquinho's chords, the fish the guitar's bass; the traíra a
//! bassoon. Dry, the band falls silent but for the record's hiss and the wind. Called on the main thread;
//! it hands notes to the audio thread (`sound.rs`).

use crate::life::{Lagoon, Life};
use crate::sim::{Event, Weather};
use crate::sound::{Hit, Sound};

/// Beats a minute, and eighths a beat.
pub const TEMPO: f64 = 104.0;
const EIGHTHS: f64 = TEMPO * 2.0 / 60.0;

/// The form, a chord a bar: its root (MIDI) and its notes above the root (semitones).
const FORM: [(u8, [u8; 4]); 16] = [
    (55, [0, 4, 7, 12]),  // G
    (55, [0, 4, 7, 11]),  // Gmaj7
    (52, [0, 4, 7, 10]),  // E7
    (57, [0, 3, 7, 12]),  // Am
    (50, [0, 4, 7, 10]),  // D7
    (50, [0, 4, 10, 14]), // D9
    (55, [0, 4, 7, 12]),  // G
    (55, [0, 4, 9, 12]),  // G6
    (59, [0, 4, 7, 10]),  // B7
    (52, [0, 3, 7, 12]),  // Em
    (57, [0, 4, 7, 10]),  // A7
    (50, [0, 4, 7, 10]),  // D7
    (55, [0, 4, 7, 12]),  // G
    (52, [0, 4, 7, 10]),  // E7
    (57, [0, 3, 7, 10]),  // Am7
    (50, [0, 4, 7, 10]),  // D7
];

fn hz(midi: f64) -> f32 {
    (440.0 * 2f64.powf((midi - 69.0) / 12.0)) as f32
}

/// Pan from the world's x (the hollow is about ten units across).
fn pan(x: f64) -> f32 {
    (x / 5.0).clamp(-0.9, 0.9) as f32
}

#[derive(Default)]
pub struct Score {
    /// eighth notes since it began
    pos: f64,
    /// the eighth just reached, once per eighth
    eighth: i64,
    fresh: bool,
    /// the flute's place on the chord, climbing with each hatch
    climb: usize,
    /// till a raindrop may tick the pandeiro again
    tick_gap: f64,
}

impl Score {
    /// Moves the music on; true when an eighth note is reached.
    pub fn tick(&mut self, dt: f64) -> bool {
        self.pos += dt * EIGHTHS;
        let e = self.pos.floor() as i64;
        self.fresh = e != self.eighth;
        self.eighth = e;
        self.tick_gap -= dt;
        self.fresh
    }

    fn chord(&self) -> (u8, [u8; 4]) {
        FORM[(self.eighth.div_euclid(4)).rem_euclid(16) as usize]
    }

    /// A note of the chord: `k` counts up through its notes and octaves from `base` octaves above its root.
    fn tone(&self, k: usize, base: i32) -> f32 {
        let (root, notes) = self.chord();
        let n = notes[k % 4] as i32 + 12 * (base + (k / 4) as i32);
        hz(f64::from(root as i32 + n))
    }

    /// The music for this step: the band on the eighth, and a note for each thing that happened.
    pub fn play(&mut self, s: &Sound, w: &Weather, l: &mut Lagoon) {
        let (fleas, fish, wolf) = l.counts();
        s.set_wind(w.wind as f32);
        if self.fresh {
            self.band(s, w, fleas, fish, wolf);
        }
        for e in &w.events {
            match *e {
                Event::Drop(x) if self.tick_gap <= 0.0 => {
                    self.tick_gap = 0.09;
                    s.hit(Hit::Jingle {
                        vel: 0.35,
                        pan: pan(x),
                    });
                }
                Event::Joined => {
                    s.hit(Hit::Strum {
                        freqs: self.strum(),
                        vel: 1.0,
                        down: true,
                    });
                    s.hit(Hit::Bass {
                        freq: self.tone(0, -1),
                        vel: 1.0,
                    });
                }
                Event::Parted => s.hit(Hit::Bass {
                    freq: self.tone(0, -1),
                    vel: 0.6,
                }),
                Event::Gathered(x) => s.hit(Hit::Flute {
                    freq: self.tone(2, 1),
                    vel: 0.6,
                    len: 0.5,
                    trill: true,
                    pan: pan(x),
                }),
                _ => {}
            }
        }
        for e in l.events.drain(..) {
            self.life(s, e);
        }
    }

    fn life(&mut self, s: &Sound, e: Life) {
        match e {
            Life::Hatch(x) => {
                // each hatch a step up the chord, back down after two octaves
                self.climb = (self.climb + 1) % 9;
                s.hit(Hit::Flute {
                    freq: self.tone(self.climb, 1),
                    vel: 0.8,
                    len: 0.22,
                    trill: false,
                    pan: pan(x),
                });
            }
            Life::Born(x) => s.hit(Hit::Flute {
                freq: self.tone(3, 2),
                vel: 0.3,
                len: 0.08,
                trill: false,
                pan: pan(x),
            }),
            Life::Laid(x) => s.hit(Hit::Flute {
                freq: self.tone(0, 1),
                vel: 0.4,
                len: 0.35,
                trill: false,
                pan: pan(x),
            }),
            Life::Eaten(x) => s.hit(Hit::Block {
                vel: 0.6,
                pan: pan(x),
            }),
            Life::FishIn => s.hit(Hit::Strum {
                freqs: self.strum(),
                vel: 0.9,
                down: true,
            }),
            Life::Wakes => s.hit(Hit::Bassoon {
                freq: self.tone(0, -2),
                to: self.tone(2, -1),
                vel: 0.9,
                len: 1.4,
            }),
            Life::Burrows => s.hit(Hit::Bassoon {
                freq: self.tone(2, -1),
                to: self.tone(0, -2),
                vel: 0.7,
                len: 1.4,
            }),
            Life::Lunge(_) => s.hit(Hit::Bassoon {
                freq: self.tone(0, -1),
                to: self.tone(1, -1),
                vel: 0.8,
                len: 0.25,
            }),
            Life::Stranded(x) => s.hit(Hit::Flute {
                freq: self.tone(0, 0),
                vel: 0.35,
                len: 0.6,
                trill: false,
                pan: pan(x),
            }),
        }
    }

    /// The band on an eighth: the pandeiro while it rains, the cavaquinho while fleas swim, the guitar's
    /// bass while fish do, the bassoon's low note now and then while the traíra is out.
    fn band(&mut self, s: &Sound, w: &Weather, fleas: usize, fish: usize, wolf: bool) {
        let k = self.eighth.rem_euclid(4);
        if w.raining > 0.05 {
            let vel = (w.raining * 0.6).min(0.9) as f32;
            s.hit(Hit::Pandeiro {
                vel: if k == 0 { vel } else { vel * 0.55 },
                thump: k == 0 || k == 3,
            });
        }
        if fleas > 3 && (k == 1 || k == 3 || (k == 2 && self.eighth.rem_euclid(8) == 6)) {
            let vel = (0.25 + fleas as f32 / 70.0).min(0.8);
            s.hit(Hit::Strum {
                freqs: self.strum(),
                vel,
                down: k != 3,
            });
        }
        if fish > 0 && (k == 0 || k == 2) {
            let base = if k == 0 { 0 } else { 2 };
            s.hit(Hit::Bass {
                freq: self.tone(base, -1),
                vel: (0.4 + fish as f32 / 20.0).min(0.9),
            });
        } else if fish > 0 && k == 3 && self.eighth.rem_euclid(8) == 7 {
            // a little run into the next bar, as the seven-string guitar does
            s.hit(Hit::Bass {
                freq: self.tone(1, -1),
                vel: 0.5,
            });
        }
        if wolf && self.eighth.rem_euclid(32) == 0 {
            s.hit(Hit::Bassoon {
                freq: self.tone(0, -2),
                to: self.tone(0, -2),
                vel: 0.45,
                len: 1.0,
            });
        }
    }

    /// The cavaquinho's chord: four strings on the chord, high.
    fn strum(&self) -> [f32; 4] {
        [
            self.tone(0, 1),
            self.tone(1, 1),
            self.tone(2, 1),
            self.tone(3, 1),
        ]
    }

    /// A finger's tap: on the water a flute's rising run, on the sand the wood block.
    pub fn tapped(&mut self, s: &Sound, x: f64, water: bool) {
        if water {
            s.hit(Hit::Flute {
                freq: self.tone(0, 1),
                vel: 0.9,
                len: 0.3,
                trill: true,
                pan: pan(x),
            });
            s.hit(Hit::Flute {
                freq: self.tone(2, 1),
                vel: 0.6,
                len: 0.25,
                trill: false,
                pan: pan(x),
            });
        } else {
            s.hit(Hit::Block {
                vel: 0.9,
                pan: pan(x),
            });
        }
    }
}
