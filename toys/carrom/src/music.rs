//! The club's radio: Tamil film music of the 1960s as Viswanathan–Ramamoorthy scored it (SOURCES.md: the
//! accordion, the piccolo, the xylophone, the tuba and new percussion, a light orchestra in a studio), heard
//! through a small valve radio on the club's shelf. It plays only what the board does: a xylophone note for
//! each carromman you pocket, climbing the scale as your turn goes on (Mohanam, the five-note raga that film
//! songs leant on); the piccolo's trill when the queen goes in; the accordion's chord when she is covered; the
//! tuba's sigh for a due; a short phrase with bongos when a board is won, a longer one for the game.
//!
//! Every note is made here from partials (no samples): `Note`s scheduled a few milliseconds ahead in a fixed
//! array, so the audio thread never allocates.

use std::f32::consts::TAU;
use toy_kit::voice::{rest, sine, Noise};

/// Sa of the scale (Hz): D above middle C.
const SA: f32 = 293.66;
/// Mohanam: Sa Ri2 Ga3 Pa Dha2 (the major pentatonic), as semitones.
const MOHANAM: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

/// A degree of the scale (0 is Sa; 5 is Sa an octave up) as a frequency.
pub fn degree(n: i32) -> f32 {
    let o = n.div_euclid(5);
    let s = MOHANAM[n.rem_euclid(5) as usize] + 12.0 * o as f32;
    SA * (s / 12.0).exp2()
}

/// The radio's tunes (degree of Mohanam, beats), invented in the manner of a film song's orchestral
/// interlude, not quoted: a board's break, a won board, a won game.
#[rustfmt::skip] // a tune, laid out as one
const OPENING: &[(i32, u8)] = &[
    (3, 1), (4, 1), (5, 2), (4, 1), (5, 1), (7, 2), (6, 1), (5, 1), (4, 1), (3, 1), (5, 4),
];
#[rustfmt::skip] // a tune, laid out as one
const BOARD: &[(i32, u8)] = &[
    (5, 1), (4, 1), (3, 1), (2, 1), (3, 2), (5, 2), (4, 1), (3, 1), (2, 1), (1, 1), (2, 4),
];
#[rustfmt::skip] // a tune, laid out as one
const GAME: &[(i32, u8)] = &[
    (5, 1), (4, 1), (3, 1), (2, 1), (3, 2), (5, 2), (4, 1), (3, 1), (2, 1), (1, 1), (2, 4),
    (5, 1), (7, 1), (8, 2), (7, 1), (6, 1), (5, 2), (4, 1), (5, 1), (7, 1), (6, 1), (5, 4),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instrument {
    Xylophone,
    Accordion,
    /// The accordion playing the tune's line: brighter, with the player's vibrato.
    Lead,
    Piccolo,
    Tuba,
    Bongo,
}

/// A note waiting or sounding.
#[derive(Clone, Copy, Debug)]
struct Note {
    inst: Instrument,
    freq: f32,
    vel: f32,
    /// Samples until it starts; then its age in samples.
    wait: f32,
    age: f32,
    dur: f32,
    phase: [f32; 8],
    on: bool,
}

const NOTES: usize = 128;

pub struct Band {
    notes: [Note; NOTES],
    noise: Noise,
    rate: f32,
    /// The radio: its band (two one-pole highs and lows), and how long it has been playing (its hiss).
    hp: [f32; 2],
    lp: [f32; 2],
    playing: f32,
}

impl Band {
    pub fn new() -> Band {
        Band {
            notes: [Note {
                inst: Instrument::Bongo,
                freq: 0.0,
                vel: 0.0,
                wait: 0.0,
                age: 0.0,
                dur: 0.0,
                phase: [0.0; 8],
                on: false,
            }; NOTES],
            noise: Noise::new(0xB0_4D),
            rate: 48_000.0,
            hp: [0.0; 2],
            lp: [0.0; 2],
            playing: 0.0,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate.max(8000.0);
    }

    /// A note `after` seconds from now.
    pub fn play(&mut self, inst: Instrument, freq: f32, vel: f32, after: f32, dur: f32) {
        let slot = self.notes.iter().position(|n| !n.on).unwrap_or_else(|| {
            // the oldest gives way
            let mut best = 0;
            for (i, n) in self.notes.iter().enumerate() {
                if n.age > self.notes[best].age {
                    best = i;
                }
            }
            best
        });
        self.notes[slot] = Note {
            inst,
            freq,
            vel: vel.clamp(0.0, 1.5),
            wait: after.max(0.0) * self.rate,
            age: 0.0,
            dur: dur * self.rate,
            phase: [0.0; 8],
            on: true,
        };
    }

    /// The phrases.
    pub fn pocket(&mut self, run: u32) {
        let n = degree(5 + run.min(9) as i32);
        self.play(Instrument::Xylophone, n, 0.8, 0.0, 0.6);
    }

    pub fn queen(&mut self) {
        for k in 0..10 {
            let f = if k % 2 == 0 { degree(12) } else { degree(13) };
            self.play(Instrument::Piccolo, f, 0.45, k as f32 * 0.07, 0.08);
        }
    }

    pub fn covered(&mut self) {
        for d in [0, 2, 4] {
            self.play(Instrument::Accordion, degree(d), 0.5, 0.0, 0.9);
        }
        for (k, d) in [5, 7, 8, 10].iter().enumerate() {
            self.play(
                Instrument::Xylophone,
                degree(*d),
                0.6,
                0.1 + k as f32 * 0.09,
                0.5,
            );
        }
    }

    pub fn due(&mut self) {
        self.play(Instrument::Tuba, degree(-3), 0.8, 0.0, 0.32);
        self.play(Instrument::Tuba, degree(-5) * 0.94, 0.8, 0.36, 0.6);
    }

    pub fn board(&mut self, long: bool) {
        let chords: &[[i32; 3]] = if long {
            &[
                [0, 2, 4],
                [3, 5, 7],
                [1, 3, 6],
                [0, 2, 4],
                [3, 5, 7],
                [0, 2, 5],
            ]
        } else {
            &[[0, 2, 4], [3, 5, 7], [0, 2, 5]]
        };
        let beat = 0.26;
        self.tune(if long { GAME } else { BOARD }, 0.0, beat * 0.5, 0.1);
        for (k, c) in chords.iter().enumerate() {
            let at = k as f32 * beat * 2.0;
            for &d in c {
                self.play(Instrument::Accordion, degree(d - 5), 0.36, at, beat * 1.8);
            }
            self.play(Instrument::Tuba, degree(c[0] - 5), 0.6, at, beat * 0.8);
            self.play(Instrument::Bongo, 520.0, 0.6, at + beat, 0.2);
            self.play(Instrument::Bongo, 360.0, 0.7, at + beat * 1.5, 0.2);
            self.play(
                Instrument::Xylophone,
                degree(c[2] + 5),
                0.5,
                at + beat * 0.5,
                0.4,
            );
        }
    }

    /// A board's break: the radio strikes up, an accordion's chord and the xylophone climbing to Sa.
    pub fn opening(&mut self) {
        for d in [0, 2, 4] {
            self.play(Instrument::Accordion, degree(d), 0.4, 0.05, 1.1);
        }
        self.play(Instrument::Tuba, degree(-5), 0.55, 0.05, 0.5);
        self.tune(OPENING, 0.15, 0.17, 0.0);
    }

    /// A tune: the lead accordion playing its line (degree, beats), the piccolo doubling it an octave up, a
    /// tuba on each bar's first beat and the bongos between, from `at` (s), `beat` long a beat.
    fn tune(&mut self, line: &[(i32, u8)], at: f32, beat: f32, lift: f32) {
        let mut t = at;
        for (k, &(d, beats)) in line.iter().enumerate() {
            let len = beats as f32 * beat;
            self.play(Instrument::Lead, degree(d), 0.95 + lift, t, len * 0.9);
            if k % 2 == 0 {
                self.play(Instrument::Piccolo, degree(d + 5), 0.32, t, len * 0.8);
            }
            t += len;
        }
        let bars = ((t - at) / (beat * 4.0)).ceil() as usize;
        for b in 0..bars {
            let bt = at + b as f32 * beat * 4.0;
            let root = line[(b * line.len() / bars.max(1)).min(line.len() - 1)].0;
            self.play(
                Instrument::Tuba,
                degree(root.rem_euclid(5) - 5),
                0.5,
                bt,
                beat * 1.5,
            );
            self.play(Instrument::Bongo, 520.0, 0.45, bt + beat, 0.2);
            self.play(Instrument::Bongo, 360.0, 0.5, bt + beat * 2.5, 0.2);
        }
    }

    /// A won board's `n`th point counted in: a short xylophone note, climbing.
    pub fn count(&mut self, n: u32) {
        self.play(
            Instrument::Xylophone,
            degree(n.min(14) as i32),
            0.5,
            0.0,
            0.25,
        );
        self.play(Instrument::Bongo, 600.0, 0.25, 0.0, 0.1);
    }

    pub fn turn(&mut self) {
        self.play(Instrument::Bongo, 540.0, 0.35, 0.0, 0.2);
        self.play(Instrument::Bongo, 380.0, 0.4, 0.12, 0.2);
    }

    /// The next sample, through the radio (mono).
    pub fn tick(&mut self) -> f32 {
        let mut out = 0.0;
        let mut any = false;
        let rate = self.rate;
        for i in 0..NOTES {
            if !self.notes[i].on {
                continue;
            }
            any = true;
            let n = &mut self.notes[i];
            if n.wait > 0.0 {
                n.wait -= 1.0;
                continue;
            }
            let (s, done) = voice(n, rate, &mut self.noise);
            out += s;
            n.age += 1.0;
            if done {
                n.on = false;
            }
        }
        self.playing = if any {
            (self.playing + 1.0 / rate).min(10.0)
        } else {
            rest(self.playing * 0.9995)
        };
        // the radio's speaker: a narrow band, a little overdriven valve, and its hiss while it plays
        let hiss = self.noise.white() * 0.004 * (self.playing * 4.0).min(1.0);
        let x = out + hiss;
        let a_hp = (-TAU * 280.0 / rate).exp();
        let a_lp = (-TAU * 3800.0 / rate).exp();
        self.hp[0] = rest(a_hp * (self.hp[0] + x - self.hp[1]));
        self.hp[1] = x;
        let y = self.hp[0];
        self.lp[0] = rest(self.lp[0] + (1.0 - a_lp) * (y - self.lp[0]));
        self.lp[1] = rest(self.lp[1] + (1.0 - a_lp) * (self.lp[0] - self.lp[1]));
        (self.lp[1] * 1.6).tanh() * 0.62
    }
}

impl Default for Band {
    fn default() -> Self {
        Band::new()
    }
}

/// One sample of a note, and whether it has ended.
fn voice(n: &mut Note, rate: f32, noise: &mut Noise) -> (f32, bool) {
    let t = n.age / rate;
    let add = |k: usize, f: f32, amp: f32, ph: &mut [f32; 8]| {
        ph[k] = (ph[k] + f / rate).fract();
        amp * sine(ph[k])
    };
    let mut ph = n.phase;
    let v = n.vel;
    let (s, done) = match n.inst {
        Instrument::Xylophone => {
            // a rosewood bar: its fundamental, the bar's tuned fourth harmonic and a high one, a mallet's click
            let e = (-t / 0.45).exp();
            let s = add(0, n.freq, e, &mut ph)
                + add(1, n.freq * 3.93, 0.3 * (-t / 0.12).exp(), &mut ph)
                + add(2, n.freq * 9.4, 0.1 * (-t / 0.04).exp(), &mut ph)
                + noise.white() * 0.3 * (-t / 0.004).exp();
            (s * v * 0.35, t > 1.6)
        }
        Instrument::Accordion => {
            // two reeds a few cents apart (the musette's beating), bellows swelling and closing
            let env = (t / 0.04).min(1.0)
                * if n.age > n.dur {
                    (-(n.age - n.dur) / (0.08 * rate)).exp()
                } else {
                    1.0
                };
            let mut s = 0.0;
            for h in 1..=4 {
                let a = 1.0 / h as f32;
                s += add(h - 1, n.freq * h as f32, a, &mut ph);
                s += add(h + 3, n.freq * h as f32 * 1.0045, a * 0.8, &mut ph);
            }
            (s * env * v * 0.12, n.age > n.dur + 0.5 * rate)
        }
        Instrument::Lead => {
            // the right hand's reeds, three a few cents apart, pressed bellows: a nasal, carrying line
            let env = (t / 0.025).min(1.0)
                * if n.age > n.dur {
                    (-(n.age - n.dur) / (0.05 * rate)).exp()
                } else {
                    1.0
                };
            let vib = 1.0 + 0.005 * (t * TAU * 5.5).sin() * (t / 0.15).min(1.0);
            let mut s = 0.0;
            for h in 1..=6 {
                let a = if h == 2 || h == 3 {
                    0.7
                } else {
                    1.0 / h as f32
                };
                s += add(h - 1, n.freq * vib * h as f32, a, &mut ph);
            }
            s += add(6, n.freq * vib * 1.004, 0.6, &mut ph);
            s += add(7, n.freq * vib * 0.997, 0.5, &mut ph);
            (s * env * v * 0.1, n.age > n.dur + 0.3 * rate)
        }
        Instrument::Piccolo => {
            let env = (t / 0.01).min(1.0);
            let fall = if n.age > n.dur {
                (-(n.age - n.dur) / (0.02 * rate)).exp()
            } else {
                1.0
            };
            let vib = 1.0 + 0.004 * (t * TAU * 6.0).sin();
            let s = add(0, n.freq * vib, 1.0, &mut ph) + noise.white() * 0.08;
            (s * env * fall * v * 0.25, n.age > n.dur + 0.1 * rate)
        }
        Instrument::Tuba => {
            // a sigh: the note sagging as it goes
            let bend = 1.0 - 0.06 * (t / (n.dur / rate).max(0.05)).min(1.0);
            let env = (t / 0.05).min(1.0)
                * if n.age > n.dur {
                    (-(n.age - n.dur) / (0.1 * rate)).exp()
                } else {
                    1.0
                };
            let mut s = 0.0;
            for h in 1..=6 {
                s += add(
                    h - 1,
                    n.freq * bend * h as f32,
                    1.0 / (h * h) as f32 * 1.4,
                    &mut ph,
                );
            }
            (s * env * v * 0.22, n.age > n.dur + 0.6 * rate)
        }
        Instrument::Bongo => {
            // a small drum's skin: its modes, the pitch dropping as the slap dies
            let drop = 1.0 + 0.3 * (-t / 0.02).exp();
            let s = add(0, n.freq * drop, (-t / 0.12).exp(), &mut ph)
                + add(1, n.freq * 1.52 * drop, 0.5 * (-t / 0.06).exp(), &mut ph)
                + add(2, n.freq * 1.98 * drop, 0.3 * (-t / 0.04).exp(), &mut ph)
                + noise.white() * 0.4 * (-t / 0.006).exp();
            (s * v * 0.3, t > 0.5)
        }
    };
    n.phase = ph;
    (s, done)
}
