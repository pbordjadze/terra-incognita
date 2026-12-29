//! The sound: the tenor pan itself, modelled the long way, close to the player; and the band around it in
//! the panyard (the engine room's iron and scratcher, the strumming pans, the bass) as a 1963 mono field
//! recording would carry it.
//!
//! **A pan note** is a dent of hammered steel ringing in its modes (`strike`): the lowest three tuned 1:2:3
//! (fundamental, octave, twelfth), a fourth near the double octave, and a few untuned modes above that die
//! fast. Each mode comes as a pair a fraction of a hertz apart, because a note's oval breaks the circle's
//! symmetry ("causing a mode splitting, so that modes occur in pairs", Hansen and Rossing 2005): that is the
//! pan's shimmer. The octave and twelfth are not struck directly: they grow out of the fundamental over the
//! first milliseconds, the steel's nonlinearity feeding them, and a harder blow feeds more of them and the
//! untuned modes ("impacts with increased force do not merely cause a proportionate spectral amplitude
//! increase, but rather excite additional spectral components"). The rubber tip's contact is a soft thump
//! under it. Notes whose partials meet ring along, weakly (`pan::rings_with`).
//!
//! **Timing.** Everything is "a sound at time T" in the toy's own clock: a finger's note at the touch's
//! time (so it starts in the very next block), the band's beats a little ahead, placed at their sample. The
//! synth's clock follows the frames' (`Sound::now`), slewed, never jumping under small jitter.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, Noise, Pink};
use toy_kit::Synth;

/// What to sound, and where (`x` -1 left .. 1 right).
#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// a tenor note: its frequency, how hard (0..1), whether its partials are tuned, the notes that ring
    /// along with it (a partial's frequency and its strength; zero strength: none), and whether a finger
    /// played it (the band then drops back under it, as a section does under a soloist)
    Pan {
        hz: f32,
        vel: f32,
        tuned: bool,
        along: [(f32, f32); 4],
        mine: bool,
    },
    /// a stick on the steel between notes, or a note's groove: no note, a dead clank
    Dead {
        vel: f32,
    },
    /// the band: a strumming pan's note, the bass pan's, the iron (open or damped), the scratcher
    Strum {
        hz: f32,
        vel: f32,
    },
    Bass {
        hz: f32,
        vel: f32,
    },
    Iron {
        vel: f32,
        open: bool,
    },
    Scratch {
        vel: f32,
        long: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Ev {
    /// the toy's clock, seconds
    pub t: f64,
    pub x: f32,
    pub kind: Kind,
}

const MAX_QUEUE: usize = 256;

#[derive(Default)]
struct Shared {
    queue: Vec<Ev>,
}

/// The toy's side of the sound: queue events, tell the clock.
#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    now: Arc<AtomicU64>,
    seq: Arc<AtomicU32>,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                queue: Vec::with_capacity(MAX_QUEUE),
            })),
            now: Arc::new(AtomicU64::new(0f64.to_bits())),
            seq: Arc::new(AtomicU32::new(0)),
        }
    }
}

impl Sound {
    pub fn play(&self, e: Ev) {
        if let Ok(mut s) = self.shared.lock() {
            if s.queue.len() < MAX_QUEUE {
                s.queue.push(e);
            }
        }
    }
    /// The frame's time: the synth's clock follows it.
    pub fn now(&self, t: f64) {
        self.now.store(t.to_bits(), Ordering::Relaxed);
        self.seq.fetch_add(1, Ordering::Relaxed);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voices::new(self.clone()))
    }
}

/// One mode: a phasor turned each sample, its decay, and how it grows in (0 at once .. 1 as it is fed).
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
    /// the growth's state (0..1) and its step
    g: f32,
    gk: f32,
}

impl Mode {
    fn new(hz: f32, amp: f32, tau: f32, grow: f32, rate: f32, phase: f32) -> Mode {
        let w = TAU * hz / rate;
        Mode {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
            g: if grow > 0.0 { 0.0 } else { 1.0 },
            gk: if grow > 0.0 {
                1.0 - (-1.0 / (grow * rate)).exp()
            } else {
                0.0
            },
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.g += (1.0 - self.g) * self.gk;
        self.im * self.g
    }
}

const MODES: usize = 14;

/// A sounding thing made of modes: a pan note, a band pan's, the iron.
#[derive(Clone, Copy)]
struct Voice {
    modes: [Mode; MODES],
    len: usize,
    /// left and right gains, and which bus (true: the band's tape)
    lr: (f32, f32),
    band: bool,
    /// the stick's thump: noise through a low pass, falling fast
    thump: f32,
    thump_k: f32,
    lp: f32,
    lp_k: f32,
    /// a guess of how loud it still is (for stealing)
    level: f32,
    level_k: f32,
    live: bool,
}

impl Default for Voice {
    fn default() -> Voice {
        Voice {
            modes: [Mode::default(); MODES],
            len: 0,
            lr: (0.7, 0.7),
            band: false,
            thump: 0.0,
            thump_k: 0.0,
            lp: 0.0,
            lp_k: 0.0,
            level: 0.0,
            level_k: 0.0,
            live: false,
        }
    }
}

/// A scrape of the scratcher: noise through a band, chopped by the ridges as the rod goes over them.
#[derive(Clone, Copy, Default)]
struct Scrape {
    left: f32,
    len: f32,
    vel: f32,
    ridge: f32,
    rate_hz: f32,
    bp: [f32; 2],
}

const MAX_VOICES: usize = 40;
const MAX_SCRAPES: usize = 4;

/// The band's tape: a 1963 portable recorder's band (no low end, nothing much past 7 kHz), its gentle
/// saturation, and a little hiss.
#[derive(Default)]
struct Tape {
    hp: f32,
    hp_x: f32,
    lp1: f32,
    lp2: f32,
}

struct Voices {
    sound: Sound,
    pending: Vec<Ev>,
    voices: [Voice; MAX_VOICES],
    scrapes: [Scrape; MAX_SCRAPES],
    tape: Tape,
    noise: Noise,
    pink: Pink,
    clock: f64,
    seq: u32,
    synced: bool,
    rate: f32,
    /// the mix's gain riding under a pile of notes
    ride: f32,
    /// the band's gain, dropping back under a finger's note and coming up again over a second or two
    duck: f32,
}

impl Voices {
    fn new(sound: Sound) -> Voices {
        Voices {
            sound,
            pending: Vec::with_capacity(MAX_QUEUE * 2),
            voices: [Voice::default(); MAX_VOICES],
            scrapes: [Scrape::default(); MAX_SCRAPES],
            tape: Tape::default(),
            noise: Noise::new(0x7A11_5EED),
            pink: Pink::default(),
            clock: 0.0,
            seq: u32::MAX,
            synced: false,
            rate: 0.0,
            ride: 1.0,
            duck: 1.0,
        }
    }

    /// A free voice, or the quietest of the band's or the pan's (so a finger's newest note always sounds).
    fn slot(&mut self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.live) {
            return i;
        }
        let mut best = 0;
        for (i, v) in self.voices.iter().enumerate() {
            if v.level < self.voices[best].level {
                best = i;
            }
        }
        best
    }

    fn start(&mut self, e: &Ev) {
        match e.kind {
            Kind::Pan {
                hz,
                vel,
                tuned,
                along,
                mine,
            } => {
                if mine {
                    self.duck = self.duck.min(0.5);
                }
                self.pan_note(hz, vel, tuned, e.x, false, 1.0);
                for (f, a) in along {
                    if a > 0.0 && f < 0.45 * self.rate {
                        self.along(f, a * vel, e.x);
                    }
                }
            }
            Kind::Strum { hz, vel } => self.pan_note(hz, vel, true, e.x, true, 0.55),
            Kind::Bass { hz, vel } => self.pan_note(hz, vel, true, e.x, true, 1.7),
            Kind::Dead { vel } => self.dead(vel, e.x),
            Kind::Iron { vel, open } => self.iron(vel, open, e.x),
            Kind::Scratch { vel, long } => {
                if let Some(s) = self.scrapes.iter_mut().find(|s| s.left <= 0.0) {
                    let len = if long { 0.16 } else { 0.07 } * self.rate;
                    *s = Scrape {
                        left: len,
                        len,
                        vel,
                        ridge: 0.0,
                        rate_hz: if long { 55.0 } else { 80.0 },
                        bp: [0.0; 2],
                    };
                }
            }
        }
    }

    /// A pan note's modes (`ring`: how long it rings against a tenor's, 1).
    fn pan_note(&mut self, hz: f32, vel: f32, tuned: bool, x: f32, band: bool, ring: f32) {
        let rate = self.rate;
        let vel = vel.clamp(0.05, 1.0);
        // a struck note ducks the others a little once many ring, so a storm of fingers stays clear
        let busy = self.voices.iter().filter(|v| v.live && !v.band).count();
        if !band && busy > 10 {
            for v in self.voices.iter_mut().filter(|v| v.live && !v.band) {
                for m in v.modes[..v.len].iter_mut() {
                    m.re *= 0.82;
                    m.im *= 0.82;
                }
                v.level *= 0.82;
            }
        }
        let i = self.slot();
        let mut modes = [Mode::default(); MODES];
        let mut len = 0;
        // a tenor note rings about a second and a half at C4, less as it climbs
        let tau1 = (1.5 * (262.0 / hz).powf(0.55)).clamp(0.35, 2.6) * ring;
        // ratios: tuned 1:2:3 and near 4; untuned, a sunk dome's own (a plate's modes, before the tuner)
        let ratios: [f32; 4] = if tuned {
            [1.0, 2.0, 3.0, 3.98]
        } else {
            [1.0, 1.52, 2.31, 2.93]
        };
        // how loud each comes in: harder blows feed the upper ones more (the steel's nonlinearity)
        let amps = [
            1.0,
            0.42 + 0.30 * vel,
            0.16 + 0.34 * vel,
            0.05 + 0.14 * vel * vel,
        ];
        let taus = [tau1, tau1 * 0.55, tau1 * 0.38, tau1 * 0.22];
        // the octave and twelfth grow out of the fundamental over the first milliseconds
        let grows = [0.0, 0.004, 0.007, 0.004];
        for k in 0..4 {
            let f = hz * ratios[k];
            if f > 0.45 * rate {
                break;
            }
            // each mode a pair, split by the oval: a fraction of a hertz to two, the pan's shimmer
            let split = 0.35 + 0.5 * k as f32 + self.noise.uniform() * 0.6;
            for (s, amp) in [(-0.5f32, 0.55f32), (0.5, 0.45)] {
                let ph = self.noise.white() * 3.1;
                modes[len] = Mode::new(f + s * split, amps[k] * amp, taus[k], grows[k], rate, ph);
                len += 1;
            }
        }
        // the untuned modes above: brief, there only when struck hard
        for (r, a) in [(4.71f32, 0.06f32), (5.43, 0.05), (6.37, 0.035)] {
            let f = hz * r * if tuned { 1.0 } else { 0.93 };
            if f > 0.45 * rate || len >= MODES {
                break;
            }
            let ph = self.noise.white() * 3.1;
            modes[len] = Mode::new(f, a * vel * vel * 1.6, 0.06, 0.0, rate, ph);
            len += 1;
        }
        let g = if band { 0.11 } else { 0.16 } * (0.35 + 0.65 * vel);
        for m in modes[..len].iter_mut() {
            m.re *= g;
            m.im *= g;
        }
        let (l, r) = pan(x * 0.6);
        // a rubber tip: a soft, short thump, harder blows shorter and brighter
        let contact = 0.0025 - 0.0012 * vel;
        self.voices[i] = Voice {
            modes,
            len,
            lr: (l, r),
            band,
            thump: 0.05 * vel * g / 0.16,
            thump_k: (-1.0 / (contact * rate)).exp(),
            lp: 0.0,
            lp_k: 1.0 - (-TAU * (900.0 + 1800.0 * vel) / rate).exp(),
            level: g,
            level_k: (-1.0 / (tau1 * rate)).exp(),
            live: true,
        };
    }

    /// A note ringing along with another's partial: just that one mode, fed slowly through the steel.
    fn along(&mut self, hz: f32, amp: f32, x: f32) {
        let rate = self.rate;
        let i = self.slot();
        let mut modes = [Mode::default(); MODES];
        let tau = (1.2 * (262.0 / hz).powf(0.55)).clamp(0.3, 2.0);
        modes[0] = Mode::new(hz, amp * 0.16, tau, 0.035, rate, 0.0);
        let (l, r) = pan(-x * 0.4);
        self.voices[i] = Voice {
            modes,
            len: 1,
            lr: (l, r),
            band: false,
            thump: 0.0,
            thump_k: 0.0,
            lp: 0.0,
            lp_k: 0.0,
            level: amp * 0.16,
            level_k: (-1.0 / (tau * rate)).exp(),
            live: true,
        };
    }

    /// The stick on the face between notes: no tuned mode at all, the drum's skirt and a dull clank.
    fn dead(&mut self, vel: f32, x: f32) {
        let rate = self.rate;
        let i = self.slot();
        let mut modes = [Mode::default(); MODES];
        let mut len = 0;
        for (f, a, tau) in [
            (412.0f32, 0.5f32, 0.05f32),
            (937.0, 0.35, 0.03),
            (1530.0, 0.25, 0.02),
            (2210.0, 0.15, 0.015),
        ] {
            let ph = self.noise.white() * 3.1;
            modes[len] = Mode::new(f, a * 0.12 * vel, tau, 0.0, rate, ph);
            len += 1;
        }
        let (l, r) = pan(x * 0.6);
        self.voices[i] = Voice {
            modes,
            len,
            lr: (l, r),
            band: false,
            thump: 0.09 * vel,
            thump_k: (-1.0 / (0.004 * rate)).exp(),
            lp: 0.0,
            lp_k: 1.0 - (-TAU * 1400.0 / rate).exp(),
            level: 0.05,
            level_k: (-1.0 / (0.05 * rate)).exp(),
            live: true,
        };
    }

    /// The iron: a car's brake drum struck with a steel rod, its thick ring's inharmonic modes; damped by
    /// the other hand on the off strokes.
    fn iron(&mut self, vel: f32, open: bool, x: f32) {
        let rate = self.rate;
        let i = self.slot();
        let mut modes = [Mode::default(); MODES];
        let mut len = 0;
        let ring = if open { 1.0 } else { 0.25 };
        for (f, a, tau) in [
            (1187.0f32, 0.5f32, 0.16f32),
            (2741.0, 0.65, 0.11),
            (3914.0, 0.45, 0.08),
            (5268.0, 0.3, 0.05),
            (6620.0, 0.18, 0.03),
            (8150.0, 0.1, 0.02),
        ] {
            if f > 0.45 * rate {
                break;
            }
            let ph = self.noise.white() * 3.1;
            modes[len] = Mode::new(f, a * 0.065 * vel, tau * ring, 0.0, rate, ph);
            len += 1;
        }
        let (l, r) = pan(x);
        self.voices[i] = Voice {
            modes,
            len,
            lr: (l, r),
            band: true,
            thump: 0.10 * vel,
            thump_k: (-1.0 / (0.0006 * rate)).exp(),
            lp: 0.0,
            lp_k: 1.0 - (-TAU * 6000.0 / rate).exp(),
            level: 0.03,
            level_k: (-1.0 / (0.3 * ring * rate)).exp(),
            live: true,
        };
    }

    fn sync_clock(&mut self) {
        let seq = self.sound.seq.load(Ordering::Relaxed);
        if seq != self.seq {
            self.seq = seq;
            let s = f64::from_bits(self.sound.now.load(Ordering::Relaxed));
            let err = s - self.clock;
            if !self.synced || err.abs() > 0.08 || !err.is_finite() {
                self.clock = s;
                self.synced = true;
            } else {
                // slewed: frames' jitter never moves a beat
                self.clock += err * 0.05;
            }
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.sound.shared.try_lock() {
            let room = self.pending.capacity() - self.pending.len();
            let n = s.queue.len().min(room);
            self.pending.extend(s.queue.drain(..n));
            s.queue.clear();
        }
    }
}

impl Synth for Voices {
    fn prepare(&mut self, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            self.rate = rate as f32;
            for v in self.voices.iter_mut() {
                v.live = false;
            }
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        out.fill(0.0);
        if channels == 0 || rate <= 0.0 {
            return;
        }
        self.prepare(rate);
        self.sync_clock();
        self.take();
        let frames = out.len() / channels;
        let sr = self.rate;
        let start = self.clock;
        let end = start + frames as f64 / rate;
        // what is due in this block, by its sample; what is long stale (a pause) is dropped
        self.pending.retain(|e| e.t > start - 0.5);
        self.pending
            .sort_unstable_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        let due = self.pending.iter().take_while(|e| e.t < end).count();
        let mut next = 0;
        let hp_k = (-TAU * 70.0 / sr).exp();
        let lp_k = 1.0 - (-TAU * 6500.0 / sr).exp();
        let bp_w = 2.0 * (TAU * 3200.0 / sr).sin();
        let duck_k = 1.0 - (-1.0 / (1.2 * sr)).exp();
        for f in 0..frames {
            let now = start + f as f64 / rate;
            while next < due && self.pending[next].t <= now {
                let e = self.pending[next];
                self.start(&e);
                next += 1;
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            let mut band = 0.0f32;
            for v in self.voices.iter_mut().filter(|v| v.live) {
                let mut s = 0.0;
                for m in v.modes[..v.len].iter_mut() {
                    s += m.tick();
                }
                if v.thump != 0.0 {
                    let n = self.noise.white() * v.thump;
                    v.lp += (n - v.lp) * v.lp_k;
                    s += v.lp;
                    v.thump = rest(v.thump * v.thump_k);
                }
                v.level *= v.level_k;
                if v.level < 1e-5 && v.thump == 0.0 {
                    v.live = false;
                }
                if v.band {
                    band += s * 0.5 * (v.lr.0 + v.lr.1);
                } else {
                    l += s * v.lr.0;
                    r += s * v.lr.1;
                }
            }
            for s in self.scrapes.iter_mut().filter(|s| s.left > 0.0) {
                s.left -= 1.0;
                let age = 1.0 - s.left / s.len;
                s.ridge = (s.ridge + s.rate_hz * (1.0 + 0.4 * age) / sr).fract();
                let chop = fall(s.ridge, 0.18);
                let n = self.noise.white();
                // a state-variable band round the grater's hiss
                s.bp[0] += bp_w * s.bp[1];
                s.bp[1] += bp_w * (n - s.bp[0] - 0.7 * s.bp[1]);
                s.bp = [settled(rest(s.bp[0])), settled(rest(s.bp[1]))];
                let env = (age * 8.0).min(1.0) * (1.0 - age);
                band += s.bp[1] * chop * env * s.vel * 0.05;
            }
            // the band through the tape: no lows, a soft top, a little drive and hiss
            let t = &mut self.tape;
            let y = band - t.hp_x + hp_k * t.hp;
            t.hp_x = band;
            t.hp = rest(y);
            t.lp1 += (t.hp - t.lp1) * lp_k;
            t.lp2 += (t.lp1 - t.lp2) * lp_k;
            t.lp1 = rest(t.lp1);
            t.lp2 = rest(t.lp2);
            let hiss = self.pink.tick(self.noise.white()) * 0.0012;
            self.duck += (1.0 - self.duck) * duck_k;
            let tape = ((t.lp2 * 1.8).tanh() * 0.62 + hiss) * self.duck;
            // ride the whole under a pile-up, then a last soft limit
            let peak = (l.abs().max(r.abs()) + tape.abs()).max(1e-6);
            let want = if peak * self.ride > 0.8 {
                0.8 / peak
            } else {
                1.0
            };
            self.ride += (want - self.ride) * if want < self.ride { 0.02 } else { 0.0002 };
            let g = self.ride * 1.45;
            let ol = settled((l + tape * 0.9) * g);
            let or = settled((r + tape * 0.9) * g);
            let ol = if ol.abs() > 0.9 {
                ol.signum() * (0.9 + 0.1 * (ol.abs() - 0.9).tanh())
            } else {
                ol
            };
            let or = if or.abs() > 0.9 {
                or.signum() * (0.9 + 0.1 * (or.abs() - 0.9).tanh())
            } else {
                or
            };
            put(&mut out[f * channels..(f + 1) * channels], ol, or);
        }
        self.pending.drain(..next);
        self.clock = end;
    }
}
