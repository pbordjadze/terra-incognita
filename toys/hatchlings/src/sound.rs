//! The sound, in the voice of Schwizgebel's films: a piano (his son Louis plays it on several of their
//! tracks) and a string quartet (L'année du daim's, the Quatuor Ortys playing Philippe Koller), the music
//! leading and the film's own small sounds added "to add weight, corporality to the objects painted"
//! (SOURCES.md › The sound).
//!
//! - Each hatchling that reaches the water plays the next note of a pentatonic tune on the piano, a cycle
//!   of sixteen (Schwizgebel likes his cycles), each held to the beat so a rush of them is a phrase, not a
//!   cluster: Paint by Moonlight's note per fill, in his instrument.
//! - The quartet's viola and cello hold an open fifth under the night, swelling with each bow.
//! - A torch held: a violin's high harmonic, close to the bridge, trembling, as long as the light is on;
//!   the village lit: the cello rubs a semitone under the fifth.
//! - The surf is a wide brushed wash as each wave runs up, a hiss as it drains; the flippers are the dry
//!   taps of a brush's heel on a cel, as many as are rowing.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::sound::pentatonic;
use toy_kit::voice::{fall, rest};
use toy_kit::Synth;

/// The tune's root (D4) and its cycle, in pentatonic steps.
const ROOT: f32 = 293.66;
const TUNE: [i32; 16] = [0, 2, 4, 3, 2, 4, 5, 7, 6, 4, 3, 2, 1, 2, 0, -1];
/// The beat the notes keep (s): an eighth at 112 a minute.
const BEAT: f64 = 60.0 / 112.0 / 2.0;

#[derive(Default)]
struct Shared {
    notes: Vec<f32>,
    taps: Vec<(f32, f32)>,
    waves: Vec<f32>,
    touch: bool,
    torch: f32,
    torch_pitch: f32,
    lit: f32,
}

/// The toy's side: what happened this frame.
#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    /// A hatchling reached the water at `pan` (-1 left .. 1 right).
    pub fn sea(&self, pan: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.notes.len() < 12 {
                s.notes.push(pan);
            }
        }
    }
    /// Flippers rowing: `n` taps this frame, each at a pan and loudness.
    pub fn taps(&self, taps: &[(f32, f32)]) {
        if let Ok(mut s) = self.0.lock() {
            let room = 24usize.saturating_sub(s.taps.len());
            s.taps.extend(taps.iter().take(room));
        }
    }
    /// A wave began to run up the sand, this big (0..1).
    pub fn wave(&self, size: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.waves.len() < 4 {
                s.waves.push(size);
            }
        }
    }
    /// A finger came down.
    pub fn touch(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.touch = true;
        }
    }
    /// The torch's brightness (0..1) and how high on the screen it is (0 foot .. 1 horizon); the village's
    /// lights (0..1).
    pub fn lights(&self, torch: f32, height: f32, lit: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.torch = torch;
            s.torch_pitch = height;
            s.lit = lit;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            clock: 0.0,
            seed: 0x2468_ACE1,
            next_beat: 0.0,
            waiting: Vec::with_capacity(16),
            step: 0,
            keys: Vec::with_capacity(12),
            clicks: Vec::with_capacity(32),
            washes: Vec::with_capacity(6),
            quartet: Quartet::default(),
            lp: [0.0; 4],
            torch: 0.0,
            torch_pitch: 0.5,
            lit: 0.0,
        })
    }
}

/// A struck piano string: a few partials, slightly stretched, each dying at its own rate, and the felt's
/// thump.
struct Key {
    f: f32,
    t: f32,
    amp: f32,
    pan: f32,
    phase: [f32; 7],
}

struct Click {
    t: f32,
    amp: f32,
    pan: f32,
    lp: f32,
    hp: f32,
}

struct Wash {
    t: f32,
    size: f32,
    lp: f32,
    lp2: f32,
}

/// The viola and cello's fifth, the violin's harmonic, the cello's rub.
#[derive(Default)]
struct Quartet {
    phase: [f32; 4],
    bow: f32,
    trem: f32,
    noise_lp: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    clock: f64,
    seed: u32,
    next_beat: f64,
    waiting: Vec<f32>,
    step: usize,
    keys: Vec<Key>,
    clicks: Vec<Click>,
    washes: Vec<Wash>,
    quartet: Quartet,
    lp: [f32; 4],
    torch: f32,
    torch_pitch: f32,
    lit: f32,
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    fn take(&mut self) {
        // never wait on the toy here: a busy lock leaves its news for the next buffer
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        // a rush is a phrase, not a wash: a few waiting at most, the rest arrive unsung
        for p in s.notes.drain(..) {
            if self.waiting.len() < 3 {
                self.waiting.push(p);
            }
        }
        for (pan, amp) in s.taps.drain(..) {
            if self.clicks.len() < 32 {
                let delay = (self.seed % 997) as f32 / 997.0 * 0.016;
                self.seed = self
                    .seed
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223);
                self.clicks.push(Click {
                    t: -delay,
                    amp,
                    pan,
                    lp: 0.0,
                    hp: 0.0,
                });
            }
        }
        for size in s.waves.drain(..) {
            if self.washes.len() < 6 {
                self.washes.push(Wash {
                    t: 0.0,
                    size,
                    lp: 0.0,
                    lp2: 0.0,
                });
            }
        }
        let touched = std::mem::take(&mut s.touch);
        // (levels the scene eases to zero come to rest there, never in slow subnormal numbers)
        self.torch = rest(s.torch);
        self.torch_pitch = s.torch_pitch;
        self.lit = rest(s.lit);
        drop(s);
        if touched {
            // the finger's answer at once: a low key, off the beat
            self.strike(pentatonic(ROOT, -5), 0.5, 0.0);
            self.quartet.bow = 1.0;
        }
    }

    fn strike(&mut self, f: f32, amp: f32, pan: f32) {
        if self.keys.len() >= 12 {
            self.keys.remove(0);
        }
        self.keys.push(Key {
            f,
            t: 0.0,
            amp,
            pan,
            phase: [0.0; 7],
        });
    }

    /// The next note of the tune, on the beat, for each hatchling waiting.
    fn beat(&mut self) {
        if self.clock < self.next_beat {
            return;
        }
        self.next_beat = (self.clock / BEAT).floor() * BEAT + BEAT;
        if self.waiting.is_empty() {
            return;
        }
        let pan = self.waiting.remove(0);
        let deg = TUNE[self.step % TUNE.len()];
        self.step += 1;
        let amp = 0.55 + 0.1 * self.noise();
        self.strike(pentatonic(ROOT, deg), amp, pan * 0.6);
        // each four notes a breath: a beat's rest, two at the phrase's end
        if self.step.is_multiple_of(4) {
            self.next_beat += if self.step.is_multiple_of(8) {
                2.0
            } else {
                1.0
            } * BEAT;
        }
    }

    fn piano(&mut self, rate: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let dt = 1.0 / rate;
        let thump = self.noise();
        for k in self.keys.iter_mut() {
            let mut v = 0.0;
            for n in 0..7 {
                let nn = (n + 1) as f32;
                let f = k.f * nn * (1.0 + 0.0004 * nn * nn).sqrt();
                if f > rate * 0.45 {
                    break;
                }
                k.phase[n] = (k.phase[n] + f * dt).fract();
                let decay = (-k.t * (0.9 + 0.55 * nn) * (k.f / 300.0).sqrt()).exp();
                v += (k.phase[n] * TAU).sin() * decay / nn.powf(1.3);
            }
            let attack = (k.t / 0.003).min(1.0);
            v = v * attack + thump * fall(k.t, 0.004) * 0.25;
            let a = k.amp * 0.16 * v;
            l += a * (1.0 - k.pan) * 0.5;
            r += a * (1.0 + k.pan) * 0.5;
            k.t += dt;
        }
        self.keys.retain(|k| k.t < 4.5);
        (l, r)
    }

    fn quartet(&mut self, rate: f32) -> (f32, f32) {
        let dt = 1.0 / rate;
        let n = self.noise();
        let q = &mut self.quartet;
        q.bow = (q.bow - dt * 0.25).max(0.0);
        q.trem += dt;
        let bows = 0.65 + 0.35 * (self.clock as f32 * 0.21).sin() + 0.4 * q.bow;
        let vib = (self.clock as f32 * 5.3 * TAU).sin() * 0.004;
        let parts = [
            (pentatonic(ROOT, -10), 0.03 * bows, -0.4), // cello, D2... a fifth's root
            (pentatonic(ROOT, -7), 0.02 * bows, 0.4),   // viola, A2... its fifth
            (
                ROOT * 2.0 * 2f32.powf((7.0 + 5.0 * self.torch_pitch.round()) / 12.0),
                0.03 * self.torch,
                0.2,
            ), // violin, a harmonic
            (ROOT * 0.25 * 2f32.powf(1.0 / 12.0), 0.06 * self.lit, -0.2), // cello, the rub
        ];
        let (mut l, mut r) = (0.0, 0.0);
        for (i, &(f, amp, pan)) in parts.iter().enumerate() {
            if amp < 1e-4 {
                continue;
            }
            let ph = &mut q.phase[i];
            *ph = (*ph + f * (1.0 + vib) * dt).fract();
            // a bowed string: its harmonics falling off, brighter for the violin near the bridge
            let bright = if i == 2 { 0.75 } else { 0.55 };
            let mut v = 0.0;
            let mut g = 1.0;
            for n in 1..9 {
                if f * n as f32 > rate * 0.45 {
                    break;
                }
                v += (*ph * n as f32 * TAU).sin() * g;
                g *= bright;
            }
            let trem = if i >= 2 {
                0.6 + 0.4 * (q.trem * 13.0 * TAU).sin()
            } else {
                1.0
            };
            let a = v * amp * trem;
            l += a * (1.0 - pan) * 0.5;
            r += a * (1.0 + pan) * 0.5;
        }
        q.noise_lp += 0.05 * (n - q.noise_lp);
        let rosin = q.noise_lp * 0.01 * (bows + self.torch);
        (l + rosin, r + rosin)
    }

    fn surf(&mut self, rate: f32) -> (f32, f32) {
        let dt = 1.0 / rate;
        // the sea's murmur, always
        let n = self.noise();
        self.lp[0] += 0.004 * (n - self.lp[0]);
        self.lp[1] += 0.03 * (self.lp[0] - self.lp[1]);
        let (mut l, mut r) = (self.lp[0] * 0.5, self.lp[0] * 0.45);
        for w in self.washes.iter_mut() {
            let n = (self.seed >> 9) as f32 / (1u32 << 22) as f32 - 1.0;
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            // the run up: a broad brushed wash; then the drain, thinner and hissing
            let up = (w.t / 0.7).min(1.0) * (-(w.t - 0.7).max(0.0) / 1.6).exp();
            let drain = ((w.t - 1.4) / 0.6).clamp(0.0, 1.0) * (-(w.t - 2.0).max(0.0) / 1.8).exp();
            w.lp += 0.08 * (n - w.lp);
            w.lp2 += 0.5 * (n - w.lp2);
            let v = w.lp * up * 1.6 * w.size + (w.lp2 - w.lp) * drain * 0.25 * w.size;
            l += v * 0.55;
            r += v * 0.45;
            w.t += dt;
        }
        self.washes.retain(|w| w.t < 7.0);
        (l, r)
    }

    fn flippers(&mut self, rate: f32) -> (f32, f32) {
        let dt = 1.0 / rate;
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..self.clicks.len() {
            let n = self.noise();
            let c = &mut self.clicks[i];
            c.t += dt;
            if c.t < 0.0 {
                continue;
            }
            // a dry tap: a short burst, its lows taken out, a little body under it
            c.lp += 0.45 * (n - c.lp);
            c.hp += 0.06 * (c.lp - c.hp);
            let env = (-c.t / 0.0025).exp();
            let v = (c.lp - c.hp) * env * c.amp;
            l += v * (1.0 - c.pan) * 0.5;
            r += v * (1.0 + c.pan) * 0.5;
        }
        self.clicks.retain(|c| c.t < 0.03);
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let rate_f = rate as f32;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            self.beat();
            let (pl, pr) = self.piano(rate_f);
            let (ql, qr) = self.quartet(rate_f);
            let (sl, sr) = self.surf(rate_f);
            let (fl, fr) = self.flippers(rate_f);
            let l = (pl + ql + sl * 0.35 + fl) * 3.0;
            let r = (pr + qr + sr * 0.35 + fr) * 3.0;
            // a soft ceiling
            let (l, r) = (l.tanh(), r.tanh());
            if channels == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                for s in frame.iter_mut().skip(2) {
                    *s = 0.0;
                }
            }
            self.clock += 1.0 / rate;
        }
    }
}
