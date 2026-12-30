//! The instrument: an upright piano of a small picture house, as the pianist who played to the films had
//! one. Each note is its strings' partials (a little stretched, as a piano's stiff strings make them), two
//! strings a note a few cents apart (it is never quite in tune), struck by a felt hammer, held while the key
//! and the pedal are down and stopped by the damper after.

use std::f32::consts::TAU;

/// One partial of a string: a phasor turned each sample.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, phase: f32) -> Partial {
        let w = TAU * freq / rate;
        Partial {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self, damp: f32) -> f32 {
        let k = self.decay * damp;
        let re = (self.re * self.cos - self.im * self.sin) * k;
        self.im = (self.re * self.sin + self.im * self.cos) * k;
        self.re = re;
        self.im
    }
}

/// Partials a string carries.
const PARTS: usize = 8;
/// Notes sounding at once.
pub const VOICES: usize = 28;

struct Note {
    parts: [Partial; PARTS * 2],
    len: usize,
    /// seconds until the damper falls
    hold: f32,
    /// the damper's pull a sample once it has fallen
    damp: f32,
    /// the hammer's thump
    thump: f32,
    pan: f32,
    age: f32,
}

pub struct Piano {
    notes: Vec<Note>,
    rate: f32,
    seed: u32,
    /// the hammer's noise, filtered
    lp: f32,
}

/// The frequency of MIDI note `m` (A4 = 440 Hz).
pub fn hz(m: f32) -> f32 {
    440.0 * 2f32.powf((m - 69.0) / 12.0)
}

impl Piano {
    pub fn new() -> Piano {
        Piano {
            notes: Vec::with_capacity(VOICES),
            rate: 48_000.0,
            seed: 0x7A9E_0F13,
            lp: 0.0,
        }
    }

    pub fn set_rate(&mut self, rate: f32) {
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            self.notes.clear();
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Strikes MIDI note `m` at velocity `vel` (0..1), held `hold` seconds.
    pub fn strike(&mut self, m: f32, vel: f32, hold: f32) {
        let rate = self.rate;
        let vel = vel.clamp(0.0, 1.2);
        let f0 = hz(m);
        // a stiff string's stretch, more in the bass and treble of a small upright
        let b = 0.00035 + 0.000004 * (m - 60.0).abs().powf(1.6) * 0.1;
        // low notes ring long, high ones briefly
        let tau0 = (9.0 * (-(m - 30.0) / 28.0).exp()).clamp(0.5, 9.0);
        let mut parts = [Partial::default(); PARTS * 2];
        let mut len = 0;
        // its two strings, never quite together: an old upright's unisons
        let out = 2.5 + 3.0 * ((m * 7.31).sin() * 0.5 + 0.5);
        for cents in [-out * 0.5, out * 0.5] {
            let f = f0 * 2f32.powf(cents / 1200.0);
            for k in 1..=PARTS {
                let kf = k as f32;
                let fk = f * kf * (1.0 + b * kf * kf).sqrt();
                if fk > 0.45 * rate {
                    break;
                }
                // struck an eighth of the way along by felt: brighter the harder
                let place = (std::f32::consts::PI * kf / 7.5).sin().abs();
                let bright = (-(kf - 1.0) * (0.75 - 0.45 * vel.min(1.0))).exp();
                let amp = vel * place * bright / kf.powf(0.7) * 0.07;
                let tau = tau0 / (1.0 + 0.45 * (kf - 1.0));
                let phase = self.noise() * 3.1;
                parts[len] = Partial::new(fk, amp, tau, rate, phase);
                len += 1;
            }
        }
        let n = Note {
            parts,
            len,
            hold: hold.max(0.05),
            damp: (-1.0 / (0.12 * rate)).exp(),
            thump: 0.03 * vel,
            pan: ((m - 60.0) / 40.0).clamp(-0.6, 0.6),
            age: 0.0,
        };
        if self.notes.len() >= VOICES {
            let old = (0..self.notes.len())
                .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(n);
    }

    /// One sample, stereo.
    pub fn tick(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.rate;
        let mut l = 0.0;
        let mut r = 0.0;
        let mut thump = 0.0;
        for n in self.notes.iter_mut() {
            let damp = if n.hold > 0.0 { 1.0 } else { n.damp };
            n.hold -= dt;
            let s: f32 = n.parts[..n.len].iter_mut().map(|p| p.tick(damp)).sum();
            thump += n.thump;
            n.thump *= 0.993;
            n.age += dt;
            l += s * (0.5 - 0.4 * n.pan);
            r += s * (0.5 + 0.4 * n.pan);
        }
        if thump > 1e-5 {
            let w = self.noise();
            self.lp += (w - self.lp) * 0.08;
            l += self.lp * thump;
            r += self.lp * thump;
        }
        [l, r]
    }

    /// Forgets the notes that have died away.
    pub fn sweep(&mut self) {
        self.notes.retain(|n| {
            n.age < 0.2
                || n.parts[..n.len]
                    .iter()
                    .any(|p| p.re.abs() + p.im.abs() > 1e-5)
        });
    }
}

impl Default for Piano {
    fn default() -> Piano {
        Piano::new()
    }
}
