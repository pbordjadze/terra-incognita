//! What the rondalla plays, from what the dance did (`dance::Event`): the guitar's waltz on the poles'
//! strikes (the bass on the first beat, a chord on the others), the bandurria's tune on the dancer's
//! steps, the bamboo, her feet, the crowd's hands on a clean bar.
//!
//! The tune is our own, a waltz in D in the manner of the dance's music (not the traditional melody):
//! a note for every beat, eight bars round.

use crate::dance::{Event, Quality, Side};
use crate::sound::{Hit, Sound};

/// The tune, a note a beat, in semitones above D4; and each bar's chord (its root, in semitones above
/// D3, and whether it is minor).
const TUNE: [i32; 24] = [
    0, 4, 7, 9, 7, 4, 5, 4, 2, 4, 2, -3, 2, 5, 9, 11, 9, 7, 5, 4, 2, 0, -5, 0,
];
const CHORDS: [(i32, bool); 8] = [
    (0, false),
    (0, false),
    (5, false),
    (7, false),
    (2, true),
    (7, false),
    (7, false),
    (0, false),
];
const D4: f32 = 293.66;
const D3: f32 = 146.83;

fn semis(base: f32, s: i32) -> f32 {
    base * 2f32.powf(s as f32 / 12.0)
}

/// Plays one event of the dance; `streak` is the clean bars running.
pub fn play(sound: &Sound, e: &Event, streak: u32) {
    match *e {
        Event::Strike { clap, idx, bar } => {
            sound.hit(Hit::Bamboo {
                clap,
                vel: if clap { 1.0 } else { 0.55 },
                muffled: false,
            });
            let (root, minor) = CHORDS[bar.rem_euclid(8) as usize];
            if idx == 0 {
                sound.hit(Hit::Guitar {
                    freq: semis(D3, root - 12),
                    vel: 0.7,
                    wait: 0.0,
                });
            } else {
                // a strum: the chord's three notes, a few ms apart
                let third = if minor { 3 } else { 4 };
                for (k, s) in [0, third, 7].iter().enumerate() {
                    sound.hit(Hit::Guitar {
                        freq: semis(D3, root + s),
                        vel: 0.28,
                        wait: 0.012 * k as f32,
                    });
                }
            }
        }
        Event::Step {
            foot,
            quality,
            note,
            ..
        } => step(sound, foot, quality, note),
        Event::Stumble { foot } => {
            let pan = if foot == Side::Left { -0.4 } else { 0.4 };
            sound.hit(Hit::Foot { vel: 0.5, pan });
        }
        Event::Caught { .. } => caught(sound),
        Event::Clean { .. } => sound.hit(Hit::Claps {
            people: 2 + streak.min(12),
            secs: 0.35,
        }),
        Event::Best => best(sound),
        Event::Start { .. } => {}
    }
}

/// A step: her foot on the plaza, and the tune's note for that beat on the bandurria.
fn step(sound: &Sound, foot: Side, quality: Quality, note: usize) {
    let pan = if foot == Side::Left { -0.4 } else { 0.4 };
    sound.hit(Hit::Foot { vel: 1.0, pan });
    // and the step's own voice, nothing in the band's: the tikling's whistled call, rising. Two on a
    // perfect step (ti-kling), one on a good, and a rough one's sags
    let calls: &[(f32, f32, f32)] = match quality {
        Quality::Perfect => &[(1900.0, 2900.0, 0.0), (2300.0, 3500.0, 0.075)],
        Quality::Good => &[(1900.0, 2900.0, 0.0)],
        Quality::Rough => &[(1700.0, 1250.0, 0.0)],
    };
    for &(from, to, wait) in calls {
        sound.hit(Hit::Call {
            from,
            to,
            secs: 0.065,
            vel: 1.0,
            pan,
            wait,
        });
    }
    let freq = semis(D4, TUNE[note % TUNE.len()]);
    match quality {
        Quality::Perfect => {
            // and the note an octave up rings over it, so a perfect step is heard over the band
            sound.hit(Hit::Pluck {
                freq: freq * 2.0,
                vel: 0.7,
                pan,
                wait: 0.0,
                sour: false,
            });
            // a perfect step rings out with the bandurria's tremolo: the plectrum back and forth
            for k in 0..3 {
                sound.hit(Hit::Pluck {
                    freq,
                    vel: 1.0 - 0.25 * k as f32,
                    pan,
                    wait: 0.045 * k as f32,
                    sour: false,
                });
            }
        }
        Quality::Good => sound.hit(Hit::Pluck {
            freq,
            vel: 1.0,
            pan,
            wait: 0.0,
            sour: false,
        }),
        Quality::Rough => {
            // a rough step slips: the note sour, and a semitone under it a beat of a moment late
            for (k, f) in [(0.0, freq), (0.07, freq * 0.944)] {
                sound.hit(Hit::Pluck {
                    freq: f,
                    vel: 0.7,
                    pan,
                    wait: k,
                    sour: true,
                });
            }
        }
    }
}

/// Caught: the poles close dully on the ankle, and the bandurria laughs, a run tumbling down.
fn caught(sound: &Sound) {
    // the bird's call slides all the way down: a slide whistle's fall
    sound.hit(Hit::Call {
        from: 2200.0,
        to: 420.0,
        secs: 0.55,
        vel: 0.9,
        pan: 0.0,
        wait: 0.03,
    });
    sound.hit(Hit::Bamboo {
        clap: true,
        vel: 1.0,
        muffled: true,
    });
    // and the whole plaza's "oh!", then the bandurria laughing
    sound.hit(Hit::Gasp {
        people: 10,
        wait: 0.06,
    });
    for k in 0..7 {
        sound.hit(Hit::Pluck {
            freq: semis(D4, 12 - 2 * k),
            vel: 0.7,
            pan: 0.2,
            wait: 0.55 + 0.07 * k as f32,
            sour: k % 2 == 1,
        });
    }
}

/// The best beaten: the whole crowd's hands, and a flourish up the chord.
fn best(sound: &Sound) {
    sound.hit(Hit::Claps {
        people: 14,
        secs: 0.9,
    });
    for (k, s) in [12, 16, 19, 24].iter().enumerate() {
        sound.hit(Hit::Pluck {
            freq: semis(D4, *s),
            vel: 0.8,
            pan: 0.0,
            wait: 0.08 * k as f32,
            sour: false,
        });
    }
}
