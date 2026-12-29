//! The flugelhorn, modelled the long way: the player's lips a valve that the breath pushes open
//! (a mass on a spring, outward-striking, after Adachi and Sato), the air through them by Bernoulli's
//! law, and the horn's bore a travelling wave that goes down the tube and comes back from the bell (a
//! digital waveguide). The lips can only buzz where the bore answers them, so the horn sounds the bore's
//! own resonances, the natural harmonic series of B-flat: 233, 350, 466, 583, 699, 932 Hz for the 2nd to
//! the 8th partial. Which one sounds is chosen as a bugler chooses it, by the lips' tension (the spring's
//! own frequency, set a little under the partial: lips that blow outward play just above their own
//! resonance). Slurring between partials while blowing is the lips changing tension mid-note.
//!
//! The bell reflects the low partials and lets the high ones out, so what we hear is what the bell does
//! not send back (the bore's wave less its lowpassed reflection), darkened by the flugelhorn's wide
//! conical bell; a harder breath opens the sound. Each partial sounds within 5 cents of its harmonic at 44.1
//! and 48 kHz (`tests`).

use std::f32::consts::TAU;
use toy_kit::voice::rest;

/// The open horn's fundamental, the pedal B-flat (Hz): concert B♭2.
pub const PEDAL: f32 = 116.54;
/// The partials the toy plays: the bugle's open notes (B♭3 F4 B♭4 D5 F5 B♭5). The 7th is left out,
/// as buglers leave it out: it sounds flat of the scale.
pub const PARTIALS: [u8; 6] = [2, 3, 4, 5, 6, 8];

/// The bore's delay line: room for its round trip at 192 kHz.
const BORE: usize = 2048;

/// The lips' own frequency for a partial, as a multiple of the pedal (just under the partial).
fn lips_for(k: f32) -> f32 {
    if k < 2.5 {
        1.5
    } else {
        k - 0.7
    }
}

pub struct Horn {
    bore: [f32; BORE],
    w: usize,
    /// the bell's reflection, a one-pole lowpass of the wave coming back
    refl: f32,
    /// the lips: opening and its velocity
    x: f32,
    v: f32,
    /// the breath now and where it is going (normalised mouth pressure)
    breath: f32,
    breath_to: f32,
    /// the lips' tension now and where it is going (multiple of the pedal)
    lips: f32,
    lips_to: f32,
    /// the darkening of the bell, its two poles
    tone: [f32; 2],
    dc: [f32; 2],
    seed: u32,
    /// seconds since the note began (for the vibrato's growing in)
    held: f32,
    vib: f32,
    /// the rate it last played at (for the tongue's seed)
    rate: f32,
    /// the tongue on the reed: seconds left of the stopped air between two notes
    tongued: f32,
    /// the sound let in after a seeded start (0..1), so the seed never clicks
    fade: f32,
}

impl Default for Horn {
    fn default() -> Horn {
        Horn {
            bore: [0.0; BORE],
            w: 0,
            refl: 0.0,
            x: 0.0,
            v: 0.0,
            breath: 0.0,
            breath_to: 0.0,
            lips: 3.3,
            lips_to: 3.3,
            tone: [0.0; 2],
            dc: [0.0; 2],
            seed: 0x1F00_D5ED,
            held: 0.0,
            vib: 0.0,
            rate: 48_000.0,
            tongued: 0.0,
            fade: 1.0,
        }
    }
}

impl Horn {
    /// Blow partial `k` at `vel` (0..1): a tongued attack if the horn was silent, a slur if it was sounding.
    pub fn blow(&mut self, k: u8, vel: f32) {
        self.lips_to = lips_for(k as f32);
        if self.breath < 0.05 {
            // a tongued start: the lips set before the air comes, and the tongue's release sends a
            // pulse down the bore that is already the note (so it speaks in a few periods, as a played
            // horn does, not in the many a blown-up oscillation would take)
            self.lips = self.lips_to;
            self.held = 0.0;
            self.seed_bore(k as f32);
        }
        self.breath_to = 0.55 + 0.75 * vel.clamp(0.0, 1.0);
    }

    fn seed_bore(&mut self, k: f32) {
        let period = self.rate / (PEDAL * k);
        let w = self.w;
        for i in 0..BORE {
            // (the newest samples are the ones read last: the pulse fades toward them)
            let age = ((w + BORE - i) % BORE) as f32 / BORE as f32;
            self.bore[i] =
                0.3 * self.bore[i] + 0.55 * (TAU * i as f32 / period).sin() * age.min(1.0);
        }
        self.fade = 0.0;
        self.x = 0.25;
        self.v = 0.0;
    }

    /// The tongue stops the air for a moment between two notes of the same partial.
    pub fn tongue(&mut self) {
        self.tongued = 0.018;
        self.held = 0.0;
    }

    /// Stop blowing: the air falls away and the bore rings down.
    pub fn stop(&mut self) {
        self.breath_to = 0.0;
    }

    /// Whether it is sounding at all.
    pub fn sounding(&self) -> bool {
        self.breath > 1e-3 || self.refl.abs() > 1e-5 || self.x.abs() > 1e-5
    }

    /// One sample at `rate`.
    #[inline]
    pub fn tick(&mut self, rate: f32) -> f32 {
        self.rate = rate;
        let dt = 1.0 / rate;
        // the breath rises in some 5 ms, falls in 40; the tongue stops it for a moment, in some 4 ms
        let (to, tau) = if self.tongued > 0.0 {
            self.tongued -= dt;
            (self.breath_to * 0.2, 0.004)
        } else if self.breath_to > self.breath {
            (self.breath_to, 0.005)
        } else {
            (self.breath_to, 0.04)
        };
        let k = 1.0 - (-dt / tau).exp();
        self.breath = rest(self.breath + (to - self.breath) * k);
        self.fade = (self.fade + dt / 0.004).min(1.0);
        // a slur: the lips change tension in some 25 ms
        self.lips += (self.lips_to - self.lips) * (1.0 - (-dt / 0.025).exp());
        self.held += dt;
        // the boatman's vibrato, a little, coming in on a held note
        self.vib = (self.vib + 5.4 * dt).fract();
        let depth = ((self.held - 0.45) / 0.6).clamp(0.0, 1.0) * 0.012;
        let wob = 1.0 + depth * (TAU * self.vib).sin();
        // breath noise: air is never steady
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let nz = ((self.seed >> 9) as f32 / 8_388_608.0) - 1.0;
        let pm = self.breath * wob * (1.0 + 0.02 * nz);

        // the bore's wave coming back from the bell (its round trip one pedal period)
        // (less the bell's reflection's own lag, so the partials sit on the harmonics)
        let a = 1.0 - (-TAU * 2600.0 * dt).exp();
        let delay = (rate / PEDAL - 0.55 * (1.0 - a) / a).min(BORE as f32 - 2.0);
        let rp = self.w as f32 + BORE as f32 - delay;
        let i0 = rp.floor();
        let fr = rp - i0;
        let i0 = i0 as usize % BORE;
        let back = self.bore[i0] * (1.0 - fr) + self.bore[(i0 + 1) % BORE] * fr;
        // the bell reflects the low part (and loses a little), lets the high part out
        self.refl = rest(self.refl + a * (back - self.refl));
        let p_minus = 0.95 * self.refl;
        let out = back - self.refl;

        // the flow through the lips: u = c·sqrt(pm - p), with p = 2p⁻ + u at the mouthpiece
        let d = (pm - 2.0 * p_minus).max(0.0);
        let c = self.x.max(0.0);
        let u = if c > 0.0 {
            let cc = c * c;
            0.5 * (-cc + (cc * cc + 4.0 * cc * d).sqrt())
        } else {
            0.0
        };
        let p = 2.0 * p_minus + u;
        // the lips: a mass on a spring pushed by the pressure across them
        let om = TAU * PEDAL * self.lips;
        let q = 10.0;
        let acc = -om / q * self.v - om * om * self.x + om * om * (pm - p);
        self.v = rest(self.v + acc * dt);
        self.x = rest(self.x + self.v * dt);
        self.bore[self.w] = rest(p_minus + u);
        self.w = (self.w + 1) % BORE;

        // the wide bell darkens it; a harder breath lets more of the top out
        let fc = 900.0 + 2400.0 * self.breath.min(1.3);
        let b = 1.0 - (-TAU * fc * dt).exp();
        self.tone[0] = rest(self.tone[0] + b * (out - self.tone[0]));
        self.tone[1] = rest(self.tone[1] + b * (self.tone[0] - self.tone[1]));
        // (the slow pressure in the mouthpiece kept out)
        let y = self.tone[1] - self.dc[0] + 0.999 * self.dc[1];
        self.dc[0] = self.tone[1];
        self.dc[1] = rest(y);
        y * 9.0 * self.fade
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pitch of a steady stretch by autocorrelation (Hz).
    /// (searched within a third of the period `near`, so a strong subharmonic peak can't fool it; the
    /// partial's own energy is checked beside it)
    fn pitch(s: &[f32], rate: f32, near: f32) -> f32 {
        let n = s.len();
        let ac = |lag: usize| (0..n - lag).map(|j| s[j] * s[j + lag]).sum::<f32>();
        let p = rate / near;
        let (mut best, mut at) = (f32::MIN, 0);
        for l in (p * 0.7) as usize..(p * 1.3) as usize {
            let c = ac(l);
            if c > best {
                best = c;
                at = l;
            }
        }
        let (a, b, c) = (ac(at - 1), ac(at), ac(at + 1));
        rate / (at as f32 + 0.5 * (a - c) / (a - 2.0 * b + c))
    }

    fn goertzel(s: &[f32], f: f32, rate: f32) -> f32 {
        let w = TAU * f / rate;
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for (i, x) in s.iter().enumerate() {
            re += x * (w * i as f32).cos();
            im += x * (w * i as f32).sin();
        }
        (re * re + im * im).sqrt()
    }

    #[test]
    fn every_partial_in_tune() {
        for rate in [44_100.0, 48_000.0] {
            for &k in &PARTIALS {
                let mut h = Horn::default();
                h.blow(k, 0.6);
                let out: Vec<f32> = (0..(rate * 0.9) as usize).map(|_| h.tick(rate)).collect();
                let s = &out[(rate * 0.6) as usize..];
                let want = PEDAL * k as f32;
                let f = pitch(s, rate, want);
                let cents = 1200.0 * (f / want).log2();
                let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                // the partial is the note, not a lower one: the energy at the octave below is small
                let below = goertzel(s, want * 0.5, rate) / goertzel(s, want, rate);
                assert!(
                    below < 0.3,
                    "partial {k} at {rate}: an octave below is {below}"
                );
                assert!(
                    cents.abs() < 5.0,
                    "partial {k} at {rate}: {f} Hz, {cents} cents"
                );
                assert!(peak > 0.05 && peak < 1.0, "partial {k}: peak {peak}");
            }
        }
    }
}

#[cfg(test)]
mod onset {
    use super::*;

    /// How soon a blown note speaks: from the blow to the first millisecond at a third of its steady level.
    fn speaks_ms(k: u8, rate: f32) -> f32 {
        let mut h = Horn::default();
        h.blow(k, 0.65);
        let out: Vec<f32> = (0..(rate * 0.5) as usize).map(|_| h.tick(rate)).collect();
        let ms = (rate / 1000.0) as usize;
        let rms = |a: usize| (out[a..a + ms].iter().map(|x| x * x).sum::<f32>() / ms as f32).sqrt();
        let steady = rms((rate * 0.4) as usize);
        (0..400)
            .find(|&i| rms(i * ms) > steady / 3.0)
            .unwrap_or(400) as f32
    }

    #[test]
    fn every_partial_speaks_at_once() {
        for &k in &PARTIALS {
            let ms = speaks_ms(k, 48_000.0);
            eprintln!("partial {k}: speaks after {ms} ms");
            assert!(ms <= 12.0, "partial {k} takes {ms} ms to speak");
        }
    }
}
