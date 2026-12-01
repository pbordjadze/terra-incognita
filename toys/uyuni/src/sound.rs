//! The sound, played as a MUSIC V orchestra would play it (Max Mathews and others, Bell Labs; the manual in
//! *The Technology of Computer Music*, 1969): unit generators computing samples at 20,000 a second, the rate
//! of the book's training orchestra; OSC repeating a stored function of 512 samples, its running sum
//! truncated to the next smaller sample, never interpolated ("the simplest OSC algorithm"); RAN, straight
//! lines joining random numbers, its bandwidth set by I2; each sample held by the converter for its whole
//! period, at twelve bits, and smoothed by a filter at the converter's output (SOURCES.md).
//!
//! The stored functions are what makes it this toy's: GEN here reads the painted sky. The function a ring's
//! note repeats is one row of the environment map, the sky at the elevation the ring's water reflects, so a
//! ring far off (reflecting the horizon's band of hills and haze) rings with another timbre than one at your
//! feet (reflecting the high blue). And the mirror's hum repeats the stretch of sky in front of you, read
//! again whenever you turn. Rain, wind, steps on dry crust and the crust's growing are RAN's noise and short
//! notes; the pitches are quantized to a pentatonic scale, as the book's PLS example quantizes them.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The orchestra's sampling rate (Hz).
pub const R: f64 = 20_000.0;
/// The orchestra's level into the converter.
const GAIN: f32 = 2.1;
/// A stored function's length: 512 samples, 511 independent (F(0) = F(511)).
const NF: usize = 512;
/// The rows of sky the ring notes read, by the elevation (degrees) the ring's water reflects.
pub const ROWS: [f32; 6] = [1.0, 3.0, 7.0, 14.0, 28.0, 55.0];

/// One note for the orchestra: a ring (rain or a footstep in water), a footstep on dry crust, a crystal.
#[derive(Clone, Copy, Debug)]
pub enum Note {
    /// pitch (Hz), loudness, decay (s), which sky row (index into `ROWS`), pan -1..1
    Ring {
        hz: f32,
        amp: f32,
        decay: f32,
        row: usize,
        pan: f32,
    },
    /// loudness and pan
    Crunch { amp: f32, pan: f32 },
}

/// One stored function, kept inline so the orchestra copies it and never allocates or frees.
type Func = [f32; NF];

struct Shared {
    notes: Vec<Note>,
    /// the wind, the rain, how much of the flat is mirror, how fast the crust grows (all 0..1)
    wind: f32,
    rain: f32,
    wet: f32,
    growing: f32,
    /// the drone's stored function and the ring notes' (the sky ahead, read again; the sky's rows), each
    /// with whether it is new since the orchestra last took it
    drone: Func,
    drone_new: bool,
    rows: [Func; ROWS.len()],
    rows_new: bool,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            notes: Vec::with_capacity(64),
            wind: 0.0,
            rain: 0.0,
            wet: 0.0,
            growing: 0.0,
            drone: [0.0; NF],
            drone_new: false,
            rows: [[0.0; NF]; ROWS.len()],
            rows_new: false,
        }
    }
}

/// A stored function from GEN's Vec.
fn func(v: &[f32]) -> Func {
    let mut f = [0.0; NF];
    f.copy_from_slice(&v[..NF]);
    f
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

/// GEN: a stored function of 512 samples: a sine, and over it any row of values, resampled, its mean taken
/// out and its peak set to one; the last sample equals the first.
pub fn gen(row: &[f32]) -> Vec<f32> {
    let sine: Vec<f32> = (0..NF)
        .map(|k| (k as f32 / (NF - 1) as f32 * std::f32::consts::TAU).sin())
        .collect();
    if row.is_empty() {
        return sine;
    }
    let mut f: Vec<f32> = (0..NF - 1).map(|k| row[k * row.len() / (NF - 1)]).collect();
    let mean = f.iter().sum::<f32>() / f.len() as f32;
    let peak = f.iter().fold(0.0f32, |m, v| m.max((v - mean).abs()));
    // a GEN sums its parts: the fundamental, and the sky's row over it, so a row of plain blue still sings
    let share = if peak < 0.01 { 0.0 } else { 0.55 };
    for (k, v) in f.iter_mut().enumerate() {
        let sky = if share > 0.0 { (*v - mean) / peak } else { 0.0 };
        *v = sine[k] * (1.0 - share) + sky * share;
    }
    f.push(f[0]);
    f
}

impl Sound {
    pub fn play(&self, notes: &[Note]) {
        if let Ok(mut s) = self.0.lock() {
            let room = 64usize.saturating_sub(s.notes.len());
            s.notes.extend(notes.iter().take(room));
        }
    }
    /// Forgets the notes not yet played (the rain before the toy opened).
    pub fn clear(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.notes.clear();
        }
    }
    pub fn set(&self, wind: f32, rain: f32, wet: f32, growing: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.wind = wind;
            s.rain = rain;
            s.wet = wet;
            s.growing = growing;
        }
    }
    /// The sky's rows for the ring notes (one per `ROWS`), once painted.
    pub fn rows(&self, rows: Vec<Vec<f32>>) {
        if let Ok(mut s) = self.0.lock() {
            for (to, r) in s.rows.iter_mut().zip(&rows) {
                *to = func(&gen(r));
            }
            s.rows_new = true;
        }
    }
    /// The stretch of sky ahead, for the hum.
    pub fn drone(&self, row: &[f32]) {
        if let Ok(mut s) = self.0.lock() {
            s.drone = func(&gen(row));
            s.drone_new = true;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Orchestra::new(self.0.clone()))
    }
}

/// OSC: a running sum stepping through a stored function, truncated.
#[derive(Clone, Copy, Default)]
struct Osc {
    sum: f64,
}

impl Osc {
    fn tick(&mut self, f: &[f32], hz: f64) -> f32 {
        let i2 = hz * (NF - 1) as f64 / R;
        let v = f.get(self.sum as usize).copied().unwrap_or(0.0);
        self.sum = (self.sum + i2).rem_euclid((NF - 1) as f64);
        v
    }
}

/// RAN: random numbers joined by straight lines, a new one every 512/I2 samples.
#[derive(Clone, Copy)]
struct Ran {
    from: f32,
    to: f32,
    t: f32,
    seed: u32,
}

impl Ran {
    fn new(seed: u32) -> Ran {
        Ran {
            from: 0.0,
            to: 0.0,
            t: 1.0,
            seed: seed | 1,
        }
    }
    fn tick(&mut self, i2: f32) -> f32 {
        self.t += i2.clamp(0.01, 512.0) / 512.0;
        if self.t >= 1.0 {
            self.t -= self.t.floor();
            self.from = self.to;
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            self.to = self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
        }
        self.from + (self.to - self.from) * self.t
    }
}

struct Voice {
    note: Note,
    t: f32,
    osc: Osc,
    ran: Ran,
}

struct Orchestra {
    shared: Arc<Mutex<Shared>>,
    sine: Func,
    rows: [Func; ROWS.len()],
    drone: [Func; 2],
    /// the crossfade from drone function 0 to 1
    fade: f32,
    drone_osc: [Osc; 4],
    voices: Vec<Voice>,
    wind: [Ran; 3],
    rain: [Ran; 2],
    tick: Ran,
    tick_osc: Osc,
    tick_t: f32,
    tick_hz: f32,
    seed: u32,
    level: [f32; 4],
    target: [f32; 4],
    /// the converter: the held sample, the phase to the next, the smoothing filter's state
    held: [f32; 2],
    phase: f64,
    smooth: [[f32; 2]; 2],
}

impl Orchestra {
    fn new(shared: Arc<Mutex<Shared>>) -> Orchestra {
        let sine = func(&gen(&[]));
        Orchestra {
            shared,
            rows: [sine; ROWS.len()],
            drone: [sine; 2],
            sine,
            fade: 1.0,
            drone_osc: [Osc::default(); 4],
            voices: Vec::with_capacity(48),
            wind: [Ran::new(11), Ran::new(23), Ran::new(37)],
            rain: [Ran::new(41), Ran::new(53)],
            tick: Ran::new(67),
            tick_osc: Osc::default(),
            tick_t: 1.0,
            tick_hz: 4000.0,
            seed: 0x5A17_0001,
            level: [0.0; 4],
            target: [0.0; 4],
            held: [0.0; 2],
            phase: 1.0,
            smooth: [[0.0; 2]; 2],
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    fn take(&mut self) {
        // never wait on the main thread: a busy lock leaves it all for the next buffer
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        for n in s.notes.drain(..) {
            if self.voices.len() < 40 {
                self.voices.push(Voice {
                    note: n,
                    t: 0.0,
                    osc: Osc::default(),
                    ran: Ran::new(self.seed.wrapping_add(self.voices.len() as u32 * 7919)),
                });
            }
        }
        self.target = [s.wind, s.rain, s.wet, s.growing];
        // the functions are copied, never moved in or dropped here: the audio thread neither allocates nor frees
        if std::mem::take(&mut s.rows_new) {
            self.rows = s.rows;
        }
        if std::mem::take(&mut s.drone_new) {
            // the new function comes in under the old one
            if self.fade >= 1.0 {
                self.drone.swap(0, 1);
                self.fade = 0.0;
            }
            self.drone[1] = s.drone;
        }
    }

    /// One sample of the orchestra, left and right.
    fn sample(&mut self) -> [f32; 2] {
        let dt = 1.0 / R as f32;
        for i in 0..4 {
            self.level[i] = rest(self.level[i] + (self.target[i] - self.level[i]) * 0.0004);
        }
        let [wind, rain, wet, growing] = self.level;
        let mut out = [0.0f32; 2];
        // the mirror's hum: the sky ahead as a waveform, a low A and the fifth above, louder over water
        self.fade = (self.fade + dt / 1.5).min(1.0);
        let hum = 0.035 + 0.075 * wet;
        let mut h = 0.0;
        for (k, hz) in [55.0, 82.5].iter().enumerate() {
            let a = self.drone_osc[k].tick(&self.drone[0], *hz);
            let b = self.drone_osc[k + 2].tick(&self.drone[1], *hz);
            h += (a * (1.0 - self.fade) + b * self.fade) * if k == 0 { 1.0 } else { 0.55 };
        }
        out[0] += h * hum;
        out[1] += h * hum;
        // the wind: RAN, its bandwidth rising with the wind, its loudness wandering on a slower RAN
        let gust = 0.6 + 0.4 * self.wind[2].tick(0.06);
        let bw = 20.0 + 170.0 * wind;
        let wa = (0.015 + 0.1 * wind) * gust;
        out[0] += self.wind[0].tick(bw) * wa;
        out[1] += self.wind[1].tick(bw) * wa;
        // the rain's hiss on water: RAN at full bandwidth
        let ra = 0.13 * rain;
        out[0] += self.rain[0].tick(400.0) * ra;
        out[1] += self.rain[1].tick(400.0) * ra;
        // the crust growing: crystals ticking, now and then, as fast as it grows
        self.tick_t += dt;
        if self.tick_t > 0.004 && self.rand() < growing * 40.0 * dt {
            self.tick_t = 0.0;
            self.tick_hz = 2500.0 + 3500.0 * self.rand();
        }
        if self.tick_t < 0.004 {
            let e = 1.0 - self.tick_t / 0.004;
            let v = self.tick_osc.tick(&self.sine, self.tick_hz as f64) * e * 0.12;
            let p = self.tick.tick(0.5);
            out[0] += v * (0.5 - p * 0.4);
            out[1] += v * (0.5 + p * 0.4);
        }
        // the notes
        let mut i = 0;
        while i < self.voices.len() {
            let v = &mut self.voices[i];
            v.t += dt;
            let (s, pan, done) = match v.note {
                Note::Ring {
                    hz,
                    amp,
                    decay,
                    row,
                    pan,
                } => {
                    // a ring's pitch falls a little as it spreads: its short ripples first, the long after
                    let glide = 1.0 - 0.18 * (1.0 - (-v.t / (decay * 0.6)).exp());
                    let f = self.rows.get(row).unwrap_or(&self.sine);
                    let env = (v.t / 0.004).min(1.0) * (-v.t / decay).exp();
                    (
                        v.osc.tick(f, (hz * glide) as f64) * amp * env * 0.6,
                        pan,
                        v.t > decay * 6.0,
                    )
                }
                Note::Crunch { amp, pan } => {
                    // a few grains of noise as the crust gives under the boot
                    let grain = ((v.t * 38.0).fract() < 0.45) as i32 as f32;
                    let env = (-v.t / 0.07).exp() * grain;
                    (v.ran.tick(512.0) * amp * env, pan, v.t > 0.4)
                }
            };
            out[0] += s * (0.5 - pan * 0.4);
            out[1] += s * (0.5 + pan * 0.4);
            if done {
                self.voices.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }
}

impl Synth for Orchestra {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let channels = channels.max(1);
        let step = R / rate.max(1.0);
        // the converter's smoothing filter: two poles at about 7 kHz, as the book asks of a 20 kHz converter
        let a = (1.0 - (-std::f64::consts::TAU * 7000.0 / rate.max(1.0)).exp()) as f32;
        for frame in out.chunks_mut(channels) {
            self.phase += step;
            while self.phase >= 1.0 {
                self.phase -= 1.0;
                let s = self.sample();
                // twelve bits, and the sample held until the next
                for c in 0..2 {
                    let v = (s[c] * GAIN).clamp(-1.0, 1.0);
                    self.held[c] = (v * 2047.0).round() / 2047.0;
                }
            }
            for c in 0..2 {
                self.smooth[c][0] =
                    rest(self.smooth[c][0] + (self.held[c] - self.smooth[c][0]) * a);
                self.smooth[c][1] =
                    rest(self.smooth[c][1] + (self.smooth[c][0] - self.smooth[c][1]) * a);
            }
            for (c, o) in frame.iter_mut().enumerate() {
                let v = self.smooth[c.min(1)][1];
                *o = if v.is_finite() { v } else { 0.0 };
            }
        }
    }
}
