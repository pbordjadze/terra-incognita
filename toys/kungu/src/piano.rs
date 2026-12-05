//! The cinema's upright, as a pianist in a hall would have had it in 1912: its strings modelled as sums of
//! their own partials (a stiff string's partials run sharp, f_n = n f0 sqrt(1 + B n^2)), each key's two
//! strings a few cents apart, the hammer's knock, the dampers, the pedal; and around it a small hall's
//! reverberation and the projector's clatter, sixteen pulls of the claw a second. This one has been retuned
//! by ear to the amadinda's scale: five equal steps to the octave, about 240 cents each, so a "key" here is a
//! step of that scale from the A below middle C. Taken from Tisza Blooming's piano (its own crate), with the
//! tuning changed. Everything here runs on the audio thread: no allocation after `Piano::new`, no locks.

use std::f32::consts::TAU;
use toy_kit::voice::Noise;

const VOICES: usize = 18;
const PARTIALS: usize = 10;
const STRINGS: usize = 2;
/// A voice not sounding.
const EMPTY: i32 = i32::MIN;

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    /// per-sample decay while the damper is off the string, and on it
    keep: f32,
    damped: f32,
}

#[derive(Clone, Copy)]
struct Voice {
    key: i32,
    p: [[Partial; PARTIALS]; STRINGS],
    n: usize,
    held: bool,
    age: u32,
    knock: f32,
    thud: f32,
    level: f32,
    pan: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            key: EMPTY,
            p: [[Partial::default(); PARTIALS]; STRINGS],
            n: 0,
            held: false,
            age: 0,
            knock: 0.0,
            thud: 0.0,
            level: 0.0,
            pan: 0.0,
        }
    }
}

/// A small hall's reverberation, standing in for the cinema: Schroeder's four combs and two all-passes.
/// The buffers are made for the fastest rate there is; `tune` sets their lengths for the rate in use.
struct Room {
    combs: [(Vec<f32>, usize, usize, f32); 4],
    alls: [(Vec<f32>, usize, usize); 2],
    lp: f32,
}

const COMB_MS: [f32; 4] = [29.7, 37.1, 41.1, 43.7];
const ALL_MS: [f32; 2] = [5.0, 1.7];

impl Room {
    fn new() -> Room {
        let max = |ms: f32| vec![0.0; (ms * 0.001 * 192_000.0) as usize + 8];
        Room {
            combs: [
                (max(COMB_MS[0]), 8, 0, 0.77),
                (max(COMB_MS[1]), 8, 0, 0.75),
                (max(COMB_MS[2]), 8, 0, 0.73),
                (max(COMB_MS[3]), 8, 0, 0.71),
            ],
            alls: [(max(ALL_MS[0]), 8, 0), (max(ALL_MS[1]), 8, 0)],
            lp: 0.0,
        }
    }

    fn tune(&mut self, sr: f32) {
        for (k, c) in self.combs.iter_mut().enumerate() {
            c.1 = ((COMB_MS[k] * 0.001 * sr) as usize).clamp(8, c.0.len());
            c.2 %= c.1;
        }
        for (k, a) in self.alls.iter_mut().enumerate() {
            a.1 = ((ALL_MS[k] * 0.001 * sr) as usize).clamp(8, a.0.len());
            a.2 %= a.1;
        }
    }

    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, len, i, g) in &mut self.combs {
            let d = buf[*i];
            buf[*i] = x + d * *g;
            *i = (*i + 1) % *len;
            y += d;
        }
        for (buf, len, i) in &mut self.alls {
            let d = buf[*i];
            let v = y + d * 0.5;
            buf[*i] = v;
            *i = (*i + 1) % *len;
            y = d - v * 0.5;
        }
        // the hall's hangings take the top off
        self.lp += 0.35 * (y - self.lp);
        self.lp * 0.25
    }
}

pub struct Piano {
    voices: [Voice; VOICES],
    pub pedal: bool,
    room: Room,
    noise: Noise,
    sr: f32,
    /// The projector: where in its frame the claw is, and the motor's hum.
    claw: f32,
    clack: f32,
    body: [f32; 2],
}

/// The key's two strings, out of tune with each other by this many cents (fixed per key; a tired upright).
fn detune(key: i32) -> f32 {
    let h = ((key as u32).wrapping_mul(2_654_435_761) >> 16) as f32 / 65536.0;
    2.0 + 7.0 * h
}

/// A step of the five-step scale (0 the A below middle C) in Hz.
pub fn hz(key: i32) -> f32 {
    220.0 * 2f32.powf(key as f32 / 5.0)
}

/// The step's place on a piano's keyboard (as a MIDI number), for the string's stiffness and ring.
fn keyboard(key: i32) -> f32 {
    57.0 + key as f32 * 2.4
}

impl Default for Piano {
    fn default() -> Self {
        Piano::new()
    }
}

impl Piano {
    pub fn new() -> Piano {
        let mut room = Room::new();
        room.tune(48_000.0);
        Piano {
            voices: [Voice::default(); VOICES],
            pedal: false,
            room,
            noise: Noise::new(0x1912),
            sr: 48_000.0,
            claw: 0.0,
            clack: 0.0,
            body: [0.0; 2],
        }
    }

    /// The output's rate, as the device gives it.
    pub fn rate(&mut self, sr: f32) {
        if (sr - self.sr).abs() > 0.5 && sr > 1000.0 {
            self.sr = sr;
            self.room.tune(sr);
        }
    }

    /// A key struck (a step of the scale), velocity 0..1, placed left to right (-1..1).
    pub fn strike(&mut self, key: i32, vel: f32, pan: f32) {
        let key = key.clamp(-15, 20);
        let vel = vel.clamp(0.02, 1.0);
        let slot = self.slot(key);
        let f0 = hz(key);
        // stiffer, so sharper partials, toward the treble (our reading of an upright's scale)
        let b = 1.2e-4 * (0.035 * (keyboard(key) - 60.0)).exp();
        let n = ((5200.0 / f0) as usize).clamp(2, PARTIALS);
        // a middle C rings two and a half seconds; the bass longer, the treble shorter
        let t0 = 2.6 * (-0.028 * (keyboard(key) - 60.0)).exp();
        let sr = self.sr;
        let v = &mut self.voices[slot];
        v.key = key;
        v.n = n;
        v.held = true;
        v.age = 0;
        v.knock = vel * (0.4 + 0.6 * vel);
        v.level = vel;
        v.pan = pan.clamp(-1.0, 1.0);
        for st in 0..STRINGS {
            let cents = if st == 0 { 0.0 } else { detune(key) };
            let f = f0 * 2f32.powf(cents / 1200.0);
            for k in 0..n {
                let m = (k + 1) as f32;
                let fk = f * m * (1.0 + b * m * m).sqrt();
                if fk > sr * 0.45 {
                    v.p[st][k] = Partial::default();
                    continue;
                }
                // the hammer: harder blows bring out the upper partials; struck an eighth along, the 8th is weak
                let tilt = m.powf(-(1.35 - 0.7 * vel));
                let place = (std::f32::consts::PI * m / 8.0).sin().abs() + 0.15;
                let amp = vel * tilt * place * 0.5;
                let tau = t0 / (1.0 + 0.55 * (m - 1.0));
                let w = TAU * fk / sr;
                v.p[st][k] = Partial {
                    re: 0.0,
                    im: amp,
                    c: w.cos(),
                    s: w.sin(),
                    keep: (-1.0 / (tau * sr)).exp(),
                    damped: (-1.0 / (0.09 * sr)).exp(),
                };
            }
        }
    }

    /// The key let go: the damper falls, unless the pedal holds it off.
    pub fn release(&mut self, key: i32) {
        for v in &mut self.voices {
            if v.key == key {
                v.held = false;
            }
        }
    }

    fn slot(&self, key: i32) -> usize {
        if let Some(i) = self.voices.iter().position(|v| v.key == key) {
            return i;
        }
        if let Some(i) = self
            .voices
            .iter()
            .position(|v| v.key == EMPTY || v.level < 1e-4)
        {
            return i;
        }
        // the quietest goes
        let mut best = 0;
        let mut lo = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            let l = v.level / (1.0 + v.age as f32 * 1e-5);
            if l < lo {
                lo = l;
                best = i;
            }
        }
        best
    }

    /// The projector's clatter at this level (0 off): sixteen frames a second, the claw's pull and the shutter.
    fn projector(&mut self, level: f32) -> f32 {
        self.claw += 16.0 / self.sr;
        if self.claw >= 1.0 {
            self.claw -= 1.0;
            self.clack = 1.0;
        }
        self.clack *= 0.9965;
        let n = self.noise.white();
        self.body[0] += 0.18 * (n * self.clack - self.body[0]);
        self.body[1] += 0.02 * (self.body[0] - self.body[1]);
        let whir = (TAU * 48.0 * self.claw).sin() * 0.15 + (self.body[0] - self.body[1]) * 1.2;
        whir * level
    }

    /// One sample, stereo.
    pub fn tick(&mut self, projector: f32) -> (f32, f32) {
        let mut l = 0.0;
        let mut r = 0.0;
        let pedal = self.pedal;
        for v in &mut self.voices {
            if v.key == EMPTY {
                continue;
            }
            let free = v.held || pedal;
            let mut s = 0.0;
            for st in 0..STRINGS {
                for p in v.p[st].iter_mut().take(v.n) {
                    let g = if free { p.keep } else { p.damped };
                    let re = (p.re * p.c - p.im * p.s) * g;
                    let im = (p.re * p.s + p.im * p.c) * g;
                    p.re = re;
                    p.im = im;
                    s += im;
                }
            }
            // the felt hammer's knock on the frame
            if v.knock > 1e-4 {
                v.thud += 0.12 * (self.noise.white() - v.thud);
                s += v.thud * v.knock * 0.12;
                v.knock *= 0.993;
            }
            v.level = v.level * 0.9999 + s.abs() * 1e-4;
            v.age = v.age.saturating_add(1);
            if v.age > 4800 && v.level < 2e-5 {
                v.key = EMPTY;
            }
            let (a, b) = toy_kit::voice::pan(v.pan * 0.6);
            l += s * a;
            r += s * b;
        }
        let wet = self.room.tick((l + r) * 0.5);
        let p = self.projector(projector);
        (
            (l * 0.6 + wet) * 0.3 + p * 0.5,
            (r * 0.6 + wet) * 0.3 + p * 0.42,
        )
    }
}
