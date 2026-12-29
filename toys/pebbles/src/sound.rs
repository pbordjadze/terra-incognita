//! The sound, as *A Game with Stones* has it: a xylophone and a music box, and odd small noises, on a
//! 35 mm print's optical track. The music box plays all round: its spring is wound at the start of a
//! round (the ratchet) and runs down as the melt comes, the tune slowing. Every stone laid on a nest
//! strikes a xylophone bar, higher the higher the nest stands, so a nest is heard climbing; a stone
//! taken off one knocks a low wooden bar. Stones click as they are picked up, an owner's blows are a
//! woodblock and a flutter of flippers, the birds bray (Adélies' calls, made with a reed and a bellows'
//! pulse here), and the melt water comes in as small bubbles. Nothing is a recording.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{fall, pan, put, rest, settled, Noise, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a xylophone bar (Hz)
    Bar { freq: f32, vel: f32, pan: f32 },
    /// a low wooden bar, dull: a stone taken off a nest
    Knock { freq: f32, vel: f32, pan: f32 },
    /// a music box tine (Hz)
    Tine { freq: f32, vel: f32 },
    /// a stone on stone
    Click { vel: f32, pan: f32 },
    /// a woodblock and flippers beating: an owner fighting a thief
    Blows { vel: f32, pan: f32 },
    /// a bird's call: its pitch, its length (s: short brays to the long display), its pan
    Call { freq: f32, long: f32, pan: f32 },
    /// a bubble in the melt (Hz)
    Bubble { freq: f32, vel: f32 },
    /// a footfall on grit
    Pat { vel: f32, pan: f32 },
}

const MAX_HITS: usize = 64;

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
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A decaying sine turned each sample.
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
            decay: (-1.0 / (tau.max(1e-3) * rate)).exp(),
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

/// A struck thing: up to four partials, a noise burst (the mallet, the stone's edge), and where it sits.
#[derive(Clone, Copy, Default)]
struct Struck {
    parts: [Partial; 4],
    len: usize,
    noise: f32,
    noise_tau: f32,
    bright: f32,
    age: f32,
    l: f32,
    r: f32,
    bp: Svf,
    /// a woodblock's repeats: blows left and the gap between them
    blows: u8,
    gap: f32,
    next: f32,
    flutter: f32,
}

/// A bird's call: a reed's pulse through a throat.
#[derive(Clone, Copy, Default)]
struct Call {
    freq: f32,
    long: f32,
    age: f32,
    phase: f32,
    l: f32,
    r: f32,
    f1: Svf,
    f2: Svf,
}

const STRUCK: usize = 24;
const CALLS: usize = 4;

pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    struck: [Struck; STRUCK],
    calls: [Call; CALLS],
    next: usize,
    noise: Noise,
    track: [Track; 2],
    rate: f32,
    hits: Vec<Hit>,
    /// the mix's power, followed over a second or so, and the gain it sets
    power: f32,
}

/// The mix's power past which a busy table is held down (an RMS of about -19 dBFS): a colony laying three
/// stones a trip strikes three times the bars, and would otherwise be heard well over every other toy.
const BUSY: f32 = 0.0126;

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            struck: [Struck::default(); STRUCK],
            calls: [Call::default(); CALLS],
            next: 0,
            noise: Noise::new(0x0057_03e5),
            track: [Track::new(6500.0, 0.0015); 2],
            rate: 48000.0,
            hits: Vec::with_capacity(MAX_HITS),
            power: 0.0,
        }
    }

    fn slot(&mut self) -> &mut Struck {
        self.next = (self.next + 1) % STRUCK;
        &mut self.struck[self.next]
    }

    fn start(&mut self, h: Hit) {
        let rate = self.rate;
        let mut s = Struck::default();
        let mut set = |ratios: &[(f32, f32, f32)], f: f32, vel: f32| {
            for (k, &(ratio, amp, tau)) in ratios.iter().enumerate().take(4) {
                s.parts[k] = Partial::new(f * ratio, amp * vel, tau, rate);
            }
            s.len = ratios.len().min(4);
        };
        let p = match h {
            Hit::Bar { freq, vel, pan } => {
                // a rosewood bar tuned so its second mode is the third harmonic
                set(
                    &[(1.0, 0.5, 0.42), (3.0, 0.22, 0.12), (6.1, 0.08, 0.04)],
                    freq,
                    vel,
                );
                s.noise = 0.12 * vel;
                s.noise_tau = 0.004;
                s.bright = 3200.0;
                pan
            }
            Hit::Knock { freq, vel, pan } => {
                set(&[(1.0, 0.55, 0.16), (2.7, 0.12, 0.05)], freq, vel);
                s.noise = 0.15 * vel;
                s.noise_tau = 0.006;
                s.bright = 1200.0;
                pan
            }
            Hit::Tine { freq, vel } => {
                // a steel tine clamped at one end: its overtones far above, quick to go
                set(
                    &[(1.0, 0.36, 1.5), (6.27, 0.07, 0.18), (17.55, 0.025, 0.04)],
                    freq,
                    vel,
                );
                s.noise = 0.05 * vel;
                s.noise_tau = 0.0015;
                s.bright = 6000.0;
                0.0
            }
            Hit::Click { vel, pan } => {
                let ping = 2200.0 + 1600.0 * self.noise.uniform();
                set(&[(1.0, 0.1, 0.012), (1.6, 0.06, 0.008)], ping, vel);
                s.noise = 0.5 * vel;
                s.noise_tau = 0.0025;
                s.bright = 4200.0;
                pan
            }
            Hit::Blows { vel, pan } => {
                set(&[(1.0, 0.4, 0.045), (2.57, 0.15, 0.02)], 880.0, vel);
                s.noise = 0.2 * vel;
                s.noise_tau = 0.004;
                s.bright = 1800.0;
                s.blows = 3;
                s.gap = 0.11;
                s.next = 0.11;
                s.flutter = 0.35 * vel;
                pan
            }
            Hit::Bubble { freq, vel } => {
                set(&[(1.0, 0.25, 0.03)], freq, vel);
                s.noise = 0.0;
                s.bright = 2000.0;
                0.0
            }
            Hit::Pat { vel, pan } => {
                s.noise = 0.18 * vel;
                s.noise_tau = 0.007;
                s.bright = 700.0;
                pan
            }
            Hit::Call { freq, long, pan } => {
                self.next = (self.next + 1) % STRUCK;
                let i = self.next % CALLS;
                let (l, r) = toy_kit::voice::pan(pan);
                self.calls[i] = Call {
                    freq,
                    long,
                    l,
                    r,
                    ..Call::default()
                };
                return;
            }
        };
        let (l, r) = pan_gain(p);
        s.l = l;
        s.r = r;
        *self.slot() = s;
    }
}

fn pan_gain(p: f32) -> (f32, f32) {
    pan(p * 0.6)
}

impl Struck {
    fn tick(&mut self, n: &mut Noise, rate: f32) -> f32 {
        let dt = 1.0 / rate;
        self.age += dt;
        let mut y = 0.0;
        for p in &mut self.parts[..self.len] {
            y += p.tick();
        }
        if self.blows > 0 && self.age >= self.next {
            // the next blow of the bill: the bar struck again
            self.blows -= 1;
            self.next += self.gap;
            for p in &mut self.parts[..self.len] {
                p.im += 0.3;
            }
        }
        let burst = fall(self.age, self.noise_tau.max(1e-4)) * self.noise;
        let mut x = n.white() * burst;
        if self.flutter > 0.0 {
            // the flippers: a rush of air beating about eighteen times a second
            let beat = 0.5 + 0.5 * (TAU * 18.0 * self.age).sin();
            x += n.white() * self.flutter * beat * fall(self.age, 0.18);
        }
        let f = self.bp.tick(x, self.bright, 1.2, rate);
        settled(y + f.band)
    }
}

impl Call {
    fn tick(&mut self, n: &mut Noise, rate: f32) -> f32 {
        if self.long <= 0.0 {
            return 0.0;
        }
        self.age += 1.0 / rate;
        let total = self.long + 0.5;
        if self.age > total {
            self.long = 0.0;
            return 0.0;
        }
        // "ka ka ka kaaa": pulses, then a long bray that drops at its end
        let pulses = self.long * 0.6;
        let gate = if self.age < pulses {
            let c = (self.age * 7.5).fract();
            if c < 0.55 {
                (c / 0.55 * std::f32::consts::PI).sin()
            } else {
                0.0
            }
        } else {
            let k = (self.age - pulses) / (total - pulses);
            (1.0 - k).max(0.0).sqrt() * (k * 30.0).min(1.0)
        };
        let bend = if self.age > pulses {
            1.0 - 0.12 * ((self.age - pulses) / (total - pulses))
        } else {
            1.0
        };
        self.phase = (self.phase + self.freq * bend / rate).fract();
        // a reed: a buzzy pulse, a little breath in it
        let reed = if self.phase < 0.3 { 1.0 } else { -0.43 } + 0.25 * n.white();
        let a = self.f1.tick(reed, 850.0, 3.0, rate).band;
        let b = self.f2.tick(reed, 1900.0, 4.0, rate).band;
        settled((a + 0.6 * b) * gate * 0.5)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        self.struck = [Struck::default(); STRUCK];
        self.calls = [Call::default(); CALLS];
        self.power = 0.0;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        if let Ok(mut s) = self.shared.try_lock() {
            self.hits.clear();
            let take = s.hits.len().min(MAX_HITS);
            self.hits.extend(s.hits.drain(..take));
        }
        for k in 0..self.hits.len() {
            let h = self.hits[k];
            self.start(h);
        }
        self.hits.clear();
        let rate = self.rate;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0, 0.0);
            for s in &mut self.struck {
                if s.len == 0 && s.noise == 0.0 && s.flutter == 0.0 {
                    continue;
                }
                let y = s.tick(&mut self.noise, rate);
                l += y * s.l;
                r += y * s.r;
                if s.age > 3.0 {
                    *s = Struck::default();
                }
            }
            for c in &mut self.calls {
                let y = c.tick(&mut self.noise, rate);
                l += y * c.l;
                r += y * c.r;
            }
            // the print's optical track: its highs gone soft, the faint hiss of its grain, the hum
            let tl = self.track[0].tick(l, rate);
            let tr = self.track[1].tick(r, rate);
            // held down gently when the whole table is busy, never in a single strike's time
            let k = 1.0 / (1.2 * rate);
            self.power = rest(self.power + ((tl * tl + tr * tr) * 0.5 - self.power) * k);
            let gain = 0.9
                * if self.power > BUSY {
                    (BUSY / self.power).powf(0.4)
                } else {
                    1.0
                };
            put(
                frame,
                toy_kit::voice::soft(gain * tl),
                toy_kit::voice::soft(gain * tr),
            );
        }
    }
}
