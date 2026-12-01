//! The pianist, playing to the picture as cinema pianists did, from what he sees (`Ears`): a waltz while
//! the evening is calm; when the swarm is thick, the "hurry" of the silent-film pianist, diminished
//! sevenths in tremolo; a lament as the river fills with the dead; at dark, a few high notes. Over it he
//! catches what happens: every nymph that splits a grace note high up, a mating flower a rolled chord, a
//! fish a sforzando in the bass, a gull a run down the keys, a fly taken a bite of a second, a female
//! laying a falling sigh; a finger's shade a trill held as long as it is, and a finger dragging the
//! evening a glissando that follows it up and down the keys.

use crate::piano::Piano;
use crate::sound::Ears;
use std::sync::Arc;
use toy_kit::voice::Noise;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Silent,
    Calm,
    Hurry,
    Lament,
    Night,
}

/// A chord: its root (MIDI) and the intervals above it.
type Chord = (i32, [i32; 4]);
const CALM: [Chord; 4] = [
    (48, [0, 4, 7, 12]),
    (53, [0, 4, 7, 12]),
    (48, [0, 4, 7, 12]),
    (43, [0, 4, 7, 10]),
];
const HURRY: [Chord; 4] = [
    (48, [0, 3, 6, 9]),
    (49, [0, 3, 6, 9]),
    (50, [0, 3, 6, 9]),
    (47, [0, 3, 6, 9]),
];
const LAMENT: [Chord; 4] = [
    (45, [0, 3, 7, 12]),
    (41, [0, 4, 7, 12]),
    (48, [0, 4, 7, 12]),
    (40, [0, 4, 7, 10]),
];
/// C major across the keyboard, for the glissando.
const SCALE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

pub struct Pianist {
    ears: Arc<Ears>,
    noise: Noise,
    mode: Mode,
    chord: usize,
    /// Where in the bar (beats, 0..3), and the seconds a beat.
    beat: f32,
    sub: i32,
    /// Notes to let go: (key, seconds left).
    offs: [(i32, f32); 40],
    /// Grace notes owed for splits, and the wait till the next.
    owed: f32,
    wait: f32,
    trill: (f32, bool),
    gliss: i32,
    run: (i32, f32, i32),
    pedal_for: f32,
}

impl Pianist {
    pub fn new(ears: Arc<Ears>) -> Pianist {
        Pianist {
            ears,
            noise: Noise::new(0x50_17),
            mode: Mode::Silent,
            chord: 0,
            beat: 0.0,
            sub: -1,
            offs: [(-1, 0.0); 40],
            owed: 0.0,
            wait: 0.0,
            trill: (0.0, false),
            gliss: i32::MIN,
            run: (0, 0.0, 0),
            pedal_for: 0.0,
        }
    }

    fn chord_now(&self) -> Chord {
        let set = match self.mode {
            Mode::Hurry => &HURRY,
            Mode::Lament | Mode::Night => &LAMENT,
            _ => &CALM,
        };
        set[self.chord % 4]
    }

    /// A tone of the chord in the octave starting at `base`.
    fn tone(&self, k: usize, base: i32) -> i32 {
        let (root, iv) = self.chord_now();
        let pc = (root + iv[k % 4]).rem_euclid(12);
        base + (pc - base.rem_euclid(12)).rem_euclid(12)
    }

    fn play(&mut self, p: &mut Piano, key: i32, vel: f32, pan: f32, hold: f32) {
        p.strike(key, vel, pan);
        if let Some(slot) = self.offs.iter_mut().find(|o| o.0 < 0) {
            *slot = (key, hold);
        } else {
            p.release(key);
        }
    }

    fn pick_mode(&self) -> Mode {
        let e = &self.ears;
        let swarm = e.swarm.get();
        if e.running.get() < 0.5 {
            Mode::Silent
        } else if swarm > 0.5 {
            Mode::Hurry
        } else if e.spent.get() > 0.3 && swarm < 0.4 {
            Mode::Lament
        } else if e.hour.get() > 21.0 && swarm < 0.12 {
            Mode::Night
        } else {
            Mode::Calm
        }
    }

    fn tempo(&self) -> f32 {
        let swarm = self.ears.swarm.get().clamp(0.0, 1.0);
        match self.mode {
            Mode::Hurry => 132.0 + 40.0 * swarm,
            Mode::Lament => 84.0,
            Mode::Night => 56.0,
            _ => 120.0 + 30.0 * swarm,
        }
    }

    /// A little time has passed (`dt` seconds): let go of what's due, play what's owed, keep the beat.
    pub fn think(&mut self, p: &mut Piano, dt: f32) {
        for o in &mut self.offs {
            if o.0 >= 0 {
                o.1 -= dt;
                if o.1 <= 0.0 {
                    p.release(o.0);
                    o.0 = -1;
                }
            }
        }
        self.catch(p, dt);
        self.accompany(p, dt);
        self.pedal_for -= dt;
    }

    /// What happens on the screen, caught as it happens.
    fn catch(&mut self, p: &mut Piano, dt: f32) {
        let e = self.ears.clone();
        let at = e.at.get().clamp(-1.0, 1.0);
        if e.fish.take() > 0.0 {
            let root = self.chord_now().0;
            self.play(p, root - 24, 0.95, at, 0.9);
            self.play(p, root - 12, 0.9, at, 0.9);
            for k in 0..4 {
                let key = 60 + root.rem_euclid(12) + 3 * k;
                self.play(p, key, 0.7, at, 0.5);
            }
            self.pedal_for = 1.4;
        }
        if e.gulls.take() > 0.0 {
            self.run = (96, 0.0, 11);
        }
        if e.taken.take() > 0.0 {
            let k = self.tone(0, 84);
            self.play(p, k, 0.45, at, 0.08);
            self.play(p, k + 1, 0.4, at, 0.08);
        }
        let flowers = e.flowers.take();
        if flowers > 0.0 {
            for k in 0..4 {
                let key = self.tone(k, 67);
                let pan = self.noise.white() * 0.6;
                self.play(
                    p,
                    key + 12 * (k as i32 / 3),
                    0.32 + 0.1 * (k as f32),
                    pan,
                    0.6,
                );
            }
        }
        if e.lays.take() > 0.0 {
            let k = self.tone(2, 74);
            self.play(p, k + 2, 0.28, 0.3, 0.2);
            self.play(p, k, 0.24, 0.3, 0.5);
        }
        self.owed = (self.owed + e.splits.take() * 0.5).min(8.0);
        self.wait -= dt;
        if self.owed >= 1.0 && self.wait <= 0.0 {
            self.owed -= 1.0;
            let (a, b) = (self.noise.uniform(), self.noise.uniform());
            let k = self.tone((a * 4.0) as usize, 79 + 12 * (b * 1.6) as i32);
            let vel = 0.12 + 0.2 * self.noise.uniform();
            let pan = self.noise.white() * 0.8;
            self.play(p, k, vel, pan, 0.1);
            self.wait = 1.0 / 9.0;
        }
        self.runs(p, dt);
        self.drag(p);
        self.trill(p, dt);
    }

    /// A gull's run down the keys.
    fn runs(&mut self, p: &mut Piano, dt: f32) {
        if self.run.2 <= 0 {
            return;
        }
        self.run.1 -= dt;
        if self.run.1 <= 0.0 {
            let key = self.run.0;
            self.play(p, key, 0.5, -0.3, 0.1);
            self.run = (
                key - if key % 12 == 4 || key % 12 == 11 {
                    1
                } else {
                    2
                },
                0.034,
                self.run.2 - 1,
            );
        }
    }

    /// The glissando under a dragging finger: a note each time the hour crosses a step of the scale.
    fn drag(&mut self, p: &mut Piano) {
        let drag = self.ears.drag.get();
        if drag == 0.0 {
            self.gliss = i32::MIN;
            return;
        }
        let hour = self.ears.hour.get();
        let step = ((hour - 17.5) / 4.25 * 28.0).floor() as i32;
        if step != self.gliss {
            let deg = step.rem_euclid(7) as usize;
            let key = 55 + 12 * step.div_euclid(7) + SCALE[deg];
            let vel = (0.25 + 0.4 * drag.abs().min(1.0)).min(0.7);
            self.play(
                p,
                key.clamp(40, 100),
                vel,
                (step as f32 / 14.0 - 1.0).clamp(-1.0, 1.0),
                0.15,
            );
            self.gliss = step;
        }
    }

    /// A trill under the finger's shade, as long as it's held.
    fn trill(&mut self, p: &mut Piano, dt: f32) {
        let shade = self.ears.shade.get();
        if shade < 0.1 {
            return;
        }
        self.trill.0 -= dt;
        if self.trill.0 <= 0.0 {
            let base = self.tone(0, 72);
            let key = if self.trill.1 { base + 1 } else { base };
            self.trill.1 = !self.trill.1;
            self.play(p, key, 0.2 + 0.35 * shade, 0.1, 0.07);
            self.trill.0 = 1.0 / 13.0;
        }
    }

    /// The left hand and the beat: a waltz, the hurry's tremolo, the lament, the night's few notes.
    fn accompany(&mut self, p: &mut Piano, dt: f32) {
        let spb = 60.0 / self.tempo();
        self.beat += dt / spb;
        if self.beat >= 3.0 {
            self.beat -= 3.0;
            self.sub = -1;
            self.mode = self.pick_mode();
            self.chord = (self.chord + 1) % 4;
        }
        // sixteenths: four a beat
        let sub = (self.beat * 4.0) as i32;
        if sub == self.sub {
            return;
        }
        self.sub = sub;
        p.pedal = self.pedal_for > 0.0
            || matches!(self.mode, Mode::Lament | Mode::Night)
            || (self.mode == Mode::Calm && sub < 11);
        self.bar(p, sub, spb);
    }

    /// What the hands play on this sixteenth of the bar, by the mood.
    fn bar(&mut self, p: &mut Piano, sub: i32, spb: f32) {
        let swarm = self.ears.swarm.get().clamp(0.0, 1.0);
        let (beat, part) = (sub / 4, sub % 4);
        match self.mode {
            Mode::Silent => {}
            Mode::Calm => {
                if part == 0 {
                    if beat == 0 {
                        let root = self.chord_now().0;
                        self.play(p, root - 12, 0.5, -0.4, spb * 1.5);
                    } else {
                        for k in 1..4 {
                            let key = self.tone(k, 55);
                            self.play(p, key, 0.26, -0.2, spb * 0.45);
                        }
                    }
                }
            }
            Mode::Hurry => {
                // the hurry: the left hand's octaves in eighths, the right hand's chord shaken in a tremolo
                let root = self.chord_now().0;
                if part % 2 == 0 {
                    let lo = if part == 0 { root - 12 } else { root };
                    self.play(p, lo, 0.22 + 0.25 * swarm, -0.4, spb * 0.4);
                }
                let k = if sub % 2 == 0 { 0 } else { 2 };
                let key = self.tone(k + (beat as usize % 2), 72);
                self.play(p, key, 0.1 + 0.18 * swarm, 0.3, spb * 0.2);
            }
            Mode::Lament => {
                // a slow broken chord, up the bar
                let k = sub as usize % 4;
                if part == 0 || part == 2 {
                    let key = if sub == 0 {
                        self.chord_now().0 - 12
                    } else {
                        self.tone(k, 57)
                    };
                    self.play(p, key, 0.3, -0.1, spb * 2.0);
                }
            }
            Mode::Night => {
                if sub == 0 && self.noise.uniform() < 0.7 {
                    let a = self.noise.uniform();
                    let pan = self.noise.white() * 0.7;
                    let key = self.tone((a * 4.0) as usize, 84);
                    self.play(p, key, 0.18, pan, spb * 2.0);
                }
            }
        }
    }
}
