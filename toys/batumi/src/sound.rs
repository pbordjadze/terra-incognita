//! What's heard: a three-voice song of the region, as a 1935 sound track carries it. Gurian and Adjaran
//! songs set a bass (bani) under two upper voices, the highest of which can break into krimanchuli, the
//! "twisted falsetto": a jump between falsetto and chest voice, most often a perfect fifth down, sometimes
//! on down a minor third and back, on vowels like i-a and u-a (Lomsadze 2021), first said to imitate birds'
//! whistling. Here the kettle is the song: while birds circle, the three voices hold a chord in a tuning of
//! pure fourths and fifths and neutral thirds (Scherbaum's measurements), stepping up as the kettle climbs
//! and closing on a fifth and an octave at its top; each bird that peels off the top is a krimanchuli
//! figure; a thermal dying under a cloud lets the voices slide down and stop. A finger warming the ground is
//! a hum rising with the warm air. Wind and the sea are far below. All of it through an optical track:
//! the band an exciter lamp and a photocell read (about 80 Hz to 5 kHz), the variable-area trace clipping
//! when the singing is loud, the track's hiss, dust's crackle, the sprocket holes' faint hum and the
//! sound drum's flutter.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The bass's lowest note (Hz).
const ROOT: f32 = 98.0;
/// The scale (cents above the bass's note): seconds of about 165, a neutral third, pure fourth and fifth,
/// a neutral sixth and seventh.
const SCALE: [f32; 8] = [0.0, 165.0, 350.0, 500.0, 700.0, 865.0, 1050.0, 1200.0];

#[derive(Clone, Default)]
struct Shared {
    /// birds circling (0..1, how full), the leading kettle's height (0..1), where it is (-1..1)
    choir: f32,
    height: f32,
    pan: f32,
    /// peel-offs waiting to be sung
    peels: Vec<f32>,
    /// a finger warming the ground (0..1), a cloud being dragged (0..1)
    warm: f32,
    drag: f32,
    /// kettles broken since last asked
    broke: u32,
    wind: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn set(&self, choir: f32, height: f32, pan: f32, warm: f32, drag: f32, wind: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.choir = choir;
            s.height = height;
            s.pan = pan;
            s.warm = warm;
            s.drag = drag;
            s.wind = wind;
        }
    }
    pub fn peel(&self, pan: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.peels.len() < 4 {
                s.peels.push(pan);
            }
        }
    }
    pub fn broke(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.broke += 1;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

/// A two-pole resonance (one formant).
#[derive(Clone, Copy, Default)]
struct Res {
    y1: f32,
    y2: f32,
}

impl Res {
    fn run(&mut self, x: f32, f: f32, bw: f32, rate: f32) -> f32 {
        let r = (-std::f32::consts::PI * bw / rate).exp();
        let a1 = 2.0 * r * (std::f32::consts::TAU * f / rate).cos();
        let a2 = r * r;
        let y = (1.0 - r) * x + a1 * self.y1 - a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// The vowels' first three formants (Hz), a man's voice.
const VOWELS: [[f32; 3]; 5] = [
    [700.0, 1150.0, 2600.0], // a
    [300.0, 2200.0, 3000.0], // i
    [330.0, 800.0, 2400.0],  // u
    [500.0, 850.0, 2500.0],  // o
    [250.0, 1000.0, 2300.0], // m (a hum)
];

/// One singer: a pulse at the glottis shaped by three formants. `chest` 0 is falsetto: a purer, thinner
/// tone.
#[derive(Clone, Copy, Default)]
struct Singer {
    ph: f32,
    f: f32,
    to: f32,
    slide: f32,
    amp: f32,
    amp_to: f32,
    vowel: [f32; 3],
    vowel_to: [f32; 3],
    chest: f32,
    chest_to: f32,
    res: [Res; 3],
    lp: f32,
    /// a singer's own vibrato (its rate, Hz, and where it is) and the slow wander of a held note
    vib: f32,
    vib_ph: f32,
    drift: f32,
    held: f32,
}

impl Singer {
    fn sing(&mut self, rate: f32, wob: f32, noise: f32) -> f32 {
        let k = 1.0 / rate;
        let before = self.f;
        self.f += (self.to - self.f) * (k * self.slide).min(1.0);
        // a voice settles on a note, then the vibrato comes in; it wanders a few cents, never still
        let moving = ((self.f - before).abs() / (self.f * k)).min(1.0);
        self.held = if moving > 0.05 {
            0.0
        } else {
            (self.held + k).min(2.0)
        };
        self.vib_ph = (self.vib_ph + self.vib.max(4.5) * k).fract();
        self.drift += (noise * 0.004 - self.drift) * (k * 3.0).min(1.0);
        let vib = 0.011 * (self.held / 0.6).min(1.0) * (std::f32::consts::TAU * self.vib_ph).sin();
        let wob = wob * (1.0 + vib + self.drift);
        self.amp += (self.amp_to - self.amp) * (k * 9.0).min(1.0);
        self.chest += (self.chest_to - self.chest) * (k * 60.0).min(1.0);
        for i in 0..3 {
            self.vowel[i] += (self.vowel_to[i] - self.vowel[i]) * (k * 18.0).min(1.0);
        }
        if self.amp < 1e-4 {
            return 0.0;
        }
        self.ph = (self.ph + self.f * wob * k).fract();
        // the glottal pulse: open for 60% of the cycle; falsetto, nearly a sine
        let open = 0.6;
        let pulse = if self.ph < open {
            0.5 - 0.5 * (std::f32::consts::TAU * self.ph / open).cos()
        } else {
            0.0
        };
        let sine = (std::f32::consts::TAU * self.ph).sin() * 0.5 + 0.5;
        // breath in the voice, more in falsetto
        let src = pulse * self.chest
            + sine * (1.0 - self.chest)
            + noise * (0.04 + 0.08 * (1.0 - self.chest));
        // differentiate (the lips' radiation), then the formants
        let d = src - self.lp;
        self.lp = src;
        let mut out = 0.0;
        let gains = [1.0, 0.6, 0.25];
        for i in 0..3 {
            out += self.res[i].run(d, self.vowel[i], 60.0 + 30.0 * i as f32, rate) * gains[i];
        }
        out * self.amp * 14.0
    }
    fn vowel(&mut self, v: usize) {
        self.vowel_to = VOWELS[v];
    }
}

/// A krimanchuli figure in progress: its notes (cents above the bass, falsetto?, vowel) and where it is.
struct Figure {
    notes: [(f32, bool, usize); 4],
    /// how many of `notes` it sings: two, or all four
    len: usize,
    at: f32,
    step: f32,
}

struct Track {
    shared: Arc<Mutex<Shared>>,
    now: Shared,
    voices: [Singer; 3],
    hum: Singer,
    figure: Option<Figure>,
    degree: usize,
    seed: u32,
    lp: [f32; 6],
    hp: [f32; 2],
    t: f64,
    fall: f32,
    rest: f32,
    /// the middle voice's tune: its degree above the bass, time left on this note, notes left in the
    /// phrase
    tune: i32,
    note_left: f32,
    phrase_left: u32,
    breath: bool,
    /// till the top voice may break into krimanchuli again
    quiet: f32,
}

fn cents(c: f32) -> f32 {
    ROOT * (c / 1200.0).exp2()
}

impl Track {
    fn new(shared: Arc<Mutex<Shared>>) -> Track {
        let mut voices = [Singer::default(); 3];
        for (i, v) in voices.iter_mut().enumerate() {
            v.f = cents(SCALE[[0, 4, 7][i]]);
            v.to = v.f;
            v.slide = 3.0;
            v.vib = [5.1, 5.6, 6.0][i];
            v.chest = 1.0;
            v.chest_to = 1.0;
            v.vowel = VOWELS[if i == 0 { 3 } else { 0 }];
            v.vowel_to = v.vowel;
        }
        let mut hum = Singer {
            slide: 1.5,
            chest: 1.0,
            chest_to: 1.0,
            vowel: VOWELS[4],
            vowel_to: VOWELS[4],
            f: ROOT * 0.75,
            to: ROOT * 0.75,
            ..Default::default()
        };
        hum.amp = 0.0;
        Track {
            shared,
            now: Shared::default(),
            voices,
            hum,
            figure: None,
            degree: 0,
            seed: 0x6E0_61A,
            lp: [0.0; 6],
            hp: [0.0; 2],
            t: 0.0,
            fall: 0.0,
            rest: 0.0,
            tune: 4,
            note_left: 0.0,
            phrase_left: 0,
            breath: false,
            quiet: 0.0,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Reads what the sky says, once a buffer: the chord, a figure to start, a fall.
    fn listen(&mut self) {
        let (peel, broke) = match self.shared.lock() {
            Ok(mut s) => {
                self.now.choir = s.choir;
                self.now.height = s.height;
                self.now.pan = s.pan;
                self.now.warm = s.warm;
                self.now.drag = s.drag;
                self.now.wind = s.wind;
                // birds peel off in ones and twos and dozens: the singer answers some, not every one
                let p = if self.figure.is_none() && self.quiet <= 0.0 && !s.peels.is_empty() {
                    Some(s.peels.remove(0))
                } else {
                    None
                };
                if self.quiet > 0.0 {
                    s.peels.clear();
                }
                (p, std::mem::take(&mut s.broke))
            }
            Err(_) => (None, 0),
        };
        if broke > 0 {
            self.fall = 1.0;
        }
        // the chord: the bass steps up the scale as the kettle climbs; middle a fourth or fifth over it;
        // the top an octave, or a seventh while it moves; near the top, the cadence: fifth and octave
        let h = self.now.height.clamp(0.0, 1.0);
        let deg = ((h * 4.0) as usize).min(3);
        self.degree = deg;
        let bass = SCALE[deg] - 1200.0 * 0.0;
        let cadence = h > 0.82;
        let mid = bass
            + if cadence || deg.is_multiple_of(2) {
                700.0
            } else {
                500.0
            };
        let top = bass
            + if cadence {
                1200.0
            } else if deg == 1 {
                1050.0
            } else {
                1200.0
            };
        let level = (0.15 + self.now.choir * 0.75).min(0.85) * (1.0 - self.fall);
        // the middle voice leads: it sings its tune over the bass, coming home to the fifth (or fourth)
        let mid = if self.phrase_left > 0 {
            bass + Self::degree_cents(self.tune)
        } else {
            mid
        };
        let targets = [bass, mid, top];
        for (i, v) in self.voices.iter_mut().enumerate() {
            v.to = cents(targets[i]) * if self.fall > 0.0 { 0.84 } else { 1.0 };
            v.slide = if self.fall > 0.0 {
                0.6
            } else {
                [2.5, 14.0, 2.5][i]
            };
            v.amp_to = level * [0.6, 0.85, 0.5][i];
        }
        if self.breath {
            self.voices[1].amp_to *= 0.15;
        }
        if self.figure.is_none() {
            self.voices[2].chest_to = 1.0;
            self.voices[2].vowel(0);
        }
        if let Some(_pan) = peel {
            // a krimanchuli figure, on the top voice: falsetto high, the break down a fifth to the chest,
            // sometimes on down a minor third and back up (Lomsadze's figures 1 and 2)
            let hi = top + 700.0;
            let long = self.noise() > 0.2;
            // a fixed array, not a Vec: this runs on the audio thread
            let notes = [
                (hi, true, 1),
                (hi - 700.0, false, 0),
                (hi - 1000.0, false, 2),
                (hi - 700.0, false, 0),
            ];
            let len = if long { 4 } else { 2 };
            let step = 0.2 + 0.1 * (self.noise() * 0.5 + 0.5);
            self.figure = Some(Figure {
                notes,
                len,
                at: 0.0,
                step,
            });
        }
        self.hum.to = ROOT * (0.75 + 0.5 * self.now.warm);
        self.hum.amp_to = self.now.warm.min(1.0) * 0.6;
    }

    /// Cents of a degree of the scale, any octave.
    fn degree_cents(d: i32) -> f32 {
        let o = d.div_euclid(7);
        SCALE[d.rem_euclid(7) as usize] + 1200.0 * o as f32
    }

    /// The middle voice's tune, a note at a time: steps up and down the scale, long notes and short in
    /// no fixed beat, a phrase of five to nine ending on the fifth, a breath, then the next. The fuller
    /// the kettles, the livelier it goes.
    fn tune(&mut self, k: f32) {
        self.note_left -= k;
        if self.note_left > 0.0 {
            return;
        }
        let u = self.noise() * 0.5 + 0.5;
        let lively = 0.6 + 0.6 * self.now.choir.min(1.0);
        if self.phrase_left == 0 {
            // a breath between phrases, then a new phrase from the third or the fourth
            self.phrase_left = 5 + (u * 5.0) as u32;
            self.tune = if u < 0.5 { 2 } else { 3 };
            self.note_left = 0.5 + 0.6 * u;
            self.breath = true;
            return;
        }
        self.breath = false;
        self.phrase_left -= 1;
        let step = if u < 0.4 {
            1
        } else if u < 0.8 {
            -1
        } else if u < 0.9 {
            2
        } else {
            0
        };
        self.tune = (self.tune + step).clamp(1, 7);
        if self.phrase_left == 0 {
            self.tune = 4;
        }
        let v = self.noise() * 0.5 + 0.5;
        let long = if self.phrase_left == 0 {
            1.6
        } else if v < 0.3 {
            0.75
        } else {
            0.32
        };
        self.note_left = long / lively * (0.85 + 0.3 * u);
        self.voices[1].vowel([0, 3, 0, 2][(v * 4.0) as usize % 4]);
    }

    fn figure(&mut self, k: f32) {
        let Some(fig) = &mut self.figure else { return };
        fig.at += k;
        let i = (fig.at / fig.step) as usize;
        if i >= fig.len {
            self.figure = None;
            self.quiet = 1.5 + 3.0 * (self.noise() * 0.5 + 0.5);
            return;
        }
        let (c, falsetto, v) = fig.notes[i];
        let s = &mut self.voices[2];
        s.to = cents(c);
        s.slide = 35.0;
        s.chest_to = if falsetto { 0.0 } else { 1.0 };
        s.vowel(v);
        s.amp_to = s.amp_to.max(0.85);
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.listen();
        let rate_f = rate as f32;
        let k = 1.0 / rate_f;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.t += 1.0 / rate;
            self.tune(k);
            self.quiet -= k;
            self.figure(k);
            if self.fall > 0.0 {
                self.fall = (self.fall - k * 0.35).max(0.0);
            }
            // the sound drum's flutter, on every voice at once
            let wob =
                1.0 + 0.0025 * (self.t as f32 * 6.3).sin() + 0.001 * (self.t as f32 * 0.7).sin();
            let mut v = 0.0;
            for i in 0..3 {
                let n = self.noise();
                v += self.voices[i].sing(rate_f, wob, n);
            }
            let n = self.noise();
            v += self.hum.sing(rate_f, wob, n);
            // warm air and wind: breath through the formants of a whisper, and the sea far below
            let n = self.noise();
            self.lp[0] += 0.02 * (n - self.lp[0]);
            self.lp[1] += 0.002 * (self.lp[0] - self.lp[1]);
            let swell = 0.6 + 0.4 * (self.t as f32 * 0.21).sin() * (self.t as f32 * 0.13).sin();
            let wind = self.lp[0] * (0.05 + 0.18 * self.now.wind + 0.5 * self.now.drag)
                + self.lp[1] * 2.5 * swell * 0.25;
            self.lp[2] += 0.12 * (n - self.lp[2]);
            let breath = (n - self.lp[2]) * 0.05 * self.now.warm;
            let mut x = v + wind + breath;
            // the optical track: the band the lamp and cell read, the trace clipping, hiss, dust, holes
            self.hp[0] += 0.0105 * (x - self.hp[0]);
            x -= self.hp[0];
            self.lp[3] += 0.48 * (x - self.lp[3]);
            self.lp[4] += 0.48 * (self.lp[3] - self.lp[4]);
            x = (self.lp[4] * 1.4).tanh() / 1.4;
            let hiss = (n - self.lp[5]) * 0.006;
            self.lp[5] += 0.3 * (n - self.lp[5]);
            self.rest -= k;
            let mut click = 0.0;
            if self.rest <= 0.0 {
                // dust: at random, now and then a few close together
                let u = self.noise() * 0.5 + 0.5;
                self.rest = if u < 0.25 {
                    0.02 + 0.05 * u
                } else {
                    -1.2 * (1.0 - u).max(1e-3).ln()
                };
                click = self.noise() * 0.035;
            }
            let holes = 0.0012 * (std::f32::consts::TAU * 96.0 * self.t as f32).sin();
            let y = (x + hiss + click + holes) * 0.4;
            for c in 0..channels {
                out[f * channels + c] = y;
            }
        }
    }
}
