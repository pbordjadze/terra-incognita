//! The instrument's sounding parts, modelled: a key, a steel lamella clamped at the bridge and free at the
//! tip, rings in the bending modes of a cantilever (Rayleigh's clamped-free bar: 1, 6.27, 17.55 and 34.39
//! times its fundamental); a thumbnail's push and release starts them from the tip, harder pushes reaching
//! the upper modes, and the nail's flick off the end is a few milliseconds of bright noise. The machachara
//! (bottle tops wired loose on the board and the gourd's rim) are each a mass that rides the board until the
//! board falls away faster than the wire pulls the top back, flies, and lands with a tick that rings its own
//! crimped steel: struck once a cycle by a loud low note, that is the buzz.

use std::f32::consts::TAU;
use toy_kit::voice::{rest, settled, Noise};

/// The cantilever's bending modes, as multiples of the fundamental.
pub const MODES: [f32; 4] = [1.0, 6.267, 17.547, 34.386];

/// One sounding mode: a phasor turned each sample, and its fall.
#[derive(Clone, Copy, Default)]
pub struct Mode {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Mode {
    fn tune(&mut self, freq: f32, tau: f32, rate: f32) {
        let w = TAU * freq / rate;
        self.cos = w.cos();
        self.sin = w.sin();
        self.decay = (-1.0 / (tau * rate)).exp();
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = settled(re);
        self.im = settled(self.im);
        self.im
    }
    /// Struck from rest at a displacement `a`: it starts as a sine (no step), on top of what still rings.
    fn strike(&mut self, a: f32, keep: f32) {
        self.re = self.re * keep + a;
        self.im *= keep;
    }
    fn energy(&self) -> f32 {
        self.re * self.re + self.im * self.im
    }
}

/// One key: its modes and the nail's flick.
#[derive(Clone, Copy, Default)]
pub struct Key {
    modes: [Mode; 4],
    /// how many of the modes are under the rate's Nyquist (with room)
    live: usize,
    flick: f32,
    flick_amp: f32,
    flick_lp: f32,
}

impl Key {
    /// Tuned to `freq` at `rate`. A key's taper and the hand forging it move its upper modes a little off the
    /// ideal bar's (`spread`, a few per cent).
    pub fn tune(&mut self, freq: f32, spread: f32, rate: f32) {
        // the low keys are long and ring for seconds; the short high ones die sooner
        let tau1 = (2.6 * (174.6 / freq).powf(0.55)).clamp(0.7, 2.8);
        let taus = [tau1, tau1 * 0.22, 0.06, 0.025];
        self.live = 0;
        for (i, m) in self.modes.iter_mut().enumerate() {
            let f = freq * MODES[i] * (1.0 + spread * i as f32);
            if f < rate * 0.42 {
                m.tune(f, taus[i], rate);
                self.live = i + 1;
            }
        }
    }

    /// Plucked with strength `vel` (0..1): the thumb stops what rang (most of it), then lets the key go.
    pub fn pluck(&mut self, vel: f32) {
        let v = vel.clamp(0.0, 1.0);
        let bright = v * v;
        let amps = [
            1.0,
            0.18 + 0.2 * bright,
            0.05 + 0.08 * bright,
            0.02 + 0.03 * bright,
        ];
        for (m, a) in self.modes.iter_mut().zip(amps).take(self.live) {
            m.strike(0.32 * v * a, 0.25);
        }
        self.flick = 1.0;
        self.flick_amp = 0.06 * v * (0.5 + v);
    }

    /// Damped by a finger resting on it.
    pub fn damp(&mut self, k: f32) {
        for m in &mut self.modes {
            m.re *= k;
            m.im *= k;
        }
    }

    #[inline]
    pub fn tick(&mut self, noise: &mut Noise, rate: f32) -> f32 {
        let mut s = 0.0;
        for m in self.modes.iter_mut().take(self.live) {
            s += m.tick();
        }
        if self.flick > 1e-4 {
            // the nail leaving the tip: a short bright scrape, falling in some 3 ms
            let n = noise.white();
            self.flick_lp += (n - self.flick_lp) * 0.55;
            s += (n - self.flick_lp) * self.flick * self.flick_amp;
            self.flick *= (-1.0 / (0.003 * rate)).exp();
        } else {
            self.flick = 0.0;
        }
        s
    }

    /// How loudly it still rings (the fundamental's amplitude).
    pub fn ring(&self) -> f32 {
        self.modes[0].energy().sqrt()
    }
}

/// One bottle top on a wire: rides the board, flies when the board drops away faster than `g`, lands with a
/// tick in its own steel's modes.
#[derive(Clone, Copy, Default)]
pub struct Cap {
    y: f32,
    vy: f32,
    flying: bool,
    g: f32,
    modes: [Mode; 3],
}

impl Cap {
    /// The `i`-th top on an instrument: each wired a little tighter or looser, each its own size.
    pub fn tune(&mut self, i: usize, rate: f32) {
        let k = 1.0 + 0.11 * (i as f32 * 1.7).sin();
        self.g = 300.0 * (1.0 + 0.25 * (i as f32 * 2.3).cos());
        for (j, (f, tau)) in [(2950.0, 0.006), (4870.0, 0.004), (7300.0, 0.0025)]
            .into_iter()
            .enumerate()
        {
            let f = (f * k * (1.0 + 0.03 * j as f32)).min(rate * 0.42);
            self.modes[j].tune(f, tau, rate);
        }
    }

    /// One sample: the board under it is at `xb`, moving at `vb`, with acceleration `ab`. Gives its tick.
    #[inline]
    pub fn tick(&mut self, xb: f32, vb: f32, ab: f32, rate: f32) -> f32 {
        let dt = 1.0 / rate;
        if !self.flying {
            self.y = xb;
            self.vy = vb;
            if ab < -self.g {
                self.flying = true;
            }
        } else {
            self.vy -= self.g * dt;
            self.y += self.vy * dt;
            if self.y <= xb {
                let hit = (vb - self.vy).max(0.0);
                self.y = xb;
                // it bounces a little, and settles once the hits are too small to lift it
                self.vy = vb + 0.25 * hit;
                if hit < 0.004 {
                    self.flying = false;
                }
                let a = (hit * 9.0).min(1.5);
                for (j, m) in self.modes.iter_mut().enumerate() {
                    m.strike(a * [1.0, 0.6, 0.35][j], 1.0);
                }
            }
            if !self.y.is_finite() || !self.vy.is_finite() {
                self.y = xb;
                self.vy = 0.0;
                self.flying = false;
            }
        }
        let mut s = 0.0;
        for m in &mut self.modes {
            s += m.tick();
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plucked_key_rings_at_its_note_and_dies_away() {
        let rate = 48_000.0;
        let mut k = Key::default();
        k.tune(220.0, 0.0, rate);
        k.pluck(0.8);
        let mut n = Noise::new(1);
        let mut zc = 0;
        let mut last = 0.0;
        let mut peak_late = 0.0f32;
        for i in 0..(rate as usize * 4) {
            let s = k.tick(&mut n, rate);
            if i > 4800 && i < 4800 + 48_000 && last <= 0.0 && s > 0.0 {
                zc += 1;
            }
            if i > rate as usize * 3 {
                peak_late = peak_late.max(s.abs());
            }
            last = s;
        }
        // about 220 upward crossings a second (the upper modes add a few)
        assert!((200..300).contains(&zc), "{zc}");
        assert!(peak_late < 0.1, "{peak_late}");
    }

    #[test]
    fn a_loud_low_note_buzzes_the_caps_and_silence_does_not() {
        let rate = 48_000.0;
        let mut c = Cap::default();
        c.tune(0, rate);
        let w = TAU * 175.0;
        let (mut ticks, mut quiet) = (0.0f32, 0.0f32);
        for i in 0..4800 {
            let t = i as f32 / rate;
            let a = 0.4;
            let s = c.tick(
                a / w * (w * t).sin(),
                a * (w * t).cos(),
                -a * w * (w * t).sin(),
                rate,
            );
            ticks += s.abs();
        }
        let mut c2 = Cap::default();
        c2.tune(0, rate);
        for _ in 0..4800 {
            quiet += c2.tick(0.0, 0.0, 0.0, rate).abs();
        }
        assert!(ticks > 0.05, "{ticks}");
        assert_eq!(quiet, 0.0);
    }
}
