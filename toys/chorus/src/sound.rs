//! The sound: the birds whistled through an acoustic phonograph, the machine of Kinemacolor's years, on which
//! Ludwig Koch made the first known recording of a bird's song in 1889 (a white-rumped shama). An acoustic
//! recording has no microphone: the song pressed through a horn on a diaphragm cutting the wax, so what
//! reaches you is the horn's narrow band and its resonances, the cylinder's turning (120 rpm: a faint wow and
//! a thump twice a second) and its surface (hiss and crackle). One horn, so one channel: mono.
//!
//! Every phrase is the sim's (`songs.rs`): a wild bird near the middle of the view, mine, or someone else's,
//! each a score of whistled notes gliding from pitch to pitch; mine louder, the others softer the farther
//! they are. At most [`VOICES`] at once; a crowd is a chorus, never a roar.

use crate::songs::{Note, Phrase, NOTES};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Noise, OnePole, Svf};
use toy_kit::Synth;

pub const VOICES: usize = 14;
const QUEUE: usize = 24;
/// The cylinder's turning (rev a second).
const REV: f32 = 2.0;

#[derive(Clone, Copy)]
struct Sung {
    phrase: Phrase,
    gain: f32,
    /// someone else's or a wild bird's: heard a little darker, farther off, than mine
    far: bool,
}

struct Bus {
    evs: [Option<Sung>; QUEUE],
    n: usize,
}

/// What the sim tells the phonograph.
#[derive(Clone)]
pub struct Gramophone(Arc<Mutex<Bus>>);

impl Default for Gramophone {
    fn default() -> Self {
        Gramophone(Arc::new(Mutex::new(Bus {
            evs: [None; QUEUE],
            n: 0,
        })))
    }
}

impl Gramophone {
    /// A phrase to whistle now, at `gain` (0..1); mine is loudest.
    pub fn sing(&self, phrase: Phrase, gain: f32, mine: bool) {
        let gain = if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let gain = if mine { gain.max(0.9) } else { gain.min(0.75) };
        if let Ok(mut b) = self.0.lock() {
            let n = b.n;
            if n < QUEUE {
                b.evs[n] = Some(Sung {
                    phrase,
                    gain,
                    far: !mine,
                });
                b.n += 1;
            } else if mine {
                b.evs[QUEUE - 1] = Some(Sung {
                    phrase,
                    gain,
                    far: false,
                });
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Horn {
            bus: self.0.clone(),
            voices: [Whistle::default(); VOICES],
            noise: Noise::new(0x5E1B_0221),
            hp: [Svf::default(), Svf::default()],
            lp: [Svf::default(); 3],
            limit: 0.0,
            res: [Svf::default(), Svf::default()],
            hiss: OnePole(0.0),
            crack: 0.0,
            crack_lp: OnePole(0.0),
            rev: 0.0,
            evs: [None; QUEUE],
        })
    }
}

#[derive(Clone, Copy)]
struct Whistle {
    on: bool,
    notes: [Note; NOTES],
    n: usize,
    at: usize,
    t: f32,
    gain: f32,
    phase: f32,
    far: bool,
    dark: OnePole,
}

impl Default for Whistle {
    fn default() -> Self {
        Whistle {
            on: false,
            notes: [Note::default(); NOTES],
            n: 0,
            at: 0,
            t: 0.0,
            gain: 0.0,
            phase: 0.0,
            far: false,
            dark: OnePole(0.0),
        }
    }
}

impl Whistle {
    fn start(&mut self, s: &Sung) {
        self.on = s.phrase.n > 0;
        self.notes = s.phrase.notes;
        self.n = s.phrase.n.min(NOTES);
        self.at = 0;
        self.t = 0.0;
        self.gain = s.gain;
        self.far = s.far;
    }

    /// One sample of the whistle (its rasp from the noise), the pitch bent by the cylinder's wow.
    fn tick(&mut self, sr: f32, wow: f32, noise: &mut Noise) -> f32 {
        let dt = 1.0 / sr;
        self.t += dt;
        while self.at < self.n && self.t > self.notes[self.at].t0 + self.notes[self.at].dur {
            self.at += 1;
        }
        if self.at >= self.n {
            self.on = false;
            return 0.0;
        }
        let n = self.notes[self.at];
        if self.t < n.t0 {
            return 0.0;
        }
        let u = ((self.t - n.t0) / n.dur).clamp(0.0, 1.0);
        let into = self.t - n.t0;
        // a bird's note swells and dies away (a bell over it), never a flat-topped tone
        let edges = (into / 0.006).min((n.dur - into) / 0.012).clamp(0.0, 1.0);
        let swell = if n.dur > 0.06 {
            0.4 + 0.6 * (std::f32::consts::PI * u.powf(0.7)).sin()
        } else {
            1.0
        };
        let beat = if n.beat > 0.0 {
            let b = 0.5 - 0.5 * voice::sine(n.beat * into + 0.25);
            b * b
        } else {
            1.0
        };
        let glide = n.f0
            * (n.f1 / n.f0).powf(u)
            * (1.0 + n.bend * (std::f32::consts::PI * u.powf(n.skew)).sin());
        let warble = 1.0 + n.depth * voice::sine(n.wob * into);
        let hz = (glide * warble * wow).clamp(50.0, sr * 0.45);
        self.phase = (self.phase + hz * dt).fract();
        let s = voice::sine(self.phase);
        // a syrinx is not a sine: a little of the second and third harmonics, more as it sings louder
        let pure = s + 0.12 * voice::sine(2.0 * self.phase) + 0.04 * voice::sine(3.0 * self.phase);
        let tone = if n.harsh > 0.0 {
            let rasp = (3.0 * s).tanh() + 0.5 * noise.white() * (0.5 + 0.5 * s);
            pure * (1.0 - n.harsh) + rasp * n.harsh * 0.7
        } else {
            pure
        };
        let x = tone * edges * swell * beat * n.amp * self.gain;
        if self.far {
            // the far birds' highs lost on the way to the horn
            self.dark.low(x, 2600.0, sr) * 1.2
        } else {
            x
        }
    }
}

struct Horn {
    bus: Arc<Mutex<Bus>>,
    voices: [Whistle; VOICES],
    noise: Noise,
    hp: [Svf; 2],
    lp: [Svf; 3],
    /// the limiter's hold on the loudest of late
    limit: f32,
    res: [Svf; 2],
    hiss: OnePole,
    crack: f32,
    crack_lp: OnePole,
    rev: f32,
    evs: [Option<Sung>; QUEUE],
}

impl Horn {
    fn intake(&mut self) {
        if let Ok(mut b) = self.bus.try_lock() {
            let n = b.n;
            self.evs[..n].copy_from_slice(&b.evs[..n]);
            for e in &mut self.evs[n..] {
                *e = None;
            }
            b.n = 0;
        } else {
            return;
        }
        for i in 0..QUEUE {
            let Some(s) = self.evs[i].take() else {
                continue;
            };
            // a free voice, else the quietest
            let k = self.voices.iter().position(|v| !v.on).unwrap_or_else(|| {
                let mut q = 0;
                for (j, v) in self.voices.iter().enumerate() {
                    if v.gain < self.voices[q].gain {
                        q = j;
                    }
                }
                q
            });
            if !self.voices[k].on || self.voices[k].gain <= s.gain {
                self.voices[k].start(&s);
            }
        }
    }
}

impl Synth for Horn {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            48_000.0
        };
        let channels = channels.max(1);
        self.intake();
        for frame in out.chunks_mut(channels) {
            self.rev = (self.rev + REV / sr).fract();
            // the cylinder a touch off centre: the pitch swings 0.3% once a turn
            let wow = 1.0 + 0.003 * voice::sine(self.rev);
            let mut x = 0.0;
            for v in &mut self.voices {
                if v.on {
                    x += v.tick(sr, wow, &mut self.noise);
                }
            }
            x *= 0.17;
            // the horn and diaphragm: almost nothing under 200 Hz or over 5 kHz, two resonances between
            let mut band = x;
            for f in &mut self.hp {
                band = f.tick(band, 220.0, 1.4, sr).high;
            }
            let a = self.res[0].tick(band, 1100.0, 1.6, sr).band;
            let b = self.res[1].tick(band, 2700.0, 2.2, sr).band;
            let y = band * 0.55 + a * 0.5 + b * 0.45;
            // the wax: hiss, a crackle now and then, a soft thump as the cylinder comes round
            let hiss = self.hiss.low(self.noise.white(), 2800.0, sr) * 0.03;
            if self.noise.uniform() < 7.0 / sr {
                self.crack = 0.25 + 0.5 * self.noise.uniform();
            }
            self.crack *= 0.985;
            let crack = self
                .crack_lp
                .low(self.crack * self.noise.white(), 3500.0, sr);
            let thump =
                0.012 * voice::sine(self.rev * 2.0) * (-12.0 * (self.rev * 2.0).fract()).exp();
            // the reproducer plays the wax's noise through the same horn as the song: steeply shut over 5 kHz
            let mut z = y * 1.4 + hiss + crack * 0.6 + thump;
            for f in &mut self.lp {
                z = f.tick(z, 4800.0, 1.3, sr).low;
            }
            let s = voice::soft(z * 1.25);
            // a limiter: never past 0.85 (-1.4 dBFS), however many sing
            self.limit = (self.limit * (1.0 - 8.0 / sr)).max(s.abs());
            let s = voice::settled(s * (0.85 / self.limit.max(0.85)));
            voice::put(frame, s, s);
        }
        self.crack = voice::rest(self.crack);
    }
}
