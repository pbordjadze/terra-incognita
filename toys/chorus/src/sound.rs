//! The sound: the birds whistled through an acoustic phonograph, the machine of Kinemacolor's years, on which
//! Ludwig Koch made the first known recording of a bird's song in 1889 (a white-rumped shama). An acoustic
//! recording has no microphone: the song pressed through a horn on a diaphragm cutting the wax, so what
//! reaches you is the horn's narrow band and its resonances, the cylinder's turning (120 rpm: a faint wow and
//! a thump twice a second) and its surface (hiss and crackle). One horn, so one channel: mono.
//!
//! Every phrase is the sim's (`songs.rs`): a wild bird near the middle of the view, mine, or someone else's,
//! each a score of whistled notes gliding from pitch to pitch; mine louder, the others softer the farther
//! they are. At most [`VOICES`] at once; a crowd is a chorus, never a roar.

use crate::songs::{Note, Phrase, NOTES};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Noise, OnePole, Svf};
use toy_kit::Synth;

pub const VOICES: usize = 14;
const QUEUE: usize = 24;
/// The cylinder's turning (rev a second).
const REV: f32 = 2.0;

/// Whose bird sings: each is heard its own way through the one horn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    /// mine: loudest, nearest, dry
    Mine,
    /// someone else's: clear, a little softer, with a short bloom of room after it (as its mark blooms)
    Other,
    /// the wild birds: the bed of the chorus, darker and farther, giving way a little when people sing
    Wild,
}

#[derive(Clone, Copy)]
struct Sung {
    phrase: Phrase,
    gain: f32,
    who: Who,
}

struct Bus {
    evs: [Option<Sung>; QUEUE],
    n: usize,
}

/// What the sim tells the phonograph.
#[derive(Clone)]
pub struct Gramophone(Arc<Mutex<Bus>>);

impl Default for Gramophone {
    fn default() -> Self {
        Gramophone(Arc::new(Mutex::new(Bus {
            evs: [None; QUEUE],
            n: 0,
        })))
    }
}

impl Gramophone {
    /// A phrase to whistle now, at `gain` (0..1); mine is loudest, the others' under it, the wild under them.
    pub fn sing(&self, phrase: Phrase, gain: f32, who: Who) {
        let gain = if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mine = who == Who::Mine;
        let gain = match who {
            Who::Mine => gain.max(0.9),
            Who::Other => gain.min(0.6),
            Who::Wild => gain.min(0.45),
        };
        if let Ok(mut b) = self.0.lock() {
            let n = b.n;
            if n < QUEUE {
                b.evs[n] = Some(Sung { phrase, gain, who });
                b.n += 1;
            } else if mine {
                b.evs[QUEUE - 1] = Some(Sung { phrase, gain, who });
            }
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Horn {
            bus: self.0.clone(),
            voices: [Whistle::default(); VOICES],
            noise: Noise::new(0x5E1B_0221),
            hp: [Svf::default(), Svf::default()],
            lp: [Svf::default(); 2],
            lp_pole: OnePole(0.0),
            post: [Svf::default(); 2],
            limit: 1.0,
            room: Room::new(),
            duck: 0.0,
            res: [Svf::default(), Svf::default()],
            hiss: OnePole(0.0),
            crack: 0.0,
            crack_lp: OnePole(0.0),
            rev: 0.0,
            evs: [None; QUEUE],
        })
    }
}

#[derive(Clone, Copy)]
struct Whistle {
    on: bool,
    notes: [Note; NOTES],
    n: usize,
    at: usize,
    t: f32,
    gain: f32,
    phase: f32,
    who: Who,
    dark: OnePole,
}

impl Default for Whistle {
    fn default() -> Self {
        Whistle {
            on: false,
            notes: [Note::default(); NOTES],
            n: 0,
            at: 0,
            t: 0.0,
            gain: 0.0,
            phase: 0.0,
            who: Who::Wild,
            dark: OnePole(0.0),
        }
    }
}

impl Whistle {
    fn start(&mut self, s: &Sung) {
        self.on = s.phrase.n > 0;
        self.notes = s.phrase.notes;
        self.n = s.phrase.n.min(NOTES);
        self.at = 0;
        self.t = 0.0;
        self.gain = s.gain;
        self.who = s.who;
    }

    /// One sample of the whistle (its rasp from the noise), the pitch bent by the cylinder's wow.
    fn tick(&mut self, sr: f32, wow: f32, noise: &mut Noise) -> f32 {
        let dt = 1.0 / sr;
        self.t += dt;
        while self.at < self.n && self.t > self.notes[self.at].t0 + self.notes[self.at].dur {
            self.at += 1;
        }
        if self.at >= self.n {
            self.on = false;
            return 0.0;
        }
        let n = self.notes[self.at];
        if self.t < n.t0 {
            return 0.0;
        }
        let u = ((self.t - n.t0) / n.dur).clamp(0.0, 1.0);
        let into = self.t - n.t0;
        // a bird's note swells and dies away (a bell over it), never a flat-topped tone
        let edges = (into / 0.006).min((n.dur - into) / 0.012).clamp(0.0, 1.0);
        let swell = if n.dur > 0.06 {
            0.4 + 0.6 * (std::f32::consts::PI * u.powf(0.7)).sin()
        } else {
            1.0
        };
        let beat = if n.beat > 0.0 {
            let b = 0.5 - 0.5 * voice::sine(n.beat * into + 0.25);
            b * b
        } else {
            1.0
        };
        let glide = n.f0
            * (n.f1 / n.f0).powf(u)
            * (1.0 + n.bend * (std::f32::consts::PI * u.powf(n.skew)).sin());
        let warble = 1.0 + n.depth * voice::sine(n.wob * into);
        let hz = (glide * warble * wow).clamp(50.0, sr * 0.45);
        self.phase = (self.phase + hz * dt).fract();
        let s = voice::sine(self.phase);
        // a syrinx is not a sine: a little of the second and third harmonics, more as it sings louder
        let pure = s + 0.12 * voice::sine(2.0 * self.phase) + 0.04 * voice::sine(3.0 * self.phase);
        let tone = if n.harsh > 0.0 {
            let rasp = (3.0 * s).tanh() + 0.5 * noise.white() * (0.5 + 0.5 * s);
            pure * (1.0 - n.harsh) + rasp * n.harsh * 0.7
        } else {
            pure
        };
        let x = tone * edges * swell * beat * n.amp * self.gain;
        // the far birds' highs lost on the way to the horn; the others' a little, the wild ones' more
        match self.who {
            Who::Mine => x,
            Who::Other => self.dark.low(x, 3800.0, sr) * 1.1,
            Who::Wild => self.dark.low(x, 2200.0, sr) * 1.25,
        }
    }
}

struct Horn {
    bus: Arc<Mutex<Bus>>,
    voices: [Whistle; VOICES],
    noise: Noise,
    hp: [Svf; 2],
    lp: [Svf; 2],
    lp_pole: OnePole,
    /// the horn's band again after the reproducer's own saturation, so nothing above it is made there
    post: [Svf; 2],
    /// the limiter's gain (1 open), and the others' room
    limit: f32,
    room: Room,
    /// how far the wild birds give way while people's birds sing (0..1)
    duck: f32,
    res: [Svf; 2],
    hiss: OnePole,
    crack: f32,
    crack_lp: OnePole,
    rev: f32,
    evs: [Option<Sung>; QUEUE],
}

impl Horn {
    fn intake(&mut self) {
        if let Ok(mut b) = self.bus.try_lock() {
            let n = b.n;
            self.evs[..n].copy_from_slice(&b.evs[..n]);
            for e in &mut self.evs[n..] {
                *e = None;
            }
            b.n = 0;
        } else {
            return;
        }
        for i in 0..QUEUE {
            let Some(s) = self.evs[i].take() else {
                continue;
            };
            // a free voice, else the quietest
            let k = self.voices.iter().position(|v| !v.on).unwrap_or_else(|| {
                let mut q = 0;
                for (j, v) in self.voices.iter().enumerate() {
                    if v.gain < self.voices[q].gain {
                        q = j;
                    }
                }
                q
            });
            if !self.voices[k].on || self.voices[k].gain <= s.gain {
                self.voices[k].start(&s);
            }
        }
    }
}

impl Synth for Horn {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            48_000.0
        };
        let channels = channels.max(1);
        self.intake();
        for frame in out.chunks_mut(channels) {
            self.rev = (self.rev + REV / sr).fract();
            // the cylinder a touch off centre: the pitch swings 0.3% once a turn
            let wow = 1.0 + 0.003 * voice::sine(self.rev);
            let (mut mine, mut other, mut wild) = (0.0, 0.0, 0.0);
            for v in &mut self.voices {
                if v.on {
                    let y = v.tick(sr, wow, &mut self.noise);
                    match v.who {
                        Who::Mine => mine += y,
                        Who::Other => other += y,
                        Who::Wild => wild += y,
                    }
                }
            }
            // the wild give way a little (a third at most) while the others sing, so more people is more
            // voices heard, not more noise
            let busy = other.abs().min(0.3) / 0.3;
            let k = if busy > self.duck { 30.0 } else { 2.0 };
            self.duck += (busy - self.duck) * (k / sr);
            let x = (mine + other + self.room.tick(other) * 0.55 + wild * (1.0 - 0.33 * self.duck))
                * 0.17;
            // the horn and diaphragm: almost nothing under 200 Hz or over 4.5 kHz, and its throat's two
            // resonances in the middle, where an acoustic record's voice is
            let mut band = x;
            for f in &mut self.hp {
                band = f.tick(band, 240.0, 0.9, sr).high;
            }
            let a = self.res[0].tick(band, 950.0, 1.5, sr).band;
            let b = self.res[1].tick(band, 2300.0, 1.8, sr).band;
            let y = band * 0.45 + a * 0.75 + b * 0.6;
            // the wax: hiss, a crackle now and then, a soft thump as the cylinder comes round
            let hiss = self.hiss.low(self.noise.white(), 2400.0, sr) * 0.026;
            if self.noise.uniform() < 6.0 / sr {
                self.crack = 0.2 + 0.4 * self.noise.uniform();
            }
            self.crack *= 0.985;
            let crack = self
                .crack_lp
                .low(self.crack * self.noise.white(), 2500.0, sr);
            let thump =
                0.01 * voice::sine(self.rev * 2.0) * (-12.0 * (self.rev * 2.0).fract()).exp();
            // the reproducer plays the wax's noise through the same horn as the song: shut over 4.5 kHz, flat
            // under 4 kHz, then with the band again after the saturation about -11 dB at 6 kHz, -28 at 8 and
            // -42 at 10 (measured at 48 kHz). Chamberlin's filter can't be damped past about 1.3 this high
            // (its corner is held down to stay stable), so the steepness comes from five gentle poles.
            let mut z = y * 1.4 + hiss + crack * 0.5 + thump;
            for (f, q) in self.lp.iter_mut().zip([0.6, 1.25]) {
                z = f.tick(z, 4300.0, q, sr).low;
            }
            let z = self.lp_pole.low(z, 5000.0, sr);
            let mut s = voice::soft(z * 1.25);
            for (f, q) in self.post.iter_mut().zip([0.9, 1.25]) {
                s = f.tick(s, 4600.0, q, sr).low;
            }
            // a limiter: a gain that closes fast and opens slowly, never letting past 0.8 (-1.9 dBFS)
            let want = (0.8 / s.abs().max(1e-6)).min(1.0);
            self.limit = if want < self.limit {
                want
            } else {
                self.limit + (1.0 - self.limit) * (3.0 / sr)
            };
            let s = voice::settled(s * self.limit);
            voice::put(frame, s, s);
        }
        self.crack = voice::rest(self.crack);
        self.room.rest();
    }
}

/// The others' room: a short, soft bloom after each of their phrases (three combs and an all-pass, made once
/// with the synth), so a stranger's song is heard as a voice in a space of its own, fading as its mark fades.
struct Room {
    combs: [(Vec<f32>, usize, OnePole); 3],
    pass: (Vec<f32>, usize),
}

impl Room {
    fn new() -> Room {
        // at 48 kHz: 31, 37 and 43 ms, the all-pass 7 ms (at other rates a little longer or shorter)
        let comb = |n: usize| (vec![0.0; n], 0, OnePole(0.0));
        Room {
            combs: [comb(1489), comb(1777), comb(2063)],
            pass: (vec![0.0; 337], 0),
        }
    }

    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, i, damp) in &mut self.combs {
            let out = buf[*i];
            // highs die first in the room
            let d = damp.low(out, 2500.0, 48_000.0);
            buf[*i] = x + d * 0.72;
            *i = (*i + 1) % buf.len();
            y += out;
        }
        let (buf, i) = &mut self.pass;
        let b = buf[*i];
        let v = y / 3.0 + b * 0.5;
        buf[*i] = v;
        *i = (*i + 1) % buf.len();
        b - v * 0.5
    }

    /// No numbers too small to matter left circulating.
    fn rest(&mut self) {
        for (buf, _, d) in &mut self.combs {
            for v in buf.iter_mut() {
                *v = voice::rest(*v);
            }
            d.0 = voice::rest(d.0);
        }
        for v in self.pass.0.iter_mut() {
            *v = voice::rest(*v);
        }
    }
}
