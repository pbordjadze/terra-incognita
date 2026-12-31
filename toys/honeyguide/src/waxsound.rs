//! The feast's own sound: the bird at the wax. Its bill knocking into the comb, a few dry pecks a second,
//! now and then two close together as it tugs a piece free; and between mouthfuls a soft, low run of its
//! "tya" notes, slower than the chatter it leads with. Played under the woods' bed, never instead of it:
//! the payoff must not fall quiet. Made on the audio thread from one number, how hard the bird is eating
//! (`Ears::feast`), and where it is (`Ears::feast_pan`); it holds no room of its own.

use std::f32::consts::TAU;
use toy_kit::voice::{fall, settled, Noise, Svf};

#[derive(Clone, Copy, Default)]
pub struct Wax {
    level: f32,
    /// seconds to the next peck, and the one queued close behind it (a tug)
    next_peck: f32,
    tug: f32,
    peck_t: f32,
    peck_hz: f32,
    peck_on: bool,
    body: Svf,
    /// seconds to the next murmur; the murmur's own clock, notes and tone
    next_murmur: f32,
    murmur_t: f32,
    murmur_notes: u8,
    murmur_on: bool,
    ph: f32,
}

impl Wax {
    /// One sample (mono) and where it sits; `want` is how hard the bird is eating (0..1).
    pub fn tick(&mut self, want: f32, sr: f32, noise: &mut Noise) -> f32 {
        let dt = 1.0 / sr;
        let want = if want.is_finite() {
            want.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.level += (want - self.level) * (1.0 - (-dt / 0.25).exp());
        if self.level < 1e-4 && !self.peck_on && !self.murmur_on {
            self.level = 0.0;
            self.next_peck = 0.0;
            self.next_murmur = 0.6;
            return 0.0;
        }
        self.schedule(dt, noise);
        let mut v = 0.0;
        if self.peck_on {
            v += self.peck(sr, noise);
        }
        if self.murmur_on {
            v += self.murmur(sr);
        }
        settled(v * self.level)
    }

    fn schedule(&mut self, dt: f32, noise: &mut Noise) {
        if want_more(self.level) {
            self.next_peck -= dt;
            if self.next_peck <= 0.0 {
                self.start_peck(noise);
                // a peck every 0.2-0.45 s; one in four followed hard by a tug
                self.next_peck = 0.2 + 0.25 * noise.uniform();
                if noise.uniform() < 0.25 {
                    self.tug = 0.045;
                }
            }
            if self.tug > 0.0 {
                self.tug -= dt;
                if self.tug <= 0.0 {
                    self.start_peck(noise);
                }
            }
            self.next_murmur -= dt;
            if self.next_murmur <= 0.0 && !self.murmur_on {
                self.murmur_on = true;
                self.murmur_t = 0.0;
                self.murmur_notes = 3 + (noise.uniform() * 3.0) as u8;
                self.next_murmur = 1.5 + 1.2 * noise.uniform();
            }
        }
    }

    fn start_peck(&mut self, noise: &mut Noise) {
        self.peck_on = true;
        self.peck_t = 0.0;
        self.peck_hz = 1500.0 + 1300.0 * noise.uniform();
    }

    /// A bill into soft wax: a short knock with a little tone in it, duller than wood.
    fn peck(&mut self, sr: f32, noise: &mut Noise) -> f32 {
        let t = self.peck_t;
        self.peck_t += 1.0 / sr;
        if t > 0.05 {
            self.peck_on = false;
            return 0.0;
        }
        let knock = self.body.tick(noise.white(), self.peck_hz, 0.5, sr).band * fall(t, 0.005);
        let tone = (TAU * self.peck_hz * 0.5 * t).sin() * fall(t, 0.008);
        1.6 * knock + 0.35 * tone
    }

    /// The contented run: low "tya" notes, eight a second, each a soft falling chirp.
    fn murmur(&mut self, sr: f32) -> f32 {
        let t = self.murmur_t;
        self.murmur_t += 1.0 / sr;
        let per = 0.125;
        let k = (t / per) as u8;
        if k >= self.murmur_notes {
            self.murmur_on = false;
            return 0.0;
        }
        let u = t - k as f32 * per;
        let env = (u / 0.006).min(1.0) * fall(u, 0.03);
        let hz = 2300.0 - 3500.0 * u - 90.0 * (k % 2) as f32;
        self.ph = (self.ph + hz / sr).fract();
        let tone = (TAU * self.ph).sin() + 0.25 * (2.0 * TAU * self.ph).sin();
        0.3 * tone * env
    }
}

/// Still eating enough to keep pecking (the last pecks ring out as it lifts its head).
fn want_more(level: f32) -> bool {
    level > 0.05
}
