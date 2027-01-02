//! The pianist at the screen, and what each desk of strings plays: a slow waltz in G whose harmony walks up
//! a chord as the gap closes by an eighth (back down when it springs open), an agitato on a diminished
//! seventh while the leaf slips, quicker and louder the harder the room hauls, a run up when it gives, a cadence for each woven seam and a flourish for a
//! finished nest; under the rain, the effects man's thunder.

use crate::sim::{Event, Nest, Stage, Who};
use crate::sound::{Bowed, Hit, Params, Sound, DESKS};

/// The waltz's chords, bass first, then three to play above.
pub const CHORDS: [[f32; 4]; 8] = [
    [43.0, 59.0, 62.0, 67.0], // G
    [40.0, 59.0, 64.0, 67.0], // E minor
    [36.0, 60.0, 64.0, 67.0], // C
    [45.0, 60.0, 64.0, 67.0], // A minor seventh
    [38.0, 57.0, 62.0, 66.0], // D
    [35.0, 59.0, 62.0, 66.0], // B minor
    [38.0, 60.0, 62.0, 66.0], // D seventh
    [43.0, 62.0, 67.0, 71.0], // G, high
];
const DIM: [f32; 4] = [42.0, 57.0, 60.0, 63.0];
const BEAT: f64 = 60.0 / 80.0;

/// The chord the music is on for a seam this far closed.
pub fn chord(progress: f32, stage: Stage) -> u8 {
    match stage {
        Stage::Weave | Stage::Shift(_) | Stage::Done(_) => 7,
        Stage::Rain(_) => 1,
        Stage::Pull => ((progress.clamp(0.0, 1.0) * 7.0).floor() as u8).min(6),
    }
}

/// A phone's own note: a chord tone by its ant's number, odd numbers an octave up (violins), even violas.
pub fn desk(chord: u8, ant: u8) -> (f32, f32) {
    let c = CHORDS[(chord % 8) as usize];
    let tone = c[1 + (ant as usize % 3)];
    if ant % 2 == 1 {
        (tone + 12.0, 1.0)
    } else {
        (tone, 0.72)
    }
}

#[derive(Default)]
pub struct Pianist {
    next: f64,
    beat: u32,
    run: Vec<(f64, f32, f32)>,
}

impl Pianist {
    fn key(sound: &Sound, midi: f32, vel: f32) {
        let pan = ((midi - 60.0) / 30.0).clamp(-0.7, 0.7);
        sound.hit(Hit::Piano { midi, vel, pan });
    }

    /// The screen's music this frame.
    pub fn play(&mut self, sound: &Sound, nest: &Nest, t: f64, quiet: bool) {
        let ch = chord(nest.progress(), nest.stage);
        for e in &nest.events {
            self.answer(sound, *e, ch, t);
        }
        self.rest(sound, nest, ch, t, quiet);
    }

    /// A phrase for something that happened.
    fn answer(&mut self, sound: &Sound, e: Event, ch: u8, t: f64) {
        {
            match e {
                Event::Gives => {
                    let c = CHORDS[ch as usize];
                    for (k, m) in [c[1], c[2], c[3], c[1] + 12.0].iter().enumerate() {
                        self.later(t + 0.09 * k as f64, *m, 0.38);
                    }
                }
                Event::Shut => {
                    for m in &CHORDS[7][1..] {
                        Self::key(sound, *m + 12.0, 0.45);
                    }
                }
                Event::Woven => {
                    for (k, m) in [CHORDS[6], CHORDS[7]].iter().enumerate() {
                        for n in m {
                            self.later(t + 0.5 * k as f64, *n, 0.55);
                        }
                    }
                }
                Event::Built => {
                    for k in 0..8 {
                        let m = [55.0, 59.0, 62.0, 67.0, 71.0, 74.0, 79.0, 83.0][k];
                        self.later(t + 0.11 * k as f64, m, 0.5);
                    }
                }
                Event::RainCame => sound.hit(Hit::Thunder { vel: 0.9 }),
                Event::Begin => {
                    for (k, m) in [62.0, 64.0, 66.0, 67.0].iter().enumerate() {
                        self.later(t + 0.16 * k as f64, *m, 0.4);
                    }
                }
                _ => {}
            }
        }
    }

    /// The runs due now, and the waltz's beat (or the agitato's tremolo while a chain slips).
    fn rest(&mut self, sound: &Sound, nest: &Nest, ch: u8, t: f64, quiet: bool) {
        while let Some(i) = self.run.iter().position(|r| r.0 <= t) {
            let (_, m, v) = self.run.swap_remove(i);
            Self::key(sound, m, v);
        }
        if t + 2.0 < self.next {
            self.next = t;
        }
        let slipping = nest.moving() > 0 && matches!(nest.stage, Stage::Pull);
        // the harder the room hauls, the quicker and louder the pianist plays: the room hears its own pull
        let haul = if matches!(nest.stage, Stage::Pull | Stage::Weave) {
            ((nest.tension - 0.6) / 1.2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let step = if slipping {
            BEAT / 4.0
        } else {
            BEAT / (1.0 + 0.45 * f64::from(haul))
        };
        if t >= self.next {
            self.next = t.max(self.next) + step;
            self.beat = self.beat.wrapping_add(1);
            let soft = if quiet { 0.5 } else { 1.0 } * (0.85 + 0.35 * haul);
            if slipping {
                // the agitato: the diminished seventh's tremolo, bass and treble in turn
                let k = (self.beat % 4) as usize;
                let m = if k.is_multiple_of(2) {
                    DIM[0] + if k == 2 { 12.0 } else { 0.0 }
                } else {
                    DIM[1 + (self.beat as usize / 2) % 3]
                };
                Self::key(sound, m, 0.3 * soft);
                return;
            }
            let c = if matches!(nest.stage, Stage::Rain(_)) {
                CHORDS[1]
            } else {
                CHORDS[ch as usize]
            };
            match self.beat % 3 {
                0 => Self::key(sound, c[0], 0.42 * soft),
                _ => {
                    for m in &c[1..] {
                        Self::key(sound, *m, 0.2 * soft);
                    }
                }
            }
            if matches!(nest.stage, Stage::Rain(_)) && self.beat % 9 == 4 {
                sound.hit(Hit::Thunder { vel: 0.45 });
            }
        }
    }

    fn later(&mut self, at: f64, m: f32, v: f32) {
        if self.run.len() < 48 {
            self.run.push((at, m, v));
        }
    }
}

/// The screen's strings: the colony's cellos always; a finger's own violin; alone (no phones), the colony's
/// upper desks too, which the phones play when they are here.
pub fn screen_desks(nest: &Nest, phones: bool, rain: f32) -> Params {
    let ch = chord(nest.progress(), nest.stage) as usize;
    let c = CHORDS[ch];
    let slipping = if nest.moving() > 0 { 1.0 } else { 0.0 };
    let pulling = matches!(nest.stage, Stage::Pull | Stage::Weave);
    let colony = if pulling {
        (0.25 + 0.5 * nest.tension.min(1.2)).min(0.8)
    } else {
        0.1
    };
    let mut desks = [Bowed::default(); DESKS];
    desks[0] = Bowed {
        midi: c[0] + 12.0,
        level: colony * 0.8,
        agitato: slipping,
        pan: -0.3,
        body: 0.42,
    };
    let hand = nest
        .chains
        .iter()
        .flat_map(|c| &c.ants)
        .find(|a| a.who == Who::Hand)
        .map_or(0.0, |a| a.effort);
    let (m, body) = desk(ch as u8, 1);
    desks[1] = Bowed {
        midi: m,
        level: hand * if pulling { 0.9 } else { 0.0 },
        agitato: slipping,
        pan: 0.2,
        body,
    };
    if !phones {
        for k in 0..2 {
            let (m, body) = desk(ch as u8, 2 + k as u8);
            desks[2 + k] = Bowed {
                midi: m,
                level: colony * 0.45,
                agitato: slipping,
                pan: if k == 0 { -0.5 } else { 0.5 },
                body,
            };
        }
    }
    Params { desks, rain }
}
