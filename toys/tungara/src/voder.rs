//! The sound: the chorus played on Voders, Bell Labs' speaking machine of 1939 (SOURCES.md, "The sound").
//! A Voder's voice was a buzz from a relaxation oscillator, its pitch on a foot pedal, or a hiss from a
//! noise tube, chosen with a wrist bar, through a bank of ten band-pass filters, each opened by a key; and
//! special keys for the stops. Here every frog has an operator at a Voder of its own:
//!
//! - the whine: the buzz, the pedal falling from about 1000 to 450 Hz over 330 ms, through the keys that
//!   hold its harmonics, loudest at the start;
//! - a chuck: a stop key, the buzz at about 200 Hz through the upper keys for 45 ms, its strength near
//!   2500 Hz (the chuck's dominant frequency);
//! - the foam a male kicks, the bat's wings and the rain: the hiss through the lower or the upper keys;
//! - the night under it all, quiet: a cricket's chirps (the buzz, high, through the top keys in short
//!   pulses), a katydid's trill (the hiss through the highest key, beating), and drips falling from the
//!   leaves (a stop key on a short falling buzz), never quite silent between the chorus's bouts.
//!
//! Each machine sits where its frog is in this phone's view (loud and in the middle for the front one).
//! Nothing here allocates on the audio thread: events go in a fixed queue under a lock the audio thread
//! only tries.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Ear, Noise, Svf};
use toy_kit::Synth;

use crate::pond::SLOTS;

/// The ten bands (Hz): our reading of a speaking machine's spread over the voice's range.
const EDGES: [f32; 11] = [
    0.0, 225.0, 450.0, 700.0, 1000.0, 1400.0, 2000.0, 2700.0, 3800.0, 5400.0, 7500.0,
];
const BANDS: usize = 10;

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    Whine {
        slot: u8,
    },
    Chuck {
        slot: u8,
    },
    Kick {
        slot: u8,
    },
    /// the bat's strike (caught or not)
    Swoop,
}

const QUEUE: usize = 64;

struct Shared {
    evs: [Ev; QUEUE],
    len: usize,
    /// each machine's loudness and place left to right
    mix: [[f32; 2]; SLOTS],
}

#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    /// the bat's nearness (0..1), the rain (0..1)
    pub bat: Arc<Ear>,
    pub rain: Arc<Ear>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                evs: [Ev::Swoop; QUEUE],
                len: 0,
                mix: [[0.5, 0.0]; SLOTS],
            })),
            bat: Arc::new(Ear::default()),
            rain: Arc::new(Ear::default()),
        }
    }
}

impl Sound {
    pub fn play(&self, e: Ev) {
        if let Ok(mut s) = self.shared.lock() {
            if s.len < QUEUE {
                let n = s.len;
                s.evs[n] = e;
                s.len += 1;
            }
        }
    }
    pub fn mix(&self, slot: usize, gain: f32, pan: f32) {
        if let Ok(mut s) = self.shared.lock() {
            if let Some(m) = s.mix.get_mut(slot) {
                *m = [gain.clamp(0.0, 1.5), pan.clamp(-1.0, 1.0)];
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voders {
            night: Night::new(),
            shared: self.shared.clone(),
            bat: self.bat.clone(),
            rain: self.rain.clone(),
            frogs: std::array::from_fn(|i| Voder::new(i as u32 + 1)),
            hiss: Voder::new(77),
            mix: [[0.5, 0.0]; SLOTS],
            kick: [0.0; SLOTS],
            swoop: 10.0,
            t: 0.0,
            noise: Noise::new(4242),
            hp: [0.0; 2],
            lp: [0.0; 2],
        })
    }
}

/// One machine: the buzz's phase, the pedal, the keys and the filters they open.
struct Voder {
    bands: [Svf; BANDS],
    phase: f32,
    /// the whine's age (s; past the whine: idle), the chuck's age
    whine: f32,
    chuck: f32,
    noise: Noise,
    idle: u32,
    jitter: f32,
}

impl Voder {
    fn new(seed: u32) -> Voder {
        let mut n = Noise::new(seed * 7919);
        let jitter = 0.95 + 0.1 * n.uniform();
        Voder {
            bands: [Svf::default(); BANDS],
            phase: 0.0,
            whine: 10.0,
            chuck: 10.0,
            noise: n,
            idle: 0,
            jitter,
        }
    }

    /// The keys for a buzz at `f0` through a whine's harmonics, falling off above.
    fn whine_keys(f0: f32, keys: &mut [f32; BANDS]) {
        *keys = [0.0; BANDS];
        for (h, w) in [
            (1.0, 1.0),
            (2.0, 0.45),
            (3.0, 0.22),
            (4.0, 0.1),
            (5.0, 0.05),
        ] {
            let f = f0 * h;
            for b in 0..BANDS {
                if f >= EDGES[b] && f < EDGES[b + 1] {
                    keys[b] = keys[b].max(w);
                }
            }
        }
    }

    const CHUCK_KEYS: [f32; BANDS] = [0.15, 0.3, 0.35, 0.45, 0.55, 0.8, 1.0, 0.6, 0.25, 0.08];

    /// One sample of this machine, its buzz or nothing.
    fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let whine = self.whine < 0.36;
        let chuck = self.chuck < 0.06;
        if !whine && !chuck {
            self.idle = self.idle.saturating_add(1);
            if self.idle > 4000 {
                return 0.0;
            }
        } else {
            self.idle = 0;
        }
        let mut keys = [0.0f32; BANDS];
        let (f0, amp) = if chuck {
            let a = self.chuck;
            keys = Voder::CHUCK_KEYS;
            let env = (a / 0.002).min(1.0) * (-a / 0.016).exp() * f32::from(a < 0.045);
            (205.0 * self.jitter * (1.0 - a * 1.5), env * 1.5)
        } else if whine {
            let a = self.whine;
            let u = (a / 0.33).min(1.0);
            let f0 = 1000.0 * self.jitter * (0.45f32).powf(u);
            Voder::whine_keys(f0, &mut keys);
            let env = (a / 0.008).min(1.0) * (1.0 - 0.55 * u) * ((0.36 - a) / 0.03).clamp(0.0, 1.0);
            (f0, env)
        } else {
            (300.0, 0.0)
        };
        if whine {
            self.whine += dt;
        }
        if chuck || self.chuck < 1.0 {
            self.chuck += dt;
        }
        // the relaxation oscillator: a ramp that charges and snaps back
        self.phase += f0 / sr;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let buzz = (1.0 - 2.0 * self.phase) * amp + self.noise.white() * 0.004 * amp;
        self.filter(buzz, &keys, sr)
    }

    /// The source through the ten bands, each as open as its key.
    fn filter(&mut self, x: f32, keys: &[f32; BANDS], sr: f32) -> f32 {
        let mut out = 0.0;
        for b in 0..BANDS {
            let lo = EDGES[b].max(80.0);
            let hi = EDGES[b + 1];
            let c = (lo * hi).sqrt();
            let q = ((hi - lo) / c).clamp(0.25, 1.4);
            let y = self.bands[b].tick(x, c, q, sr).band * q;
            out += y * keys[b];
        }
        rest(out)
    }

    /// The hiss through keys `keys` (the bat's wings, foam, rain), at `amp`.
    fn hiss(&mut self, amp: f32, keys: &[f32; BANDS], sr: f32) -> f32 {
        let x = self.noise.white() * amp;
        self.filter(x, keys, sr)
    }
}

/// How much of the katydids is heard between one's stretches of song.
const TRILL_FLOOR: f32 = 0.35;

/// The night's own sounds under the chorus: three more machines, quiet, never silent.
struct Night {
    cricket: Voder,
    trill: Voder,
    drip: Voder,
    /// the cricket's chirp's age and the wait for the next; the drip's age, the wait and its pan
    chirp: f32,
    chirp_wait: f32,
    /// this chirp's pulses and their rate; the chirps left in this bout of them
    pulses: f32,
    rate: f32,
    bout: u32,
    /// the katydid's beat (its phase, so its rate can wander) and its own bouts: on or off, and for how long
    beat: f32,
    trill_on: bool,
    trill_wait: f32,
    trill_gain: f32,
    drop: f32,
    drop_wait: f32,
    drop_pan: f32,
    drop_f: f32,
    t: f32,
}

impl Night {
    fn new() -> Night {
        Night {
            cricket: Voder::new(301),
            trill: Voder::new(302),
            drip: Voder::new(303),
            chirp: 10.0,
            chirp_wait: 0.3,
            pulses: 4.0,
            rate: 30.0,
            bout: 6,
            beat: 0.0,
            trill_on: true,
            trill_wait: 3.0,
            trill_gain: 0.0,
            drop: 10.0,
            drop_wait: 1.2,
            drop_pan: 0.3,
            drop_f: 1400.0,
            t: 0.0,
        }
    }

    const CRICKET_KEYS: [f32; BANDS] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.35, 1.0, 0.2];
    const TRILL_KEYS: [f32; BANDS] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.6, 1.0];
    const DRIP_KEYS: [f32; BANDS] = [0.0, 0.0, 0.0, 0.3, 1.0, 0.8, 0.3, 0.1, 0.0, 0.0];

    /// One sample of the night: (left, right).
    fn tick(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        self.t = (self.t + dt) % 1000.0;
        // the cricket, off to the left: chirps of two to five pulses, each 12 ms, about 30 a second, in
        // bouts of a few chirps at an uneven pace, then a rest (a live animal, never a metronome)
        self.chirp += dt;
        self.chirp_wait -= dt;
        if self.chirp_wait <= 0.0 {
            let n = &mut self.cricket.noise;
            self.chirp = 0.0;
            self.pulses = (2.0 + 4.0 * n.uniform()).floor();
            self.rate = 26.0 + 8.0 * n.uniform();
            if self.bout == 0 {
                self.bout = 3 + (7.0 * n.uniform()) as u32;
                self.chirp_wait = 1.5 + 4.5 * n.uniform();
            } else {
                self.bout -= 1;
                self.chirp_wait = 0.38 + 0.55 * n.uniform() * n.uniform() + 0.1 * n.uniform();
            }
        }
        let pulse = self.chirp % (1.0 / self.rate);
        let on = self.chirp < self.pulses / self.rate && pulse < 0.012;
        let env = if on {
            (pulse / 0.002).min(1.0) * (1.0 - pulse / 0.012)
        } else {
            0.0
        };
        self.cricket.phase = (self.cricket.phase + 4500.0 / sr) % 1.0;
        let c = self.cricket.filter(
            (1.0 - 2.0 * self.cricket.phase) * env * 0.7,
            &Night::CRICKET_KEYS,
            sr,
        );
        // the katydid, far off to the right: a hiss beating about 55 times a second, its rate wandering,
        // sung in long uneven stretches, and between them never quite gone (others farther off keep on,
        // so the night has no silent gap)
        self.trill_wait -= dt;
        if self.trill_wait <= 0.0 {
            let n = &mut self.trill.noise;
            self.trill_on = !self.trill_on;
            self.trill_wait = if self.trill_on {
                2.5 + 6.0 * n.uniform()
            } else {
                1.0 + 4.0 * n.uniform()
            };
        }
        let to = if self.trill_on { 1.0 } else { TRILL_FLOOR };
        self.trill_gain += (to - self.trill_gain) * (dt / 0.4).min(1.0);
        let wander = 55.0 + 4.0 * (TAU * 0.11 * self.t).sin() + 2.0 * (TAU * 0.037 * self.t).sin();
        self.beat = (self.beat + wander * dt) % 1.0;
        let swell = 0.65 + 0.35 * (TAU * 0.07 * self.t).sin();
        let beat = (TAU * self.beat).sin().max(0.0);
        let k = self.trill.hiss(
            0.22 * swell * beat * self.trill_gain,
            &Night::TRILL_KEYS,
            sr,
        );
        // a drip from the leaves now and then, somewhere across the water
        self.drop += dt;
        self.drop_wait -= dt;
        if self.drop_wait <= 0.0 {
            self.drop = 0.0;
            self.drop_wait = 0.9 + 3.0 * self.drip.noise.uniform();
            self.drop_pan = self.drip.noise.uniform() * 1.6 - 0.8;
            self.drop_f = 1100.0 + 900.0 * self.drip.noise.uniform();
        }
        let d = if self.drop < 0.03 {
            let a = self.drop;
            let f = self.drop_f * (1.0 - 8.0 * a);
            self.drip.phase = (self.drip.phase + f / sr) % 1.0;
            (1.0 - 2.0 * self.drip.phase) * (a / 0.001).min(1.0) * (-a / 0.008).exp() * 0.6
        } else {
            0.0
        };
        let d = self.drip.filter(d, &Night::DRIP_KEYS, sr);
        let (dl, dr) = toy_kit::voice::pan(self.drop_pan);
        (c * 0.85 + k * 0.35 + d * dl, c * 0.35 + k * 0.85 + d * dr)
    }
}

struct Voders {
    night: Night,
    shared: Arc<Mutex<Shared>>,
    bat: Arc<Ear>,
    rain: Arc<Ear>,
    frogs: [Voder; SLOTS],
    hiss: Voder,
    mix: [[f32; 2]; SLOTS],
    /// a foam kick's age at each frog (s), the bat's swoop's age
    kick: [f32; SLOTS],
    swoop: f32,
    t: f32,
    noise: Noise,
    hp: [f32; 2],
    lp: [f32; 2],
}

impl Voders {
    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        self.mix = s.mix;
        for i in 0..s.len {
            match s.evs[i] {
                Ev::Whine { slot } => {
                    if let Some(v) = self.frogs.get_mut(slot as usize) {
                        v.whine = 0.0;
                        v.chuck = 10.0;
                    }
                }
                Ev::Chuck { slot } => {
                    if let Some(v) = self.frogs.get_mut(slot as usize) {
                        v.chuck = 0.0;
                        v.whine = v.whine.max(0.36);
                    }
                }
                Ev::Kick { slot } => {
                    if let Some(k) = self.kick.get_mut(slot as usize) {
                        *k = 0.0;
                    }
                }
                Ev::Swoop => self.swoop = 0.0,
            }
        }
        s.len = 0;
    }

    fn noises(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let bat = self.bat.get().clamp(0.0, 1.0);
        let rain = self.rain.get().clamp(0.0, 1.0);
        // the bat's wings: a hiss through the low keys, pulsing with each beat; louder in its strike
        let beat = (TAU * 9.0 * self.t).sin().abs().powi(3);
        let sw = if self.swoop < 0.5 {
            (1.0 - self.swoop / 0.5) * 1.6
        } else {
            0.0
        };
        self.swoop = (self.swoop + dt).min(10.0);
        let wing = bat * (0.25 + 0.75 * beat) * 0.5 + sw * 0.6;
        let mut keys = [0.0f32; BANDS];
        keys[0] = 0.9;
        keys[1] = 1.0;
        keys[2] = 0.6;
        keys[3] = 0.25;
        // the rain: hiss through the upper keys, and a stop key for a drop now and then
        for (b, k) in keys.iter_mut().enumerate().skip(5) {
            *k = rain * (0.15 + 0.08 * b as f32);
        }
        let drop = if rain > 0.0 && self.noise.uniform() < rain * 0.0016 {
            0.5
        } else {
            0.0
        };
        let src = wing.max(rain * 0.25) + drop;
        let h = self.hiss.hiss(src, &keys, sr);
        // foam kicks: a short wet hiss through the middle keys, placed at the frog
        let mut l = h * 0.7;
        let mut r = h * 0.7;
        for s in 0..SLOTS {
            if self.kick[s] < 0.12 {
                let a = self.kick[s];
                let env = (1.0 - a / 0.12) * (0.4 + 0.6 * (TAU * 38.0 * a).sin().abs());
                let x = self.noise.white() * env * 0.35 * self.mix[s][0];
                let (pl, pr) = toy_kit::voice::pan(self.mix[s][1]);
                l += x * pl;
                r += x * pr;
            }
            self.kick[s] = (self.kick[s] + dt).min(10.0);
        }
        (l, r)
    }
}

impl Synth for Voders {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = rate as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = self.noises(sr);
            let (nl, nr) = self.night.tick(sr);
            l += nl;
            r += nr;
            for s in 0..SLOTS {
                let y = self.frogs[s].tick(sr) * self.mix[s][0];
                let (pl, pr) = toy_kit::voice::pan(self.mix[s][1]);
                l += y * pl;
                r += y * pr;
            }
            self.t = (self.t + 1.0 / sr) % 1000.0;
            // the machine's loudspeaker: no deep bass, the top rolled off
            let mut lr = [l, r];
            for i in 0..2 {
                self.hp[i] = rest(self.hp[i] + (lr[i] - self.hp[i]) * (TAU * 90.0 / sr));
                let x = lr[i] - self.hp[i];
                self.lp[i] = rest(self.lp[i] + (x - self.lp[i]) * (TAU * 6500.0 / sr).min(1.0));
                lr[i] = toy_kit::voice::soft(self.lp[i] * 0.9);
            }
            toy_kit::voice::put(frame, lr[0], lr[1]);
        }
    }
}
