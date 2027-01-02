//! The sound: a Costa Rican marimba played by the run, on a 35 mm print's optical track (one channel). The marimba is
//! Costa Rica's national instrument (Decree 25114-C, 1996); in Central America each bar's resonator has a
//! hole covered with a thin membrane of pig's intestine that buzzes when the bar is struck, the charleo.
//! Here the two feet are its two players: the left foot strikes the bass bars (the root and fifth of the
//! tune's chord), the right the melody, which climbs the scale as the streak of sweet steps grows and is
//! struck with two mallets, a third apart, on a sweet one. Under each note, the slap of a foot on the
//! water. A step too soon is a mallet's dry knock on the frame; a foot caught in the water is a glug; a
//! sinking is the melody running down and the creek closing over it; across, a roll up the bars. The
//! creek runs under it all, quietly.
//!
//! What is attested: the instrument, its decree and its buzzing membrane (SOURCES.md). The bars' tuning,
//! their partials and the buzz's shape are ours.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{rest, Noise, OnePole, Pink};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a marimba bar: its pitch (Hz), how hard, where, and how long from now (s)
    Bar {
        freq: f32,
        vel: f32,
        pan: f32,
        after: f32,
    },
    /// a foot slapping the water
    Slap { vel: f32, pan: f32 },
    /// a dry knock on the frame
    Knock { pan: f32 },
    /// water closing over something
    Glug { vel: f32 },
    /// a drop leaping off the water, its pitch flying up: a sweet step's own sound
    Plip { vel: f32, pan: f32 },
}

const MAX_HITS: usize = 64;
const MAX_NOTES: usize = 24;
const MAX_SPLASH: usize = 12;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// how loud the whole is (the attract mode plays a little softer)
    level: f32,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Shared {
            hits: Vec::with_capacity(MAX_HITS),
            level: 1.0,
        })))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn level(&self, l: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.level = l;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A phasor turned each sample, and its decay.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Partial {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// A struck bar: three partials (the bar's fundamental, held by its resonator; two higher modes that
/// die fast), the mallet's tick, and where it sits.
#[derive(Clone, Copy, Default)]
struct Note {
    parts: [Partial; 3],
    pan: f32,
    tick: f32,
    age: f32,
}

/// A burst of filtered noise: a slap, a knock, the start of a glug.
#[derive(Clone, Copy, Default)]
struct Splash {
    left: f32,
    vel: f32,
    pan: f32,
    lp: OnePole,
    hp: OnePole,
    /// the corner of its colour (Hz)
    hz: f32,
    /// a glug: a falling tone with it
    glug: f32,
    /// a plip: a rising tone, and no noise
    plip: f32,
    ph: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    notes: [Note; MAX_NOTES],
    next_note: usize,
    splash: [Splash; MAX_SPLASH],
    next_splash: usize,
    rate: f32,
    noise: Noise,
    pink: Pink,
    /// the creek's bed under two poles, its top trimmed so it murmurs and never hisses
    creek: [OnePole; 2],
    buzz: OnePole,
    /// two more poles before the track, so nothing of the noise reaches up to a hiss
    tone: [OnePole; 2],
    track: Track,
    level: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: [Note::default(); MAX_NOTES],
            next_note: 0,
            splash: [Splash::default(); MAX_SPLASH],
            next_splash: 0,
            rate: 0.0,
            noise: Noise::new(0xBA51_115C),
            pink: Pink::default(),
            creek: [OnePole::default(); 2],
            buzz: OnePole::default(),
            tone: [OnePole::default(); 2],
            track: Track::new(5200.0, 0.0005),
            level: 1.0,
        }
    }

    fn bar(&mut self, freq: f32, vel: f32, pan: f32, after: f32) {
        let r = self.rate;
        let vel = vel.clamp(0.0, 1.5);
        // low bars ring longer
        let ring = (0.9 * (220.0 / freq).powf(0.5)).clamp(0.25, 1.4);
        let n = Note {
            parts: [
                Partial::new(freq, 0.3 * vel, ring, r),
                Partial::new(freq * 3.93, 0.08 * vel, ring * 0.18, r),
                Partial::new(freq * 9.6, 0.03 * vel, ring * 0.05, r),
            ],
            pan,
            tick: 0.12 * vel,
            age: -after.clamp(0.0, 2.0),
        };
        self.notes[self.next_note] = n;
        self.next_note = (self.next_note + 1) % MAX_NOTES;
    }

    fn splash(&mut self, s: Splash) {
        self.splash[self.next_splash] = s;
        self.next_splash = (self.next_splash + 1) % MAX_SPLASH;
    }

    fn take_hits(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => {
                self.pending.append(&mut s.hits);
                self.level = s.level;
            }
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Bar {
                    freq,
                    vel,
                    pan,
                    after,
                } => self.bar(freq, vel, pan, after),
                Hit::Slap { vel, pan } => self.splash(Splash {
                    left: 0.035,
                    vel: 0.5 * vel,
                    pan,
                    hz: 2200.0,
                    ..Splash::default()
                }),
                Hit::Knock { pan } => self.splash(Splash {
                    left: 0.012,
                    vel: 0.35,
                    pan,
                    hz: 900.0,
                    ..Splash::default()
                }),
                Hit::Glug { vel } => self.splash(Splash {
                    left: 0.28,
                    vel: 0.3 * vel,
                    pan: 0.0,
                    hz: 500.0,
                    glug: 1.0,
                    ..Splash::default()
                }),
                Hit::Plip { vel, pan } => self.splash(Splash {
                    left: 0.07,
                    vel: 0.5 * vel,
                    pan,
                    hz: 3000.0,
                    plip: 1.0,
                    ..Splash::default()
                }),
            }
        }
        self.pending.clear();
    }

    /// One sample of the bars (left, right).
    fn bars(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0, 0.0];
        for n in self.notes.iter_mut() {
            if n.age > 4.0 {
                continue;
            }
            if n.age < 0.0 {
                n.age += dt;
                continue;
            }
            let mut s: f32 = n.parts.iter_mut().map(|p| p.tick()).sum();
            if n.tick > 1e-4 {
                s += n.tick * self.noise.white();
                n.tick = rest(n.tick * 0.96);
            }
            n.age += dt;
            out[0] += s * (0.5 - 0.4 * n.pan);
            out[1] += s * (0.5 + 0.4 * n.pan);
        }
        // the charleo: the membranes rattle on the loud part of each swing
        let m = 0.5 * (out[0] + out[1]);
        let over = (m.abs() - 0.05).max(0.0);
        let rattle = self.noise.white() * over * 2.2;
        let r = rattle - self.buzz.low(rattle, 600.0, self.rate);
        [out[0] + r, out[1] + r]
    }

    fn splashes(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0, 0.0];
        let rate = self.rate;
        for s in self.splash.iter_mut() {
            if s.left <= 0.0 {
                continue;
            }
            s.left -= dt;
            let w = self.noise.white();
            let lo = s.lp.low(w, s.hz, rate);
            let band = lo - s.hp.low(lo, s.hz * 0.3, rate);
            let env = (s.left * 40.0).min(1.0);
            let mut x = band * s.vel * env * 2.0;
            if s.plip > 0.0 {
                // a drop's note: up from 700 Hz to near 2 kHz in its first moments, ringing off
                let a = 1.0 - s.left / 0.07;
                let f = 700.0 + 1300.0 * (a * 3.0).min(1.0);
                s.ph = (s.ph + f * dt).fract();
                x = (s.ph * TAU).sin() * s.vel * (1.0 - a).powi(2) + band * 0.15 * s.vel * env;
            } else if s.glug > 0.0 {
                // a falling tone, and a pop of a bubble near the end
                let f = 140.0 + 520.0 * (s.left / 0.28).powi(2);
                s.ph = (s.ph + f * dt).fract();
                x = x * 0.4 + (s.ph * TAU).sin() * s.vel * env * 0.8;
            }
            out[0] += x * (0.5 - 0.4 * s.pan);
            out[1] += x * (0.5 + 0.4 * s.pan);
        }
        out
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
        }
        self.take_hits();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let b = self.bars(dt);
            let s = self.splashes(dt);
            // the creek: pink noise low under it all
            let w = self.noise.white();
            let pk = self.pink.tick(w);
            let creek = self.creek[0].low(pk, 500.0, self.rate);
            let creek = self.creek[1].low(creek, 500.0, self.rate) * 0.06;
            // a 35 mm print's optical track is one channel: the two players and the water meet on it
            let mix = 0.42 * (b[0] + s[0] + b[1] + s[1]) * self.level + creek;
            let mix = self.tone[0].low(mix, 4200.0, self.rate);
            let mix = self.tone[1].low(mix, 4200.0, self.rate);
            let m = self.track.tick(mix, self.rate).clamp(-1.0, 1.0);
            let (l, r) = (m, m);
            if ch >= 2 {
                out[f * ch] = l;
                out[f * ch + 1] = r;
                for c in 2..ch {
                    out[f * ch + c] = 0.0;
                }
            } else {
                out[f] = 0.5 * (l + r);
            }
        }
    }
}
