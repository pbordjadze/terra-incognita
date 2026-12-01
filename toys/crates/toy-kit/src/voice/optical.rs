//! Sound made as light on film: the optical soundtrack running beside the picture, and what film
//! makers drew or swung onto it themselves (the Whitneys' pendulums; McLaren's and Fischinger's drawn
//! waves). What each toy takes from which maker is in `docs/voices.md`.

use super::{Noise, OnePole};
use std::f32::consts::TAU;

/// The optical track a film's sound is read from: its highs cut off where the slit and the film's
/// grain blur them, and the faint hiss of the grain itself.
#[derive(Clone, Copy, Debug)]
pub struct Track {
    lp: [OnePole; 2],
    hiss: Noise,
    /// Where the highs go (Hz).
    pub top: f32,
    /// The grain's hiss, 0..1 of full level.
    pub grain: f32,
}

impl Track {
    pub fn new(top: f32, grain: f32) -> Track {
        Track {
            lp: [OnePole::default(); 2],
            hiss: Noise::new(0x0f11_7e57),
            top,
            grain,
        }
    }
    pub fn tick(&mut self, x: f32, sr: f32) -> f32 {
        let x = x + self.hiss.white() * self.grain;
        let y = self.lp[0].low(x, self.top, sr);
        self.lp[1].low(y, self.top, sr)
    }
}

/// A pendulum writing a tone onto the track: a sine at `hz` whose swing dies away (to a thousandth in
/// `ring` seconds) unless pushed again.
#[derive(Clone, Copy, Debug)]
pub struct Pendulum {
    pub hz: f32,
    pub ring: f32,
    phase: f32,
    swing: f32,
}

impl Pendulum {
    pub fn new(hz: f32, ring: f32) -> Pendulum {
        super::sine(0.0); // the sine table, built here rather than on the audio thread
        Pendulum {
            hz,
            ring,
            phase: 0.0,
            swing: 0.0,
        }
    }
    /// Adds to its swing (never past 1).
    pub fn push(&mut self, by: f32) {
        self.swing = (self.swing + by).min(1.0);
    }
    pub fn swing(&self) -> f32 {
        self.swing
    }
    pub fn tick(&mut self, sr: f32) -> f32 {
        self.phase = super::settled((self.phase + self.hz / sr).fract());
        self.swing = super::settled(super::rest(
            self.swing * (-6.9 / (self.ring.max(1e-3) * sr)).exp(),
        ));
        super::sine(self.phase) * self.swing
    }
}

/// A wave drawn by hand, one cycle of it, read as a tone (a card or an ornament on the track).
#[derive(Clone, Debug)]
pub struct Drawn {
    cycle: Vec<f32>,
    phase: f32,
}

impl Drawn {
    /// From `cycle`'s samples (made before the audio thread needs it), set to a mean of zero and a peak
    /// of one.
    pub fn new(mut cycle: Vec<f32>) -> Drawn {
        let n = cycle.len().max(1) as f32;
        let mean = cycle.iter().sum::<f32>() / n;
        cycle.iter_mut().for_each(|v| *v -= mean);
        let peak = cycle.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
        cycle.iter_mut().for_each(|v| *v /= peak);
        if cycle.is_empty() {
            cycle.push(0.0);
        }
        Drawn { cycle, phase: 0.0 }
    }
    /// A shape given as a function of the cycle's 0..1, drawn at `n` points.
    pub fn shape(n: usize, f: impl Fn(f32) -> f32) -> Drawn {
        Drawn::new((0..n).map(|i| f(i as f32 / n as f32)).collect())
    }
    /// Read at `hz`, as the track runs past the slit: no smoothing between the drawn points.
    pub fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        self.phase = super::settled((self.phase + hz / sr).fract());
        self.cycle[(self.phase * self.cycle.len() as f32) as usize % self.cycle.len()]
    }
}

/// A sine's own shape, for `Drawn::shape`.
pub fn round(x: f32) -> f32 {
    (x * TAU).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pendulum_rings_out_unless_pushed() {
        let mut p = Pendulum::new(220.0, 0.5);
        p.push(1.0);
        for _ in 0..24_000 {
            p.tick(48_000.0);
        }
        assert!(
            (p.swing() - 0.001).abs() < 2e-4,
            "a thousandth after its ring: {}",
            p.swing()
        );
        p.push(0.5);
        assert!(p.swing() > 0.5);
    }

    #[test]
    fn a_drawn_wave_is_centred_and_full() {
        let mut d = Drawn::shape(64, |x| if x < 0.25 { 3.0 } else { 1.0 });
        let ys: Vec<f32> = (0..4800).map(|_| d.tick(100.0, 48_000.0)).collect();
        let mean = ys.iter().sum::<f32>() / ys.len() as f32;
        assert!(mean.abs() < 0.05);
        assert!((ys.iter().fold(0.0f32, |m, v| m.max(v.abs())) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn the_track_takes_off_the_highs() {
        let mut t = Track::new(1000.0, 0.0);
        let hi: f32 = (0..4800)
            .map(|i| t.tick(if i % 2 == 0 { 1.0 } else { -1.0 }, 48_000.0).abs())
            .skip(100)
            .fold(0.0, f32::max);
        assert!(hi < 0.01, "{hi}");
    }
}
