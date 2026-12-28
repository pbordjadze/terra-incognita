//! The sound: the Wayang Siam's own ensemble, the panjak, playing behind the dalang inside the panggung, as
//! it does for every figure that moves on the screen (music is always required for movement). Its
//! instruments as Patricia Matusky describes them: the serunai, a double-reed pipe, the one melodic voice,
//! played without a break; the drums, gedumbak (a goblet drum: "dong", "chap", "ting"), geduk (a barrel
//! drum beaten with sticks) and gendang; and the metallophones that mark time and the form, the two hanging
//! tetawak gongs (ibu low, anak high), the two small canang (their high one struck with the kesi cymbals
//! left to ring, the low one with them damped) and the dalang's pemetik, a wooden clapper at his knee that
//! cues the players and makes the sound effects of a battle.
//!
//! The fish play it: each seat's coil is its own drum rolling faster as it tightens (seat 0 the gedumbak's
//! ting, seat 1 the geduk), a leap is that drum's stroke and the serunai leaping up with it as high as the
//! fish, a stand-off is the pemetik's crack, a landing a slap of mud and, at the top of a gaping leap, the
//! low pop mudskippers make at each other. The tide brings the tempo up and the water's lap. Under it all,
//! the hiss of the kerosene pressure lamp.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, settled, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something struck, for the audio thread.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A fish sprang (seat, height 0..1).
    Leap(usize, f32),
    /// A fish came down (height).
    Land(f32),
    /// The pemetik's crack (how hard).
    Clap(f32),
    /// The low pop of a gaping male.
    Pop(usize),
    /// A beat of the count-in: the low canang with damped kesi.
    Beat,
    /// The round is on, or a round has come out: a gong (ibu the low one).
    Gong { ibu: bool, vel: f32 },
    /// The match's end: the serunai's last phrase falls to the tonic, gong under it.
    Cadence,
}

const MAX_HITS: usize = 64;

/// What the simulation tells the sound continuously.
#[derive(Default)]
pub struct Ears {
    /// each seat's coil (0..1; 0 when not coiling)
    pub coil: [Ear; 2],
    /// the tide over the flat (0..1)
    pub tide: Ear,
    /// the ensemble's level (playing a round, or the quieter practice)
    pub level: Ear,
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
        Box::new(Panjak::new(self.shared.clone(), self.ears.clone()))
    }
}

/// One ringing partial: a phasor turned each sample, decaying.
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

/// A burst of noise through a resonance: a drum's slap, a clapper, a cymbal's sizzle, water.
#[derive(Clone, Copy, Default)]
struct Burst {
    env: f32,
    decay: f32,
    hz: f32,
    q: f32,
    gain: f32,
    svf: Svf,
}

const PARTS: usize = 160;
const BURSTS: usize = 24;

/// The 7-step scale the serunai plays in (cents above its tonic): Siamese tuning divides the octave into
/// seven near-equal steps, and the Kelantan play came by way of the south of Siam.
const SCALE: [f32; 7] = [0.0, 171.4, 342.9, 514.3, 685.7, 857.1, 1028.6];
/// The tune the serunai keeps going round, in steps of the scale (one note a beat; a few long).
const TUNE: [i32; 16] = [4, 5, 4, 2, 3, 2, 0, 1, 2, 4, 5, 7, 5, 4, 2, 0];

/// The beat: sixteen strokes to one gong cycle. Each row: gedumbak (1 dong, 2 chap, 3 ting), canang
/// (1 ibu with damped kesi, 2 anak with open kesi), and the gong (1 anak, 2 ibu).
const DRUM: [u8; 16] = [1, 0, 3, 1, 0, 3, 2, 0, 1, 0, 3, 1, 0, 3, 2, 3];
const CANANG: [u8; 16] = [0, 0, 1, 0, 2, 0, 1, 0, 0, 0, 1, 0, 2, 0, 1, 0];
const GONG: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2];

/// The serunai: a double reed's buzz through the formants of its conical bore.
#[derive(Default)]
struct Serunai {
    phase: f32,
    vib: f32,
    freq: Glide,
    amp: Glide,
    /// semitones above the tune's note now (a leap's ornament), easing back
    bend: f32,
    f1: Svf,
    f2: Svf,
    body: OnePole,
}

impl Serunai {
    fn tick(&mut self, target: f32, level: f32, sr: f32) -> f32 {
        let hz = target * 2f32.powf(self.bend / 12.0);
        let f = self.freq.to(hz, Glide::rate(0.035, sr));
        let a = self.amp.to(level, Glide::rate(0.08, sr));
        self.bend = settled(self.bend * (1.0 - 2.5 / sr));
        self.vib = (self.vib + 5.3 / sr).fract();
        let fv = f * (1.0 + 0.006 * (TAU * self.vib).sin());
        self.phase = (self.phase + fv / sr).fract();
        // the reed shuts for part of each cycle: a narrow pulse, rich in odd and even partials
        let p = self.phase;
        let reed = if p < 0.32 {
            (p / 0.32 * std::f32::consts::PI).sin()
        } else {
            0.0
        } - 0.2;
        let x = self.body.low(reed, 3800.0, sr);
        let b1 = self.f1.tick(x, 1150.0, 0.35, sr).band;
        let b2 = self.f2.tick(x, 2700.0, 0.5, sr).band;
        settled((x * 0.25 + b1 * 0.9 + b2 * 0.5) * a)
    }
}

pub struct Panjak {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: [Option<Hit>; MAX_HITS],
    parts: [Partial; PARTS],
    next_part: usize,
    bursts: [Burst; BURSTS],
    next_burst: usize,
    noise: Noise,
    serunai: Serunai,
    /// the beat: where in the gong cycle, and samples to the next stroke
    step: usize,
    to_step: f32,
    /// each seat's roll: samples to its next stroke
    roll: [f32; 2],
    hiss: OnePole,
    water: OnePole,
    swell: f32,
    level: Glide,
    rate: f32,
    /// the cadence: notes still to fall
    cadence: u32,
}

impl Panjak {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Panjak {
        Panjak {
            shared,
            ears,
            pending: [None; MAX_HITS],
            parts: [Partial::default(); PARTS],
            next_part: 0,
            bursts: [Burst::default(); BURSTS],
            next_burst: 0,
            noise: Noise::new(0x5EED),
            serunai: Serunai::default(),
            step: 0,
            to_step: 0.0,
            roll: [0.0; 2],
            hiss: OnePole::default(),
            water: OnePole::default(),
            swell: 0.0,
            level: Glide::default(),
            rate: 48_000.0,
            cadence: 0,
        }
    }

    fn part(&mut self, freq: f32, amp: f32, tau: f32) {
        self.parts[self.next_part] = Partial::new(freq, amp, tau, self.rate);
        self.next_part = (self.next_part + 1) % PARTS;
    }

    fn burst(&mut self, hz: f32, q: f32, gain: f32, tau: f32) {
        self.bursts[self.next_burst] = Burst {
            env: 1.0,
            decay: (-1.0 / (tau.max(1e-3) * self.rate)).exp(),
            hz,
            q,
            gain,
            svf: Svf::default(),
        };
        self.next_burst = (self.next_burst + 1) % BURSTS;
    }

    /// The gedumbak: its "dong" (open, low), "chap" (a slap) and "ting" (a high ring by the rim).
    fn gedumbak(&mut self, stroke: u8, vel: f32) {
        match stroke {
            1 => {
                self.part(176.0, 0.5 * vel, 0.22);
                self.part(176.0 * 1.59, 0.18 * vel, 0.12);
                self.burst(400.0, 1.2, 0.25 * vel, 0.02);
            }
            2 => self.burst(1300.0, 0.9, 0.9 * vel, 0.035),
            _ => {
                self.part(523.0, 0.3 * vel, 0.14);
                self.part(523.0 * 2.13, 0.1 * vel, 0.06);
                self.burst(2600.0, 1.0, 0.15 * vel, 0.01);
            }
        }
    }

    /// The geduk, beaten with sticks: a dry thump and the stick's click.
    fn geduk(&mut self, vel: f32) {
        self.part(118.0, 0.55 * vel, 0.16);
        self.part(118.0 * 2.3, 0.15 * vel, 0.07);
        self.burst(3200.0, 1.4, 0.35 * vel, 0.008);
    }

    /// A tetawak: a big bossed gong, its partials beating against each other.
    fn gong(&mut self, ibu: bool, vel: f32) {
        let f = if ibu { 98.0 } else { 147.0 };
        for (r, a, tau) in [
            (1.0, 0.5, 3.5),
            (1.006, 0.35, 3.2),
            (2.02, 0.16, 1.6),
            (2.76, 0.1, 1.1),
            (4.1, 0.05, 0.6),
        ] {
            self.part(f * r, a * vel, tau);
        }
    }

    /// A canang (ibu low, anak high) with its kesi: damped with the low, left to ring with the high.
    fn canang(&mut self, anak: bool, vel: f32) {
        let f = if anak { 784.0 } else { 587.0 };
        self.part(f, 0.22 * vel, 0.5);
        self.part(f * 2.71, 0.07 * vel, 0.25);
        let tau = if anak { 0.35 } else { 0.05 };
        self.burst(6500.0, 0.6, 0.22 * vel, tau);
        self.burst(9000.0, 0.8, 0.12 * vel, tau * 0.7);
    }

    fn take(&mut self) {
        let mut n = 0;
        if let Ok(mut s) = self.shared.try_lock() {
            for h in s.hits.drain(..) {
                if n < MAX_HITS {
                    self.pending[n] = Some(h);
                    n += 1;
                }
            }
        }
        for k in 0..n {
            if let Some(h) = self.pending[k].take() {
                self.play(h);
            }
        }
    }

    fn play(&mut self, h: Hit) {
        match h {
            Hit::Leap(seat, height) => {
                if seat == 0 {
                    self.gedumbak(1, 0.8 + 0.6 * height);
                } else {
                    self.geduk(0.8 + 0.6 * height);
                }
                // the serunai leaps with him: up to a seventh for the highest
                self.serunai.bend = self.serunai.bend.max(3.0 + 8.0 * height);
            }
            Hit::Land(height) => {
                // a slap of wet mud
                self.burst(260.0, 1.6, 0.6 * (0.4 + height), 0.05);
                self.part(70.0, 0.25 * (0.4 + height), 0.07);
            }
            Hit::Clap(vel) => {
                self.burst(950.0, 0.25, 1.4 * vel, 0.03);
                self.burst(2300.0, 0.35, 0.9 * vel, 0.02);
                self.part(950.0, 0.15 * vel, 0.04);
            }
            Hit::Pop(seat) => {
                // a few rapidly damped cycles, below 100 Hz
                let f = if seat == 0 { 72.0 } else { 86.0 };
                self.part(f, 0.7, 0.025);
            }
            Hit::Beat => self.canang(false, 1.2),
            Hit::Gong { ibu, vel } => self.gong(ibu, vel),
            Hit::Cadence => {
                self.cadence = 4;
                self.gong(true, 1.2);
            }
        }
    }

    /// The ensemble's next stroke in the gong cycle.
    fn beat(&mut self, level: f32) {
        let k = self.step % 16;
        if DRUM[k] > 0 {
            self.gedumbak(DRUM[k], 0.5 * level);
        }
        match CANANG[k] {
            1 => self.canang(false, 0.55 * level),
            2 => self.canang(true, 0.55 * level),
            _ => {}
        }
        match GONG[k] {
            1 => self.gong(false, 0.45 * level),
            2 => self.gong(true, 0.55 * level),
            _ => {}
        }
        if self.cadence > 0 && k % 2 == 1 {
            self.cadence -= 1;
        }
        self.step = (self.step + 1) % 64;
    }

    /// Each seat's roll while it coils: its drum, faster as the coil tightens.
    fn rolls(&mut self) {
        for i in 0..2 {
            let c = self.ears.coil[i].get().clamp(0.0, 1.0);
            if c <= 0.0 {
                self.roll[i] = 0.0;
                continue;
            }
            self.roll[i] -= 1.0;
            if self.roll[i] <= 0.0 {
                let per = self.rate / (5.0 + 14.0 * c);
                self.roll[i] = per;
                if i == 0 {
                    self.gedumbak(3, 0.35 + 0.5 * c);
                } else {
                    self.geduk(0.3 + 0.45 * c);
                }
            }
        }
    }

    fn sample(&mut self) -> f32 {
        let tide = self.ears.tide.get().clamp(0.0, 1.0);
        let level = self.level.to(
            self.ears.level.get().clamp(0.0, 1.0),
            Glide::rate(0.5, self.rate),
        );
        // the beat: quickening as the water comes in (the dalang cues it with the pemetik)
        let bpm = 112.0 * (1.0 + 0.45 * tide);
        self.to_step -= 1.0;
        if self.to_step <= 0.0 {
            self.to_step += self.rate * 60.0 / (bpm * 2.0);
            self.beat(level);
        }
        self.rolls();
        let mut out = 0.0;
        for p in &mut self.parts {
            if p.im != 0.0 || p.re != 0.0 {
                out += p.tick();
            }
        }
        for k in 0..BURSTS {
            let b = &mut self.bursts[k];
            if b.env > 1e-4 {
                let w = self.noise.white();
                let y = b.svf.tick(w, b.hz, b.q, self.rate).band;
                out += y * b.env * b.gain;
                b.env = rest(b.env * b.decay);
            }
        }
        // the serunai's note: the tune a note a beat, or the cadence falling to the tonic
        let k = self.step / 2 % TUNE.len();
        let deg = if self.cadence > 0 {
            self.cadence as i32 - 1
        } else {
            TUNE[k]
        };
        let oct = deg.div_euclid(7);
        let cents = SCALE[deg.rem_euclid(7) as usize] + 1200.0 * oct as f32;
        let note = 293.0 * 2f32.powf(cents / 1200.0);
        out += self
            .serunai
            .tick(note, 0.16 * (0.35 + 0.65 * level), self.rate);
        // the pressure lamp's hiss and, as the tide comes in, the water at the flat's edge
        let w = self.noise.white();
        let hiss = w - self.hiss.low(w, 2500.0, self.rate);
        out += hiss * 0.006;
        self.swell = (self.swell + 0.11 / self.rate).fract();
        let lap = self.water.low(self.noise.white(), 380.0, self.rate);
        out += lap * tide * (0.2 + 0.14 * (TAU * self.swell).sin());
        settled(out * 0.55)
    }
}

impl Synth for Panjak {
    fn prepare(&mut self, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
        // (what was ringing at the old rate is let go: its turning was for that rate)
        self.parts = [Partial::default(); PARTS];
        self.bursts = [Burst::default(); BURSTS];
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            self.prepare(rate);
        }
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let s = toy_kit::voice::soft(self.sample() * 1.3) * 0.9;
            for c in frame.iter_mut() {
                *c = s;
            }
        }
    }
}
