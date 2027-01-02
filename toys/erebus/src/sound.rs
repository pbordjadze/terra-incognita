//! The sound, in the voice of an Australasian studio of the early 1980s: the Fairlight CMI, built in
//! Sydney from 1979, the sampler that made New Zealand and Australian film and television of those years
//! sound as they did. A Series II: eight voices, each with its own 16 kB of 8-bit samples, played back at
//! its own rate up to 32 kHz, so a sample is pitched by its clock, held step to step with no smoothing, and
//! its aliasing and grit come up with it as it is pitched down.
//!
//! Nothing is recorded: the four samples are made here when the toy opens, as a Fairlight user made a sound
//! on its waveform pages, and then the volcano plays them. The vents breathe (one voice looping a breath of
//! filtered noise, louder and higher as the gas rises), the wind is the same breath pitched down, every
//! layer of rime that freezes onto a tower strikes a glassy ice note (higher as the tower grows, on a
//! pentatonic scale), a fallen tower cracks and booms, and a bubble bursting in the lava lake is the boom
//! pitched far down, its grit and all.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, settled, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// One sample's bytes, as the Series II held them per voice.
const LEN: usize = 16 * 1024;
/// The voices (the CMI's eight), two of them the breath and the wind.
const VOICES: usize = 8;
const MAX_HITS: usize = 48;
/// The mix's level (about -16 LUFS over the opening).
const MASTER: f32 = 0.74;
/// The loudest a sample may be (-5.5 dBFS), so with the output filter's and the encoder's overshoot
/// the film still peaks under -4 dB.
const CEILING: f32 = 0.53;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a layer of rime: its pitch step on the scale and where it is
    Ice {
        step: i32,
        vel: f32,
        pan: f32,
    },
    Crack {
        vel: f32,
        pan: f32,
    },
    Boom {
        pitch: f32,
        vel: f32,
        pan: f32,
    },
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    /// all the vents' gas together, and the wind
    pub gas: Arc<Ear>,
    pub wind: Arc<Ear>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Cmi::new(self.clone()))
    }
}

/// A sample: its 8-bit values and the rate it was made at.
struct Sample {
    data: Vec<i8>,
    rate: f32,
    looped: bool,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    sample: usize,
    pos: f64,
    /// samples advanced per output sample
    step: f64,
    gain: f32,
    pan: f32,
    on: bool,
    age: u64,
}

struct Cmi {
    sound: Sound,
    samples: [Sample; 4],
    voices: [Voice; VOICES],
    breath: [Glide; 4],
    out: [OnePole; 2],
    /// the limiter's gain: it drops at once to hold a peak under `CEILING`, then comes back slowly
    duck: f32,
    count: u64,
    inbox: Vec<Hit>,
}

const BREATH: usize = 0;
const ICE: usize = 1;
const BOOM: usize = 2;
const CRACK: usize = 3;

/// A pentatonic scale, in semitones.
const SCALE: [f32; 5] = [0.0, 3.0, 5.0, 7.0, 10.0];

impl Cmi {
    fn new(sound: Sound) -> Cmi {
        let mut voices = [Voice::default(); VOICES];
        voices[0] = Voice {
            sample: BREATH,
            on: true,
            ..Voice::default()
        };
        voices[1] = Voice {
            sample: BREATH,
            on: true,
            pos: (LEN / 2) as f64,
            ..Voice::default()
        };
        Cmi {
            sound,
            samples: [breath(), ice(), boom(), crack()],
            voices,
            breath: [Glide::default(); 4],
            out: [OnePole::default(); 2],
            duck: 1.0,
            count: 0,
            inbox: Vec::with_capacity(MAX_HITS),
        }
    }

    fn start(&mut self, sample: usize, pitch: f32, gain: f32, pan: f32, sr: f32) {
        // the voice that has sounded longest is taken (never the breath's or the wind's)
        let k = (2..VOICES)
            .min_by_key(|&k| {
                if self.voices[k].on {
                    self.voices[k].age
                } else {
                    0
                }
            })
            .unwrap_or(2);
        self.count += 1;
        self.voices[k] = Voice {
            sample,
            pos: 0.0,
            step: (self.samples[sample].rate * pitch / sr) as f64,
            gain,
            pan,
            on: true,
            age: self.count,
        };
    }

    fn take_hits(&mut self, sr: f32) {
        // swapped with a list kept here, so the audio thread neither allocates nor frees
        match self.sound.shared.try_lock() {
            Ok(mut s) if !s.hits.is_empty() => std::mem::swap(&mut s.hits, &mut self.inbox),
            _ => return,
        }
        let mut inbox = std::mem::take(&mut self.inbox);
        for &h in &inbox {
            match h {
                Hit::Ice { step, vel, pan } => {
                    let n = SCALE.len() as i32;
                    let semi =
                        SCALE[step.rem_euclid(n) as usize] + 12.0 * step.div_euclid(n) as f32;
                    let pitch = 2f32.powf((semi - 12.0) / 12.0);
                    self.start(ICE, pitch, 0.5 * vel, pan, sr);
                }
                Hit::Crack { vel, pan } => self.start(CRACK, 0.8, 0.8 * vel, pan, sr),
                Hit::Boom { pitch, vel, pan } => self.start(BOOM, pitch, vel, pan, sr),
            }
        }
        inbox.clear();
        self.inbox = inbox;
    }
}

impl Synth for Cmi {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let ch = channels.max(1);
        self.take_hits(sr);
        let gas = settled(self.sound.gas.get()).clamp(0.0, 4.0);
        let wind = settled(self.sound.wind.get()).abs().min(3.0);
        let r = Glide::rate(0.25, sr);
        let br = self.samples[BREATH].rate;
        for frame in out.chunks_mut(ch) {
            let g0 = self.breath[0].to(0.05 + 0.13 * (gas / 2.0).min(1.3), r);
            let p0 = self.breath[1].to(0.75 + 0.2 * (gas / 2.0).min(1.3), r);
            let g1 = self.breath[2].to(0.04 + 0.06 * wind, r);
            let p1 = self.breath[3].to(0.3 + 0.08 * wind, r);
            self.voices[0].step = (br * p0 / sr) as f64;
            self.voices[0].gain = g0;
            self.voices[0].pan = -0.2;
            self.voices[1].step = (br * p1 / sr) as f64;
            self.voices[1].gain = g1;
            self.voices[1].pan = 0.3;
            let (mut l, mut rr) = (0.0f32, 0.0f32);
            for v in self.voices.iter_mut().filter(|v| v.on) {
                let s = &self.samples[v.sample];
                let i = v.pos as usize;
                // the voice's own clock: each 8-bit value held until it ticks on
                let x = s.data[i.min(LEN - 1)] as f32 / 128.0 * v.gain;
                let (a, b) = pan(v.pan);
                l += x * a;
                rr += x * b;
                v.pos += v.step;
                if v.pos >= LEN as f64 {
                    if s.looped {
                        v.pos -= LEN as f64;
                    } else {
                        v.on = false;
                    }
                }
            }
            // the CMI's output filter
            let l = self.out[0].low(l * MASTER, 11_000.0, sr);
            let rr = self.out[1].low(rr * MASTER, 11_000.0, sr);
            // a limiter after it, so a fall and a burst together stay under the ceiling
            let (l, rr) = (settled(l), settled(rr));
            let peak = l.abs().max(rr.abs());
            if peak * self.duck > CEILING {
                self.duck = CEILING / peak;
            }
            self.duck += (1.0 - self.duck) * (2.0 / sr);
            put(
                frame,
                (l * self.duck).clamp(-CEILING, CEILING),
                (rr * self.duck).clamp(-CEILING, CEILING),
            );
        }
    }
}

fn to8(x: &[f32]) -> Vec<i8> {
    let peak = x.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    x.iter()
        .map(|v| (v / peak * 127.0).round().clamp(-127.0, 127.0) as i8)
        .collect()
}

/// A breath of steam: noise through a band, its loudness wandering, the ends crossfaded to loop.
fn breath() -> Sample {
    let sr = 24_000.0;
    let mut n = Noise::new(7);
    let mut f = Svf::default();
    let mut x: Vec<f32> = (0..LEN)
        .map(|i| {
            let t = i as f32 / sr;
            let wander = 0.7 + 0.3 * (t * 9.0).sin() * (t * 3.1).cos();
            f.tick(n.white(), 1400.0, 0.6, sr).band * wander
        })
        .collect();
    let fade = 2048;
    for i in 0..fade {
        let k = i as f32 / fade as f32;
        let head = x[i];
        x[i] = head * k + x[LEN - fade + i] * (1.0 - k);
    }
    Sample {
        data: to8(&x),
        rate: sr,
        looped: true,
    }
}

/// Ice struck: a few inharmonic partials (a free bar's), dying fast, the top ones first.
fn ice() -> Sample {
    let sr = 24_000.0;
    let f0 = 1046.5;
    let parts = [
        (1.0, 1.0, 0.5),
        (2.756, 0.5, 0.25),
        (5.404, 0.3, 0.12),
        (8.933, 0.18, 0.06),
    ];
    let mut n = Noise::new(3);
    let x: Vec<f32> = (0..LEN)
        .map(|i| {
            let t = i as f32 / sr;
            let tone: f32 = parts
                .iter()
                .map(|(m, a, d)| a * (std::f32::consts::TAU * f0 * m * t).sin() * (-t / d).exp())
                .sum();
            tone + n.white() * 0.4 * (-t / 0.006).exp()
        })
        .collect();
    Sample {
        data: to8(&x),
        rate: sr,
        looped: false,
    }
}

/// A boom: a low swept tone and a rumble, made at the CMI's lowest rate so it lasts.
fn boom() -> Sample {
    let sr = 8_000.0;
    let mut n = Noise::new(5);
    let mut lp = OnePole::default();
    let mut ph = 0.0f32;
    let x: Vec<f32> = (0..LEN)
        .map(|i| {
            let t = i as f32 / sr;
            let f = 38.0 + 50.0 * (-t / 0.25).exp();
            ph += f / sr;
            let env = (t / 0.01).min(1.0) * (-t / 0.7).exp();
            let rumble = lp.low(n.white(), 180.0, sr) * (-t / 1.2).exp();
            (std::f32::consts::TAU * ph).sin() * env + rumble * 1.5
        })
        .collect();
    Sample {
        data: to8(&x),
        rate: sr,
        looped: false,
    }
}

/// A crack: a burst of noise ringing through two bands, the ice splitting.
fn crack() -> Sample {
    let sr = 24_000.0;
    let mut n = Noise::new(11);
    let mut a = Svf::default();
    let mut b = Svf::default();
    let x: Vec<f32> = (0..LEN)
        .map(|i| {
            let t = i as f32 / sr;
            let w = n.white() * (-t / 0.09).exp();
            a.tick(w, 1900.0, 0.12, sr).band * 0.3
                + 0.2 * b.tick(w, 3400.0, 0.08, sr).band
                + w * 0.3
        })
        .collect();
    Sample {
        data: to8(&x),
        rate: sr,
        looped: false,
    }
}
