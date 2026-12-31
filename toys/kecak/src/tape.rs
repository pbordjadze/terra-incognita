//! The tape the chorus is heard from: a battery-driven portable recorder in the field, as the kecak was
//! first carried away from Bali on tape (`SOURCES.md`: David Lewiston's Concertone 727, "a battery-operated
//! stereo recorder", "five-inch reels and was pretty flimsy", with "a pair of very decent small condenser
//! mics"). What the machine does to the sound, each kept rather than smoothed away:
//!
//! - its motor on batteries: the speed wanders slowly (wow) and sags as the passage wears on, and the
//!   flimsy transport shakes it fast (flutter), so every pitch wavers together;
//! - its tape: loud chorus pressed softly flat, the highs cut off, and its hiss under everything;
//! - its two small microphones: the circle heard left to right as they stood in it.
//!
//! The rates, depths and corners are ours (no measurement of that machine was found). Everything is made in
//! `Tape::default` and kept in fixed arrays: the audio thread never asks the heap for anything.

use toy_kit::voice::{rest, settled, Noise, OnePole};

/// The delay line the speed's wavering reads through (samples): enough for the deepest wow at 96 kHz.
const LINE: usize = 4096;

pub struct Tape {
    line: [[f32; LINE]; 2],
    at: usize,
    wow: f32,
    flutter: f32,
    drift: f32,
    drift_to: f32,
    noise: Noise,
    hiss: [OnePole; 2],
    hiss_low: [OnePole; 2],
    top: [[OnePole; 2]; 2],
    floor: [OnePole; 2],
    /// how far through the passage the batteries have worn (0 fresh .. 1)
    pub wear: f32,
}

impl Default for Tape {
    fn default() -> Tape {
        Tape {
            line: [[0.0; LINE]; 2],
            at: 0,
            wow: 0.0,
            flutter: 0.0,
            drift: 0.0,
            drift_to: 0.0,
            noise: Noise::new(4711),
            hiss: [OnePole::default(); 2],
            hiss_low: [OnePole::default(); 2],
            top: [[OnePole::default(); 2]; 2],
            floor: [OnePole::default(); 2],
            wear: 0.0,
        }
    }
}

/// The tape's soft saturation: loud passes pressed flat, quiet ones untouched.
#[inline]
fn press(x: f32) -> f32 {
    let x = x * 1.2;
    x / (1.0 + 0.28 * x.abs() + 0.08 * x * x)
}

impl Tape {
    /// One sample of the two tracks through the machine.
    pub fn tick(&mut self, l: f32, r: f32, sr: f32) -> (f32, f32) {
        let tau = std::f32::consts::TAU;
        self.wow = (self.wow + 0.55 / sr).fract();
        self.flutter = (self.flutter + 8.7 / sr).fract();
        if self.noise.uniform() < 2.0 / sr {
            self.drift_to = self.noise.uniform() - 0.5;
        }
        self.drift = settled(self.drift + (self.drift_to - self.drift) * (0.4 / sr));
        // the speed's error as a fraction, and the delay that gives it (its integral)
        let wow_depth = 0.0022 + 0.002 * self.wear;
        let flut_depth = 0.0007;
        let d = wow_depth / (tau * 0.55) * (tau * self.wow).sin()
            + flut_depth / (tau * 8.7) * (tau * self.flutter).sin()
            + 0.004 * self.drift
            + 0.008 * self.wear;
        let delay = (0.012 + d) * sr;
        let delay = delay.clamp(2.0, (LINE - 2) as f32);
        let mut out = [0.0f32; 2];
        for (ch, x) in [l, r].into_iter().enumerate() {
            let line = &mut self.line[ch];
            line[self.at] = rest(press(x));
            let pos = self.at as f32 - delay;
            let pos = if pos < 0.0 { pos + LINE as f32 } else { pos };
            let i = pos.floor() as usize % LINE;
            let j = (i + 1) % LINE;
            let f = pos - pos.floor();
            let y = line[i] + (line[j] - line[i]) * f;
            // the highs the tape and the small mics lose, and the lowest rumble
            let y = self.top[ch][0].low(y, 9000.0, sr);
            let y = self.top[ch][1].low(y, 11000.0, sr);
            let y = y - self.floor[ch].low(y, 70.0, sr);
            // the hiss: white noise with its lows taken out
            let n = self.noise.white();
            let h = self.hiss[ch].low(n, 7000.0, sr);
            let h = h - self.hiss_low[ch].low(h, 900.0, sr);
            out[ch] = y + h * 0.012;
        }
        self.at = (self.at + 1) % LINE;
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_comes_through_wavering_but_whole() {
        let mut t = Tape::default();
        let sr = 48_000.0;
        let mut peak = 0.0f32;
        for k in 0..48_000 {
            let x = (std::f32::consts::TAU * 440.0 * k as f32 / sr).sin() * 0.5;
            let (l, r) = t.tick(x, x, sr);
            assert!(l.is_finite() && r.is_finite());
            if k > 4800 {
                peak = peak.max(l.abs());
            }
        }
        assert!(peak > 0.3 && peak < 0.7, "{peak}");
    }
}
