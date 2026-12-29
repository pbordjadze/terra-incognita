//! The sound: the picture palace's piano and small orchestra, playing from the library Union Theatres and
//! Australasian Films kept at Film House in Pitt Street, Sydney, of "piano and orchestral music to
//! accompany silent films" lent to their cinemas from about 1915 (National Library of Australia, the State
//! Theatre Collection): overtures, marches, waltzes. *Cartoons of the Moment* came out of the same company,
//! and was silent; this is the hall's music for it, made here, not a piece from the library.
//!
//! Round a big screen the room is the orchestra: each phone is one desk of strings and bows its own ant's
//! note, swelling with how hard it pulls, trembling (an agitato) when the leaf springs back, gliding to the
//! next chord as the seam closes, so the chord the room holds is the pull the room is giving. The screen is
//! the pianist (a waltz, its harmony walking up as the gap shuts, a cadence for each seam), the colony's
//! cellos under it, and the effects man's rain machine and thunder sheet. It never plays a phone's part.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{put, rest, settled, soft, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something struck.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Piano {
        midi: f32,
        vel: f32,
        pan: f32,
    },
    /// A string plucked (pizzicato): a phone's own on a woven seam.
    Pizz {
        midi: f32,
        vel: f32,
        pan: f32,
    },
    Thunder {
        vel: f32,
    },
}

/// One bowed desk: its note, how hard it is bowed, how much it trembles, where, and its size (1 a violin,
/// lower a viola or a cello).
#[derive(Clone, Copy, Debug, Default)]
pub struct Bowed {
    pub midi: f32,
    pub level: f32,
    pub agitato: f32,
    pub pan: f32,
    pub body: f32,
}

pub const DESKS: usize = 5;

#[derive(Clone, Copy, Debug, Default)]
pub struct Params {
    pub desks: [Bowed; DESKS],
    pub rain: f32,
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    p: Params,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn new() -> Sound {
        let s = Sound::default();
        if let Ok(mut g) = s.0.lock() {
            g.hits.reserve(MAX_HITS);
        }
        s
    }
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn set(&self, p: Params) {
        if let Ok(mut s) = self.0.lock() {
            s.p = p;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

pub fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// A turning phasor: one partial of a struck string.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(f: f32, amp: f32, tau: f32, sr: f32) -> Partial {
        let w = TAU * f.min(sr * 0.45) / sr;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * sr)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.re
    }
}

const PARTS: usize = 9;

/// A note on the hall's tired upright (two strings a few cents apart for the low partials, the rest one,
/// stretched as real strings are, a hammer's felt thump), or a plucked string.
#[derive(Clone, Copy, Default)]
struct Struck {
    parts: [Partial; PARTS],
    n: usize,
    thump: f32,
    lp: f32,
    pan: f32,
    age: f32,
    on: bool,
}

impl Struck {
    fn piano(midi: f32, vel: f32, pan: f32, sr: f32) -> Struck {
        let f0 = hz(midi);
        let mut s = Struck {
            pan,
            thump: vel * 0.5,
            on: true,
            ..Struck::default()
        };
        let mut k = 0;
        for n in 1..=6 {
            let nf = n as f32;
            let f = f0 * nf * (1.0 + 0.0004 * nf * nf).sqrt();
            let bright = (vel * 1.2).min(1.0);
            let amp = vel * 0.32 / nf.powf(1.3 - 0.4 * bright);
            let tau = (2.6 * (220.0 / f0).powf(0.35) / nf.powf(0.7)).clamp(0.12, 5.0);
            if f > sr * 0.45 {
                break;
            }
            let strings = if n <= 3 { 2 } else { 1 };
            for st in 0..strings {
                if k >= PARTS {
                    break;
                }
                let cents = if st == 0 { 0.0 } else { 2.2 + 0.4 * nf };
                s.parts[k] =
                    Partial::new(f * 2f32.powf(cents / 1200.0), amp / strings as f32, tau, sr);
                k += 1;
            }
        }
        s.n = k;
        s
    }

    fn pizz(midi: f32, vel: f32, pan: f32, sr: f32) -> Struck {
        let f0 = hz(midi);
        let mut s = Struck {
            pan,
            on: true,
            ..Struck::default()
        };
        for n in 1..=5 {
            let nf = n as f32;
            s.parts[n - 1] = Partial::new(f0 * nf, vel * 0.25 / nf, 0.35 / nf.powf(0.5), sr);
        }
        s.n = 5;
        s
    }

    #[inline]
    fn tick(&mut self, noise: f32, sr: f32) -> f32 {
        let mut x = 0.0;
        for p in &mut self.parts[..self.n] {
            x += p.tick();
        }
        if self.thump > 1e-4 {
            self.lp = rest(self.lp + (noise * self.thump - self.lp) * 0.08);
            self.thump = rest(self.thump * (1.0 - 300.0 / sr));
            x += self.lp;
        }
        self.age += 1.0 / sr;
        if self.age > 6.0 {
            self.on = false;
        }
        x
    }
}

/// A desk of strings: a bowed sawtooth (the bow's stick and slip), its vibrato, the box's resonances, the
/// hair's noise, and, for an agitato, the bow turning fast on the string.
#[derive(Clone, Copy, Default)]
struct Bow {
    phase: f32,
    f: Glide,
    lv: Glide,
    ag: Glide,
    vib: f32,
    trem: f32,
    body: [Svf; 3],
    hair: Svf,
    lp: OnePole,
}

impl Bow {
    fn tick(&mut self, b: &Bowed, noise: f32, sr: f32) -> f32 {
        let slow = Glide::rate(0.12, sr);
        let f = self
            .f
            .to(hz(b.midi.clamp(24.0, 100.0)), Glide::rate(0.09, sr));
        let lv = self.lv.to(b.level.clamp(0.0, 1.0), slow);
        let ag = self.ag.to(b.agitato.clamp(0.0, 1.0), slow);
        if lv < 1e-5 && f > 0.0 {
            self.phase = 0.0;
            return 0.0;
        }
        self.vib = (self.vib + 5.6 / sr).fract();
        let vf = f * (1.0 + 0.004 * lv.sqrt() * (TAU * self.vib).sin());
        let dt = vf / sr;
        self.phase += dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let mut saw = 2.0 * self.phase - 1.0;
        // polyBLEP: the corner rounded, so the high notes don't alias
        let t = self.phase;
        if t < dt {
            let x = t / dt;
            saw -= x + x - x * x - 1.0;
        } else if t > 1.0 - dt {
            let x = (t - 1.0) / dt;
            saw -= x * x + x + x + 1.0;
        }
        // the agitato: the bow turning ten times a second, each stroke a swell
        self.trem = (self.trem + 9.5 / sr).fract();
        let stroke = 1.0 - ag * (0.75 - 0.75 * (TAU * self.trem).sin().abs());
        let k = b.body.clamp(0.3, 1.0);
        let x = saw + 0.06 * noise;
        let r1 = self.body[0].tick(x, 290.0 * k, 0.5, sr).band;
        let r2 = self.body[1].tick(x, 520.0 * k, 0.4, sr).band;
        let r3 = self.body[2].tick(x, 2600.0 * k.sqrt(), 0.8, sr).band;
        let hair = self.hair.tick(noise, 3200.0, 1.0, sr).band * 0.05;
        let y = 0.35 * r1 + 0.45 * r2 + 0.35 * r3 + 0.1 * x + hair;
        self.lp.low(y, 6000.0 * k.sqrt(), sr) * lv * stroke
    }
}

/// The effects man's rain machine (dried peas turning in a drum) and his thunder sheet.
#[derive(Clone, Copy, Default)]
struct Effects {
    rain: Glide,
    peas: Svf,
    patter: f32,
    sheet: [Partial; 5],
    rumble: f32,
    roll: OnePole,
    roll2: OnePole,
}

impl Effects {
    fn thunder(&mut self, vel: f32, sr: f32) {
        for (i, f) in [61.0, 97.0, 153.0, 231.0, 347.0].iter().enumerate() {
            self.sheet[i] = Partial::new(*f, vel * 0.05 / (1.0 + i as f32 * 0.6), 1.6, sr);
        }
        self.rumble = vel;
    }

    fn tick(&mut self, rain: f32, n1: f32, n2: f32, sr: f32) -> f32 {
        let r = self.rain.to(rain, Glide::rate(1.0, sr));
        let mut x = 0.0;
        if r > 1e-4 {
            // a pea strikes the drum's skin now and then, more as it turns faster
            if n2 > 1.0 - r * 0.004 {
                self.patter = 1.0;
            }
            self.patter = rest(self.patter * 0.985);
            let grit = self
                .peas
                .tick(n1 * (0.35 + self.patter), 2200.0, 0.9, sr)
                .band;
            x += grit * r * 0.5;
        }
        if self.rumble > 1e-4 {
            self.rumble = rest(self.rumble * (1.0 - 0.6 / sr));
            let low = self.roll2.low(self.roll.low(n2, 110.0, sr), 70.0, sr);
            x += low * self.rumble * 2.4;
            for p in &mut self.sheet {
                x += p.tick();
            }
        }
        x
    }
}

const VOICES: usize = 14;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    p: Params,
    struck: [Struck; VOICES],
    bows: [Bow; DESKS],
    fx: Effects,
    noise: Noise,
    noise2: Noise,
    sr: f32,
    room: [f32; 2],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            p: Params::default(),
            struck: [Struck::default(); VOICES],
            bows: [Bow::default(); DESKS],
            fx: Effects::default(),
            noise: Noise::new(0x5eed_1915),
            noise2: Noise::new(0x0a17_5ca7),
            sr: 48_000.0,
            room: [0.0; 2],
        }
    }

    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        self.p = s.p;
        let sr = self.sr;
        for h in s.hits.drain(..) {
            match h {
                Hit::Piano { midi, vel, pan } | Hit::Pizz { midi, vel, pan } => {
                    let i = self.struck.iter().position(|v| !v.on).unwrap_or_else(|| {
                        (0..VOICES)
                            .max_by(|&a, &b| self.struck[a].age.total_cmp(&self.struck[b].age))
                            .unwrap_or(0)
                    });
                    let vel = settled(vel).clamp(0.0, 1.0);
                    let midi = settled(midi).clamp(20.0, 108.0);
                    self.struck[i] = if matches!(h, Hit::Piano { .. }) {
                        Struck::piano(midi, vel, pan, sr)
                    } else {
                        Struck::pizz(midi, vel, pan, sr)
                    };
                }
                Hit::Thunder { vel } => self.fx.thunder(settled(vel).clamp(0.0, 1.0), sr),
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.sr = (rate as f32).max(8000.0);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.sr = (rate as f32).max(8000.0);
        self.take();
        let sr = self.sr;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let n1 = self.noise.white();
            let n2 = self.noise2.uniform();
            let (mut l, mut r) = (0.0, 0.0);
            for v in self.struck.iter_mut().filter(|v| v.on) {
                let x = v.tick(n1, sr);
                let (gl, gr) = toy_kit::voice::pan(v.pan);
                l += x * gl;
                r += x * gr;
            }
            for (b, d) in self.bows.iter_mut().zip(self.p.desks.iter()) {
                let x = b.tick(d, n1, sr) * 0.22;
                let (gl, gr) = toy_kit::voice::pan(d.pan);
                l += x * gl;
                r += x * gr;
            }
            let fx = self.fx.tick(self.p.rain, n1, n2 * 2.0 - 1.0, sr) * 0.5;
            l += fx;
            r += fx;
            // the hall: a little of everything back off the walls, a beat late
            self.room[0] = rest(self.room[0] * 0.995 + l * 0.005);
            self.room[1] = rest(self.room[1] * 0.995 + r * 0.005);
            let lo = soft(1.45 * (l + 0.6 * self.room[1]));
            let ro = soft(1.45 * (r + 0.6 * self.room[0]));
            put(frame, lo, ro);
        }
    }
}
