//! The piano in the hall: Gaston Paulin played his own music to every performance of the Pantomimes
//! lumineuses, the first music written for an animated picture. His scores for them aren't to be had; this
//! one is ours, in the manner of a Paris salon pianist of 1892 and for Venice a barcarolle (six-eight, the
//! gondoliers' rocking bass), which darkens to the minor as the water comes up, goes to the melodrama's
//! tremolo on a diminished seventh while the sirocco blows, and stops dead for the sirens.
//!
//! The instrument: an upright of the period, each note two strings a hair apart (they beat), its partials a
//! little sharp of harmonic (a stiff string's), the higher ones dying sooner, a felt hammer's thud at the
//! start, the damper's stop at the end. Every partial is a rotating phasor (a complex multiply a sample).

const VOICES: usize = 20;
const PARTIALS: usize = 9;

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    amp: f32,
    decay: f32,
}

#[derive(Clone, Copy)]
struct Note {
    p: [Partial; PARTIALS * 2],
    /// the hammer's thud (a decaying noise), the damper (1 sounding; falls once let go), when it ends
    thud: f32,
    damp: f32,
    held: f32,
    pan: f32,
    on: bool,
}

impl Default for Note {
    fn default() -> Self {
        Note {
            p: [Partial::default(); PARTIALS * 2],
            thud: 0.0,
            damp: 1.0,
            held: 0.0,
            pan: 0.0,
            on: false,
        }
    }
}

/// How the music goes: 0 calm (major), 1 rising (minor), 2 storm (tremolo); and whether to stop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm,
    Rising,
    Storm,
}

/// The most notes waiting to be struck late.
const LATE: usize = 32;

pub struct Piano {
    notes: [Note; VOICES],
    next: usize,
    rate: f32,
    seed: u32,
    lp: f32,
    /// the score: where in the bar (eighths), the bar count, the phrase
    clock: f64,
    eighth: u32,
    bar: u32,
    phrase: u32,
    pub mood: Mood,
    /// silent (for the sirens) until this many seconds have passed
    pub rest: f64,
    tremolo: u32,
    /// notes struck a moment late (the bass a breath behind the melody, a chord rolled): seconds to wait,
    /// the note, its velocity and hold
    late: Vec<(f64, i32, f32, f32)>,
}

// a phrase: (scale degree from the tonic, 0-based, 7 an octave up; eighths), two bars of six eighths each
const CALM: [&[(i32, u32)]; 4] = [
    &[(4, 2), (3, 1), (2, 2), (3, 1), (4, 3), (2, 3)],
    &[(5, 2), (4, 1), (3, 2), (1, 1), (2, 6)],
    &[(2, 2), (1, 1), (0, 2), (1, 1), (2, 2), (4, 1), (7, 3)],
    &[(6, 2), (5, 1), (4, 2), (3, 1), (4, 6)],
];
const RISING: [&[(i32, u32)]; 4] = [
    &[(4, 2), (5, 1), (4, 2), (2, 1), (4, 3), (0, 3)],
    &[(7, 2), (6, 1), (5, 2), (4, 1), (6, 6)],
    &[(3, 3), (2, 2), (1, 1), (2, 2), (-1, 1), (0, 3)],
    &[(4, 1), (5, 1), (4, 1), (5, 2), (7, 1), (4, 6)],
];
// chords by bar (degree of the root), the cycle repeating
const CALM_ROOTS: [i32; 8] = [0, 5, 1, 4, 0, 3, 4, 0];
const RISING_ROOTS: [i32; 8] = [0, 3, 4, 0, 5, 1, 4, 4];

const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
/// The key: G (MIDI 55 for the bass's tonic).
const TONIC: i32 = 55;

fn degree(scale: &[i32; 7], d: i32) -> i32 {
    let o = d.div_euclid(7);
    scale[d.rem_euclid(7) as usize] + 12 * o
}

impl Piano {
    pub fn new(rate: f32) -> Piano {
        Piano {
            notes: [Note::default(); VOICES],
            next: 0,
            rate,
            seed: 0x0005_1A7E,
            lp: 0.0,
            clock: 0.0,
            eighth: 0,
            bar: 0,
            phrase: 0,
            mood: Mood::Rising,
            rest: 0.0,
            tremolo: 0,
            late: Vec::with_capacity(LATE),
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Strikes MIDI note `m` at velocity `v` (0..1), held `hold` seconds.
    pub fn strike(&mut self, m: i32, v: f32, hold: f32) {
        let f0 = 440.0 * 2f32.powf((m as f32 - 69.0) / 12.0);
        let b = 0.00035 * (f0 / 261.6).powf(0.6);
        let bright = (0.45 + 0.55 * v) * (1.0 - (m as f32 - 40.0) / 120.0).clamp(0.3, 1.0);
        let mut note = Note {
            thud: 0.35 * v,
            damp: 1.0,
            held: hold,
            pan: ((m - 60) as f32 / 30.0).clamp(-0.8, 0.8),
            on: true,
            ..Note::default()
        };
        for k in 0..PARTIALS {
            let n = (k + 1) as f32;
            let f = f0 * n * (1.0 + b * n * n).sqrt();
            if f > self.rate * 0.45 {
                continue;
            }
            // brighter for a harder blow; upper partials fall away
            let amp = v * bright.powf(n - 1.0) / n.powf(0.7) * 0.22;
            // lower notes ring longer; higher partials die sooner
            let t60 = (9.0 * (220.0 / f0).powf(0.55)).clamp(0.8, 14.0) / (1.0 + 0.45 * (n - 1.0));
            let decay = (-6.9 / (t60 * self.rate)).exp();
            for (j, cents) in [(0usize, -0.9f32), (1, 1.1)] {
                let fr = f * 2f32.powf(cents / 1200.0);
                let w = std::f32::consts::TAU * fr / self.rate;
                note.p[k * 2 + j] = Partial {
                    re: 0.0,
                    im: 1.0,
                    c: w.cos(),
                    s: w.sin(),
                    amp: amp * 0.5,
                    decay,
                };
            }
        }
        self.notes[self.next] = note;
        self.next = (self.next + 1) % VOICES;
    }

    /// A note to strike a moment late, if there is room for it (the queue never grows past its capacity).
    fn later(&mut self, n: (f64, i32, f32, f32)) {
        if self.late.len() < LATE {
            self.late.push(n);
        }
    }

    /// The score moves on by `dt` seconds, striking what falls due.
    fn play(&mut self, dt: f64, push: f32) {
        // struck in place as they fall due (no allocation on the audio thread)
        let mut i = 0;
        while i < self.late.len() {
            self.late[i].0 -= dt;
            if self.late[i].0 <= 0.0 {
                let (_, m, v, hold) = self.late.swap_remove(i);
                self.strike(m, v, hold);
            } else {
                i += 1;
            }
        }
        if self.rest > 0.0 {
            self.rest -= dt;
            if self.rest <= 0.0 {
                // back in on the tonic, firmly
                let s = self.scale();
                for d in [0, 4, 7] {
                    self.strike(TONIC + degree(s, d), 0.7, 1.5);
                }
                self.strike(TONIC - 12, 0.8, 2.0);
            }
            return;
        }
        let tempo = match self.mood {
            Mood::Calm => 0.36,
            Mood::Rising => 0.31,
            Mood::Storm => 0.24,
        } * (1.0 - 0.2 * push as f64);
        self.clock += dt;
        if self.mood == Mood::Storm {
            // the melodrama's tremolo: a diminished seventh hammered in the left hand
            let period = 0.055;
            while self.clock >= period {
                self.clock -= period;
                self.tremolo = self.tremolo.wrapping_add(1);
                let chord = [
                    TONIC - 12 + 1,
                    TONIC - 12 + 4,
                    TONIC - 12 + 7,
                    TONIC - 12 + 10,
                ];
                let k = (self.tremolo % 2) as usize;
                let shift = ((self.tremolo / 48) % 3) as i32 * 3;
                self.strike(chord[k] + shift, 0.32 + 0.25 * push, 0.08);
                self.strike(chord[k + 2] + shift, 0.28 + 0.2 * push, 0.08);
                if self.tremolo.is_multiple_of(24) {
                    // a stab above, rising
                    self.strike(
                        chord[3] + 12 + shift + (self.tremolo / 24 % 4) as i32,
                        0.8,
                        0.4,
                    );
                }
            }
            return;
        }
        // a barcarolle's lilt: the first eighth of each half-bar leans, the rest give way; the last bar of
        // every four drawn out to its close
        let e = self.eighth % 6;
        let lilt = [1.1, 0.95, 0.95, 1.05, 0.95, 1.0][e as usize];
        let rit = if self.bar % 4 == 3 && e >= 3 {
            1.0 + 0.12 * (e - 2) as f64
        } else {
            1.0
        };
        let this = tempo * lilt * rit;
        while self.clock >= this {
            self.clock -= this;
            self.step(this as f32);
        }
    }

    fn scale(&self) -> &'static [i32; 7] {
        if self.mood == Mood::Calm {
            &MAJOR
        } else {
            &MINOR
        }
    }

    /// One eighth of the barcarolle: the rocking bass, and the melody's notes that start on it.
    fn step(&mut self, eighth: f32) {
        let s = self.scale();
        let (roots, phrases) = if self.mood == Mood::Calm {
            (&CALM_ROOTS, &CALM)
        } else {
            (&RISING_ROOTS, &RISING)
        };
        let root = roots[(self.bar % 8) as usize];
        // bass: root low, then up through the chord and back (the boat's rock), each eighth
        let pattern = [0, 2, 4, 7, 4, 2];
        let e = self.eighth % 6;
        let mut bass = TONIC - 12 + degree(s, root + pattern[e as usize]);
        if self.mood == Mood::Rising && root == 4 && pattern[e as usize] == 2 {
            bass += 1; // the minor's dominant with its raised leading tone
        }
        let v = if e == 0 {
            0.5
        } else if e == 3 {
            0.38
        } else {
            0.25
        } + 0.04 * self.noise();
        // the bass a breath behind the melody, held by the pedal to the bar's end
        let pedal = eighth * (6 - e) as f32 + 0.15;
        let late = 0.018 + 0.006 * self.noise() as f64;
        self.later((late, bass, v, pedal));
        // the melody: where are we in the two-bar phrase?
        let phrase = phrases[(self.phrase % 4) as usize];
        let pos = (self.bar % 2) * 6 + e;
        let mut at = 0;
        for &(d, len) in phrase {
            if at == pos {
                let mut m = TONIC + 12 + degree(s, d);
                if self.mood != Mood::Calm && d.rem_euclid(7) == 6 {
                    m += 1;
                }
                // the phrase swells to its middle and falls away
                let arc = (std::f32::consts::PI * pos as f32 / 12.0).sin();
                let v = 0.5 + 0.18 * arc + 0.06 * self.noise();
                self.strike(m, v, eighth * len as f32 * 1.05);
                if len >= 3 {
                    // a third under the long notes, rolled up to them
                    let under = m - 3 - (self.mood == Mood::Calm) as i32;
                    let hold = eighth * len as f32 * 0.95;
                    self.later((0.035, under, 0.3 + 0.1 * arc, hold));
                }
            }
            at += len;
        }
        self.eighth += 1;
        if self.eighth.is_multiple_of(6) {
            self.bar += 1;
            if self.bar.is_multiple_of(2) {
                self.phrase += 1 + (self.noise() > 0.4) as u32;
            }
        }
    }

    /// The next stereo sample, the score moving on by a sample.
    pub fn sample(&mut self, push: f32) -> (f32, f32) {
        self.play(1.0 / self.rate as f64, push);
        let mut l = 0.0;
        let mut r = 0.0;
        let release = (-6.9 / (0.12 * self.rate)).exp();
        let dt = 1.0 / self.rate;
        let n = self.noise();
        for note in self.notes.iter_mut() {
            if !note.on {
                continue;
            }
            let mut x = 0.0;
            let mut live = false;
            for p in note.p.iter_mut() {
                if p.amp < 1e-5 {
                    continue;
                }
                let re = p.re * p.c - p.im * p.s;
                let im = p.re * p.s + p.im * p.c;
                p.re = re;
                p.im = im;
                x += re * p.amp;
                p.amp = toy_kit::voice::rest(p.amp * p.decay);
                live = true;
            }
            // the hammer's felt: a short thud of noise
            x += n * note.thud;
            note.thud = toy_kit::voice::rest(note.thud * 0.985);
            note.held -= dt;
            if note.held < 0.0 {
                note.damp *= release;
                if note.damp < 1e-3 {
                    note.on = false;
                }
            }
            x *= note.damp;
            if !live && note.thud < 1e-4 {
                note.on = false;
            }
            l += x * (0.55 - 0.3 * note.pan);
            r += x * (0.55 + 0.3 * note.pan);
        }
        // the cabinet's warmth: a gentle low-pass on the thud's hiss
        self.lp = toy_kit::voice::rest(self.lp + 0.5 * ((l + r) * 0.5 - self.lp));
        (l * 0.7 + self.lp * 0.3, r * 0.7 + self.lp * 0.3)
    }
}
