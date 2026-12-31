//! The sound, mono, as a Brazilian feature's optical track was in 1972 (`voice::optical::Track`: its narrow
//! band and its hiss), all of it the simulation's own (`falls::Heard`):
//!
//! - the falls: pink noise roaring low, a hiss of white over it, as loud as the water pouring;
//! - the swifts on the wing: their call as the field guides write it, "ti-ti-ti" then a buzz,
//!   "tshaarr", more often the more are flying;
//! - a swift through the water: a splash, and a string of a Paraguayan harp plucked, the strings laid
//!   across the falls low to high from left to right (the harp of the Triple Frontier, diatonic, played
//!   with the nails); a swift leaving its ledge: the harpist's thumb running up the high strings;
//!   a swift beaten down: a low string and a thump;
//! - a touch on the falls plucks its string at once.
//!
//! The strings are plucked strings in Karplus and Strong's manner (a burst of noise, as a nail's attack,
//! in a delay one period long, averaged as it goes round).

use crate::falls::Heard;
use std::sync::Arc;
use toy_kit::voice::optical::Track;
use toy_kit::voice::{put, rest, soft, Ear, Glide, Noise, Pink, Strike, Svf};
use toy_kit::Synth;

/// The harp's strings across the falls: D major from D4, two octaves and a step.
pub const STRINGS: usize = 16;
const VOICES: usize = 6;
const DELAY: usize = 2048;

fn string_hz(k: usize) -> f32 {
    const STEPS: [f32; 7] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0];
    let oct = (k / 7) as f32;
    293.66 * 2f32.powf((oct * 12.0 + STEPS[k % 7]) / 12.0)
}

/// The string under `x` (0 left .. 1 right).
pub fn string_of(x: f32) -> usize {
    let x = if x.is_finite() {
        x.clamp(0.0, 0.999)
    } else {
        0.5
    };
    (x * STRINGS as f32) as usize
}

#[derive(Default)]
struct Ears {
    water: Ear,
    flying: Ear,
    plucks: [Ear; STRINGS],
    splash: Ear,
    gliss: Ear,
    gliss_at: Ear,
    beaten: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    pub fn hear(&self, h: &Heard) {
        let e = &self.0;
        e.water.set(h.water);
        e.flying.set(h.flying as f32);
        for &x in &h.through[..h.n_through.min(8)] {
            e.plucks[string_of(x)].add(1.0);
            e.splash.add(1.0);
        }
        for &x in &h.out[..h.n_out.min(8)] {
            e.gliss_at.set(x);
            e.gliss.add(1.0);
            e.splash.add(0.6);
        }
        if h.beaten > 0 {
            e.beaten.add(h.beaten as f32);
            e.splash.add(1.0);
        }
    }

    /// A touch on the falls at `x`: its string, at once.
    pub fn pluck(&self, x: f32) {
        self.0.plucks[string_of(x)].add(1.0);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x16_A5_C0),
            pink: Pink::default(),
            low: Svf::default(),
            hiss: Svf::default(),
            water: Glide::default(),
            strings: Box::new([Kstring::default(); VOICES]),
            next: 0,
            splash: Strike::default(),
            splash_f: Svf::default(),
            thump: Strike::default(),
            thump_ph: 0.0,
            gliss: None,
            call: Call::default(),
            track: Track::new(6000.0, 0.003),
        })
    }
}

/// A plucked string: a delay a period long, averaged as it goes round.
#[derive(Clone, Copy)]
struct Kstring {
    buf: [f32; DELAY],
    len: usize,
    at: usize,
    decay: f32,
    live: bool,
}

impl Default for Kstring {
    fn default() -> Self {
        Kstring {
            buf: [0.0; DELAY],
            len: 100,
            at: 0,
            decay: 0.996,
            live: false,
        }
    }
}

impl Kstring {
    fn pluck(&mut self, hz: f32, sr: f32, noise: &mut Noise, loud: f32) {
        self.len = ((sr / hz.max(30.0)) as usize).clamp(8, DELAY - 1);
        let mut prev = 0.0;
        for i in 0..self.len {
            // a nail's attack: bright noise, a little smoothed
            let x = noise.white();
            self.buf[i] = (0.7 * x + 0.3 * prev) * loud;
            prev = x;
        }
        self.at = 0;
        // higher strings die sooner, as on the harp
        self.decay = 0.9985 - 0.0012 * (hz / 600.0).min(1.5);
        self.live = true;
    }

    fn tick(&mut self) -> f32 {
        if !self.live {
            return 0.0;
        }
        let n = self.len;
        let a = self.buf[self.at];
        let b = self.buf[(self.at + 1) % n];
        let y = rest(0.5 * (a + b) * self.decay);
        self.buf[self.at] = y;
        self.at = (self.at + 1) % n;
        if self.at == 0 && self.buf[..n].iter().all(|x| x.abs() < 1e-5) {
            self.live = false;
        }
        a
    }
}

/// A swift's call: three ticks, then the buzz.
#[derive(Default)]
struct Call {
    t: f32,
    on: bool,
    pitch: f32,
    ph: f32,
    band: Svf,
}

impl Call {
    fn tick(&mut self, noise: &mut Noise, sr: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let t = self.t;
        let mut y = 0.0;
        if t < 0.24 {
            // ti-ti-ti
            let k = (t / 0.075).floor();
            let in_tick = t - k * 0.075;
            if in_tick < 0.018 {
                self.ph = (self.ph + self.pitch * (1.0 + 0.1 * k) / sr).fract();
                let env = (in_tick / 0.003).min(1.0) * (1.0 - in_tick / 0.018);
                y = (self.ph * std::f32::consts::TAU).sin() * env * 0.35;
            }
        } else if t < 0.52 {
            // tshaarr: a buzz of noise, chopped
            let u = t - 0.24;
            let chop = 0.5 + 0.5 * (u * 70.0 * std::f32::consts::TAU).sin();
            let env = (u / 0.02).min(1.0) * (1.0 - u / 0.28);
            let x = self
                .band
                .tick(noise.white(), 3200.0 * self.pitch / 4300.0, 0.5, sr)
                .band;
            y = x * chop * env * 0.6;
        } else {
            self.on = false;
        }
        y
    }
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    low: Svf,
    hiss: Svf,
    water: Glide,
    strings: Box<[Kstring; VOICES]>,
    next: usize,
    splash: Strike,
    splash_f: Svf,
    thump: Strike,
    thump_ph: f32,
    /// A thumb's run up the strings: (next string, seconds to it, strings left).
    gliss: Option<(usize, f32, usize)>,
    call: Call,
    track: Track,
}

impl Voice {
    fn pluck(&mut self, k: usize, sr: f32, loud: f32) {
        let hz = string_hz(k.min(STRINGS - 1));
        let v = self.next;
        self.next = (self.next + 1) % VOICES;
        self.strings[v].pluck(hz, sr, &mut self.noise, loud);
    }

    fn listen(&mut self, sr: f32) {
        let e = self.ears.clone();
        for k in 0..STRINGS {
            let n = e.plucks[k].take();
            if n > 0.0 {
                self.pluck(k, sr, 1.0);
            }
        }
        let s = e.splash.take();
        if s > 0.0 {
            self.splash.start(0.002, 0.22 + 0.08 * s.min(2.0));
        }
        if e.gliss.take() > 0.0 && self.gliss.is_none() {
            let start = string_of(e.gliss_at.get()).min(STRINGS - 5);
            self.gliss = Some((start, 0.0, 5));
        }
        if e.beaten.take() > 0.0 {
            self.thump.start(0.004, 0.35);
            let v = self.next;
            self.next = (self.next + 1) % VOICES;
            self.strings[v].pluck(string_hz(0) * 0.5, sr, &mut self.noise, 0.9);
        }
    }

    fn sample(&mut self, sr: f32, water: f32, calls: f32) -> f32 {
        // the falls
        let p = self.pink.tick(self.noise.white());
        let roar = self.low.tick(p, 420.0 + 160.0 * water, 0.7, sr).low * (0.38 + 0.42 * water);
        let hiss = self.hiss.tick(self.noise.white(), 2600.0, 0.8, sr).band * (0.05 + 0.06 * water);
        // the thumb's run
        if let Some((k, wait, left)) = self.gliss {
            let wait = wait - 1.0 / sr;
            if wait <= 0.0 {
                self.pluck(k + 6, sr, 0.5);
                self.gliss = if left > 1 {
                    Some((k + 1, 0.045, left - 1))
                } else {
                    None
                };
            } else {
                self.gliss = Some((k, wait, left));
            }
        }
        let mut harp = 0.0;
        for s in self.strings.iter_mut() {
            harp += s.tick();
        }
        // the splash
        let sp = self.splash.tick(sr);
        let splash = if sp > 0.0 {
            self.splash_f.tick(self.noise.white(), 1900.0, 0.7, sr).band * sp * 0.9
        } else {
            0.0
        };
        let th = self.thump.tick(sr);
        let thump = if th > 0.0 {
            self.thump_ph = (self.thump_ph + 70.0 / sr).fract();
            (self.thump_ph * std::f32::consts::TAU).sin() * th * 0.7
        } else {
            0.0
        };
        // the swifts call
        if !self.call.on && self.noise.uniform() < calls / sr {
            self.call = Call {
                on: true,
                pitch: 4000.0 + 800.0 * self.noise.uniform(),
                ..Call::default()
            };
        }
        let call = self.call.tick(&mut self.noise, sr);
        roar + hiss + harp * 0.62 + splash + thump + call * 0.5
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr.is_nan() || sr <= 1000.0 {
            return;
        }
        self.listen(sr);
        let target = self.ears.water.get();
        let target = if target.is_finite() {
            target.clamp(0.0, 2.6)
        } else {
            1.0
        };
        let flying = self.ears.flying.get();
        let calls = if flying.is_finite() {
            (flying * 0.05).clamp(0.0, 4.0)
        } else {
            0.0
        };
        let rate = Glide::rate(0.3, sr);
        for frame in out.chunks_mut(channels) {
            let water = self.water.to(target, rate);
            let x = self.sample(sr, water, calls);
            let y = soft(self.track.tick(x, sr) * 0.62);
            put(frame, y, y);
        }
    }
}
