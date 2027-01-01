//! The sound. *Symphonie Diagonale* is silent, so the wrens are sung on the electric instrument of its
//! years: Lev Termen's theremin (Petrograd, 1920), one for each part, as a player
//! would draw a phrase on it: the pitch hand never lifts, so every note glides into the next and scoops up
//! to its first pitch; the volume hand shapes each phrase and closes between them; vibrato comes in once
//! a note is held. The two are not quite the same instrument: hers a little brighter, his rounder. In the
//! hall, the projector's shutter flutters at 24 frames a second, and the room gives them a short reverb.
//!
//! Everything is made live from the song (`Hit::Phrase`), a phrase sounding the moment it is sung, and all
//! the room the audio thread needs is made before it runs.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// What sounds.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A phrase: its part (0 hers, 1 his), its pitch at four points through it (Hz), how long (s), how
    /// strong, where (-1 left .. 1 right).
    Phrase {
        part: u8,
        pitch: [f32; 4],
        dur: f32,
        vel: f32,
        pan: f32,
    },
}

const MAX_HITS: usize = 32;
const VOICES: usize = 8;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.0.clone()))
    }
}

/// One theremin playing one phrase.
#[derive(Clone, Copy, Default)]
struct Voice {
    on: bool,
    part: u8,
    pitch: [f32; 4],
    dur: f32,
    t: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    freq: f32,
    env: f32,
    vib: f32,
}

impl Voice {
    /// Where the pitch hand is `t` into the phrase.
    fn target(&self) -> f32 {
        let u = (self.t / self.dur.max(1e-3)).clamp(0.0, 1.0) * 3.0;
        let i = (u.floor() as usize).min(2);
        let f = u - i as f32;
        let f = f * f * (3.0 - 2.0 * f);
        let p = self.pitch[i] + (self.pitch[i + 1] - self.pitch[i]) * f;
        // the hand comes to the first pitch from a little below
        let scoop = (1.0 - self.t / 0.022).max(0.0);
        p * 2f32.powf(-1.6 * scoop / 12.0)
    }

    fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let target = self.target();
        if self.freq <= 0.0 {
            self.freq = target;
        }
        self.freq += (target - self.freq) * (1.0 - (-dt / 0.004).exp());
        // vibrato, once the note has been held a moment
        self.vib = (self.vib + 5.6 * dt).fract();
        let depth = 0.004 * ((self.t - 0.06) / 0.08).clamp(0.0, 1.0);
        let f = self.freq * (1.0 + depth * (TAU * self.vib).sin());
        self.phase = (self.phase + f * dt).fract();
        let open = self.t < self.dur;
        let tau = if open { 0.006 } else { 0.03 };
        let goal = if open { 1.0 } else { 0.0 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !open && self.env < 1e-4 {
            self.on = false;
        }
        let s = (TAU * self.phase).sin();
        // the heterodyne's slight bend: a second and third harmonic, more of them in hers
        let (b2, b3) = if self.part == 0 {
            (0.16, 0.07)
        } else {
            (0.09, 0.03)
        };
        let w = s + b2 * (2.0 * TAU * self.phase).sin() + b3 * (3.0 * TAU * self.phase).sin();
        w * self.env * self.vel
    }
}

/// A comb or all-pass line, its room made for the fastest rate it may run at.
struct Line {
    buf: Vec<f32>,
    len: usize,
    at: usize,
    store: f32,
}

impl Line {
    fn new(most: usize) -> Line {
        Line {
            buf: vec![0.0; most.max(1)],
            len: most.max(1),
            at: 0,
            store: 0.0,
        }
    }
    fn size(&mut self, len: usize) {
        self.len = len.clamp(1, self.buf.len());
        self.at = 0;
        self.buf.iter_mut().for_each(|x| *x = 0.0);
        self.store = 0.0;
    }
    fn comb(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.at];
        self.store = rest(y * (1.0 - damp) + self.store * damp);
        self.buf[self.at] = rest(x + self.store * fb);
        self.at = (self.at + 1) % self.len;
        y
    }
    fn allpass(&mut self, x: f32) -> f32 {
        let b = self.buf[self.at];
        self.buf[self.at] = rest(x + b * 0.5);
        self.at = (self.at + 1) % self.len;
        b - x
    }
}

/// The lengths of the room's lines at 44.1 kHz (Schroeder's and Moorer's kind of small room).
const COMBS: [usize; 4] = [1116, 1188, 1277, 1356];
const PASSES: [usize; 2] = [556, 441];
/// The fastest rate the room is made for.
const MOST_RATE: f32 = 192_000.0;

struct Hall {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    voices: [Voice; VOICES],
    combs: Vec<Line>,
    passes: Vec<Line>,
    rate: f32,
    noise: u32,
    shutter: f32,
    hum: f32,
}

impl Hall {
    fn new(shared: Arc<Mutex<Shared>>) -> Hall {
        let most = |n: usize| (n as f32 * MOST_RATE / 44_100.0) as usize + 32;
        Hall {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            voices: [Voice::default(); VOICES],
            combs: (0..8).map(|i| Line::new(most(COMBS[i % 4]))).collect(),
            passes: (0..4).map(|i| Line::new(most(PASSES[i % 2]))).collect(),
            rate: 0.0,
            noise: 0x2B0E_77A1,
            shutter: 0.0,
            hum: 0.0,
        }
    }

    fn size_room(&mut self, rate: f32) {
        self.rate = rate;
        let k = rate / 44_100.0;
        for (i, c) in self.combs.iter_mut().enumerate() {
            // the right channel's lines a little longer: the room is wide
            let spread = if i >= 4 { 23 } else { 0 };
            c.size(((COMBS[i % 4] + spread) as f32 * k) as usize);
        }
        for (i, p) in self.passes.iter_mut().enumerate() {
            let spread = if i >= 2 { 23 } else { 0 };
            p.size(((PASSES[i % 2] + spread) as f32 * k) as usize);
        }
        self.voices = [Voice::default(); VOICES];
    }

    fn take(&mut self) {
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            let Hit::Phrase {
                part,
                pitch,
                dur,
                vel,
                pan,
            } = self.pending[i];
            if !pitch
                .iter()
                .all(|p| p.is_finite() && *p > 20.0 && *p < 8000.0)
            {
                continue;
            }
            // a free theremin, or the one nearest its end
            let slot = (0..VOICES)
                .find(|&k| !self.voices[k].on)
                .unwrap_or_else(|| {
                    (0..VOICES)
                        .max_by(|&a, &b| self.voices[a].t.total_cmp(&self.voices[b].t))
                        .unwrap_or(0)
                });
            self.voices[slot] = Voice {
                on: true,
                part,
                pitch,
                dur: dur.clamp(0.02, 2.0),
                t: 0.0,
                vel: vel.clamp(0.0, 1.0),
                pan: pan.clamp(-1.0, 1.0),
                phase: 0.0,
                freq: 0.0,
                env: 0.0,
                vib: 0.0,
            };
        }
        self.pending.clear();
    }

    fn white(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        (self.noise as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// The projector in the hall: its shutter's flutter, a soft whirr.
    fn projector(&mut self) -> f32 {
        let n = self.white();
        self.hum = rest(self.hum + (n - self.hum) * 0.02);
        self.shutter = (self.shutter + 24.0 / self.rate).fract();
        let blade = 0.6 + 0.4 * (TAU * self.shutter).sin();
        self.hum * blade * 0.02
    }

    fn room(&mut self, x: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        for (ch, o) in out.iter_mut().enumerate() {
            let mut s = 0.0;
            for c in &mut self.combs[ch * 4..ch * 4 + 4] {
                s += c.comb(x, 0.72, 0.3);
            }
            for p in &mut self.passes[ch * 2..ch * 2 + 2] {
                s = p.allpass(s);
            }
            *o = s * 0.25;
        }
        out
    }
}

impl Synth for Hall {
    fn prepare(&mut self, rate: f64) {
        self.size_room((rate as f32).clamp(8000.0, MOST_RATE));
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = (rate as f32).clamp(8000.0, MOST_RATE);
        if (self.rate - rate).abs() > 1.0 {
            self.size_room(rate);
        }
        self.take();
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let mut l = 0.0;
            let mut r = 0.0;
            for v in self.voices.iter_mut().filter(|v| v.on) {
                let s = v.tick(rate) * 0.38;
                l += s * (0.55 - 0.4 * v.pan);
                r += s * (0.55 + 0.4 * v.pan);
            }
            let wet = self.room((l + r) * 0.5);
            let p = self.projector();
            let o = [soft(l + wet[0] * 0.35 + p), soft(r + wet[1] * 0.35 + p)];
            if channels >= 2 {
                out[f * channels] = o[0];
                out[f * channels + 1] = o[1];
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (o[0] + o[1]);
            }
        }
    }
}

/// A gentle limit, so that four phrases at once never clip.
fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
