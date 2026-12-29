//! The sound: a picture palace's photoplayer of 1918, the piano-and-pipes instrument that played under silent
//! films, its effects pulled by the operator's chains. The flute pipes hold the sea's chord, swelling and
//! falling with the waves' cycle; the piano answers every touch: each mark drawn on the note a note of the
//! pentatonic scale, higher up the paper higher up the keys (and the same notes again when the note is uncorked
//! and its marks draw themselves); the orchestra bells for the bottle's glass when a finger finds one; the bass
//! drum and a short wash of the effects' water for the splash; the roll's barcarolle under it all (`roll.rs`); a
//! run up the keys as a friend's bottle's track draws itself; a left
//! hand's tremolo while the years run again under a switched rule.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, OnePole, Svf};
use toy_kit::Synth;

/// D minor pentatonic, from D3 (Hz).
const SCALE: [f32; 5] = [146.83, 174.61, 196.0, 220.0, 261.63];
/// The pipes' chords, and the roll's, two bars of the barcarolle each (Hz).
pub const CHORDS: [[f32; 3]; 4] = [
    [146.83, 220.0, 293.66],
    [116.54, 174.61, 293.66],
    [130.81, 196.0, 261.63],
    [110.0, 164.81, 277.18],
];

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Hit {
    #[default]
    Piano,
    Bell,
    Drum,
    Cymbal,
}

#[derive(Clone, Copy, Default)]
struct Ev {
    hz: f32,
    amp: f32,
    hit: Hit,
}

const QUEUE: usize = 32;

#[derive(Clone, Copy, Default)]
struct Shared {
    queue: [Ev; QUEUE],
    written: u32,
    /// the sea's swell (0..1), the waves' phase (0..1), the agitato (0..1)
    sea: f32,
    phase: f32,
    agitato: f32,
    /// the roll's chord now
    chord: usize,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

/// The scale's note `step` steps up from D3 (any step: octaves go on).
pub fn step_hz(step: i32) -> f32 {
    let o = step.div_euclid(5);
    SCALE[step.rem_euclid(5) as usize] * 2f32.powi(o)
}

impl Sound {
    pub fn hit(&self, hit: Hit, hz: f32, amp: f32) {
        if let Ok(mut s) = self.0.lock() {
            let i = s.written as usize % QUEUE;
            s.queue[i] = Ev { hz, amp, hit };
            s.written = s.written.wrapping_add(1);
        }
    }
    /// A piano note `step` up the scale.
    pub fn key(&self, step: i32, amp: f32) {
        self.hit(Hit::Piano, step_hz(step), amp);
    }
    pub fn set(&self, sea: f32, phase: f32, agitato: f32, chord: usize) {
        if let Ok(mut s) = self.0.lock() {
            s.sea = sea;
            s.phase = phase;
            s.agitato = agitato;
            s.chord = chord % CHORDS.len();
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Player {
            shared: self.0.clone(),
            heard: 0,
            keys: [Key::default(); KEYS],
            next: 0,
            pipes: [0.0; 9],
            swell: 0.0,
            agit: 0.0,
            trem: 0.0,
            trem_n: 0,
            noise: Noise::new(0x1918_0720),
            breath: OnePole::default(),
            drum: Drum::default(),
            cym: Cymbal::default(),
            hall: [OnePole::default(), OnePole::default()],
            t: 0.0,
            target: Shared::default(),
        })
    }
}

const KEYS: usize = 20;
const PARTIALS: usize = 4;

#[derive(Clone, Copy, Default)]
struct Key {
    hz: f32,
    amp: f32,
    age: f32,
    life: f32,
    bell: bool,
    ratio: [f32; PARTIALS],
    env: [f32; PARTIALS],
    fall: [f32; PARTIALS],
    ph: [f32; PARTIALS * 2],
    hammer: Svf,
}

impl Key {
    fn new(hz: f32, amp: f32, bell: bool, sr: f32) -> Key {
        let mut k = Key {
            hz,
            amp,
            bell,
            ..Key::default()
        };
        let low = (220.0 / hz).clamp(0.5, 2.5);
        for p in 0..PARTIALS {
            let n = (p + 1) as f32;
            let (ratio, tau, gain) = if bell {
                (
                    [1.0, 2.76, 5.40, 8.93][p],
                    [1.6, 0.9, 0.4, 0.2][p],
                    [1.0, 0.5, 0.3, 0.15][p],
                )
            } else {
                // a struck string: slightly sharp upper partials, the higher dying first
                (
                    n * (1.0 + 0.0004 * n * n).sqrt(),
                    1.4 * low / n,
                    1.0 / n.powf(1.3),
                )
            };
            k.ratio[p] = ratio;
            k.env[p] = gain * 0.5;
            k.fall[p] = (-1.0 / (tau * sr)).exp();
        }
        k.life = if bell { 6.0 } else { 4.0 * low };
        k
    }

    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        if self.amp == 0.0 {
            return 0.0;
        }
        self.age += 1.0 / sr;
        let mut s = 0.0;
        for p in 0..PARTIALS {
            self.env[p] *= self.fall[p];
            for string in 0..2 {
                let detune = if string == 0 { 1.0 } else { 1.0007 };
                let i = p * 2 + string;
                self.ph[i] = (self.ph[i] + self.hz * self.ratio[p] * detune / sr).fract();
                s += toy_kit::voice::sine(self.ph[i]) * self.env[p];
            }
        }
        // the felt hammer's knock
        let knock = if self.age < 0.012 && !self.bell {
            self.hammer.tick(n, 1800.0, 1.2, sr).band * (1.0 - self.age / 0.012)
        } else {
            0.0
        };
        if self.age > self.life {
            self.amp = 0.0;
        }
        rest((s + knock * 0.6) * self.amp)
    }
}

#[derive(Clone, Copy, Default)]
struct Drum {
    age: f32,
    amp: f32,
    ph: f32,
}

#[derive(Clone, Copy, Default)]
struct Cymbal {
    age: f32,
    amp: f32,
    hp: OnePole,
}

struct Player {
    shared: Arc<Mutex<Shared>>,
    heard: u32,
    keys: [Key; KEYS],
    next: usize,
    pipes: [f32; 9],
    swell: f32,
    agit: f32,
    trem: f32,
    trem_n: u32,
    noise: Noise,
    breath: OnePole,
    drum: Drum,
    cym: Cymbal,
    hall: [OnePole; 2],
    t: f64,
    target: Shared,
}

impl Player {
    fn strike(&mut self, e: Ev, sr: f32) {
        match e.hit {
            Hit::Piano | Hit::Bell => {
                self.keys[self.next] = Key::new(
                    e.hz.clamp(30.0, 4000.0),
                    e.amp.clamp(0.0, 1.0),
                    e.hit == Hit::Bell,
                    sr,
                );
                self.next = (self.next + 1) % KEYS;
            }
            Hit::Drum => {
                self.drum = Drum {
                    age: 0.0,
                    amp: e.amp.clamp(0.0, 1.0),
                    ph: 0.0,
                }
            }
            Hit::Cymbal => {
                self.cym.age = 0.0;
                self.cym.amp = e.amp.clamp(0.0, 1.0);
            }
        }
    }

    fn sample(&mut self, sr: f32) -> f32 {
        let n = self.noise.white();
        // the flute pipes: the bar's chord, swelling with the waves' cycle
        let bar = self.target.chord % CHORDS.len();
        let breathe = 0.6 + 0.4 * (std::f32::consts::TAU * self.target.phase).sin();
        self.swell += (self.target.sea * breathe - self.swell) * 0.00004;
        self.swell = rest(self.swell);
        let mut pipes = 0.0;
        for (i, &hz) in CHORDS[bar].iter().enumerate() {
            for (h, g) in [(1.0, 1.0), (2.0, 0.22), (3.0, 0.07)] {
                let j = i * 3 + (h as usize - 1);
                self.pipes[j] = (self.pipes[j] + hz * h / sr).fract();
                pipes += toy_kit::voice::sine(self.pipes[j]) * g;
            }
        }
        let chiff = self.breath.low(n, 600.0, sr) * 0.4;
        let pipes = (pipes * 0.09 + chiff * 0.015) * self.swell;
        // the left hand's tremolo: D2 and D3 in turn, twelve a second, while the years run again
        self.agit += (self.target.agitato - self.agit) * 0.0005;
        self.agit = rest(self.agit);
        self.trem += 12.0 / sr;
        if self.trem >= 1.0 {
            self.trem -= 1.0;
            self.trem_n = self.trem_n.wrapping_add(1);
            if self.agit > 0.05 {
                let hz = if self.trem_n.is_multiple_of(2) {
                    73.42
                } else {
                    146.83
                };
                self.strike(
                    Ev {
                        hz,
                        amp: 0.45 * self.agit,
                        hit: Hit::Piano,
                    },
                    sr,
                );
            }
        }
        let mut keys = 0.0;
        for k in &mut self.keys {
            keys += k.tick(n, sr);
        }
        // the bass drum: a felt beater on a deep skin, and the water's wash
        let mut drum = 0.0;
        if self.drum.amp > 0.0 {
            self.drum.age += 1.0 / sr;
            let hz = 46.0 + 30.0 * (-self.drum.age / 0.05).exp();
            self.drum.ph = (self.drum.ph + hz / sr).fract();
            drum =
                toy_kit::voice::sine(self.drum.ph) * (-self.drum.age / 0.35).exp() * self.drum.amp;
            if self.drum.age > 2.0 {
                self.drum.amp = 0.0;
            }
        }
        let mut cym = 0.0;
        if self.cym.amp > 0.0 {
            self.cym.age += 1.0 / sr;
            // the splash: a short wash of water, not a crash: the noise's middle, gone in under a second
            let mid = self.cym.hp.low(n, 1800.0, sr);
            cym = mid * (-self.cym.age / 0.16).exp() * self.cym.amp * 0.35;
            if self.cym.age > 1.0 {
                self.cym.amp = 0.0;
            }
        }
        rest(pipes + keys * 0.32 + drum * 0.7 + cym)
    }
}

impl Synth for Player {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if let Ok(s) = self.shared.lock() {
            self.target = *s;
        }
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let sr = rate as f32;
        while self.heard != self.target.written {
            let e = self.target.queue[self.heard as usize % QUEUE];
            // (a burst bigger than the queue: the oldest are gone)
            if self.target.written.wrapping_sub(self.heard) as usize <= QUEUE {
                self.strike(e, sr);
            }
            self.heard = self.heard.wrapping_add(1);
        }
        for f in 0..frames {
            let x = self.sample(sr);
            // the hall: a little darkening, the left and right a little apart
            let l = self.hall[0].low(x, 6500.0, sr);
            let r = self.hall[1].low(x, 5500.0, sr);
            let (l, r) = (soft(l * 1.8), soft(r * 1.8));
            if ch >= 2 {
                out[f * ch] = l;
                out[f * ch + 1] = r;
                for c in 2..ch {
                    out[f * ch + c] = 0.0;
                }
            } else {
                out[f] = 0.5 * (l + r);
            }
            self.t += 1.0 / rate;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
