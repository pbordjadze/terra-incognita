//! The huddle's sound, in its style's place and time: Kitty (Moscow, 1968) had no score of its own
//! (SOURCES.md), so the huddle is read as Moscow's photoelectric synthesizer of those years, Murzin's ANS,
//! read its glass plates: a score scratched through black mastic, time running across and pitch up the
//! plate on a logarithmic scale in steps of a seventy-second of an octave, a reading line passing over it
//! and every scratch under the line sounding its pure tone. Here the huddle seen from above is the plate:
//! the reading line sweeps across the screen, and every penguin under it sounds the microtone of its height
//! on the screen, so the packed huddle is a dense microtonal cloud and its edges thin threads; as the birds
//! peel off and press in, the cloud shifts. The wind is how fast the plate is read. A finger put down is a
//! scratch through the mastic, heard at once at its height, and read again each time the line comes round
//! while it holds; a call, a short scratch. The ANS's loudness ran through a bank of bandpass filters with
//! their own faders; here the wind tilts them, brighter as it blows harder.

use std::sync::Arc;
use toy_kit::voice::{sine, soft, Ear, Glide};
use toy_kit::Synth;

/// How many tones can sound at once.
pub const SLOTS: usize = 32;
/// The plate's steps: a seventy-second of an octave; the lowest the screen's bottom reads, and how many
/// octaves the screen's height spans.
pub const STEPS: f32 = 72.0;
pub const LOW_HZ: f32 = 110.0;
pub const OCTAVES: f32 = 3.0;

/// What the sound hears, set each step: for each slot the microtone sounding (a step over `LOW_HZ`) and
/// how loud; where the reading line is (-1 left .. 1 right); the wind (0..1); and the finger's scratch.
#[derive(Default)]
pub struct Ears {
    pub step: [Ear; SLOTS],
    pub level: [Ear; SLOTS],
    pub line: Ear,
    pub wind: Ear,
    /// The finger's scratch: 1 while one is down and under the line or just put down; its microtone.
    pub scratch: Ear,
    pub scratch_step: Ear,
    /// Calls since the sound last looked, and the last one's microtone.
    pub calls: Ear,
    pub call_step: Ear,
}

#[derive(Clone, Copy, Default)]
struct Tone {
    phase: f32,
    hz: f32,
    /// The microtone it is set to, and the one it is asked for.
    at: f32,
    want: f32,
    amp: Glide,
}

pub struct Sound {
    ears: Arc<Ears>,
    tones: [Tone; SLOTS],
    scratch: Tone,
    call: Tone,
    call_left: f32,
    wind: Glide,
    line: Glide,
}

fn hz_of(step: f32) -> f32 {
    LOW_HZ * 2f32.powf(step / STEPS)
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            tones: [Tone::default(); SLOTS],
            scratch: Tone::default(),
            call: Tone::default(),
            call_left: 0.0,
            wind: Glide::default(),
            line: Glide::default(),
        }
    }

    /// The bandpass bank's fader for a tone at `hz`: the wind lifts the high bands.
    fn fader(hz: f32, wind: f32) -> f32 {
        let up = ((hz / LOW_HZ).log2() / OCTAVES).clamp(0.0, 1.0);
        (1.0 - up * (0.8 - 0.6 * wind)).max(0.05)
    }
}

/// One tone a sample: a tone asked to move to another microtone fades out, moves, and fades back in, as a
/// scratch ends on the plate and another begins (the ANS's tones never glide).
fn tone(t: &mut Tone, level: f32, fast: f32, slow: f32, sr: f32) -> f32 {
    let moving = (t.want - t.at).abs() > 0.5;
    let target = if moving { 0.0 } else { level };
    let a = t.amp.to(target, if moving { fast } else { slow });
    if moving && a < 1e-3 {
        t.at = t.want;
        t.hz = hz_of(t.at);
    }
    if a == 0.0 {
        return 0.0;
    }
    if t.hz == 0.0 {
        t.hz = hz_of(t.at);
    }
    t.phase = (t.phase + t.hz / sr).fract();
    sine(t.phase) * a
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = self.ears.clone();
        let mut levels = [0.0f32; SLOTS];
        for (k, t) in self.tones.iter_mut().enumerate() {
            t.want = clean(e.step[k].get()).clamp(0.0, STEPS * OCTAVES);
            levels[k] = clean(e.level[k].get()).clamp(0.0, 1.0);
        }
        let wind = clean(e.wind.get()).clamp(0.0, 1.0);
        let line = clean(e.line.get()).clamp(-1.0, 1.0);
        let scratch = clean(e.scratch.get()).clamp(0.0, 1.0);
        self.scratch.want = clean(e.scratch_step.get()).clamp(0.0, STEPS * OCTAVES);
        if e.calls.take() >= 1.0 {
            self.call.want = clean(e.call_step.get()).clamp(0.0, STEPS * OCTAVES);
            self.call_left = 0.35;
        }
        let (fast, slow, follow) = (
            Glide::rate(0.004, sr),
            Glide::rate(0.03, sr),
            Glide::rate(0.2, sr),
        );
        let dt = 1.0 / sr;
        let faders: [f32; SLOTS] =
            std::array::from_fn(|k| Self::fader(hz_of(self.tones[k].want), wind));
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let w = self.wind.to(wind, follow);
            // the line come round to the left edge again: no sweep back across the speakers
            if (line - self.line.v).abs() > 1.0 {
                self.line.v = line;
            }
            let pos = self.line.to(line, follow);
            let mut s = 0.0;
            for (k, t) in self.tones.iter_mut().enumerate() {
                s += tone(t, levels[k] * faders[k], fast, slow, sr);
            }
            s *= 0.05 * (0.7 + 0.3 * w);
            let sc = tone(&mut self.scratch, scratch * 0.18, fast, slow, sr);
            self.call_left = (self.call_left - dt).max(0.0);
            let cl = if self.call_left > 0.0 { 0.12 } else { 0.0 };
            let ca = tone(&mut self.call, cl, fast, slow, sr);
            // the line's place across the plate, heard as a place across the speakers
            let (l, r) = ((1.0 - pos) * 0.5 + 0.5, (1.0 + pos) * 0.5 + 0.5);
            let l = soft((s * l + sc + ca) * 1.4);
            let r = soft((s * r + sc + ca) * 1.4);
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + r) * 0.5;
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
    fn a_scratch_is_heard_in_the_first_buffer() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 2048];
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) < 1e-4);
        ears.scratch.set(1.0);
        ears.scratch_step.set(100.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.02, "{}", rms(&buf));
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn the_plate_steps_by_a_seventy_second_of_an_octave() {
        assert!((hz_of(STEPS) - 2.0 * LOW_HZ).abs() < 1e-3);
        let cents = 1200.0 * (hz_of(1.0) / hz_of(0.0)).log2();
        assert!((cents - 16.667).abs() < 0.01);
    }
    // Regression (283e85ac): the line come round from the right edge to the left glided back across the
    // speakers; it starts again on the left at once.
    #[test]
    fn the_line_come_round_starts_again_on_the_left() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 2048];
        ears.wind.set(0.5);
        ears.step[0].set(100.0);
        ears.level[0].set(1.0);
        ears.line.set(0.98);
        for _ in 0..30 {
            s.render(&mut buf, 2, 48_000.0);
        }
        let side = |buf: &[f32], c: usize| {
            rms(&buf.iter().skip(c).step_by(2).copied().collect::<Vec<_>>())
        };
        assert!(
            side(&buf, 1) > 2.0 * side(&buf, 0),
            "the tone should be on the right"
        );
        ears.line.set(-0.98);
        s.render(&mut buf, 2, 48_000.0);
        let (l, r) = (side(&buf, 0), side(&buf, 1));
        assert!(
            l > 2.0 * r,
            "the line swept back across the speakers: left {l}, right {r}"
        );
    }
}
