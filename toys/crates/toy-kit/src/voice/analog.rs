//! Voltage-controlled sound, as on the Moog and EMU modular synthesizers of the late 1960s and 1970s
//! that Dan Sandin's Image Processor was modelled on and Bob Snyder played beside it: an oscillator
//! (`Vco`), a four-pole low-pass ladder (`Ladder`), a sample-and-hold (`SampleHold`), patched by hand
//! in each toy. Facts and our readings: `docs/voices.md`.

use super::Noise;
use std::f32::consts::PI;

/// The oscillator's waves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Saw,
    Pulse(u8),
    Triangle,
}

/// A voltage-controlled oscillator: a saw, a pulse of a width (in hundredths) or a triangle, the
/// saw's and pulse's steps smoothed so they don't alias (a polynomial step, polyBLEP).
#[derive(Clone, Copy, Debug, Default)]
pub struct Vco {
    phase: f32,
}

fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

impl Vco {
    pub fn tick(&mut self, wave: Wave, hz: f32, sr: f32) -> f32 {
        let hz = if hz.is_finite() { hz } else { 0.0 };
        let dt = (hz / sr).clamp(1e-6, 0.45);
        let t = self.phase;
        let y = match wave {
            Wave::Saw => 2.0 * t - 1.0 - blep(t, dt),
            Wave::Pulse(w) => pulse(t, dt, w),
            // its corners are soft already: little to alias
            Wave::Triangle => 1.0 - 4.0 * (t - 0.5).abs(),
        };
        self.phase = (self.phase + dt).fract();
        y
    }
}

fn pulse(t: f32, dt: f32, width: u8) -> f32 {
    let w = (width.clamp(1, 99) as f32) / 100.0;
    let mut y = if t < w { 1.0 } else { -1.0 };
    y += blep(t, dt);
    y -= blep((t - w).rem_euclid(1.0), dt);
    y
}

/// The four-pole low-pass ladder: four one-pole stages in a row with the last fed back (`res` 0..1,
/// near 1 it rings), each stage's transistors softly saturating (tanh).
#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
}

impl Ladder {
    pub fn tick(&mut self, x: f32, hz: f32, res: f32, sr: f32) -> f32 {
        // (an upper bound under the lower, at a rate under 22 Hz or NaN, would panic in clamp)
        let g = 1.0 - (-2.0 * PI * hz.clamp(10.0, (sr * 0.45).max(10.0)) / sr).exp();
        let mut u = (x - 4.0 * res.clamp(0.0, 1.0) * self.s[3]).tanh();
        for s in self.s.iter_mut() {
            *s = super::settled(*s + g * (u - *s));
            // fed silence, each stage comes to rest at exactly zero, not in slow subnormal numbers
            // (wasm has no flush-to-zero)
            if s.abs() < 1e-20 {
                *s = 0.0;
            }
            u = *s;
        }
        self.s[3]
    }
}

/// Sample-and-hold: a new random voltage `hz` times a second, held between.
#[derive(Clone, Copy, Debug)]
pub struct SampleHold {
    noise: Noise,
    t: f32,
    held: f32,
}

impl SampleHold {
    pub fn new(seed: u32) -> SampleHold {
        SampleHold {
            noise: Noise::new(seed),
            t: 1.0,
            held: 0.0,
        }
    }
    /// The held value (0..1) and whether it was just taken.
    pub fn tick(&mut self, hz: f32, sr: f32) -> (f32, bool) {
        if hz.is_finite() {
            self.t += hz.max(0.0) / sr;
        }
        if self.t >= 1.0 {
            self.t -= self.t.floor();
            self.held = self.noise.uniform();
            return (self.held, true);
        }
        (self.held, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_stay_in_bounds_and_have_their_pitch() {
        for wave in [Wave::Saw, Wave::Pulse(30), Wave::Triangle] {
            let mut v = Vco::default();
            let ys: Vec<f32> = (0..48_000).map(|_| v.tick(wave, 220.0, 48_000.0)).collect();
            assert!(ys.iter().all(|y| y.abs() < 1.6), "{wave:?}");
            let mean = ys.iter().sum::<f32>() / ys.len() as f32;
            let ups = ys
                .windows(2)
                .filter(|w| w[0] < mean && w[1] >= mean)
                .count();
            assert!((215..=225).contains(&ups), "{wave:?}: {ups}");
        }
    }

    #[test]
    fn the_ladder_passes_lows_and_stops_highs() {
        let run = |hz: f32| {
            let (mut l, mut v) = (Ladder::default(), Vco::default());
            (0..48_000)
                .map(|_| l.tick(0.5 * v.tick(Wave::Saw, hz, 48_000.0), 400.0, 0.2, 48_000.0))
                .skip(4800)
                .fold(0.0f32, |m, y| m.max(y.abs()))
        };
        assert!(run(100.0) > 10.0 * run(6000.0));
    }
}
