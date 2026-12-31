//! The sound, as Lucasfilm's Audio Signal Processor made it in 1982: additive synthesis, many oscillators at
//! once, each reading a stored wave rich in harmonics (the Deep Note's was a digitized cello tone), set by a
//! program that visits every voice in turn and moves its pitch and loudness. Here the program is the sea.
//! Thirty voices, as Moorer set up, each one thirtieth of the 1992 toys: it wanders at random between
//! 200 and 400 Hz while its toys are adrift, and as they come ashore it settles onto its note of a chord, so
//! the spill's sound slowly comes to rest over the years. A toy that lands rings a soft note; the people's
//! toys chime as they bob, a splash where one is dropped, two that meet sound a fifth together.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, Svf};
use toy_kit::Synth;

/// Moorer's thirty voices.
pub const VOICES: usize = 30;
const TABLE: usize = 2048;
const NOTES: usize = 24;
const QUEUE: usize = 32;
const GAIN: f32 = 2.4;

/// Something struck: a note (Hz, how loud, where left to right), a splash, the storm.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Note {
        hz: f32,
        vel: f32,
        pan: f32,
        bright: f32,
    },
    Splash {
        vel: f32,
        pan: f32,
    },
    Storm,
}

/// A number the sea writes and the sound reads, without a lock.
#[derive(Default)]
struct Ear(AtomicU32);
impl Ear {
    fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

pub struct Shared {
    hz: [Ear; VOICES],
    amp: [Ear; VOICES],
    pan: [Ear; VOICES],
    hits: Mutex<([Option<Hit>; QUEUE], usize)>,
}

#[derive(Clone)]
pub struct Sound(Arc<Shared>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Shared {
            hz: Default::default(),
            amp: Default::default(),
            pan: Default::default(),
            hits: Mutex::new(([None; QUEUE], 0)),
        }))
    }
}

impl Sound {
    /// Voice `i` of the thirty: its pitch, loudness and place.
    pub fn voice(&self, i: usize, hz: f32, amp: f32, pan: f32) {
        if i < VOICES && hz.is_finite() && amp.is_finite() && pan.is_finite() {
            self.0.hz[i].set(hz.clamp(40.0, 2000.0));
            self.0.amp[i].set(amp.clamp(0.0, 1.0));
            self.0.pan[i].set(pan.clamp(-1.0, 1.0));
        }
    }
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.0.hits.lock() {
            let (slots, n) = &mut *q;
            if *n < QUEUE {
                slots[*n] = Some(h);
                *n += 1;
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The stored wave: a bowed string's spectrum, harmonics falling off with a little formant near the fifth.
fn table() -> Vec<f32> {
    const AMPS: [f32; 14] = [
        1.0, 0.72, 0.55, 0.42, 0.46, 0.33, 0.22, 0.2, 0.14, 0.1, 0.08, 0.06, 0.045, 0.03,
    ];
    let mut t: Vec<f32> = (0..TABLE)
        .map(|i| {
            let x = i as f32 / TABLE as f32;
            AMPS.iter()
                .enumerate()
                .map(|(k, a)| a * (TAU * (k + 1) as f32 * x + k as f32 * 0.7).sin())
                .sum()
        })
        .collect();
    let peak = t.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    t.iter_mut().for_each(|v| *v /= peak);
    t
}

#[derive(Clone, Copy, Default)]
struct Drone {
    phase: f32,
    hz: f32,
    amp: f32,
    pan: f32,
}

/// A struck note: six partials, each a phasor turned every sample and dying away.
#[derive(Clone, Copy, Default)]
struct Note {
    re: [f32; 6],
    im: [f32; 6],
    cos: [f32; 6],
    sin: [f32; 6],
    decay: [f32; 6],
    pan: f32,
    on: bool,
}

struct Splash {
    left: f32,
    vel: f32,
    pan: f32,
    f: Svf,
    g: Svf,
    plop: f32,
    plop_hz: f32,
}

struct Voice {
    shared: Arc<Shared>,
    table: Vec<f32>,
    drones: [Drone; VOICES],
    notes: [Note; NOTES],
    next: usize,
    splashes: [Option<Splash>; 6],
    storm: f32,
    storm_f: Svf,
    noise: Noise,
    rate: f32,
    bus: [f32; 2],
    /// the limiter's gain, falling at once on a peak and coming back over a quarter of a second
    gain: f32,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            table: table(),
            drones: [Drone::default(); VOICES],
            notes: [Note::default(); NOTES],
            next: 0,
            splashes: Default::default(),
            storm: 0.0,
            storm_f: Svf::default(),
            noise: Noise::new(0xF1047),
            rate: 48_000.0,
            bus: [0.0; 2],
            gain: 1.0,
        }
    }

    fn strike(&mut self, h: Hit) {
        let sr = self.rate;
        match h {
            Hit::Note {
                hz,
                vel,
                pan,
                bright,
            } => {
                let n = &mut self.notes[self.next];
                self.next = (self.next + 1) % NOTES;
                // a soft mallet on something hollow: the harmonics a little stretched, the high ones short
                const RATIO: [f32; 6] = [1.0, 2.0, 3.01, 4.03, 5.08, 6.9];
                for k in 0..6 {
                    let f = (hz * RATIO[k]).min(sr * 0.45);
                    let w = TAU * f / sr;
                    // (no partial above 5 kHz: a crowd's high plinks would glitter like a whine)
                    let a = vel
                        * [0.55, 0.3 * bright, 0.17 * bright, 0.1 * bright, 0.06, 0.04][k]
                        * if f > 5000.0 { 0.0 } else { 1.0 };
                    let tau = [1.8, 1.0, 0.6, 0.4, 0.25, 0.15][k];
                    n.re[k] = 0.0;
                    n.im[k] = a;
                    n.cos[k] = w.cos();
                    n.sin[k] = w.sin();
                    n.decay[k] = (-1.0 / (tau * sr)).exp();
                }
                n.pan = pan;
                n.on = true;
            }
            Hit::Splash { vel, pan } => {
                if let Some(slot) = self.splashes.iter_mut().find(|s| s.is_none()) {
                    *slot = Some(Splash {
                        left: 0.5,
                        vel,
                        pan,
                        f: Svf::default(),
                        g: Svf::default(),
                        plop: 1.0,
                        plop_hz: 420.0,
                    });
                }
            }
            Hit::Storm => self.storm = 1.0,
        }
    }

    fn take_hits(&mut self) {
        let mut got = [None; QUEUE];
        let mut n = 0;
        if let Ok(mut q) = self.shared.hits.try_lock() {
            let (slots, count) = &mut *q;
            n = *count;
            got[..n].copy_from_slice(&slots[..n]);
            *count = 0;
        }
        for h in got.iter().take(n).flatten() {
            self.strike(*h);
        }
    }

    fn frame(&mut self) -> (f32, f32) {
        let sr = self.rate;
        let (mut dl, mut dr) = (0.0f32, 0.0f32);
        let len = TABLE as f32;
        for d in &mut self.drones {
            if d.amp < 1e-5 {
                continue;
            }
            let i = d.phase * len;
            let (i0, fr) = (i as usize % TABLE, i.fract());
            let s = self.table[i0] + (self.table[(i0 + 1) % TABLE] - self.table[i0]) * fr;
            d.phase = (d.phase + d.hz / sr).fract();
            let v = s * d.amp;
            dl += v * (0.5 - 0.5 * d.pan);
            dr += v * (0.5 + 0.5 * d.pan);
        }
        // the voices' bus through one pole near 2.4 kHz: the stored wave's top harmonics, gliding as the voices
        // settle, would otherwise fan out into a whine
        let k = 1.0 - (-TAU * 2400.0 / sr).exp();
        self.bus[0] += (dl - self.bus[0]) * k;
        self.bus[1] += (dr - self.bus[1]) * k;
        let (mut l, mut r) = (self.bus[0], self.bus[1]);
        for n in &mut self.notes {
            if !n.on {
                continue;
            }
            let (mut s, mut left) = (0.0, false);
            for k in 0..6 {
                let re = (n.re[k] * n.cos[k] - n.im[k] * n.sin[k]) * n.decay[k];
                let im = (n.re[k] * n.sin[k] + n.im[k] * n.cos[k]) * n.decay[k];
                // (a partial gone below hearing, -180 dB, is let go whole, before its products go subnormal)
                let gone = re.abs() + im.abs() < 1e-9;
                (n.re[k], n.im[k]) = if gone { (0.0, 0.0) } else { (re, im) };
                left |= !gone;
                s += n.im[k];
            }
            if !left {
                n.on = false;
            }
            l += s * (0.5 - 0.5 * n.pan);
            r += s * (0.5 + 0.5 * n.pan);
        }
        for slot in &mut self.splashes {
            if let Some(s) = slot {
                s.left -= 1.0 / sr;
                let env = (s.left / 0.5).clamp(0.0, 1.0);
                // the water closing over it: noise through two low-pass poles, dark and falling, under the plop
                let w = self.noise.white();
                let cut = 260.0 + 1500.0 * env * env;
                let low = s.f.tick(w, cut, 0.8, sr).low;
                let wash = s.g.tick(low, cut, 0.7, sr).low;
                s.plop = rest(s.plop * (-1.0 / (0.09 * sr)).exp());
                s.plop_hz = rest(s.plop_hz * (-1.0 / (0.12 * sr)).exp());
                let plop = (TAU * s.plop_hz * (0.5 - s.left)).sin() * s.plop * 0.5;
                let v = (wash * env * env * 0.9 + plop) * s.vel;
                l += v * (0.5 - 0.5 * s.pan);
                r += v * (0.5 + 0.5 * s.pan);
                if s.left <= 0.0 {
                    *slot = None;
                }
            }
        }
        if self.storm > 0.0 {
            self.storm = rest(self.storm * (-1.0 / (1.8 * sr)).exp());
            let w = self.noise.white();
            let low = self.storm_f.tick(w, 90.0 + 200.0 * self.storm, 0.9, sr).low;
            let v = low * self.storm * 1.4;
            l += v;
            r += v;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate as f32;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate as f32;
        }
        self.take_hits();
        // the program's visit: every voice moved towards what the sea says, once a block
        for (i, d) in self.drones.iter_mut().enumerate() {
            let (hz, amp, pan) = (
                self.shared.hz[i].get(),
                self.shared.amp[i].get(),
                self.shared.pan[i].get(),
            );
            if d.hz <= 0.0 {
                d.hz = hz;
            }
            d.hz += (hz - d.hz) * 0.02;
            d.amp = rest(d.amp + (amp - d.amp) * 0.02);
            d.pan = rest(d.pan + (pan - d.pan) * 0.02);
        }
        let ch = channels.max(1);
        let back = 1.0 - (-1.0 / (0.25 * self.rate)).exp();
        for f in out.chunks_mut(ch) {
            let (l, r) = self.frame();
            let (l, r) = (finite(l * GAIN), finite(r * GAIN));
            // the limiter: never past CEILING, its gain recovering slowly so a crowd's notes don't pump
            let peak = l.abs().max(r.abs());
            let want = if peak * self.gain > CEILING {
                CEILING / peak
            } else {
                self.gain + (1.0 - self.gain) * back
            };
            self.gain = rest(want.min(1.0)).max(0.05);
            let (l, r) = (
                (l * self.gain).clamp(-CEILING, CEILING),
                (r * self.gain).clamp(-CEILING, CEILING),
            );
            if ch == 1 {
                f[0] = 0.5 * (l + r);
            } else {
                f[0] = l;
                f[1] = r;
                for x in f.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
        }
    }
}

/// The loudest a sample may be: -1.2 dBFS.
const CEILING: f32 = 0.87;

fn finite(x: f32) -> f32 {
    if x.is_finite() {
        x.clamp(-8.0, 8.0)
    } else {
        0.0
    }
}
