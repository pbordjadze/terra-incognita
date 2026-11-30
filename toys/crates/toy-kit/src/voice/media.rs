//! What a period sound passed through on its way out: the converters, tracks and tapes that marked it.
//! Each toy names the medium its style's sound was made on, with its limits taken from the sources in
//! its SOURCES.md.

/// A floating-point converter: `bits` of value under a gain of `steps` halvings, so quiet sound keeps
/// its detail and loud sound carries the grain (the gain-ranged DACs of early digital instruments).
#[derive(Clone, Copy, Debug)]
pub struct FloatDac {
    pub bits: u32,
    pub steps: u32,
}

impl FloatDac {
    pub fn tick(&self, x: f32) -> f32 {
        let x = x.clamp(-1.0, 1.0);
        let m = x.abs().max(1e-9);
        let e = (-m.log2()).floor().clamp(0.0, self.steps as f32);
        let step = 2f32.powf(-e) / (1u32 << (self.bits.clamp(1, 24) - 1)) as f32;
        (x / step).round() * step
    }
}

/// A converter that holds each value for the period of a slower clock: an instrument whose own
/// sample rate was `hz`, heard at the device's. Holds without filtering, as the hardware's did
/// before its output filter (which `OnePole` after it can stand for).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hold {
    t: f32,
    held: f32,
}

impl Hold {
    pub fn tick(&mut self, x: f32, hz: f32, sr: f32) -> f32 {
        self.t = super::settled(self.t + hz / sr);
        if self.t >= 1.0 {
            self.t -= self.t.floor();
            self.held = super::settled(x);
        }
        self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_dac_is_fine_when_quiet_and_coarse_when_loud() {
        let dac = FloatDac { bits: 12, steps: 7 };
        let quiet = 0.001234;
        assert!((dac.tick(quiet) - quiet).abs() < 1e-5);
        let loud = 0.7001;
        let err = (dac.tick(loud) - loud).abs();
        assert!(err > 1e-6 && err < 1.0 / 2048.0);
    }

    #[test]
    fn hold_steps_at_its_own_rate() {
        let mut h = Hold::default();
        let ys: Vec<f32> = (0..8)
            .map(|i| h.tick(i as f32, 12_000.0, 48_000.0))
            .collect();
        assert_eq!(ys, vec![0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0, 7.0]);
    }
}
