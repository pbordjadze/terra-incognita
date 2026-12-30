//! The water's sound, modelled from how a hand makes it (on the audio thread: fixed pools, nothing
//! allocated). What the fluid dynamicists filmed (SOURCES.md): a flat slap opens a wide, shallow pocket of
//! air under the palm, a cupped slap a deeper one, a plunge a deep cavity that closes on itself, a plough
//! draws air down behind the hand; "the larger the cavity, the deeper and longer the resulting sound".
//!
//! So each stroke is made of the parts the water makes:
//! - the hand's impact on the surface: a short burst of noise through the resonance of the palm's shape
//!   (bright and hard for a flat palm, hollower cupped, soft for a plunge);
//! - the air pocket ringing as a Helmholtz resonator while its mouth closes, so its note falls as it shuts
//!   (our reading of the cavity's sound; its frequencies are ours, chosen by the pocket's size);
//! - the bubble the closing pocket pinches off, and the smaller ones round it, each ringing at its
//!   Minnaert frequency, f = (1 / 2πR) √(3κp₀/ρ) ≈ 3.3 / R Hz for R in metres, damped within a few
//!   dozen cycles, rising a little as it nears the surface;
//! - the spray: drops thrown up that fall back over the next few hundred milliseconds, each a tick on
//!   the surface and, for some, a tiny bubble's "plink".
//!
//! A stroke off the woman's pulse is the real mistake: the hand goes in at the wrong angle and holds less
//! air, so the pocket and its bubble sound thin (a dead stroke, still water); with the rule "air under the
//! hand" off, no stroke holds any.

use crate::song::Kind;
use toy_kit::voice::{rest, sine, Noise, Svf};

/// Minnaert's constant: √(3κp₀/ρ) / 2π for air in water at the surface (κ = 1.4, p₀ = 101325 Pa,
/// ρ = 1000 kg/m³), Hz·m.
pub const MINNAERT: f32 = 3.283;

/// A damped tone: a pocket or a bubble. Starts after `wait` samples; its frequency glides from `hz`
/// toward `to` at `glide` a sample (a ratio); its amplitude decays by `keep` a sample after a short rise.
#[derive(Clone, Copy, Default)]
struct Tone {
    wait: u32,
    hz: f32,
    to: f32,
    glide: f32,
    amp: f32,
    keep: f32,
    rise: f32,
    up: f32,
    phase: f32,
    /// how far the pocket's note wanders as the water round it churns (a ratio; 0 for a clean bubble)
    wob: f32,
    drift: f32,
}

impl Tone {
    fn live(&self) -> bool {
        self.amp > 1e-5
    }
    #[inline]
    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        if self.wait > 0 {
            self.wait -= 1;
            return 0.0;
        }
        self.up = (self.up + self.rise).min(1.0);
        self.hz += (self.to - self.hz) * self.glide;
        // a pocket of air in churning water is no clean pipe: its note wanders, quickly and at random
        self.drift += (n - self.drift) * 0.004;
        let hz = self.hz * (1.0 + self.wob * self.drift * 12.0);
        self.phase = (self.phase + hz / sr).fract();
        let y = sine(self.phase) * self.amp * self.up;
        self.amp = rest(self.amp * self.keep);
        y
    }
}

/// A burst of noise through a band: the hand on the surface, a drop's tick.
#[derive(Clone, Copy, Default)]
struct Burst {
    wait: u32,
    hz: f32,
    q: f32,
    amp: f32,
    keep: f32,
    f: Svf,
}

impl Burst {
    fn live(&self) -> bool {
        self.amp > 1e-5
    }
    #[inline]
    fn tick(&mut self, n: f32, sr: f32) -> f32 {
        if self.wait > 0 {
            self.wait -= 1;
            return 0.0;
        }
        let y = self.f.tick(n * self.amp, self.hz, self.q, sr).band;
        self.amp = rest(self.amp * self.keep);
        y
    }
}

const TONES: usize = 160;
const BURSTS: usize = 96;

/// Every pocket, bubble and burst sounding.
pub struct Water {
    tones: [Tone; TONES],
    bursts: [Burst; BURSTS],
    noise: Noise,
    pick: Noise,
    sr: f32,
    /// the plough: a hand drawn through the water (0 to 1), and its bubbles' clock
    plough: f32,
    plough_f: Svf,
    plough_next: f32,
}

/// How a stroke went in.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub kind: Kind,
    pub vel: f32,
    /// how much air the hand held: all of it on her pulse, some off it, almost none with the rule off,
    /// none for a pulse let go (the dead stroke)
    pub air: f32,
    /// the piece's last stroke, thrown high by all of them
    pub big: bool,
    /// a little of each woman's own hands: 0 to 1 (pitch and brightness move by it)
    pub hand: f32,
}

impl Water {
    pub fn new(sr: f32) -> Water {
        Water {
            tones: [Tone::default(); TONES],
            bursts: [Burst::default(); BURSTS],
            noise: Noise::new(0x5EA),
            pick: Noise::new(0x7A11),
            sr,
            plough: 0.0,
            plough_f: Svf::default(),
            plough_next: 0.0,
        }
    }

    pub fn set_rate(&mut self, sr: f32) {
        // what is sounding was built for the old rate: let it go
        *self = Water {
            plough: self.plough,
            ..Water::new(sr)
        };
    }

    /// The hand drawn through the water this hard (0 to 1).
    pub fn plough(&mut self, speed: f32) {
        self.plough = speed.clamp(0.0, 1.0);
    }

    fn rnd(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.pick.uniform()
    }

    fn samples(&self, s: f32) -> u32 {
        (s.max(0.0) * self.sr) as u32
    }

    /// A tone into the quietest place.
    fn tone(
        &mut self,
        wait: f32,
        hz: f32,
        to: f32,
        glide_s: f32,
        amp: f32,
        tau: f32,
    ) -> Option<usize> {
        let sr = self.sr;
        let t = Tone {
            wait: self.samples(wait),
            hz,
            to,
            glide: 1.0 - (-1.0 / (glide_s.max(1e-4) * sr)).exp(),
            amp,
            keep: (-1.0 / (tau.max(1e-4) * sr)).exp(),
            rise: 1.0 / (0.0015 * sr),
            up: 0.0,
            phase: 0.0,
            wob: 0.0,
            drift: 0.0,
        };
        let i = self
            .tones
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.amp * a.1.up.max(0.1)).total_cmp(&(b.1.amp * b.1.up.max(0.1))))
            .map(|(i, _)| i)?;
        self.tones[i] = t;
        Some(i)
    }

    /// A pocket of air: a tone whose note wanders by `wob` as the water churns round it.
    #[allow(clippy::too_many_arguments)] // a pocket is a tone and how much it wanders
    fn pocket(&mut self, wait: f32, hz: f32, to: f32, glide_s: f32, amp: f32, tau: f32, wob: f32) {
        if let Some(i) = self.tone(wait, hz, to, glide_s, amp, tau) {
            self.tones[i].wob = wob;
        }
    }

    fn burst(&mut self, wait: f32, hz: f32, q: f32, amp: f32, tau: f32) {
        let b = Burst {
            wait: self.samples(wait),
            hz,
            q,
            amp,
            keep: (-1.0 / (tau.max(1e-4) * self.sr)).exp(),
            f: Svf::default(),
        };
        if let Some(slot) = self
            .bursts
            .iter_mut()
            .min_by(|a, b| a.amp.total_cmp(&b.amp))
        {
            *slot = b;
        }
    }

    /// A bubble of radius `r` metres ringing after `wait` s.
    fn bubble(&mut self, wait: f32, r: f32, amp: f32, chirp: f32) {
        let hz = MINNAERT / r.max(2e-4);
        // radiation, thermal and viscous losses together (our reading): about 0.05 to 0.08 of a cycle's
        // energy, a little more for the smallest
        let delta = 0.045 + 0.02 * (hz / 3000.0).min(2.0);
        let tau = (1.0 / (delta * std::f32::consts::PI * hz)).max(0.004);
        let _ = self.tone(wait, hz, hz * (1.0 + chirp), tau * 1.5, amp, tau);
    }

    /// The spray of `n` drops coming down between `from` and `to` s.
    fn spray(&mut self, n: usize, from: f32, to: f32, amp: f32, plinks: f32) {
        for _ in 0..n {
            let w = self.rnd(from, to);
            let hz = self.rnd(2500.0, 6500.0);
            let a = amp * self.rnd(0.4, 1.0);
            self.burst(w, hz, 1.2, a, 0.0007);
            if self.pick.uniform() < plinks {
                let r = self.rnd(0.0009, 0.0026);
                let chirp = self.rnd(0.15, 0.6);
                self.bubble(w + 0.002, r, a * 1.4, chirp);
            }
        }
    }

    /// A stroke into the water, now (or `wait` s from now).
    pub fn strike(&mut self, s: Stroke, wait: f32) {
        // the newest on top: what still rings gives way
        for t in self.tones.iter_mut() {
            t.amp *= 0.8;
        }
        for b in self.bursts.iter_mut() {
            b.amp *= 0.85;
        }
        let v = s.vel.clamp(0.1, 1.2);
        let air = s.air.clamp(0.0, 1.0);
        // each woman's hands are her own: a little higher or lower, a little brighter
        let own = 1.0 + 0.12 * (s.hand - 0.5);
        let w = wait;
        if air < 0.01 {
            // a pulse let go (no air at all): her hands come down late and flat, a dull short thud low in
            // the water, well under a struck stroke, with no ring, no bubble and no spray
            self.burst(w, 260.0 * own, 0.8, 0.5 * v, 0.014);
            self.burst(w, 520.0 * own, 0.5, 0.18 * v, 0.006);
            return;
        }
        // the water itself thrown about: a wide band of noise under every stroke, so the pocket's note sits
        // inside a splash rather than ringing clean like a struck bar
        let body = match s.kind {
            Kind::Plunge => (600.0, 0.5),
            Kind::Slap => (1800.0, 0.7),
            Kind::Cup => (1100.0, 0.6),
            Kind::Scoop => (1400.0, 0.45),
        };
        self.burst(w, body.0 * own, 0.35, body.1 * v, 0.022);
        match s.kind {
            Kind::Plunge => {
                self.burst(w, 420.0 * own, 0.7, 0.5 * v, 0.006);
                // the deep whump of the hole closing on its air: low, felt more than heard
                self.burst(w + 0.01, 120.0 * own, 1.1, 2.4 * v * air.max(0.3), 0.035);
                self.pocket(w, 190.0 * own, 76.0 * own, 0.05, 0.6 * v * air, 0.09, 0.16);
                self.bubble(w + 0.07, 0.024 / own, 0.55 * v * air, 0.12);
                for _ in 0..5 {
                    let r = self.rnd(0.004, 0.009);
                    let d = self.rnd(0.07, 0.16);
                    self.bubble(w + d, r, 0.1 * v * air, 0.2);
                }
                self.spray(3, 0.15, 0.3, 0.05 * v, 0.3);
            }
            Kind::Slap => {
                self.burst(w, 2600.0 * own, 0.6, 1.6 * v, 0.0028);
                self.burst(w, 700.0 * own, 1.0, 0.6 * v, 0.008);
                self.pocket(
                    w,
                    820.0 * own,
                    640.0 * own,
                    0.012,
                    0.2 * v * air,
                    0.016,
                    0.12,
                );
                for _ in 0..4 {
                    let r = self.rnd(0.003, 0.006);
                    let d = self.rnd(0.015, 0.05);
                    self.bubble(w + d, r, 0.1 * v * air, 0.25);
                }
                self.spray(14, 0.14, 0.38, 0.09 * v, 0.45);
            }
            Kind::Cup => {
                self.burst(w, 1300.0 * own, 0.9, 0.9 * v, 0.0035);
                self.pocket(w, 430.0 * own, 300.0 * own, 0.02, 0.5 * v * air, 0.04, 0.15);
                self.bubble(w + 0.035, 0.011 / own, 0.35 * v * air, 0.15);
                self.spray(5, 0.12, 0.3, 0.06 * v, 0.4);
            }
            Kind::Scoop => {
                let big = if s.big { 1.5 } else { 1.0 };
                self.burst(w, 800.0 * own, 0.5, 0.45 * v, 0.02);
                self.pocket(w, 170.0 * own, 118.0 * own, 0.03, 0.3 * v * air, 0.06, 0.16);
                for _ in 0..6 {
                    let r = self.rnd(0.005, 0.015);
                    let d = self.rnd(0.0, 0.08);
                    self.bubble(w + d, r, 0.12 * v * air, 0.2);
                }
                let n = if s.big { 46 } else { 28 };
                self.spray(n, 0.22, 0.62 * big, 0.08 * v, 0.5);
            }
        }
    }

    /// The next sample.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let sr = self.sr;
        let mut y = 0.0;
        let mut noise = self.noise;
        for t in self.tones.iter_mut().filter(|t| t.live()) {
            y += t.tick(noise.white(), sr);
        }
        for b in self.bursts.iter_mut().filter(|b| b.live()) {
            y += b.tick(noise.white(), sr);
        }
        self.noise = noise;
        if self.plough > 1e-4 {
            let n = self.noise.white();
            y += self.plough_f.tick(n, 900.0, 0.6, sr).band * 0.25 * self.plough;
            // air drawn down behind the hand: bubbles as fast as it moves
            self.plough_next -= self.plough * 90.0 / sr;
            if self.plough_next <= 0.0 {
                self.plough_next = self.pick.uniform();
                let r = self.rnd(0.002, 0.008);
                self.bubble(0.0, r, 0.06 * self.plough, 0.3);
            }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bubble_rings_at_minnaerts_frequency() {
        // a bubble 1 mm across rings near 3.3 kHz; one 3 cm across near 110 Hz
        assert!((MINNAERT / 0.001 - 3283.0).abs() < 1.0);
        assert!((MINNAERT / 0.03 - 109.4).abs() < 0.5);
    }

    #[test]
    fn every_stroke_sounds_and_settles_to_silence() {
        let mut w = Water::new(48_000.0);
        for kind in [Kind::Plunge, Kind::Slap, Kind::Cup, Kind::Scoop] {
            w.strike(
                Stroke {
                    kind,
                    vel: 1.0,
                    air: 1.0,
                    big: true,
                    hand: 0.5,
                },
                0.0,
            );
        }
        let mut peak = 0f32;
        for _ in 0..4800 {
            peak = peak.max(w.tick().abs());
        }
        assert!(peak > 0.05 && peak.is_finite(), "{peak}");
        for _ in 0..48_000 * 2 {
            w.tick();
        }
        assert!(w.tick().abs() < 1e-4);
    }
}
