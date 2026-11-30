//! Nazaré's sound, in its style's means: Max's *Carla's Island* (1981) drew the sea as a sum of waves,
//! eight bits a pixel through a colour table changed as the sun set, and its music, by one account Carla
//! Winter's "wonderfully kitschy soundtrack", is not described further (SOURCES.md). So the sea is heard
//! as the picture is made: the swell's own period, raised a dozen octaves, sounds as a chord of a few
//! partials that swells as each crest comes through the peak; each wave that breaks there crashes; a
//! sweet, plain tune on a string machine of the time takes one note for each wave, warmer as the sun goes
//! down; a swipe sending a swell is a run up the strings at once, longer for a longer swell. And all of
//! it is EIGHT BITS, as every pixel was: the sum is rounded to 256 levels on its way out, so its quiet
//! tails step down and stop rather than fade.

use std::sync::Arc;
use toy_kit::voice::analog::{Vco, Wave};
use toy_kit::voice::{sine, Ear, Noise, OnePole};
use toy_kit::Synth;

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// waves broken at the peak since the sound last looked, and the last one's loudness (0..1)
    pub crashes: Ear,
    pub crash_amp: Ear,
    /// how near the sea is (0..1), the swell's period (s), where the peak is in its wave's cycle (0..1,
    /// the crest at 0), and the sun's height (degrees)
    pub near: Ear,
    pub period: Ear,
    pub phase: Ear,
    pub sun: Ear,
    /// swells sent by a swipe since the sound last looked, and how long the last one is (0..1)
    pub swipes: Ear,
    pub swipe_len: Ear,
}

/// The tune: a plain phrase in C major, as semitones above C4, one note a wave.
const TUNE: [f32; 16] = [
    4.0, 7.0, 12.0, 11.0, 9.0, 7.0, 4.0, 5.0, 4.0, 2.0, 0.0, 2.0, 4.0, 7.0, 5.0, 4.0,
];
const C4: f32 = 261.63;
/// The swell's period raised this many octaves into hearing.
const OCTAVES_UP: f32 = 12.0;
/// The chord's partials over the swell's raised period, and their loudness.
const CHORD: [(f32, f32); 4] = [(1.0, 1.0), (1.5, 0.5), (2.0, 0.4), (3.0, 0.2)];

/// A string machine's note: three saws a little apart, through a gentle low-pass.
#[derive(Default, Clone, Copy)]
struct Strings {
    saws: [Vco; 3],
    lp: OnePole,
    hz: f32,
    amp: f32,
    t: f32,
    len: f32,
    live: bool,
}

impl Strings {
    /// How loud it is now (a silent one -1, so it goes first).
    fn level(&self) -> f32 {
        if !self.live {
            -1.0
        } else if self.t < self.len {
            self.amp
        } else {
            self.amp * (-(self.t - self.len) / 0.5).exp()
        }
    }
    fn start(&mut self, hz: f32, amp: f32, len: f32) {
        self.hz = hz;
        self.amp = amp;
        self.t = 0.0;
        self.len = len;
        self.live = true;
    }
    fn tick(&mut self, warm: f32, sr: f32) -> f32 {
        if !self.live {
            return 0.0;
        }
        let dt = 1.0 / sr;
        let s: f32 = self
            .saws
            .iter_mut()
            .zip([0.997, 1.0, 1.004])
            .map(|(v, d)| v.tick(Wave::Saw, self.hz * d, sr))
            .sum();
        // the string machine's slow swell in and its long release
        let env = (self.t / 0.08).min(1.0)
            * if self.t < self.len {
                1.0
            } else {
                (-(self.t - self.len) / 0.5).exp()
            };
        self.t += dt;
        if self.t > self.len + 4.0 {
            self.live = false;
            self.lp = OnePole::default();
            return 0.0;
        }
        self.lp.low(s / 3.0, warm, sr) * env * self.amp
    }
}

/// A wave breaking: the lip landing's falling thump, and the wash of white water.
#[derive(Default, Clone, Copy)]
struct Crash {
    amp: f32,
    t: f32,
    ph: f32,
    wash: [OnePole; 2],
    live: bool,
}

pub struct Surf {
    ears: Arc<Ears>,
    noise: Noise,
    near: f32,
    period: f32,
    phase: f32,
    chord: [f32; 4],
    tune: [Strings; 12],
    at: usize,
    crashes: [Crash; 4],
    next_crash: usize,
    /// the run up the strings: notes left, its next note's time and step
    run_left: u32,
    run_next: f32,
    run_step: usize,
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// Eight bits: the sum rounded to one of 256 levels.
fn eight_bits(x: f32) -> f32 {
    (x.clamp(-1.0, 1.0) * 127.0).round() / 127.0
}

/// The C major scale's `k`th note up from C4.
fn major(k: usize) -> f32 {
    const STEPS: [f32; 7] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0];
    C4 * 2f32.powf((k / 7) as f32 + STEPS[k % 7] / 12.0)
}

impl Surf {
    pub fn new(ears: Arc<Ears>) -> Surf {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Surf {
            ears,
            noise: Noise::new(0x1981_51AB),
            near: 0.0,
            period: 0.0,
            phase: 0.0,
            chord: [0.0; 4],
            tune: [Strings::default(); 12],
            at: 0,
            crashes: [Crash::default(); 4],
            next_crash: 0,
            run_left: 0,
            run_next: 0.0,
            run_step: 0,
        }
    }

    fn note(&mut self, hz: f32, amp: f32, len: f32) {
        // the quietest gives way, so a sounding note is never cut off
        let k = (0..self.tune.len())
            .min_by(|&a, &b| self.tune[a].level().total_cmp(&self.tune[b].level()))
            .unwrap_or(0);
        self.tune[k].start(hz, amp, len);
    }
}

impl Synth for Surf {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dt = 1.0 / sr;
        let e = self.ears.clone();
        let near = clean(e.near.get()).clamp(0.0, 1.0);
        let period = clean(e.period.get()).clamp(0.0, 30.0);
        let phase = clean(e.phase.get()).rem_euclid(1.0);
        let sun = clean(e.sun.get()).clamp(-10.0, 30.0);
        // the sunset warms the strings: the filter closes as the sun goes down
        let warm = 900.0 + 3000.0 * ((sun + 5.0) / 9.0).clamp(0.0, 1.0);
        // a wave broken: its crash, and the tune's next note, as loud as the wave
        if e.crashes.take() >= 1.0 {
            let amp = clean(e.crash_amp.get()).clamp(0.0, 1.0);
            self.crashes[self.next_crash] = Crash {
                amp,
                live: true,
                ..Crash::default()
            };
            self.next_crash = (self.next_crash + 1) % self.crashes.len();
            let hz = C4 * 2f32.powf(TUNE[self.at % TUNE.len()] / 12.0);
            self.at += 1;
            self.note(hz, 0.12 + 0.2 * amp, 1.2);
        }
        // a swell sent: a run up the strings, longer for a longer swell
        if e.swipes.take() >= 1.0 {
            let k = clean(e.swipe_len.get()).clamp(0.0, 1.0);
            self.run_left = 4 + (k * 8.0) as u32;
            self.run_next = 0.0;
            self.run_step = 0;
        }
        // the first look: the sea as it is, not slid into from nothing
        if self.period == 0.0 && period > 0.0 {
            self.period = period;
            self.near = near;
            self.phase = phase;
        }
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.near += (near - self.near) * (dt / 0.5).min(1.0);
            self.period += (period - self.period) * (dt / 0.3).min(1.0);
            // the phase follows the sea's the shortest way round the cycle
            let mut d = phase - self.phase;
            d -= d.round();
            self.phase = (self.phase + d * (dt / 0.2).min(1.0)).rem_euclid(1.0);
            let mut s = 0.0;
            // the sea's chord: the swell's period raised into hearing, swelling as a crest comes through
            if self.period > 1.0 {
                let f0 = 2f32.powf(OCTAVES_UP) / self.period;
                let crest = (0.5 + 0.5 * (std::f32::consts::TAU * self.phase).cos()).powi(3);
                // (loud enough that its eight bits still hold a chord, not a buzz)
                let lvl = (0.25 + 0.75 * crest) * self.near * 0.1;
                for (ph, (r, w)) in self.chord.iter_mut().zip(CHORD) {
                    *ph = (*ph + f0 * r * dt).fract();
                    s += sine(*ph) * w * lvl;
                }
            }
            // the crashes
            let n = self.noise.white();
            for c in self.crashes.iter_mut().filter(|c| c.live) {
                let attack = (c.t / 0.2).min(1.0);
                let env = attack * attack * (-c.t / 2.2).exp() * c.amp;
                let bright = 400.0 + 1400.0 * (-c.t / 0.9).exp();
                let w0 = c.wash[0].low(n, bright, sr);
                let w = c.wash[1].low(w0, bright, sr);
                c.ph = (c.ph + (48.0 + 30.0 * (-c.t / 0.08).exp()) * dt).fract();
                let thump = sine(c.ph) * (-c.t / 0.35).exp() * c.amp * attack;
                s += w * env * 1.2 + thump * 0.35;
                c.t += dt;
                if c.t > 9.0 {
                    c.live = false;
                }
            }
            // the run up the strings
            if self.run_left > 0 {
                self.run_next -= dt;
                if self.run_next <= 0.0 {
                    self.run_next = 0.07;
                    self.run_left -= 1;
                    let hz = major(self.run_step + 2);
                    self.run_step += 1;
                    self.note(hz, 0.16, 0.12);
                }
            }
            for v in self.tune.iter_mut() {
                s += v.tick(warm, sr);
            }
            let y = eight_bits((s * 1.4).tanh());
            if channels >= 2 {
                out[f * channels] = y;
                out[f * channels + 1] = y;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(buf: &[f32]) -> f32 {
        (buf.iter().map(|v| v * v).sum::<f32>() / buf.len() as f32).sqrt()
    }

    #[test]
    fn a_swipe_is_heard_at_once_and_all_of_it_is_eight_bits() {
        let ears = Arc::new(Ears::default());
        let mut s = Surf::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 4096];
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) == 0.0);
        ears.swipes.add(1.0);
        ears.swipe_len.set(0.5);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.01, "{}", rms(&buf));
        assert!(buf
            .iter()
            .all(|v| v.abs() <= 1.0 && ((v * 127.0).round() - v * 127.0).abs() < 1e-3));
    }

    #[test]
    fn a_longer_swell_sounds_lower() {
        let f0 = |p: f32| 2f32.powf(OCTAVES_UP) / p;
        assert!(f0(21.0) < f0(5.0));
        assert!(f0(21.0) > 100.0 && f0(5.0) < 1000.0);
    }
}
