//! The sound: a small 1932 studio orchestra playing to the picture, every event caught by the music as the
//! Silly Symphonies caught them (what came to be called Mickey-Mousing), heard through a variable-density
//! optical track of the time (Flowers and Trees was recorded on Powers Cinephone, a copy of De Forest's
//! Phonofilm): narrow in band, softly compressed by the film's density, with the hiss of the emulsion,
//! crackle from dust, a faint hum from the sprocket holes and the projector's slow wow.
//!
//! Who plays what: each petal painted plays the next note of a pentatonic tune (Paint by Moonlight's fill),
//! a celesta for the first night's white, a harp for the second night's pink; a beetle taking off is a
//! muted trumpet's slide up, landing a slide down and a pizzicato; flying beetles a flutter-tongued muted
//! horn; frogs at night a bassoon's staccato; a closing flower a harp falling; a string chord under it all,
//! changing with the light.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::sound::pentatonic;
use toy_kit::voice::rest;
use toy_kit::Synth;

/// What the picture asks the band to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A white petal painted: the tune's next note on the celesta.
    White(i32, f32),
    /// A pink petal painted: on the harp.
    Pink(i32, f32),
    TakeOff,
    Land,
    Close,
    Sink,
    Rise,
    /// A drop on the water (a finger): a pizzicato.
    Drop(i32),
}

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    flying: f32,
    /// dusk, night, dawn weights
    light: [f32; 3],
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Mutex::new(Shared {
            light: [1.0, 0.0, 0.0],
            ..Default::default()
        })))
    }
}

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < 64 {
                s.cues.push(c);
            }
        }
    }
    pub fn set(&self, flying: usize, light: [f32; 3]) {
        if let Ok(mut s) = self.0.lock() {
            s.flying = flying as f32;
            s.light = light;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// The tune the fills step through (degrees of the pentatonic scale), as PBM's fills do.
const TUNE: [i32; 16] = [0, 2, 4, 5, 4, 2, 3, 1, 2, 4, 7, 5, 4, 3, 1, 0];

enum Kind {
    Celesta,
    /// Karplus-Strong string: the delay line, its place, and how fast it dies.
    String {
        line: Vec<f32>,
        at: usize,
        keep: f32,
    },
    /// A muted trumpet's slide from one pitch to another over `len` seconds.
    Horn {
        to: f32,
        len: f32,
        phase: f32,
        lp: f32,
    },
    /// A bassoon's short note.
    Reed {
        phase: f32,
        lp: f32,
    },
}

struct Voice {
    kind: Kind,
    f: f32,
    t: f32,
    amp: f32,
    delay: f32,
}

/// A two-pole filter (biquad), low-pass or band-pass.
#[derive(Default, Clone, Copy)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn lowpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f / rate;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 - c) / 2.0 / a0, (1.0 - c) / a0, (1.0 - c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f / rate;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        // (fed silence, it comes to rest at zero, never in slow subnormal numbers)
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// At most this many voices sound; a new one past it takes the oldest's place.
const VOICES: usize = 28;
/// The longest string's delay line: a period of its lowest note (30 Hz) at up to 120 kHz.
const LINE: usize = 4096;

struct Band {
    shared: Arc<Mutex<Shared>>,
    voices: Vec<Voice>,
    /// The strings' delay lines not in use, each with room for `LINE`, made once: a string takes one and gives
    /// it back when it ends, so the audio thread never allocates or frees.
    lines: Vec<Vec<f32>>,
    /// Cues taken from the main thread, their room made once (the shared Vec keeps its own).
    cues: Vec<Cue>,
    rate: f32,
    note: usize,
    rng: u32,
    t: f32,
    flying: f32,
    light: [f32; 3],
    frog_in: f32,
    // the beetles' horn
    buzz_phase: f32,
    buzz_bp: Biquad,
    // the strings' chord
    bed_phase: [f32; 6],
    bed_lp: Biquad,
    // the optical track
    hp: [f32; 2],
    hp_x: [f32; 2],
    lp: Biquad,
    lp2: f32,
    hiss_lp: f32,
    crackle: f32,
    horn_bp: Biquad,
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>) -> Band {
        Band {
            shared,
            voices: Vec::with_capacity(VOICES),
            lines: (0..=VOICES).map(|_| Vec::with_capacity(LINE)).collect(),
            cues: Vec::with_capacity(64),
            rate: 48000.0,
            note: 0,
            rng: 0x1932_0715,
            t: 0.0,
            flying: 0.0,
            light: [1.0, 0.0, 0.0],
            frog_in: 3.0,
            buzz_phase: 0.0,
            buzz_bp: Biquad::bandpass(1300.0, 2.0, 48000.0),
            bed_phase: [0.0; 6],
            bed_lp: Biquad::lowpass(900.0, 0.7, 48000.0),
            hp: [0.0; 2],
            hp_x: [0.0; 2],
            lp: Biquad::lowpass(4800.0, 0.7, 48000.0),
            lp2: 0.0,
            hiss_lp: 0.0,
            crackle: 0.0,
            horn_bp: Biquad::bandpass(1400.0, 1.6, 48000.0),
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn next_note(&mut self) -> i32 {
        let d = TUNE[self.note % TUNE.len()];
        self.note += 1;
        d
    }

    fn string(&mut self, f: f32, amp: f32, keep: f32, bright: f32, delay: f32) {
        let n = ((self.rate / f.max(30.0)).round().max(2.0) as usize).min(LINE);
        let Some(mut line) = self.lines.pop() else {
            return;
        };
        line.clear();
        let mut prev = 0.0;
        for _ in 0..n {
            let x = self.rand();
            // a softer pluck is a duller excitation
            prev = prev + (x - prev) * bright;
            line.push(prev);
        }
        self.push(Voice {
            kind: Kind::String { line, at: 0, keep },
            f,
            t: 0.0,
            amp,
            delay,
        });
    }

    fn horn(&mut self, from: f32, to: f32, len: f32, amp: f32, delay: f32) {
        self.push(Voice {
            kind: Kind::Horn {
                to,
                len,
                phase: 0.0,
                lp: 0.0,
            },
            f: from,
            t: 0.0,
            amp,
            delay,
        });
    }

    fn push(&mut self, v: Voice) {
        if self.voices.len() >= VOICES {
            let old = self.voices.remove(0);
            self.retire(old);
        }
        self.voices.push(v);
    }

    /// A voice ended: its string's line back with the others (its room kept, nothing freed).
    fn retire(&mut self, v: Voice) {
        if let Kind::String { line, .. } = v.kind {
            self.lines.push(line);
        }
    }

    fn take(&mut self, c: Cue) {
        match c {
            Cue::White(_, _) => {
                let d = self.next_note();
                self.push(Voice {
                    kind: Kind::Celesta,
                    f: pentatonic(523.25, d),
                    t: 0.0,
                    amp: 0.2,
                    delay: 0.0,
                });
            }
            Cue::Pink(_, _) => {
                let d = self.next_note();
                self.string(pentatonic(261.63, d), 0.42, 0.9975, 0.5, 0.0);
            }
            Cue::TakeOff => self.horn(196.0, 330.0, 0.22, 0.2, 0.0),
            Cue::Land => {
                self.horn(392.0, 175.0, 0.28, 0.17, 0.0);
                self.string(130.8, 0.5, 0.985, 0.8, 0.22);
            }
            Cue::Close => {
                for (k, d) in [9, 7, 5, 4, 2, 0].iter().enumerate() {
                    self.string(pentatonic(261.63, *d), 0.3, 0.997, 0.5, k as f32 * 0.07);
                }
                self.push(Voice {
                    kind: Kind::Reed {
                        phase: 0.0,
                        lp: 0.0,
                    },
                    f: 87.3,
                    t: 0.0,
                    amp: 0.32,
                    delay: 0.45,
                });
            }
            Cue::Sink => self.horn(165.0, 82.0, 0.9, 0.2, 0.0),
            Cue::Rise => {
                for (k, d) in [0, 2, 4].iter().enumerate() {
                    self.push(Voice {
                        kind: Kind::Celesta,
                        f: pentatonic(1046.5, *d),
                        t: 0.0,
                        amp: 0.1,
                        delay: k as f32 * 0.09,
                    });
                }
            }
            Cue::Drop(d) => self.string(pentatonic(196.0, d), 0.55, 0.986, 0.7, 0.0),
        }
    }

    fn voice(v: &mut Voice, dt: f32, wow: f32, horn_bp: &mut Biquad) -> (f32, bool) {
        if v.delay > 0.0 {
            v.delay -= dt;
            return (0.0, true);
        }
        v.t += dt;
        let t = v.t;
        match &mut v.kind {
            Kind::Celesta => {
                // a struck steel bar over a wooden resonator: the fundamental, a quick metallic partial
                let f = v.f * wow;
                let env = (t / 0.003).min(1.0) * (-t / 1.3).exp();
                let s = (TAU * f * t).sin()
                    + 0.3 * (-t / 0.12).exp() * (TAU * 4.0 * f * t).sin()
                    + 0.07 * (TAU * 2.0 * f * t).sin();
                (v.amp * env * s, t < 4.0)
            }
            Kind::String { line, at, keep } => {
                let n = line.len();
                let a = line[*at];
                let b = line[(*at + 1) % n];
                line[*at] = *keep * 0.5 * (a + b);
                *at = (*at + 1) % n;
                (v.amp * a, t < 4.0)
            }
            Kind::Horn { to, len, phase, lp } => {
                let u = (t / *len).min(1.0);
                let f = (v.f + (*to - v.f) * u * u) * wow;
                *phase = (*phase + f * dt).fract();
                let saw = 2.0 * *phase - 1.0;
                *lp += (saw - *lp) * 0.35;
                let env = (t / 0.02).min(1.0)
                    * if t > *len {
                        (-(t - *len) / 0.06).exp()
                    } else {
                        1.0
                    };
                let s = horn_bp.run(*lp) * 2.2 + *lp * 0.25;
                (v.amp * env * s, t < *len + 0.4)
            }
            Kind::Reed { phase, lp } => {
                let f = v.f * wow;
                *phase = (*phase + f * dt).fract();
                let pulse = if *phase < 0.3 { 1.0 } else { -0.43 };
                *lp += (pulse - *lp) * 0.08;
                let env = (t / 0.012).min(1.0) * (-t / 0.11).exp();
                (v.amp * env * *lp, t < 0.8)
            }
        }
    }

    fn bed(&mut self, dt: f32, wow: f32) -> f32 {
        // the strings hold a chord of the scale; the night's is lower and darker
        let [d, n, w] = self.light;
        let chords: [[f32; 3]; 3] = [
            [130.8, 196.0, 329.6],
            [110.0, 164.8, 261.6],
            [174.6, 220.0, 293.7],
        ];
        let mut s = 0.0;
        for (k, ph) in self.bed_phase.iter_mut().enumerate() {
            let note = k % 3;
            let f = (chords[0][note] * d + chords[1][note] * n + chords[2][note] * w)
                * wow
                * if k >= 3 { 1.004 } else { 0.997 };
            *ph = (*ph + f * dt).fract();
            s += 2.0 * *ph - 1.0;
        }
        let swell = 0.75 + 0.25 * (self.t * 0.21).sin();
        self.bed_lp.run(s) * 0.022 * swell
    }

    fn buzz(&mut self, dt: f32, wow: f32) -> f32 {
        if self.flying < 0.01 {
            return 0.0;
        }
        // a flutter-tongued muted horn, its pitch wandering as the beetles do
        let f = (205.0 + 18.0 * (self.t * 1.3).sin() + 9.0 * (self.t * 3.7).sin()) * wow;
        self.buzz_phase = (self.buzz_phase + f * dt).fract();
        let saw = 2.0 * self.buzz_phase - 1.0;
        let flutter = 0.6 + 0.4 * (TAU * 27.0 * self.t).sin();
        let level = (self.flying / 4.0).min(1.0) * 0.11;
        self.buzz_bp.run(saw) * flutter * level * 2.0
    }

    /// The optical track: a soft knee from the film's density, the band the 1932 track could hold, the
    /// emulsion's hiss, dust's crackle, the sprockets' hum.
    fn track(&mut self, x: f32, dt: f32) -> f32 {
        let x = (1.3 * x).tanh() / 1.3;
        // high-pass twice at about 110 Hz
        let k = (-TAU * 110.0 * dt).exp();
        let mut y = x;
        for i in 0..2 {
            let o = k * (self.hp[i] + y - self.hp_x[i]);
            self.hp_x[i] = y;
            self.hp[i] = rest(o);
            y = o;
        }
        let y = self.lp.run(y);
        self.lp2 = rest(self.lp2 + (y - self.lp2) * 0.6);
        let noise = self.rand();
        self.hiss_lp += (noise - self.hiss_lp) * 0.3;
        let frame = 1.0 + 0.25 * (TAU * 24.0 * self.t).sin();
        let hiss = self.hiss_lp * 0.0045 * frame;
        if self.rand() > 1.0 - 5.0 / self.rate {
            self.crackle = 0.05 * self.rand();
        }
        self.crackle = rest(self.crackle * 0.93);
        let hum = 0.0018 * (TAU * 96.0 * self.t).sin();
        self.lp2 + hiss + self.crackle + hum
    }
}

impl Synth for Band {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            self.lp = Biquad::lowpass(4800.0, 0.7, rate);
            self.bed_lp = Biquad::lowpass(900.0, 0.7, rate);
            self.buzz_bp = Biquad::bandpass(1300.0, 2.0, rate);
            self.horn_bp = Biquad::bandpass(1400.0, 1.6, rate);
        }
        // (appended, not taken: a taken Vec would be freed here on the audio thread)
        let got = self.shared.try_lock().ok().map(|mut s| {
            self.cues.append(&mut s.cues);
            (s.flying, s.light)
        });
        if let Some((flying, light)) = got {
            self.flying += (flying - self.flying) * 0.2;
            self.light = light;
            let mut cues = std::mem::take(&mut self.cues);
            for c in cues.drain(..) {
                self.take(c);
            }
            self.cues = cues;
        }
        let dt = 1.0 / rate;
        let ch = channels.max(1);
        let frames = out.len() / ch;
        for i in 0..frames {
            self.t += dt;
            // the projector's wow, a slow waver in every pitch
            let wow = 1.0 + 0.0025 * (TAU * 0.55 * self.t).sin();
            let mut mix = 0.0;
            let mut k = 0;
            while k < self.voices.len() {
                let (s, alive) = Band::voice(&mut self.voices[k], dt, wow, &mut self.horn_bp);
                mix += s;
                if alive {
                    k += 1;
                } else {
                    let old = self.voices.swap_remove(k);
                    self.retire(old);
                }
            }
            mix += self.bed(dt, wow) + self.buzz(dt, wow);
            // frogs at night, a bassoon's two short notes
            self.frog_in -= dt;
            if self.frog_in <= 0.0 {
                let night = self.light[1];
                if night > 0.3 {
                    let f = if self.rand() > 0.0 { 98.0 } else { 110.0 };
                    for d in [0.0, 0.16] {
                        self.push(Voice {
                            kind: Kind::Reed {
                                phase: 0.0,
                                lp: 0.0,
                            },
                            f,
                            t: 0.0,
                            amp: 0.28 * night,
                            delay: d,
                        });
                    }
                }
                self.frog_in = 1.8 + 2.2 * (self.rand() * 0.5 + 0.5);
            }
            let y = self.track(mix * 0.42, dt) * 0.9;
            for c in 0..ch {
                out[i * ch + c] = y;
            }
        }
    }
}
