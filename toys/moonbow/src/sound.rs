//! The sound of a 1902 screening, behind and beside the screen.
//!
//! - The pianist at an upright: each band of colour that floods in plays the next note of "Au clair de la
//!   lune" (pentatonic), and a held finger is the sustain pedal: the notes ring while the shutter is open,
//!   and the dampers fall when it closes. Three strings a note, a little out of tune with each other, as a
//!   hall's upright is; partials a touch sharp (a stiff string's inharmonicity), the high ones dying first.
//! - The bruiteur's falls: a rain box (a canvas-covered box of dried peas, rocked on a pivot, the V&A's of
//!   about 1900) for the spray, and a wind machine (canvas rubbing a turning drum of slats, its pitch and
//!   loudness following the crank) for the roar; both thin to a trickle at low water.
//! - The projector, cranked by hand at fourteen frames a second: the claw's click each frame, unsteady.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The tune's C (Hz): the pianist plays round middle C.
const ROOT: f32 = 261.63;

#[derive(Default)]
struct Shared {
    notes: Vec<(i32, f32, f32)>,
    pedal: bool,
    flow: f32,
    thump: f32,
}

/// The toy's end: notes, the pedal, how high the river is.
#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    /// Plays pentatonic degree `degree` (0 = C) at `pan` (-1..1), `amp` 0..1.
    pub fn note(&self, degree: i32, pan: f32, amp: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.notes.len() < 16 {
                s.notes.push((degree, pan.clamp(-1.0, 1.0), amp));
            }
        }
    }
    /// The sustain pedal down (the shutter open) or up; a change thumps.
    pub fn pedal(&self, down: bool) {
        if let Ok(mut s) = self.0.lock() {
            if s.pedal != down {
                s.thump = if down { 1.0 } else { 0.6 };
            }
            s.pedal = down;
        }
    }
    /// The river, 0 low water .. 1 in flood.
    pub fn flow(&self, level: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.flow = level.clamp(0.0, 1.0);
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall {
            shared: self.0.clone(),
            keys: Vec::with_capacity(24),
            pending: Vec::with_capacity(16),
            seed: 0x5EED_1902,
            time: 0.0,
            pedal: false,
            flow: 1.0,
            thump: 0.0,
            thump_env: 0.0,
            rain: Bandpass::default(),
            rain_env: 0.0,
            wind: Bandpass::default(),
            wind_lo: 0.0,
            claw_next: 0.0,
            claw: 0.0,
            claw_bp: Bandpass::default(),
            thump_lp: 0.0,
            rate: 0.0,
        })
    }
}

/// A state-variable band-pass.
#[derive(Default, Clone, Copy)]
struct Bandpass {
    low: f32,
    band: f32,
}

impl Bandpass {
    fn run(&mut self, x: f32, freq: f32, q: f32, rate: f32) -> f32 {
        let f = 2.0 * (std::f32::consts::PI * (freq / rate).min(0.24)).sin();
        let high = x - self.low - self.band / q;
        // (fed silence, it comes to rest at zero, never in slow subnormal numbers)
        self.band = rest(self.band + f * high);
        self.low = rest(self.low + f * self.band);
        self.band
    }
}

/// One key: three strings and their partials, each partial a turning phasor (no sine a sample).
struct Key {
    pan: f32,
    age: f32,
    /// how many partials sound (at most 3 strings of `PARTIALS`); arrays, not Vecs: a key is struck on the
    /// audio thread, which never allocates
    n: usize,
    /// each string's partials: the phasor (cos, sin) and its turn a sample (cos, sin)
    phasor: [[f32; 4]; 3 * PARTIALS],
    /// each partial's level now, and the share it keeps a sample (pedal down, pedal up)
    level: [f32; 3 * PARTIALS],
    keep: [[f32; 2]; 3 * PARTIALS],
}

const PARTIALS: usize = 6;
/// A stiff string's partials run sharp: f_n = n f √(1 + B n²).
const STIFF: f32 = 0.0004;

impl Key {
    fn new(freq: f32, amp: f32, pan: f32, detune: [f32; 3], rate: f32) -> Key {
        let mut k = Key {
            pan,
            age: 0.0,
            n: 0,
            phasor: [[0.0; 4]; 3 * PARTIALS],
            level: [0.0; 3 * PARTIALS],
            keep: [[0.0; 2]; 3 * PARTIALS],
        };
        for d in detune {
            for n in 0..PARTIALS {
                let nf = (n + 1) as f32;
                let f = freq * d * nf * (1.0 + STIFF * nf * nf).sqrt();
                if f > rate * 0.45 {
                    break;
                }
                let w = std::f32::consts::TAU * f / rate;
                k.phasor[k.n] = [1.0, 0.0, w.cos(), w.sin()];
                k.level[k.n] = amp / 3.0 / nf.powf(1.1);
                // the high partials die first; the dampers stop a note in a quarter of a second
                let tau = 3.2 / (1.0 + 0.5 * nf);
                k.keep[k.n] = [(-1.0 / (tau * rate)).exp(), (-1.0 / (0.08 * rate)).exp()];
                k.n += 1;
            }
        }
        k
    }

    fn sample(&mut self, rate: f32, pedal: bool) -> f32 {
        self.age += 1.0 / rate;
        let damper = if pedal { 0 } else { 1 };
        let mut s = 0.0;
        let n = self.n;
        for ((p, l), k) in self.phasor[..n]
            .iter_mut()
            .zip(self.level[..n].iter_mut())
            .zip(&self.keep[..n])
        {
            let (c, sn) = (p[0] * p[2] - p[1] * p[3], p[0] * p[3] + p[1] * p[2]);
            p[0] = c;
            p[1] = sn;
            s += sn * *l;
            *l = rest(*l * k[damper]);
        }
        // the hammer's felt: a soft onset, and a little more of the prompt sound at first
        let attack = (self.age / 0.004).min(1.0) * (1.0 + 0.6 * (-self.age / 0.25).exp());
        s * attack
    }

    fn done(&self) -> bool {
        self.age > 9.0 || self.level[..self.n].iter().all(|&l| l < 1e-4)
    }

    /// Keeps the phasors on the unit circle (rounding drifts them over seconds).
    fn renormalise(&mut self) {
        for p in self.phasor[..self.n].iter_mut() {
            let m = (p[0] * p[0] + p[1] * p[1]).sqrt().max(1e-6);
            p[0] /= m;
            p[1] /= m;
        }
    }
}

struct Hall {
    shared: Arc<Mutex<Shared>>,
    keys: Vec<Key>,
    /// notes taken from the main thread, their room made once (the shared Vec keeps its own)
    pending: Vec<(i32, f32, f32)>,
    seed: u32,
    time: f64,
    pedal: bool,
    flow: f32,
    thump: f32,
    thump_env: f32,
    rain: Bandpass,
    rain_env: f32,
    wind: Bandpass,
    wind_lo: f32,
    claw_next: f64,
    claw: f32,
    claw_bp: Bandpass,
    thump_lp: f32,
    rate: f32,
}

impl Hall {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    fn take(&mut self) {
        if self.rate <= 0.0 {
            return;
        }
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        self.pedal = s.pedal;
        self.flow = s.flow;
        if s.thump > 0.0 {
            self.thump = s.thump;
            s.thump = 0.0;
        }
        // (appended, not taken: a taken Vec would be freed here on the audio thread)
        self.pending.append(&mut s.notes);
        drop(s);
        let mut notes = std::mem::take(&mut self.pending);
        for &(degree, pan, amp) in &notes {
            let freq = toy_kit::sound::pentatonic(ROOT, degree);
            // a hall upright: its three strings a few cents apart, each piano its own way
            let cents = |c: f32| 2f32.powf(c / 1200.0);
            let detune = [
                cents(-4.0 - 3.0 * self.rand()),
                1.0,
                cents(4.0 + 4.0 * self.rand()),
            ];
            if self.keys.len() >= 10 {
                self.keys.remove(0);
            }
            self.keys
                .push(Key::new(freq, 0.3 * amp, pan, detune, self.rate));
        }
        notes.clear();
        self.pending = notes;
    }

    /// The bruiteur's falls: rain box and wind machine, mono.
    fn falls(&mut self, rate: f32) -> f32 {
        let t = self.time as f32;
        let flow = self.flow;
        // the rain box rocked to and fro: the peas run one way, then the other
        let rock = 0.55 + 0.45 * (t * std::f32::consts::TAU / 3.7).sin().abs();
        let rate_peas = 900.0 * rock * (0.15 + 0.85 * flow);
        if self.rand() < rate_peas / rate {
            self.rain_env = self.rain_env.max(0.4 + 0.6 * self.rand());
        }
        self.rain_env = rest(self.rain_env * (-1.0 / (0.0025 * rate)).exp());
        let n = self.rand() * 2.0 - 1.0;
        let peas = self
            .rain
            .run(n * self.rain_env, 3200.0 + 900.0 * rock, 1.6, rate);
        // the wind machine: the crank's speed wanders; faster is higher and louder
        let crank = 1.1 + 0.25 * (t * 0.31).sin() + 0.12 * (t * 0.83 + 1.0).sin();
        let slats = 0.75 + 0.25 * (t * std::f32::consts::TAU * crank * 12.0).sin();
        let n = self.rand() * 2.0 - 1.0;
        let rasp = self.wind.run(n, 260.0 + 320.0 * crank, 3.0, rate) * slats;
        self.wind_lo += (n - self.wind_lo) * (90.0 / rate);
        let roar = (rasp * 0.9 + self.wind_lo * 1.4) * crank;
        (peas * 0.55 + roar * 0.32) * (0.2 + 0.8 * flow)
    }

    /// The projector's claw, fourteen a second, the crank's hand not quite even.
    fn projector(&mut self, rate: f32) -> f32 {
        if self.time >= self.claw_next {
            self.claw = 1.0;
            let jitter = (self.rand() - 0.5) * 0.008;
            self.claw_next = self.time + 1.0 / 14.0 + jitter as f64;
        }
        self.claw = rest(self.claw * (-1.0 / (0.006 * rate)).exp());
        let n = self.rand() * 2.0 - 1.0;
        self.claw_bp.run(n * self.claw, 1500.0, 2.5, rate) * 0.13
    }

    /// The pedal's wooden thump as the foot goes down or up.
    fn pedal_thump(&mut self, rate: f32) -> f32 {
        if self.thump > 0.0 {
            self.thump_env = self.thump;
            self.thump = 0.0;
        }
        self.thump_env = rest(self.thump_env * (-1.0 / (0.03 * rate)).exp());
        let n = self.rand() * 2.0 - 1.0;
        self.thump_lp = rest(self.thump_lp + (n * self.thump_env - self.thump_lp) * (400.0 / rate));
        self.thump_lp * 0.9
    }
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let r = rate as f32;
        self.rate = r;
        self.take();
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let mut l = 0.0;
            let mut rr = 0.0;
            for k in self.keys.iter_mut() {
                let s = k.sample(r, self.pedal);
                let p = (k.pan + 1.0) * 0.25 * std::f32::consts::PI;
                l += s * p.cos();
                rr += s * p.sin();
            }
            let falls = self.falls(r);
            let claw = self.projector(r);
            let thump = self.pedal_thump(r);
            // the bruiteur stage left, the projector behind, the piano under the screen
            let mono = thump + claw;
            l += falls * 0.8 + mono + claw * 0.4;
            rr += falls * 0.6 + mono;
            let l = (l * 0.72).tanh();
            let rr = (rr * 0.72).tanh();
            if channels == 1 {
                frame[0] = (l + rr) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = rr;
                for c in frame.iter_mut().skip(2) {
                    *c = 0.0;
                }
            }
            self.time += 1.0 / rate;
        }
        for k in self.keys.iter_mut() {
            k.renormalise();
        }
        self.keys.retain(|k| !k.done());
    }
}
