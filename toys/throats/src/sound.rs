//! Throats' sound, in the manner of its style's maker: John and James Whitney wrote the sound of their
//! Five Film Exercises (1943–44) straight onto the film's optical track with pendulums. Permutations'
//! own score was played by a musician, so the voice here is the brothers' pendulums, not that score
//! (`docs/voices.md`). Each throat colour is a pair of pendulums, tuned in the plain ratios Whitney's
//! harmonic motion is built on (4 : 5 : 6, and each one's octave); a colour taking rocks pushes its
//! pair, a colour holding the hill keeps it swinging, a stroke of yours pushes hard. One track, mono,
//! as the film's was.

use std::sync::Arc;
use toy_kit::voice::optical::{Pendulum, Track};
use toy_kit::voice::{put, soft, Ear, Glide};
use toy_kit::Synth;

/// What the sound hears, for each colour (orange, blue, yellow): how much of the hill it holds, the
/// rocks it took in the last step, and how hard you have just poured it.
#[derive(Default)]
pub struct Ears {
    pub held: [Ear; 3],
    pub took: [Ear; 3],
    pub poured: [Ear; 3],
    /// Counts up once a step, so the sound knows a new step's news has come.
    pub step: Ear,
}

impl Ears {
    /// After a step: the hill's colours (`kind`, 1..3 the colours) and the rocks each colour took.
    pub fn heard(&self, kind: &[u8], took: [u32; 3]) {
        let mut held = [0u32; 3];
        for k in kind {
            if (1..=3).contains(k) {
                held[(*k - 1) as usize] += 1;
            }
        }
        let n = kind.len().max(1) as f32;
        for c in 0..3 {
            self.held[c].set(held[c] as f32 / n);
            self.took[c].set(took[c] as f32 / n);
        }
        self.step.set(self.step.get() + 1.0);
    }
    pub fn pour(&self, colour: u8, cells: usize) {
        if let Some(e) = self.poured.get((colour as usize).wrapping_sub(1)) {
            e.set(e.get() + cells as f32);
        }
    }
}

/// 4 : 5 : 6 over A (110 Hz), two octaves up: orange, blue, yellow.
const TUNE: [f32; 3] = [440.0, 550.0, 660.0];

pub struct Sound {
    ears: Arc<Ears>,
    swing: [[Pendulum; 2]; 3],
    track: Track,
    step: f32,
    poured: [f32; 3],
    held: [Glide; 3],
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let pair = |hz: f32| [Pendulum::new(hz, 2.6), Pendulum::new(hz * 2.0, 1.1)];
        Sound {
            ears,
            swing: [pair(TUNE[0]), pair(TUNE[1]), pair(TUNE[2])],
            track: Track::new(6000.0, 0.003),
            step: 0.0,
            poured: [0.0; 3],
            held: [Glide::default(); 3],
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        // A new step: each colour's pair is pushed by the rocks it took (a spiral's turning edge).
        let step = self.ears.step.get();
        if step != self.step {
            self.step = step;
            for c in 0..3 {
                let took = self.ears.took[c].get();
                let push = (took * 60.0).min(0.6);
                self.swing[c][0].push(push);
                self.swing[c][1].push(push * 0.5);
            }
        }
        for c in 0..3 {
            let poured = self.ears.poured[c].get();
            if poured > self.poured[c] {
                let by = ((poured - self.poured[c]) / 40.0).min(1.0);
                self.swing[c][0].push(by);
                self.swing[c][1].push(by);
            }
            self.poured[c] = poured;
        }
        let g = Glide::rate(0.5, sr);
        for frame in out.chunks_mut(channels) {
            let mut s = 0.0;
            for c in 0..3 {
                // a colour holding the hill keeps its pendulum swinging a little
                let held = self.held[c].to(self.ears.held[c].get(), g);
                let [a, b] = &mut self.swing[c];
                if a.swing() < held * 0.25 {
                    a.push(held * 0.25 - a.swing());
                }
                s += a.tick(sr) * 0.22 + b.tick(sr) * 0.1;
            }
            let y = soft(self.track.tick(s, sr) * 1.2);
            put(frame, y, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_taking_rocks_sounds_and_a_still_hill_hums() {
        let ears = Arc::new(Ears::default());
        let mut kind = vec![1u8; 1000];
        kind[..300].fill(2);
        ears.heard(&kind, [0, 0, 0]);
        let mut sound = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 48_000];
        sound.render(&mut out, 2, 48_000.0);
        let hum = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(hum > 0.01 && hum < 0.3, "hum {hum}");
        ears.heard(&kind, [0, 30, 0]);
        sound.render(&mut out, 2, 48_000.0);
        let loud = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(loud > hum, "{loud} vs {hum}");
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }
}
