//! The pianist: what the goats and a finger do, turned into notes (`sound.rs` plays them), and his slow
//! vamp under it, its chords changing as the glass of the sky is changed. Notes a few tens of
//! milliseconds apart (a rolled chord, a grace note, a tremolo) wait here in a short queue.

use crate::herd::Ev;
use crate::sound::{Hit, Sound};

/// One glass of the day: its two chords (bass, then the chord) and the scale the goats' notes are in.
struct Glass {
    chords: [[f32; 4]; 2],
    scale: [f32; 6],
}

fn midi(n: f32) -> f32 {
    440.0 * 2f32.powf((n - 69.0) / 12.0)
}

/// Afternoon: G major 7 and D major 7; sunset: E minor 9 and C major 7; night: A minor 9 and F major 7.
const GLASSES: [Glass; 3] = [
    Glass {
        chords: [[43.0, 59.0, 62.0, 66.0], [38.0, 57.0, 61.0, 66.0]],
        scale: [67.0, 69.0, 71.0, 74.0, 76.0, 78.0],
    },
    Glass {
        chords: [[40.0, 55.0, 59.0, 66.0], [36.0, 52.0, 55.0, 59.0]],
        scale: [64.0, 67.0, 69.0, 71.0, 74.0, 76.0],
    },
    Glass {
        chords: [[45.0, 60.0, 64.0, 71.0], [41.0, 57.0, 60.0, 64.0]],
        scale: [69.0, 71.0, 72.0, 76.0, 79.0, 81.0],
    },
];

/// The vamp's beat (s): a slow three.
const BEAT: f64 = 0.85;
const MAX_QUEUE: usize = 32;

pub struct Music {
    queue: Vec<(f64, Hit)>,
    beat: i64,
}

impl Default for Music {
    fn default() -> Music {
        Music {
            queue: Vec::with_capacity(MAX_QUEUE),
            beat: -1,
        }
    }
}

fn glass(day: f64) -> usize {
    let k = day.fract();
    if (0.5..0.66).contains(&k) {
        1
    } else if (0.66..0.88).contains(&k) {
        2
    } else {
        0
    }
}

fn pan(x: f64) -> f32 {
    (x / 3.0).clamp(-1.0, 1.0) as f32
}

impl Music {
    fn later(&mut self, at: f64, h: Hit) {
        if self.queue.len() < MAX_QUEUE {
            self.queue.push((at, h));
        }
    }

    /// The goats' notes for this step's events, the vamp's beat, and the queue's due notes.
    pub fn play(&mut self, sound: &Sound, events: &[Ev], t: f64, day: f64) {
        let g = &GLASSES[glass(day)];
        for e in events {
            self.event(sound, g, e, t);
        }
        let beat = (t / BEAT).floor() as i64;
        if beat != self.beat {
            self.beat = beat;
            let bar = beat.div_euclid(3);
            let ch = g.chords[bar.rem_euclid(2) as usize];
            match beat.rem_euclid(3) {
                0 => sound.hit(Hit::Key {
                    freq: midi(ch[0]),
                    vel: 0.42,
                    pan: -0.3,
                    ring: 3.0,
                }),
                1 => {
                    for (k, &n) in ch[1..].iter().enumerate() {
                        self.later(
                            t + 0.012 * k as f64,
                            Hit::Key {
                                freq: midi(n),
                                vel: 0.2,
                                pan: 0.1,
                                ring: 2.0,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
        let mut i = 0;
        while i < self.queue.len() {
            if self.queue[i].0 <= t {
                sound.hit(self.queue[i].1);
                self.queue.swap_remove(i);
            } else {
                i += 1;
            }
        }
        // a backgrounded toy's clock jump must not leave notes waiting forever
        self.queue.retain(|q| q.0 < t + 5.0);
    }

    fn event(&mut self, sound: &Sound, g: &Glass, e: &Ev, t: f64) {
        match *e {
            Ev::Land { x, y, big } => {
                // higher up the tree, higher up the scale
                let d = ((y / 0.9).floor().max(0.0) as usize).min(g.scale.len() - 1);
                let vel = (0.28 + 0.3 * (big / 1.3)) as f32;
                sound.hit(Hit::Key {
                    freq: midi(g.scale[d]),
                    vel,
                    pan: pan(x),
                    ring: 1.6,
                });
            }
            Ev::Bite { x } => {
                sound.hit(Hit::Key {
                    freq: midi(g.scale[5] + 12.0),
                    vel: 0.22,
                    pan: pan(x),
                    ring: 0.22,
                });
            }
            Ev::Spit { x } => {
                sound.hit(Hit::Key {
                    freq: midi(g.scale[3] + 12.0),
                    vel: 0.25,
                    pan: pan(x),
                    ring: 0.15,
                });
                self.later(
                    t + 0.07,
                    Hit::Key {
                        freq: midi(g.scale[1]),
                        vel: 0.3,
                        pan: pan(x),
                        ring: 0.6,
                    },
                );
            }
            Ev::Ripen { x, n, .. } => {
                for k in 0..n.clamp(3, 5) as usize {
                    let note = g.scale[k];
                    self.later(
                        t + 0.07 * k as f64,
                        Hit::Key {
                            freq: midi(note),
                            vel: 0.5,
                            pan: pan(x),
                            ring: 2.2,
                        },
                    );
                }
            }
            Ev::Bleat { x, kid } => sound.hit(Hit::Bleat { kid, pan: pan(x) }),
            Ev::Thud { x } => sound.hit(Hit::Thud {
                vel: 0.5,
                pan: pan(x),
            }),
            Ev::Sprout { x } => {
                sound.hit(Hit::Key {
                    freq: midi(g.scale[4] + 12.0),
                    vel: 0.3,
                    pan: pan(x),
                    ring: 2.5,
                });
            }
        }
    }

    /// A shaken tree: the leaves' patter, and a few low notes on the piano as hard as the shake.
    pub fn shake(&mut self, sound: &Sound, t: f64, day: f64, hard: f64) {
        let g = &GLASSES[glass(day)];
        sound.hit(Hit::Rustle {
            vel: (0.16 * hard) as f32,
        });
        let ch = g.chords[0];
        for k in 0..3 {
            let n = if k % 2 == 0 {
                ch[0] + 12.0
            } else {
                ch[0] + 19.0
            };
            self.later(
                t + 0.16 * k as f64,
                Hit::Key {
                    freq: midi(n),
                    vel: (0.12 + 0.06 * hard.min(1.5)) as f32,
                    pan: 0.0,
                    ring: 0.8,
                },
            );
        }
    }
}
