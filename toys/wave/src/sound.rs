//! The Wave's sound, in its style's lab and year: Knowlton's BEFLIX films came out of Bell Labs in 1963,
//! the year and the lab of Mathews and Miller's MUSIC IV, so the crowd is heard as MUSIC computed it: a
//! stored function stepped through by an oscillator without smoothing, the same oscillator run once as a
//! note's envelope, and a random generator whose values are joined by lines. Two things Bell Labs made
//! with it shape what it plays (SOURCES.md). Shepard's tones, octaves under a fixed bell of loudness, climb
//! forever: the bowl is cut into sections, and as the wave's crest reaches each one a tone a semitone
//! above the last sounds there, so a wave going round is a scale climbing without end, and as the crowd
//! tires the tones thin. Knowlton's own idea, a beat that seems to speed up (or slow down) without end, is
//! the crowd clapping: while the wave grows its clapping hurries on and on, while it dies it slows and
//! slows. Under them the crowd's roar is the random generator, as loud as the number standing.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use toy_kit::voice::music::{Once, Osc, Rand, Table};
use toy_kit::voice::{soft, Ear};
use toy_kit::Synth;

/// The sections round the bowl, each a semitone of Shepard's scale (twelve to the octave).
pub const SECTIONS: usize = 60;
/// Notes the sim can hand the sound between two of its buffers.
pub const NOTES: usize = 8;
/// The lowest octave's C, the scale's octaves above it, and the bell of loudness over them (its middle
/// and width, in octaves above the lowest).
const LOW_HZ: f32 = 32.70;
const OCTAVES: usize = 8;
const BELL_MID: f32 = 4.0;
const BELL_WIDE: f32 = 1.6;
/// The clapping's slowest beat (claps a second) and its layers, each twice the one before.
const BEAT_HZ: f32 = 1.0;
const LAYERS: usize = 4;

/// One note handed over: the section (a step of the scale), where it is across the screen and how loud.
#[derive(Default)]
pub struct Note {
    pub section: Ear,
    pub pan: Ear,
    pub amp: Ear,
}

/// What the sound hears, set each step.
#[derive(Default)]
pub struct Ears {
    /// the share of the crowd standing (0..1), where they are across the screen (-1..1) and how near
    pub standing: Ear,
    pub pan: Ear,
    pub near: Ear,
    /// how fast the standing grow (above zero) or dwindle (below), per second, in their logarithm
    pub growth: Ear,
    /// notes, a ring: `written` counts every one handed over, the one `n` in slot `n % NOTES`
    pub notes: [Note; NOTES],
    pub written: std::sync::atomic::AtomicU32,
}

/// Shepard's tone at step `k` (0..12) of the octave: every octave of it under one fixed bell.
fn shepard(k: usize) -> Table {
    Table::harmonics(&octaves(k))
}

/// Shepard's tone's harmonics' strengths at step `k`: only the octaves, under the bell.
fn octaves(k: usize) -> Vec<f32> {
    let mut amps = vec![0.0f32; 1 << (OCTAVES - 1)];
    for o in 0..OCTAVES {
        let at = o as f32 + k as f32 / 12.0;
        let x = (at - BELL_MID) / BELL_WIDE;
        amps[(1 << o) - 1] = (-x * x).exp();
    }
    amps
}

#[derive(Default)]
struct Voice {
    osc: Osc,
    env: Once,
    step: usize,
    amp: f32,
    pan: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    tables: Vec<Table>,
    envelope: Table,
    clap_env: Table,
    voices: [Voice; 6],
    next_voice: usize,
    read: u32,
    /// the clapping: where it is in the endless speed-up (0..1 of a doubling), its beat's place, the
    /// beats each layer last struck, and the claps sounding
    climb: f32,
    beat: f64,
    struck: [i64; LAYERS],
    claps: [(Once, f32); 4],
    next_clap: usize,
    clap_noise: Rand,
    roar: Rand,
    murmur: Rand,
    level: f32,
    pan: f32,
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
        let read = ears.written.load(Ordering::Acquire);
        Sound {
            ears,
            tables: (0..12).map(shepard).collect(),
            envelope: Table::segments(&[(0.0, 0.0), (0.04, 1.0), (0.3, 0.55), (1.0, 0.0)]),
            clap_env: Table::segments(&[(0.0, 1.0), (0.15, 0.5), (1.0, 0.0)]),
            voices: Default::default(),
            next_voice: 0,
            read,
            climb: 0.5,
            beat: 0.0,
            struck: [0; LAYERS],
            claps: [(Once::default(), 0.0); 4],
            next_clap: 0,
            clap_noise: Rand::new(0x1963_0B11),
            roar: Rand::new(0x0087_0000),
            murmur: Rand::new(0x0A27_EC01),
            level: 0.0,
            pan: 0.0,
        }
    }

    /// The notes handed over since the last buffer (if more came than the ring holds, the latest).
    fn take_notes(&mut self) {
        // (acquired: a note's numbers are seen with its count)
        let written = self.ears.written.load(Ordering::Acquire);
        if written.wrapping_sub(self.read) > NOTES as u32 {
            self.read = written.wrapping_sub(NOTES as u32);
        }
        while self.read != written {
            let n = &self.ears.notes[self.read as usize % NOTES];
            let section = clean(n.section.get()).max(0.0) as usize % SECTIONS;
            let v = &mut self.voices[self.next_voice];
            v.step = section % 12;
            v.amp = clean(n.amp.get()).clamp(0.0, 1.0);
            v.pan = clean(n.pan.get()).clamp(-1.0, 1.0);
            v.env.start(0.9);
            self.next_voice = (self.next_voice + 1) % self.voices.len();
            self.read = self.read.wrapping_add(1);
        }
    }

    /// The clapping's layers struck at this sample: the loudness of the claps.
    fn clap(&mut self, growth: f32, dt: f32) -> f32 {
        // the climb follows the wave's growth; past a doubling it starts over a layer down (each layer
        // carrying on as the one above it, in step), so it never gets anywhere
        self.climb += growth * 0.35 * dt;
        let mut moved = false;
        if self.climb >= 1.0 {
            self.climb -= 1.0;
            self.beat *= 0.5;
            moved = true;
        } else if self.climb < 0.0 {
            self.climb += 1.0;
            self.beat = (self.beat * 2.0) % 256.0;
            moved = true;
        }
        self.beat += (BEAT_HZ * 2f32.powf(self.climb) * dt) as f64;
        if self.beat >= 256.0 {
            self.beat -= 256.0;
            moved = true;
        }
        if moved {
            // the layers' counts start from where they now are: a rescaled count is no clap
            for (j, s) in self.struck.iter_mut().enumerate() {
                *s = (self.beat * (1u32 << j) as f64).floor() as i64;
            }
        }
        let mut hit = 0.0f32;
        for j in 0..LAYERS {
            let at = (self.beat * (1u32 << j) as f64).floor() as i64;
            if at != self.struck[j] {
                self.struck[j] = at;
                let y = (j as f32 + self.climb) / LAYERS as f32;
                let w = (y * std::f32::consts::PI).sin().powi(2);
                hit = hit.max(w);
            }
        }
        hit
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dt = 1.0 / sr;
        self.take_notes();
        let e = self.ears.clone();
        let standing = clean(e.standing.get()).clamp(0.0, 1.0);
        let pan = clean(e.pan.get()).clamp(-1.0, 1.0);
        let near = clean(e.near.get()).clamp(0.0, 1.0);
        let growth = clean(e.growth.get()).clamp(-2.0, 2.0);
        // the roar follows the standing, up fast, down slower
        let want = (standing * 60.0).sqrt().min(1.0) * (0.55 + 0.45 * near);
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let k = if want > self.level { 3.0 } else { 0.8 };
            self.level += (want - self.level) * (dt * k).min(1.0);
            if self.level < 1e-6 && want == 0.0 {
                self.level = 0.0;
            }
            self.pan += (pan - self.pan) * (dt * 2.0).min(1.0);
            if (self.pan - pan).abs() < 1e-6 {
                self.pan = pan;
            }
            // the crest's tones
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for v in self.voices.iter_mut() {
                if !v.env.sounding() {
                    continue;
                }
                let a = v.env.tick(&self.envelope, sr) * v.amp;
                let hz = LOW_HZ * 2f32.powf(v.step as f32 / 12.0);
                let y = v.osc.tick(&self.tables[v.step], hz, a, sr) * 0.3;
                l += y * (0.5 - 0.5 * v.pan).sqrt();
                r += y * (0.5 + 0.5 * v.pan).sqrt();
            }
            // the clapping, as loud as the wave is
            if self.level > 0.02 {
                let hit = self.clap(growth, dt);
                if hit > 0.05 {
                    let c = &mut self.claps[self.next_clap];
                    c.0.start(0.03);
                    c.1 = hit;
                    self.next_clap = (self.next_clap + 1) % self.claps.len();
                }
            }
            let mut clap = 0.0;
            for (env, w) in self.claps.iter_mut() {
                if env.sounding() {
                    clap += env.tick(&self.clap_env, sr) * *w;
                }
            }
            if clap > 0.0 {
                clap *= self.clap_noise.tick(3200.0, sr) * self.level * 0.35;
            }
            // the roar: random values a couple of thousand times a second, joined by lines
            let roar = self.roar.tick(1800.0, sr) * self.level * 0.22;
            let murmur = self.murmur.tick(260.0, sr) * 0.035;
            let p = self.pan * 0.5 + 0.5;
            l += roar * (1.0 - p).sqrt() + murmur + clap;
            r += roar * p.sqrt() + murmur + clap;
            let (l, r) = (soft(l * 2.0), soft(r * 2.0));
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
    fn a_note_handed_over_is_heard_in_the_next_buffer() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 2048];
        s.render(&mut buf, 2, 48_000.0);
        let quiet = rms(&buf);
        ears.notes[0].section.set(7.0);
        ears.notes[0].amp.set(1.0);
        ears.written.store(1, Ordering::Release);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > quiet * 4.0, "{} vs {}", rms(&buf), quiet);
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn the_scale_comes_round_on_itself() {
        // every step only octaves, the loudest always within half an octave of the bell's middle, and
        // the top step's octaves the bottom step's a semitone down: the scale closes on itself
        for k in 0..12 {
            let a = octaves(k);
            for (i, v) in a.iter().enumerate() {
                assert!(*v == 0.0 || (i + 1).is_power_of_two(), "{k} {i}");
            }
            let loud = (0..OCTAVES)
                .max_by(|x, y| a[(1 << x) - 1].total_cmp(&a[(1 << y) - 1]))
                .unwrap();
            let at = loud as f32 + k as f32 / 12.0;
            assert!((at - BELL_MID).abs() <= 0.5 + 1e-6, "{k}: {at}");
        }
        let (top, bottom) = (octaves(11), octaves(0));
        for o in 0..OCTAVES - 1 {
            let x = |at: f32| (-((at - BELL_MID) / BELL_WIDE).powi(2)).exp();
            assert!((top[(1 << o) - 1] - x(o as f32 + 11.0 / 12.0)).abs() < 1e-6);
            assert!((bottom[(1 << (o + 1)) - 1] - x(o as f32 + 1.0)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_wrap_keeps_the_claps_in_step() {
        // climbing through a doubling: no two claps closer than the fastest layer's beat allows
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears);
        let sr = 48_000.0;
        let mut last = -1.0f32;
        let mut closest = f32::MAX;
        for i in 0..(sr as usize * 12) {
            if s.clap(1.0, 1.0 / sr) > 0.05 {
                let t = i as f32 / sr;
                if last >= 0.0 {
                    closest = closest.min(t - last);
                }
                last = t;
            }
        }
        let fastest = BEAT_HZ * 2f32.powi(LAYERS as i32);
        assert!(closest > 0.9 / fastest, "{closest}");
    }

    #[test]
    fn a_growing_wave_claps_ever_faster_but_never_runs_away() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears);
        let sr = 48_000.0;
        let mut claps = 0;
        for _ in 0..(sr as usize * 20) {
            if s.clap(1.0, 1.0 / sr) > 0.05 {
                claps += 1;
            }
        }
        // twenty seconds of growth: the climb has gone round several times and the claps are still
        // at a human pace
        assert!(s.climb >= 0.0 && s.climb < 1.0);
        let per_s = claps as f32 / 20.0;
        assert!(per_s > 1.0 && per_s < 30.0, "{per_s}");
    }
}
