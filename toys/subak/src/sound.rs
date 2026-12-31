//! The sound of the terraces, made live from the year, in the voices the fields and the village have: no
//! recording (a prasi was never filmed; the leaves are the medium). The water in the canal and its falls
//! from terrace to terrace (bubbles bursting as it drops), the rain, the frogs in the flooded fields; the
//! planthoppers' dry ticking and a field cracking as it dries. A finger's planting is a genggong, Bali's
//! jaw harp of palm-leaf stem: its tongue set going by a jerk of its string, its notes the harmonics of
//! one fundamental picked out by the player's mouth (here, each subak down the canal a harmonic lower, so
//! a drag down the leaves plays a falling run). The kulkul, the hollow wooden slit drum hung by the
//! meeting halls to call people together, beats at the harvest and when a new year begins.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a genggong note: the harmonic it sounds, how hard, where
    Genggong { k: f32, vel: f32, pan: f32 },
    /// the kulkul: strikes, how far apart, how hard
    Kulkul { n: u8, gap: f32, vel: f32 },
    /// a crack opening in a drying field
    Crack { vel: f32 },
}

const MAX_HITS: usize = 48;

/// What the year tells the sound, without a lock.
#[derive(Default)]
pub struct Ears {
    /// the canal's water, 0..1
    pub water: Ear,
    /// water falling from leaf to leaf, 0..1
    pub falls: Ear,
    pub rain: Ear,
    /// fields under water or green, 0..1: the frogs
    pub frogs: Ear,
    /// pests in growing rice, 0..1
    pub pests: Ear,
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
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
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// The genggong's one fundamental (Hz): its notes are this one's harmonics.
const F0: f32 = 98.0;

#[derive(Clone, Copy, Default)]
struct Jaw {
    /// seconds since the string was jerked (infinite: silent)
    age: f32,
    k: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    f: [Svf; 2],
    /// a second jerk of the string a moment later, as players do
    again: f32,
}

#[derive(Clone, Copy, Default)]
struct Wood {
    age: f32,
    vel: f32,
    phase: [f32; 3],
}

#[derive(Clone, Copy, Default)]
struct Bubble {
    age: f32,
    f: f32,
    phase: f32,
    amp: f32,
    pan: f32,
}

#[derive(Clone, Copy, Default)]
struct Frog {
    age: f32,
    pulses: f32,
    rate: f32,
    f: f32,
    phase: f32,
    pan: f32,
    amp: f32,
}

/// The mix's gain, and the limiter's ceiling (-2.6 dBFS).
const GAIN: f32 = 2.6;
const CEIL: f32 = 0.74;

const JAWS: usize = 8;
const WOODS: usize = 6;
const BUBBLES: usize = 10;
const FROGS: usize = 6;
const DRUM: usize = 16;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    jaws: [Jaw; JAWS],
    woods: [Wood; WOODS],
    /// kulkul strikes still to come: (in seconds, how hard)
    drum: [(f32, f32); DRUM],
    bubbles: [Bubble; BUBBLES],
    frogs: [Frog; FROGS],
    cracks: [(f32, f32); 4],
    noise: Noise,
    water: [Svf; 3],
    rainf: Svf,
    ticks: Svf,
    /// the water's and rain's noise darkened before and after their filters, so the bed is a murmur
    /// under 2 kHz, never a hiss up to the top of the hearing (one pole each side, two for the bed)
    dark: OnePole,
    pink: Pink,
    hush: [OnePole; 4],
    top: [OnePole; 4],
    /// the canal's gurgle: a slow random swell
    gurgle: (f32, f32, OnePole),
    levels: [Glide; 5],
    /// the limiter's gain now
    lim: f32,
    /// the canal's murmur wandering, a slow phase
    lfo: f32,
    rate: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        let inf = f32::INFINITY;
        Voice {
            shared,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            jaws: [Jaw {
                age: inf,
                ..Jaw::default()
            }; JAWS],
            woods: [Wood {
                age: inf,
                ..Wood::default()
            }; WOODS],
            drum: [(inf, 0.0); DRUM],
            bubbles: [Bubble {
                age: inf,
                ..Bubble::default()
            }; BUBBLES],
            frogs: [Frog {
                age: inf,
                ..Frog::default()
            }; FROGS],
            cracks: [(inf, 0.0); 4],
            noise: Noise::new(0x5B4C_1993),
            water: [Svf::default(); 3],
            rainf: Svf::default(),
            ticks: Svf::default(),
            dark: OnePole::default(),
            pink: Pink::default(),
            hush: [OnePole::default(); 4],
            top: [OnePole::default(); 4],
            gurgle: (0.0, 0.0, OnePole::default()),
            levels: [Glide::default(); 5],
            lfo: 0.0,
            lim: 1.0,
            rate: 48_000.0,
        }
    }

    fn take_hits(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Genggong { k, vel, pan } => {
                    let j = oldest(self.jaws.iter().map(|j| j.age));
                    self.jaws[j] = Jaw {
                        age: 0.0,
                        k: k.clamp(2.0, 16.0),
                        vel: vel.clamp(0.0, 1.0),
                        pan: pan.clamp(-1.0, 1.0),
                        phase: 0.0,
                        f: [Svf::default(); 2],
                        again: 0.16,
                    };
                }
                Hit::Kulkul { n, gap, vel } => {
                    for s in 0..n.min(10) {
                        if let Some(slot) = self.drum.iter_mut().find(|d| !d.0.is_finite()) {
                            // the beats quicken, as a kulkul's call does
                            let at: f32 = (0..s).map(|q| gap * 0.88f32.powi(q as i32)).sum();
                            *slot = (at, vel.clamp(0.0, 1.0));
                        }
                    }
                }
                Hit::Crack { vel } => {
                    if let Some(c) = self.cracks.iter_mut().find(|c| !c.0.is_finite()) {
                        *c = (0.0, vel.clamp(0.0, 1.0));
                    }
                }
            }
        }
        self.pending.clear();
    }

    /// The genggong: a buzzing tongue, its harmonic `k` sung out by a narrow mouth resonance.
    fn jaw(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let sr = self.rate;
        for j in &mut self.jaws {
            if !j.age.is_finite() {
                continue;
            }
            j.age += dt;
            // the tongue: a bright pulse wave, falling a little in pitch as it rings down
            let f = F0 * (1.0 - 0.012 * (j.age * 3.0).min(1.0));
            j.phase = (j.phase + f * dt).fract();
            let x = if j.phase < 0.18 { 1.0 } else { -0.22 };
            let mut env = j.vel * fall(j.age, 0.22);
            if j.age > j.again {
                env += 0.6 * j.vel * fall(j.age - j.again, 0.3);
            }
            let fk = F0 * j.k;
            let a = j.f[0].tick(x * env, fk, 0.06, sr).band;
            let b = j.f[1].tick(x * env, fk * 2.0, 0.12, sr).band;
            let s = a * 0.5 + b * 0.18;
            let (l, r) = pan(j.pan * 0.6);
            out[0] += s * l;
            out[1] += s * r;
            if j.age > 1.6 {
                j.age = f32::INFINITY;
            }
        }
        out
    }

    /// The kulkul: a hollow log's three low modes and the knock of the beater.
    fn kulkul(&mut self, dt: f32) -> f32 {
        for d in &mut self.drum {
            if d.0.is_finite() {
                d.0 -= dt;
                if d.0 <= 0.0 {
                    let w = oldest(self.woods.iter().map(|w| w.age));
                    self.woods[w] = Wood {
                        age: 0.0,
                        vel: d.1,
                        phase: [0.0; 3],
                    };
                    *d = (f32::INFINITY, 0.0);
                }
            }
        }
        let mut s = 0.0;
        let knock = self.noise.white();
        for w in &mut self.woods {
            if !w.age.is_finite() {
                continue;
            }
            w.age += dt;
            let modes = [(118.0, 0.32, 1.0), (279.0, 0.16, 0.5), (461.0, 0.08, 0.28)];
            for (m, &(f, tau, a)) in modes.iter().enumerate() {
                w.phase[m] = (w.phase[m] + f * dt).fract();
                s += a * w.vel * fall(w.age, tau) * toy_kit::voice::sine(w.phase[m]);
            }
            s += knock * w.vel * fall(w.age, 0.006) * 0.5;
            if w.age > 1.2 {
                w.age = f32::INFINITY;
            }
        }
        s * 0.32
    }

    fn bubbles(&mut self, dt: f32, falls: f32) -> [f32; 2] {
        // a bubble bursts as the water drops: a short rising whistle
        if self.noise.uniform() < falls * 22.0 * dt {
            let b = oldest(self.bubbles.iter().map(|b| b.age));
            let f = 520.0 + 900.0 * self.noise.uniform();
            self.bubbles[b] = Bubble {
                age: 0.0,
                f,
                phase: 0.0,
                amp: 0.03 + 0.04 * self.noise.uniform(),
                pan: self.noise.white() * 0.8,
            };
        }
        let mut out = [0.0; 2];
        for b in &mut self.bubbles {
            if !b.age.is_finite() {
                continue;
            }
            b.age += dt;
            let f = b.f * (1.0 + 2.5 * b.age);
            b.phase = (b.phase + f * dt).fract();
            let s = b.amp * fall(b.age, 0.018) * toy_kit::voice::sine(b.phase);
            let (l, r) = pan(b.pan);
            out[0] += s * l;
            out[1] += s * r;
            if b.age > 0.15 {
                b.age = f32::INFINITY;
            }
        }
        out
    }

    /// Rice-field frogs: calls of quick pulses, more of them the more fields are wet.
    fn frogs(&mut self, dt: f32, wet: f32) -> [f32; 2] {
        if self.noise.uniform() < wet * 2.2 * dt {
            let f = oldest(self.frogs.iter().map(|f| f.age));
            self.frogs[f] = Frog {
                age: 0.0,
                pulses: 3.0 + (self.noise.uniform() * 9.0).floor(),
                rate: 14.0 + 10.0 * self.noise.uniform(),
                f: 1300.0 + 900.0 * self.noise.uniform(),
                phase: 0.0,
                pan: self.noise.white(),
                amp: 0.02 + 0.03 * self.noise.uniform(),
            };
        }
        let mut out = [0.0; 2];
        for fr in &mut self.frogs {
            if !fr.age.is_finite() {
                continue;
            }
            fr.age += dt;
            let k = fr.age * fr.rate;
            if k >= fr.pulses {
                fr.age = f32::INFINITY;
                continue;
            }
            let ph = k.fract();
            let env = if ph < 0.45 {
                (ph / 0.45 * std::f32::consts::PI).sin()
            } else {
                0.0
            };
            fr.phase = (fr.phase + fr.f * dt).fract();
            let s = fr.amp
                * env
                * toy_kit::voice::sine(fr.phase)
                * (0.6 + 0.4 * toy_kit::voice::sine(fr.phase * 0.5));
            let (l, r) = pan(fr.pan);
            out[0] += s * l;
            out[1] += s * r;
        }
        out
    }

    fn sample(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate;
        let sr = self.rate;
        let g = Glide::rate(0.4, sr);
        let water = self.levels[0].to(self.ears.water.get().clamp(0.0, 1.0), g);
        let falls = self.levels[1].to(self.ears.falls.get().clamp(0.0, 1.0), g);
        let rain = self.levels[2].to(self.ears.rain.get().clamp(0.0, 1.0), g);
        let wet = self.levels[3].to(self.ears.frogs.get().clamp(0.0, 1.0), g);
        let pests = self.levels[4].to(self.ears.pests.get().clamp(0.0, 1.0), g);
        let n = self.noise.white();
        let brown = self.dark.low(n, 600.0, sr) * 3.0;
        // the canal: running water, its murmur wandering and swelling as it gurgles over the stones
        self.lfo = (self.lfo + 0.13 * dt).fract();
        let wob = 1.0 + 0.3 * toy_kit::voice::sine(self.lfo);
        self.gurgle.0 -= dt;
        if self.gurgle.0 <= 0.0 {
            self.gurgle.0 = 0.15 + 0.5 * self.noise.uniform();
            self.gurgle.1 = 0.45 + 0.9 * self.noise.uniform();
        }
        let swell = self.gurgle.2.low(self.gurgle.1, 3.0, sr);
        let a = self.water[0].tick(brown, 430.0 * wob, 0.9, sr).band;
        let b = self.water[1].tick(brown, 1100.0 * wob, 0.8, sr).band;
        let w = (a * 0.6 + b * 0.22) * water.sqrt() * swell * 0.1;
        let pk = self.pink.tick(n);
        let r = self.rainf.tick(pk, 2200.0, 1.2, sr).low * rain * rain * 0.05;
        let hop = if self.noise.uniform() < pests * 0.0025 {
            self.noise.white() * 0.6
        } else {
            0.0
        };
        let tick = self.ticks.tick(hop, 3800.0, 0.4, sr).band * 0.5;
        let bub = self.bubbles(dt, falls);
        let fr = self.frogs(dt, wet);
        let jaw = self.jaw(dt);
        let drum = self.kulkul(dt);
        let mut crack = 0.0;
        for c in &mut self.cracks {
            if c.0.is_finite() {
                c.0 += dt;
                crack += c.1 * fall(c.0, 0.004) * n * 0.25;
                if c.0 > 0.05 {
                    *c = (f32::INFINITY, 0.0);
                }
            }
        }
        let bed_l = w + r * 0.9;
        let bed_r = w * 0.9 + r;
        let h0 = self.hush[0].low(bed_l, 2000.0, sr);
        let bed_l = self.hush[1].low(h0, 2000.0, sr);
        let h2 = self.hush[2].low(bed_r, 2000.0, sr);
        let bed_r = self.hush[3].low(h2, 2000.0, sr);
        let l = bed_l + tick + bub[0] + fr[0] + jaw[0] + drum + crack;
        let rr = bed_r + tick * 0.7 + bub[1] + fr[1] + jaw[1] + drum + crack;
        // the mix through a peak limiter (instant attack, a fifth of a second's release) held under
        // -2.6 dBFS, so it is loud enough to hear on a phone and its true peak stays under -1 dBFS
        // and nothing much above 8 kHz: the clicks and knocks rounded off, two poles each side
        let t0 = self.top[0].low(l, 8000.0, sr);
        let l = self.top[1].low(t0, 8000.0, sr);
        let t2 = self.top[2].low(rr, 8000.0, sr);
        let rr = self.top[3].low(t2, 8000.0, sr);
        let (l, rr) = (l * GAIN, rr * GAIN);
        let peak = l.abs().max(rr.abs());
        let want = if peak > CEIL { CEIL / peak } else { 1.0 };
        self.lim = if want < self.lim {
            want
        } else {
            self.lim + (1.0 - self.lim) * (dt / 0.2).min(1.0)
        };
        let g = self.lim;
        [settled(rest(l * g)), settled(rest(rr * g))]
    }
}

fn oldest(ages: impl Iterator<Item = f32>) -> usize {
    let mut best = (0, f32::MIN);
    for (i, a) in ages.enumerate() {
        let a = if a.is_finite() { a } else { f32::MAX };
        if a > best.1 {
            best = (i, a);
        }
    }
    best.0
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
    }
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
        self.take_hits();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let [l, r] = self.sample();
            put(frame, l, r);
        }
    }
}
