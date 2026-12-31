//! The sound: the chorus as the kecak was first carried away from Bali, on tape. The drawings of 1974 were
//! shot silent on 8 mm (no sound of theirs is described); a kecak heard far from Bali in those years was a
//! field recording made on a battery tape recorder, two small microphones in the open air (`tape.rs`,
//! `SOURCES.md`). So here the men's own voices, made live from the chant, go through that machine.
//!
//! Each man's "cak" is a man's voice: the "c" a stop let go into a short hiss, the "a" his voice through
//! an open mouth, and the "k" a stop that cuts it off unreleased. A call is two to eight men a hair apart.
//! The timekeeper's "pung" is a lower voice closing on the nose; the singer above the chorus holds a line
//! on a few vowels; the leader's cry at a passage's end rises high, and the cut-off stops every voice at
//! once, then the circle breathes out. Under it, the lamp's fire crackles as high as the chant has made it,
//! and the sea breaks at the foot of the cliff.
//!
//! Everything a voice needs is made in `Voice::new` and kept in fixed arrays: the audio thread never asks
//! the heap for anything, and every recursion comes to rest at zero (`rest`).

use crate::tape::Tape;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a "cak" from one arc: where it sits (−1..1), how strong, how many men, and whether it clashed
    Cak {
        pan: f32,
        strength: f32,
        men: u8,
        clash: bool,
    },
    /// the timekeeper's beat (the first of the cycle lower)
    Pung { down: bool },
    /// the leader's cry at a passage's end, higher when the fire reached the top
    Cry { top: bool },
    /// the cut-off: every voice stops at once
    Cut,
}

const MAX_HITS: usize = 64;
/// The men of the chorus that can sound at once.
const MEN: usize = 40;

struct Queue {
    hits: [Option<Hit>; MAX_HITS],
    n: usize,
}

struct Shared {
    queue: Mutex<Queue>,
    /// the fire (0..1), and whether a passage is being chanted (1) or the men lie back (0)
    fire: Ear,
    chanting: Ear,
    /// how far into the passage (0..1): the batteries wearing
    wear: Ear,
}

#[derive(Clone)]
pub struct Sound(Arc<Shared>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Shared {
            queue: Mutex::new(Queue {
                hits: [None; MAX_HITS],
                n: 0,
            }),
            fire: Ear::default(),
            chanting: Ear::default(),
            wear: Ear::default(),
        }))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.0.queue.lock() {
            if q.n < MAX_HITS {
                let n = q.n;
                q.hits[n] = Some(h);
                q.n += 1;
            }
        }
    }
    pub fn set(&self, fire: f64, chanting: bool, wear: f64) {
        self.0.wear.set(wear.clamp(0.0, 1.0) as f32);
        self.0.fire.set(fire as f32);
        self.0.chanting.set(if chanting { 1.0 } else { 0.0 });
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A man's voice at its source: the folds' puffs of air, a little uneven from one to the next.
#[derive(Clone, Copy, Default)]
struct Folds {
    phase: f32,
    jitter: f32,
    lip: f32,
}

impl Folds {
    #[inline]
    fn tick(&mut self, hz: f32, noise: f32, sr: f32) -> f32 {
        self.phase += hz * (1.0 + self.jitter) / sr;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            self.jitter = noise * 0.02;
        }
        // open, then shut sharply (Rosenberg's shape), and the lips' radiation (its slope)
        let x = self.phase;
        let flow = if x < 0.4 {
            0.5 - 0.5 * (std::f32::consts::PI * x / 0.4).cos()
        } else if x < 0.6 {
            (std::f32::consts::FRAC_PI_2 * (x - 0.4) / 0.2).cos()
        } else {
            0.0
        };
        let out = flow - self.lip;
        self.lip = flow;
        out * 6.0
    }
}

/// One man saying one "cak".
#[derive(Clone, Copy, Default)]
struct Man {
    on: bool,
    t: f32,
    wait: f32,
    hz: f32,
    amp: f32,
    gl: f32,
    gr: f32,
    clash: bool,
    folds: Folds,
    f1: Svf,
    f2: Svf,
    f3: Svf,
    hiss: Svf,
}

/// How long a "cak" lasts (s).
const CAK: f32 = 0.1;

impl Man {
    #[inline]
    fn tick(&mut self, noise: f32, sr: f32) -> (f32, f32) {
        if !self.on {
            return (0.0, 0.0);
        }
        if self.wait > 0.0 {
            self.wait -= 1.0 / sr;
            return (0.0, 0.0);
        }
        let t = self.t;
        self.t += 1.0 / sr;
        if t > CAK {
            self.on = false;
            return (0.0, 0.0);
        }
        // "c": the tongue let go from the roof of the mouth, a short hiss
        let c_env = if t < 0.006 {
            t / 0.006
        } else {
            (1.0 - (t - 0.006) / 0.022).max(0.0)
        };
        let c = self.hiss.tick(noise, 3300.0, 0.45, sr).band * c_env * c_env * 0.9;
        // "a": the voice through the open mouth; then "k", the back of the tongue shutting it at once
        let open = ((t - 0.016) / 0.01).clamp(0.0, 1.0);
        let shut = ((t - 0.074) / 0.006).clamp(0.0, 1.0);
        let env = open * (1.0 - shut);
        let close = ((t - 0.05) / 0.025).clamp(0.0, 1.0);
        let (f1, f2) = if self.clash {
            (560.0, 1750.0)
        } else {
            (760.0 - 120.0 * close, 1250.0 + 300.0 * close)
        };
        let src = self.folds.tick(self.hz * (1.0 - 0.05 * close), noise, sr) * env;
        let a = self.f1.tick(src, f1, 0.18, sr).band * 1.2
            + self.f2.tick(src, f2, 0.14, sr).band * 0.7
            + self.f3.tick(src, 2600.0, 0.12, sr).band * 0.3;
        let y = (c + a) * self.amp;
        (y * self.gl, y * self.gr)
    }
}

/// The timekeeper: "pung", a lower voice closing on the nose.
#[derive(Clone, Copy, Default)]
struct Pung {
    t: f32,
    hz: f32,
    folds: Folds,
    mouth: Svf,
    nose: Svf,
    puff: OnePole,
}

impl Pung {
    #[inline]
    fn tick(&mut self, noise: f32, sr: f32) -> f32 {
        if self.t > 0.35 {
            return 0.0;
        }
        let t = self.t;
        self.t += 1.0 / sr;
        let p = if t < 0.006 { 1.0 - t / 0.006 } else { 0.0 };
        let puff = self.puff.low(noise, 800.0, sr) * p * 1.4;
        let env = (t / 0.01).min(1.0) * (-t / 0.1).exp();
        let src = self.folds.tick(self.hz, noise, sr) * env;
        // "u" for a moment, then the mouth shut and only the nose: "ng"
        let u =
            (1.0 - ((t - 0.03) / 0.04).clamp(0.0, 1.0)) * self.mouth.tick(src, 330.0, 0.2, sr).band;
        let ng = self.nose.tick(src, 260.0, 0.12, sr).band * 1.3;
        puff + u + ng
    }
}

/// A held voice on a few vowels: the singer's line, and the leader's cry.
#[derive(Clone, Copy, Default)]
struct Held {
    folds: Folds,
    f1: Svf,
    f2: Svf,
    vib: f32,
}

impl Held {
    #[inline]
    fn tick(&mut self, hz: f32, vowel: (f32, f32), noise: f32, sr: f32) -> f32 {
        self.vib = (self.vib + 5.3 / sr).fract();
        let wob = 1.0 + 0.012 * (std::f32::consts::TAU * self.vib).sin();
        let src = self.folds.tick(hz * wob, noise, sr);
        self.f1.tick(src, vowel.0, 0.14, sr).band + 0.6 * self.f2.tick(src, vowel.1, 0.12, sr).band
    }
}

pub struct Voice {
    shared: Arc<Shared>,
    men: [Man; MEN],
    next: usize,
    pung: Pung,
    noise: Noise,
    rng: Noise,
    singer: Held,
    vowel: f32,
    sing_amp: f32,
    /// the leader's cry, seconds left of it, and its pitch
    cry: f32,
    cry_hz: f32,
    crier: Held,
    /// the fire, the sea, the breath after the cut
    roar: OnePole,
    crack: Svf,
    crack_env: f32,
    sea: OnePole,
    sea_phase: f32,
    hush: f32,
    fire: f32,
    chanting: f32,
    tape: Tape,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            men: [Man::default(); MEN],
            next: 0,
            pung: Pung {
                t: 1.0,
                ..Default::default()
            },
            noise: Noise::new(7),
            rng: Noise::new(91),
            singer: Held::default(),
            vowel: 0.0,
            sing_amp: 0.0,
            cry: 0.0,
            cry_hz: 330.0,
            crier: Held::default(),
            roar: OnePole::default(),
            crack: Svf::default(),
            crack_env: 0.0,
            sea: OnePole::default(),
            sea_phase: 0.0,
            hush: 0.0,
            fire: 0.0,
            chanting: 0.0,
            tape: Tape::default(),
        }
    }

    fn call(&mut self, p: f32, strength: f32, men: u8, clash: bool) {
        let men = men.clamp(1, 8) as usize;
        // more men, each a little softer: a fuller chorus, not a louder one
        let each = (2.0 / men as f32).sqrt();
        for k in 0..men {
            let i = self.next;
            self.next = (self.next + 1) % MEN;
            let spread = (self.rng.uniform() - 0.5) * 0.35;
            let (gl, gr) = pan((p + spread).clamp(-1.0, 1.0));
            let scatter = if clash { 0.03 } else { 0.009 };
            self.men[i] = Man {
                on: true,
                // each man a hair after the first: a chorus, not one voice
                wait: if k == 0 {
                    0.0
                } else {
                    self.rng.uniform() * scatter
                },
                hz: 128.0 * (1.0 + 0.16 * (self.rng.uniform() - 0.5)),
                amp: strength.clamp(0.0, 1.0) * (0.75 + 0.25 * self.rng.uniform()) * 0.42 * each,
                gl,
                gr,
                clash,
                ..Man::default()
            };
        }
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Cak {
                pan: p,
                strength,
                men,
                clash,
            } => self.call(p, strength, men, clash),
            Hit::Pung { down } => {
                self.pung.t = 0.0;
                self.pung.hz = if down { 92.0 } else { 104.0 };
            }
            Hit::Cry { top } => {
                self.cry = 1.3;
                self.cry_hz = if top { 392.0 } else { 330.0 };
            }
            Hit::Cut => {
                for m in &mut self.men {
                    m.on = false;
                }
                self.cry = self.cry.min(0.05);
                self.hush = 1.0;
            }
        }
    }

    /// The air round the voices: the fire's roar and crackle, the sea below, the breath after the cut.
    fn air(&mut self, n: f32, sr: f32) -> f32 {
        let roar = self.roar.low(n, 140.0, sr) * (0.02 + 0.05 * self.fire);
        if self.rng.uniform() < (2.0 + 40.0 * self.fire * self.fire) / sr {
            self.crack_env = 0.4 + 0.6 * self.rng.uniform();
        }
        self.crack_env = rest(self.crack_env * 0.9985);
        let crack = self.crack.tick(n * self.crack_env, 2400.0, 0.4, sr).band * 0.22;
        // the swell breaking at the cliff's foot, every eight seconds or so
        self.sea_phase = (self.sea_phase + 0.12 / sr).fract();
        let swell = 0.5 - 0.5 * (std::f32::consts::TAU * self.sea_phase).cos();
        let sea = self.sea.low(n, 380.0, sr) * (0.015 + 0.05 * swell * swell);
        self.hush = rest(self.hush * (1.0 - 1.6 / sr));
        let hush = n * 0.035 * self.hush * self.hush;
        roar + crack + sea + hush
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.max(8000.0) as f32;
        let mut taken = [None; MAX_HITS];
        let shared = self.shared.clone();
        if let Ok(mut q) = shared.queue.try_lock() {
            let n = q.n;
            for (slot, h) in taken.iter_mut().zip(q.hits.iter_mut()).take(n) {
                *slot = h.take();
            }
            q.n = 0;
        }
        for h in taken.into_iter().flatten() {
            self.start(h);
        }
        let fire_to = self.shared.fire.get().clamp(0.0, 1.2);
        let chant_to = self.shared.chanting.get().clamp(0.0, 1.0);
        let wear_to = self.shared.wear.get().clamp(0.0, 1.0);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.fire += (fire_to - self.fire) * 0.0005;
            self.chanting += (chant_to - self.chanting) * 0.0002;
            self.tape.wear += (wear_to - self.tape.wear) * 0.0001;
            let n = self.noise.white();
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for m in &mut self.men {
                let (a, b) = m.tick(n, sr);
                l += a;
                r += b;
            }
            let pung = self.pung.tick(n, sr) * 0.5;
            // the singer: one line held over the chorus, moving through a, o, u and e
            self.vowel += 0.11 / sr;
            if self.vowel > 4.0 {
                self.vowel -= 4.0;
            }
            let phrase = 0.5 - 0.5 * (std::f32::consts::TAU * self.vowel / 2.0).cos();
            let want = self.chanting * (0.05 + 0.05 * self.fire) * (0.3 + 0.7 * phrase);
            self.sing_amp += (want - self.sing_amp) * 0.0004;
            let sing = self.singer.tick(196.0, vowel(self.vowel), n, sr) * self.sing_amp;
            // the leader's cry: high, sliding up
            let mut cry = 0.0;
            if self.cry > 0.0 {
                self.cry -= 1.0 / sr;
                let u = 1.0 - (self.cry / 1.3).clamp(0.0, 1.0);
                let env = (u / 0.06).min(1.0) * (1.0 - u).sqrt();
                cry = self
                    .crier
                    .tick(self.cry_hz * (1.0 + 0.15 * u), (820.0, 1350.0), n, sr)
                    * env
                    * 0.3;
            }
            let mid = pung + sing + cry + self.air(n, sr);
            let (a, b) = self.tape.tick(l + mid, r + mid, sr);
            // (the soft limit's ceiling under full scale, so a film with its sound, encoded, peaks near -4 dB:
            // the loudest ends had pressed against it, and an encoder's overshoot adds a decibel or two)
            let (gain, ceiling) = (3.4, 0.72);
            put(frame, ceiling * soft(a * gain), ceiling * soft(b * gain));
        }
    }
}

/// The singer's mouth: a, o, u, e in turn (formants in Hz), gliding.
fn vowel(v: f32) -> (f32, f32) {
    const V: [(f32, f32); 4] = [
        (760.0, 1260.0),
        (520.0, 880.0),
        (330.0, 700.0),
        (480.0, 1800.0),
    ];
    let i = (v.floor() as usize) % 4;
    let j = (i + 1) % 4;
    let f = v - v.floor();
    let f = f * f * (3.0 - 2.0 * f);
    (
        V[i].0 + (V[j].0 - V[i].0) * f,
        V[i].1 + (V[j].1 - V[i].1) * f,
    )
}
