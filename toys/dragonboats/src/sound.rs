//! The sound: a shadow troupe's band playing the race, heard as Berthold Laufer's wax cylinders heard Peking's
//! bands in 1901 and 1902 (`Cylinder`). The troupe's drums are the boats' drums, one each, deep for the red
//! and higher for the green, struck on every beat the race's drummers strike; the big gong calls the start
//! three times and sends them off; the crash cymbals and the gong roll at the finish and a suona plays the
//! winners in, firecrackers going off on the bank; the crowd on the banks roars as the boats near the line,
//! and shouts with a boat whose whole crew lands as one, the hull surging under them. Every village paddler's catch is a
//! splash, so a crew in time lands as one heavy slap of water and a ragged one patters.
//!
//! On a phone round the screen, the sound is only that bench's: its blade's catch (a clean bite on the drum,
//! a flat slap when it checks the boat) and the rush of its pull. The screen plays everything else, the
//! drums included, and never a phone's own stroke.
//!
//! The cylinder: one channel, as it was; the horn's few resonances and no deep bass, its band falling away
//! above about four kilohertz; the surface's hiss and crackle; and the wobble of a cylinder turning 144
//! times a minute. Our reading of acoustic recording, not measured from Laufer's cylinders.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, rest, Noise, Svf};
use toy_kit::Synth;

/// Something struck.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a boat's drum (0 red, deep; 1 green, higher)
    Drum { boat: u8, vel: f32 },
    /// a blade's catch: in time (quality near 1) bites; a check (below 0) slaps
    Splash { vel: f32, quality: f32 },
    /// the big gong
    Gong { vel: f32 },
    /// the crash cymbals
    Cymbals { vel: f32 },
    /// the suona's phrase for the winners
    Suona,
    /// a phone's own pull through the water (its length)
    Pull { len: f32 },
    /// a whole boat's strokes landing as one: the hull's surge through the water (how together, 0..1)
    Surge { vel: f32 },
    /// a bank's crowd shouting with a boat's stroke
    Shout { vel: f32, boat: u8 },
    /// a string of firecrackers going off on the bank
    Crackers,
}

const MAX_HITS: usize = 96;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// the crowd's roar, 0..1
    crowd: f32,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Shared {
            hits: Vec::with_capacity(MAX_HITS),
            crowd: 0.0,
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
    pub fn crowd(&self, v: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.crowd = v.clamp(0.0, 1.0);
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// A decaying sine (one mode of a drumhead, a gong's partial), turned as a phasor.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    d: f32,
    /// a gong's pitch bend: the rotation's slow change
    bend: f32,
}

impl Mode {
    fn set(&mut self, hz: f32, amp: f32, tau: f32, sr: f32, bend: f32) {
        let w = TAU * hz / sr;
        *self = Mode {
            re: 0.0,
            im: amp,
            c: w.cos(),
            s: w.sin(),
            d: (-1.0 / (tau * sr)).exp(),
            bend,
        };
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.d);
        self.im = rest((self.re * self.s + self.im * self.c) * self.d);
        self.re = re;
        if self.bend != 0.0 {
            // (a small turn of the rotation: the gong's pitch falls as it rings)
            let (c, s) = (self.c, self.s);
            let k = 1.0 + self.bend;
            self.s = s * k;
            self.c = (1.0 - self.s * self.s).max(0.0).sqrt() * c.signum();
        }
        self.im
    }
}

/// Up to eight modes and a burst of noise, struck together.
#[derive(Clone, Copy, Default)]
struct Struck {
    modes: [Mode; 8],
    n: usize,
    noise: f32,
    noise_tau: f32,
    t: f32,
    filt: Svf,
    hz: f32,
    q: f32,
    live: bool,
}

impl Struck {
    #[inline]
    fn tick(&mut self, white: f32, sr: f32) -> f32 {
        if !self.live {
            return 0.0;
        }
        let mut x = 0.0;
        for m in &mut self.modes[..self.n] {
            x += m.tick();
        }
        let env = self.noise * fall(self.t, self.noise_tau);
        if env > 0.0 {
            x += self.filt.tick(white * env, self.hz, self.q, sr).band;
        }
        self.t += 1.0 / sr;
        if self.t > 6.0 {
            self.live = false;
        }
        x
    }
}

/// The suona's phrase for the winners: a pentatonic climb and a held top (our own).
const PHRASE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.16, 2.0),
    (0.32, 4.0),
    (0.5, 7.0),
    (0.62, 9.0),
    (0.8, 7.0),
    (0.95, 12.0),
];

/// The cylinder's chain: horn resonances, the band, hiss, crackle, wobble.
struct Cylinder {
    horn: [Svf; 3],
    hp: Svf,
    lp: Svf,
    /// the wobble's line, made once for the highest rate (192 kHz) and used as long as the rate needs
    delay: Vec<f32>,
    n: usize,
    w: usize,
    phase: f32,
    crackle: f32,
}

impl Cylinder {
    fn new() -> Cylinder {
        Cylinder {
            horn: [Svf::default(); 3],
            hp: Svf::default(),
            lp: Svf::default(),
            delay: vec![0.0; 1924],
            n: 484,
            w: 0,
            phase: 0.0,
            crackle: 0.0,
        }
    }

    /// For a rate: how much of the line it needs (allocating nothing).
    fn rate(&mut self, sr: f32) {
        self.n = ((sr * 0.01) as usize + 4).clamp(16, self.delay.len());
        self.w %= self.n;
    }

    fn tick(&mut self, x: f32, noise: &mut Noise, sr: f32) -> f32 {
        // the wobble: read a few samples back, the distance turning with the cylinder (144 a minute)
        let n = self.n;
        self.delay[self.w] = x;
        self.phase = (self.phase + 2.4 / sr) % 1.0;
        let back = 0.004 * sr + 0.0006 * sr * (TAU * self.phase).sin();
        let r = (self.w as f32 - back).rem_euclid(n as f32);
        let i = r as usize % n;
        let f = r - r.floor();
        let y = self.delay[i] * (1.0 - f) + self.delay[(i + 1) % n] * f;
        self.w = (self.w + 1) % n;
        // the horn's band: no deep bass, three resonances, the top rolling off
        let y = self.hp.tick(y, 160.0, 0.7, sr).high;
        let h = self.horn[0].tick(y, 620.0, 2.2, sr).band * 0.9
            + self.horn[1].tick(y, 1480.0, 2.6, sr).band * 0.7
            + self.horn[2].tick(y, 2700.0, 3.0, sr).band * 0.45;
        let y = 0.55 * y + h;
        let mut y = self.lp.tick(y, 4200.0, 0.6, sr).low;
        // the wax's surface: hiss, and now and then a crackle
        let white = noise.white();
        y += white * 0.0035;
        if noise.uniform() < 6.0 / sr {
            self.crackle = 0.05 * (0.3 + noise.uniform());
        }
        y += self.crackle * white.signum();
        self.crackle = rest(self.crackle * 0.6);
        y
    }
}

pub struct Band {
    shared: Arc<Mutex<Shared>>,
    hits: Vec<Hit>,
    rate: f32,
    noise: Noise,
    voices: [Struck; 40],
    next: usize,
    cylinder: Cylinder,
    crowd: f32,
    crowd_goal: f32,
    crowd_f: [Svf; 2],
    suona: Option<f32>,
    suona_ph: f32,
    suona_f: [Svf; 2],
    pull: (f32, f32),
    pull_f: Svf,
    /// the firecrackers: how long they have been going (s; past their end, none)
    crackers: f32,
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>) -> Band {
        Band {
            shared,
            hits: Vec::with_capacity(MAX_HITS),
            rate: 48_000.0,
            noise: Noise::new(0x5EED),
            voices: [Struck::default(); 40],
            next: 0,
            cylinder: Cylinder::new(),
            crowd: 0.0,
            crowd_goal: 0.0,
            crowd_f: [Svf::default(); 2],
            suona: None,
            suona_ph: 0.0,
            suona_f: [Svf::default(); 2],
            pull: (f32::INFINITY, 0.0),
            pull_f: Svf::default(),
            crackers: f32::INFINITY,
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.shared.try_lock() {
            std::mem::swap(&mut self.hits, &mut s.hits);
            self.crowd_goal = s.crowd;
        }
        let sr = self.rate;
        for k in 0..self.hits.len() {
            let h = self.hits[k];
            self.strike(h, sr);
        }
        self.hits.clear();
    }

    fn voice(&mut self) -> &mut Struck {
        self.next = (self.next + 1) % self.voices.len();
        &mut self.voices[self.next]
    }

    fn strike(&mut self, h: Hit, sr: f32) {
        match h {
            Hit::Drum { boat, vel } => {
                // a barrel drum's head: the circular membrane's first modes (1, 1.59, 2.14, 2.30, 2.65)
                let f0 = if boat == 0 { 92.0 } else { 150.0 };
                let v = self.voice();
                *v = Struck::default();
                for (k, (r, a, tau)) in [
                    (1.0, 1.0, 0.28),
                    (1.59, 0.5, 0.16),
                    (2.14, 0.35, 0.11),
                    (2.3, 0.25, 0.09),
                    (2.65, 0.2, 0.07),
                ]
                .iter()
                .enumerate()
                {
                    v.modes[k].set(f0 * r, a * vel * 0.5, *tau, sr, 0.0);
                }
                v.n = 5;
                v.noise = 0.5 * vel;
                v.noise_tau = 0.012;
                v.hz = 1800.0;
                v.q = 1.2;
                v.live = true;
            }
            Hit::Splash { vel, quality } => {
                let v = self.voice();
                *v = Struck::default();
                let check = quality < 0.0;
                v.noise = vel * if check { 0.9 } else { 0.55 };
                v.noise_tau = if check { 0.03 } else { 0.07 };
                v.hz = if check {
                    700.0
                } else {
                    1300.0 + 500.0 * quality.max(0.0)
                };
                v.q = if check { 0.9 } else { 1.6 };
                // the blade's bite: a hollow knock
                v.modes[0].set(if check { 210.0 } else { 330.0 }, vel * 0.25, 0.04, sr, 0.0);
                v.n = 1;
                v.live = true;
            }
            Hit::Gong { vel } => {
                // the opera's big gong: its partials, its pitch falling as it rings
                let v = self.voice();
                *v = Struck::default();
                for (k, (r, a, tau)) in [
                    (1.0, 1.0, 2.2),
                    (1.47, 0.6, 1.6),
                    (2.09, 0.5, 1.2),
                    (2.76, 0.35, 0.9),
                    (3.52, 0.25, 0.6),
                    (4.4, 0.15, 0.4),
                ]
                .iter()
                .enumerate()
                {
                    v.modes[k].set(180.0 * r, a * vel * 0.28, *tau, sr, -2.0e-7);
                }
                v.n = 6;
                v.noise = 0.4 * vel;
                v.noise_tau = 0.03;
                v.hz = 900.0;
                v.q = 0.8;
                v.live = true;
            }
            Hit::Cymbals { vel } => {
                let v = self.voice();
                *v = Struck::default();
                v.noise = vel * 0.8;
                v.noise_tau = 0.6;
                v.hz = 3200.0;
                v.q = 0.5;
                v.live = true;
            }
            Hit::Suona => {
                self.suona = Some(0.0);
            }
            Hit::Pull { len } => {
                self.pull = (0.0, len.clamp(0.2, 1.0));
            }
            Hit::Surge { .. } | Hit::Shout { .. } => self.strike_room(h, sr),
            Hit::Crackers => self.crackers = 0.0,
        }
    }

    /// What the room does together, heard on the screen: a boat's strokes landing as one, its bank's shout.
    fn strike_room(&mut self, h: Hit, sr: f32) {
        match h {
            Hit::Surge { vel } => {
                // the hull thrown forward: a deep knock of wood and a heavy rush of water
                let vel = vel.clamp(0.0, 1.0);
                let v = self.voice();
                *v = Struck::default();
                v.modes[0].set(190.0, vel * 0.45, 0.12, sr, 0.0);
                v.modes[1].set(285.0, vel * 0.2, 0.08, sr, 0.0);
                v.n = 2;
                v.noise = vel * 0.9;
                v.noise_tau = 0.11;
                v.hz = 520.0;
                v.q = 0.8;
                v.live = true;
            }
            Hit::Shout { vel, boat } => {
                // a crowd's "hey": many voices, two of the vowel's formants
                let vel = vel.clamp(0.0, 1.0);
                let lift = if boat == 0 { 1.0 } else { 1.12 };
                for (hz, q, a) in [(620.0, 2.5, 1.0), (1850.0, 3.0, 0.55)] {
                    let v = self.voice();
                    *v = Struck::default();
                    v.noise = vel * a * 1.4;
                    v.noise_tau = 0.13;
                    v.hz = hz * lift;
                    v.q = q;
                    v.live = true;
                }
            }
            _ => {}
        }
    }

    fn suona(&mut self, sr: f32) -> f32 {
        let Some(t) = self.suona else { return 0.0 };
        let mut note = 0.0;
        for (at, semi) in PHRASE {
            if t >= at {
                note = semi;
            }
        }
        let end = 1.9;
        if t > end {
            self.suona = None;
            return 0.0;
        }
        // a double reed: a bright buzz, a little vibrato, its body's two formants
        let hz = 523.0 * 2f32.powf(note / 12.0) * (1.0 + 0.008 * (TAU * 5.5 * t).sin());
        self.suona_ph = (self.suona_ph + hz / sr) % 1.0;
        let saw = 2.0 * self.suona_ph - 1.0;
        let buzz = saw * saw * saw.signum();
        let env = (t / 0.03).min(1.0) * ((end - t) / 0.3).clamp(0.0, 1.0);
        let y = self.suona_f[0].tick(buzz, 1250.0, 2.0, sr).band
            + 0.6 * self.suona_f[1].tick(buzz, 2600.0, 2.5, sr).band;
        self.suona = Some(t + 1.0 / sr);
        y * env * 0.35
    }

    /// The firecrackers: sharp pops at random, thickening then thinning, for about three seconds.
    fn crackers(&mut self, sr: f32) {
        let t = self.crackers;
        if t > 3.0 {
            return;
        }
        self.crackers = t + 1.0 / sr;
        let rate = 40.0 * (t / 0.3).min(1.0) * (1.0 - t / 3.0);
        if self.noise.uniform() < rate / sr {
            let vel = 0.5 + 0.5 * self.noise.uniform();
            let v = self.voice();
            *v = Struck::default();
            v.noise = vel * 1.6;
            v.noise_tau = 0.005;
            v.hz = 2400.0;
            v.q = 0.6;
            v.modes[0].set(900.0, vel * 0.15, 0.01, sr, 0.0);
            v.n = 1;
            v.live = true;
        }
    }

    fn crowd(&mut self, white: f32, sr: f32) -> f32 {
        self.crowd += (self.crowd_goal - self.crowd) * (1.0 / (0.6 * sr));
        if self.crowd < 1e-4 {
            return 0.0;
        }
        let a = self.crowd_f[0].tick(white, 520.0, 0.9, sr).band;
        let b = self.crowd_f[1].tick(white, 1400.0, 1.4, sr).band;
        (a + 0.6 * b) * self.crowd * 0.55
    }

    fn pull(&mut self, white: f32, sr: f32) -> f32 {
        let (t, len) = self.pull;
        if t > 0.5 {
            return 0.0;
        }
        // the rush of water past the blade, falling in pitch as the stroke goes through
        let hz = 2400.0 - 3200.0 * t;
        let env = (t / 0.03).min(1.0) * (1.0 - t / 0.5);
        self.pull.0 = t + 1.0 / sr;
        self.pull_f.tick(white, hz.max(300.0), 1.3, sr).band * env * len * 0.6
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        self.cylinder.rate(self.rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if (sr - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        self.take();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        for f in 0..frames {
            self.crackers(sr);
            let white = self.noise.white();
            let mut x = 0.0;
            for v in &mut self.voices {
                x += v.tick(white, sr);
            }
            x += self.suona(sr);
            x += self.crowd(white, sr);
            x += self.pull(white, sr);
            let y = self.cylinder.tick(x * 0.36, &mut self.noise, sr);
            let y = (y * 1.2) / (1.0 + (y * 1.2).abs());
            for c in 0..ch {
                out[f * ch + c] = if c < 2 { y } else { 0.0 };
            }
        }
    }
}
