//! The sound, in the phenakistiscope's own years: the disc was silent, and the voice of its decade was a
//! machine's. Wolfgang von Kempelen's speaking machine (1791), rebuilt by Charles Wheatstone in 1837: a
//! bellows for lungs, a single reed for a voice (so it spoke on one note), a rubber mouth shaped by the
//! hand for the vowels, levers and tubes for "s" and "sh", two nostrils for the nasals; it could not say
//! "k" or "t", which came out as "p". So here every man of the circle is one such machine, and his "cak"
//! comes out as the machine could make it: a hiss from the "sh" lever, the reed through the hand's open
//! mouth for the "a", and the mouth closed on it for a "p" (`SOURCES.md`). The timekeeper's "pung" is the
//! machine's nostrils; the singer above the chorus is one reed held long while the hand moves through the
//! vowels; the bellows breathe under it all, and the lamp's fire crackles as high as the chant has made it.
//!
//! Everything a voice needs is made in `Voice::new` and kept in fixed arrays: the audio thread never asks
//! the heap for anything, and every recursion comes to rest at zero (`rest`).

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
/// The machines of the chorus that can sound at once.
const MACHINES: usize = 40;

struct Queue {
    hits: [Option<Hit>; MAX_HITS],
    n: usize,
}

struct Shared {
    queue: Mutex<Queue>,
    /// the fire (0..1), and whether a passage is being chanted (1) or the men lie back (0)
    fire: Ear,
    chanting: Ear,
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
    pub fn set(&self, fire: f64, chanting: bool) {
        self.0.fire.set(fire as f32);
        self.0.chanting.set(if chanting { 1.0 } else { 0.0 });
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The machine's reed: a beating reed's buzz, one note, the bellows' pressure wobbling it a little.
#[derive(Clone, Copy, Default)]
struct Reed {
    phase: f32,
}

impl Reed {
    #[inline]
    fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        self.phase += hz / sr;
        self.phase -= self.phase.floor();
        // the reed is shut most of its cycle and slaps open: a narrow pulse, rounded
        let x = self.phase;
        let open = if x < 0.32 {
            let s = x / 0.32;
            s * (1.0 - s) * 4.0
        } else {
            0.0
        };
        open - 0.32
    }
}

/// One man's machine saying one "cak" (a "chap").
#[derive(Clone, Copy, Default)]
struct Machine {
    on: bool,
    t: f32,
    wait: f32,
    hz: f32,
    amp: f32,
    gl: f32,
    gr: f32,
    clash: bool,
    reed: Reed,
    f1: Svf,
    f2: Svf,
    hiss: Svf,
    puff: OnePole,
}

/// How long a machine's "chap" lasts (s).
const CHAP: f32 = 0.105;

impl Machine {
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
        if t > CHAP {
            self.on = false;
            return (0.0, 0.0);
        }
        // "sh": the lever's hiss first
        let sh_env = (t / 0.004).min(1.0) * (1.0 - ((t - 0.012) / 0.02).clamp(0.0, 1.0));
        let sh = self.hiss.tick(noise, 3100.0, 0.55, sr).band * sh_env * 0.45;
        // "a": the reed through the open mouth, then the hand closing it for "p"
        let open = ((t - 0.012) / 0.012).clamp(0.0, 1.0);
        let close = ((t - 0.062) / 0.026).clamp(0.0, 1.0);
        let reed_env = open * (1.0 - close);
        let (f1, f2) = if self.clash {
            (520.0 - 200.0 * close, 1000.0 - 250.0 * close)
        } else {
            (760.0 - 460.0 * close, 1260.0 - 560.0 * close)
        };
        let src = self.reed.tick(self.hz * (1.0 - 0.06 * close), sr) * reed_env;
        let a =
            self.f1.tick(src, f1, 0.16, sr).band * 1.3 + self.f2.tick(src, f2, 0.12, sr).band * 0.8;
        // "p": the lips let go a small puff of air
        let p_env = if (0.088..0.1).contains(&t) {
            1.0 - (t - 0.088) / 0.012
        } else {
            0.0
        };
        let puff = self.puff.low(noise, 900.0, sr) * p_env * 1.6;
        let y = (sh + a + puff) * self.amp;
        (y * self.gl, y * self.gr)
    }
}

/// The timekeeper: the machine's nostrils, "pung".
#[derive(Clone, Copy, Default)]
struct Pung {
    t: f32,
    hz: f32,
    reed: Reed,
    nose: Svf,
    low: OnePole,
    puff: OnePole,
}

impl Pung {
    #[inline]
    fn tick(&mut self, noise: f32, sr: f32) -> f32 {
        if self.t > 0.4 {
            return 0.0;
        }
        let t = self.t;
        self.t += 1.0 / sr;
        let p = if t < 0.008 { 1.0 - t / 0.008 } else { 0.0 };
        let puff = self.puff.low(noise, 700.0, sr) * p * 1.2;
        let env = (t / 0.01).min(1.0) * (-t / 0.11).exp();
        let src = self.reed.tick(self.hz, sr) * env;
        let n =
            self.nose.tick(src, 260.0, 0.25, sr).band * 1.4 + self.low.low(src, 380.0, sr) * 0.6;
        puff + n
    }
}

pub struct Voice {
    shared: Arc<Shared>,
    machines: [Machine; MACHINES],
    next: usize,
    pung: Pung,
    noise: Noise,
    rng: Noise,
    /// the singer: one reed held, the hand moving through the vowels
    singer: Reed,
    s1: Svf,
    s2: Svf,
    vowel: f32,
    sing_amp: f32,
    sing_hz: f32,
    /// the leader's cry, seconds left of it, and its pitch
    cry: f32,
    cry_hz: f32,
    cry_reed: Reed,
    cry_f1: Svf,
    cry_f2: Svf,
    /// the bellows, the fire
    bellows: OnePole,
    pump: f32,
    roar: OnePole,
    crack: Svf,
    crack_env: f32,
    hush: f32,
    fire: f32,
    chanting: f32,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            machines: [Machine::default(); MACHINES],
            next: 0,
            pung: Pung {
                t: 1.0,
                ..Default::default()
            },
            noise: Noise::new(7),
            rng: Noise::new(91),
            singer: Reed::default(),
            s1: Svf::default(),
            s2: Svf::default(),
            vowel: 0.0,
            sing_amp: 0.0,
            sing_hz: 147.0,
            cry: 0.0,
            cry_hz: 220.0,
            cry_reed: Reed::default(),
            cry_f1: Svf::default(),
            cry_f2: Svf::default(),
            bellows: OnePole::default(),
            pump: 0.0,
            roar: OnePole::default(),
            crack: Svf::default(),
            crack_env: 0.0,
            hush: 0.0,
            fire: 0.0,
            chanting: 0.0,
        }
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Cak {
                pan: p,
                strength,
                men,
                clash,
            } => {
                let men = men.clamp(1, 8) as usize;
                // more men, each a little softer: a fuller chorus, not a louder one
                let each = (2.0 / men as f32).sqrt();
                for k in 0..men {
                    let i = self.next;
                    self.next = (self.next + 1) % MACHINES;
                    let spread = (self.rng.uniform() - 0.5) * 0.35;
                    let (gl, gr) = pan((p + spread).clamp(-1.0, 1.0));
                    let scatter = if clash { 0.03 } else { 0.008 };
                    self.machines[i] = Machine {
                        on: true,
                        t: 0.0,
                        // each man a hair after the first: a chorus, not one voice
                        wait: if k == 0 {
                            0.0
                        } else {
                            self.rng.uniform() * scatter
                        },
                        hz: 112.0 * (1.0 + 0.09 * (self.rng.uniform() - 0.5)),
                        amp: strength.clamp(0.0, 1.0)
                            * (0.75 + 0.25 * self.rng.uniform())
                            * 0.5
                            * each,
                        gl,
                        gr,
                        clash,
                        ..Machine::default()
                    };
                }
            }
            Hit::Pung { down } => {
                self.pung.t = 0.0;
                self.pung.hz = if down { 82.0 } else { 98.0 };
            }
            Hit::Cry { top } => {
                self.cry = 1.3;
                self.cry_hz = if top { 262.0 } else { 220.0 };
            }
            Hit::Cut => {
                for m in &mut self.machines {
                    m.on = false;
                }
                self.cry = self.cry.min(0.05);
                self.hush = 1.0;
            }
        }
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
        let fire_to = self.shared.fire.get().clamp(0.0, 1.0);
        let chant_to = self.shared.chanting.get().clamp(0.0, 1.0);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.fire += (fire_to - self.fire) * 0.0005;
            self.chanting += (chant_to - self.chanting) * 0.0002;
            let n = self.noise.white();
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for m in &mut self.machines {
                let (a, b) = m.tick(n, sr);
                l += a;
                r += b;
            }
            let pung = self.pung.tick(n, sr) * 0.55;
            // the singer: a long reed on one note, the hand opening and rounding the mouth
            self.vowel += 0.11 / sr;
            if self.vowel > 4.0 {
                self.vowel -= 4.0;
            }
            let v = self.vowel;
            let (f1, f2) = vowel(v);
            let phrase = 0.5 - 0.5 * (std::f32::consts::TAU * v / 2.0).cos();
            let want = self.chanting * (0.12 + 0.1 * self.fire) * (0.35 + 0.65 * phrase);
            self.sing_amp += (want - self.sing_amp) * 0.0004;
            let wob = 1.0 + 0.006 * (self.pump * std::f32::consts::TAU).sin();
            let src = self.singer.tick(self.sing_hz * wob, sr);
            let sing = (self.s1.tick(src, f1, 0.14, sr).band
                + 0.6 * self.s2.tick(src, f2, 0.12, sr).band)
                * self.sing_amp;
            // the leader's cry: the same machine pushed hard and high, sliding up
            let mut cry = 0.0;
            if self.cry > 0.0 {
                self.cry -= 1.0 / sr;
                let u = 1.0 - (self.cry / 1.3).clamp(0.0, 1.0);
                let env = (u / 0.06).min(1.0) * (1.0 - u).sqrt();
                let src = self.cry_reed.tick(self.cry_hz * (1.0 + 0.15 * u), sr);
                cry = (self.cry_f1.tick(src, 820.0, 0.15, sr).band
                    + 0.7 * self.cry_f2.tick(src, 1350.0, 0.12, sr).band)
                    * env
                    * 0.7;
            }
            // the bellows breathing, the fire's roar and crackle
            self.pump += 0.31 / sr;
            self.pump -= self.pump.floor();
            let breath = self.bellows.low(n, 520.0, sr)
                * (0.012 + 0.009 * (std::f32::consts::TAU * self.pump).sin());
            let roar = self.roar.low(n, 140.0, sr) * (0.02 + 0.05 * self.fire);
            if self.rng.uniform() < (2.0 + 40.0 * self.fire * self.fire) / sr {
                self.crack_env = 0.4 + 0.6 * self.rng.uniform();
            }
            self.crack_env = rest(self.crack_env * 0.9985);
            let crack = self.crack.tick(n * self.crack_env, 2400.0, 0.4, sr).band * 0.25;
            // the hush after the cut-off: the circle's breath let out
            self.hush = rest(self.hush * (1.0 - 1.6 / sr));
            let hush = n * 0.04 * self.hush * self.hush;
            let mid = pung + sing + cry + breath + roar + crack + hush;
            let gain = 1.25;
            put(frame, soft((l + mid) * gain), soft((r + mid) * gain));
        }
    }
}

/// The singer's hand moving the mouth: a, o, u, e in turn (formants in Hz), gliding.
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
