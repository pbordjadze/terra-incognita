//! Murmuration's sound (the word is the sound), fed by what the simulation hears (`Ears`), played on
//! six-operator FM in the manner of 1983 (`toy_kit::voice::fm`): Growth itself was silent, so the
//! voice is its year's instrument, not its film's. The whole flock is a held chord whose brightness
//! is how many birds are near (the mod wheel); each bird passing close is its own breathy note, placed
//! where it passes; your bird's wingbeats are plucks in step with the one seen.

use crate::flock::{dot, length, scale, sub, Flock, V3};
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use toy_kit::voice::fm::{Env, Fm, Key, OpPatch, Patch, ALG1, ALG5};
use toy_kit::voice::{put as out, semis, soft, Glide, Noise};
use toy_kit::Synth;

/// What the sound hears, from the simulation (levels as f32 bits).
#[derive(Default)]
pub(crate) struct Ears {
    pub rush: AtomicU32,
    pub murmur: AtomicU32,
    pub wings: AtomicU32,
    pub rate: AtomicU32,
    pub phase: AtomicU32,
    /// Where the flock is, -1 left .. 1 right of the eye.
    pub pan: AtomicU32,
    /// Where the birds passing close are, and how much passing there is.
    pub pass_pan: AtomicU32,
    pub pass: AtomicU32,
}

impl Ears {
    /// What the ears hear, from the flock round the eye at `eye` (`right` its right, `near` how far
    /// it has come down to your bird): the hush of the birds round it, and the whoosh of each one
    /// passing close, by how near it comes and how fast it goes past; where the flock is; your bird.
    pub(crate) fn hear(&self, flock: &Flock, eye: V3, right: V3, near: f32) {
        let eye_v = scale(flock.birds[flock.you].vel, near);
        let (mut round, mut pass, mut pass_pan) = (0.0f32, 0.0f32, 0.0f32);
        for b in &flock.birds {
            let d = sub(b.pos, eye);
            let d2 = dot(d, d);
            if d2 < 400.0 {
                round += 1.0 / (1.0 + d2 * 0.25);
                if d2 < 49.0 {
                    let k = 1.0 - d2.sqrt() / 7.0;
                    let p = k * k * length(sub(b.vel, eye_v)) / 10.0;
                    pass += p;
                    pass_pan += p * (dot(d, right) / d2.sqrt().max(0.1));
                }
            }
        }
        let (c, _) = flock.centre();
        let to_c = sub(c, eye);
        let dc = length(to_c);
        let you = &flock.birds[flock.you];
        put(
            &self.rush,
            (0.17 * (1.0 + round).ln() + 0.09 * pass).min(1.6),
        );
        let far = (0.55 * (90.0 / dc.max(1.0)).powf(0.7)).min(1.0);
        put(&self.murmur, far * (1.0 - 0.3 * near));
        put(&self.wings, near * (0.15 + 0.5 * you.flap));
        put(&self.rate, you.rate);
        put(&self.phase, you.phase);
        put(&self.pan, (dot(to_c, right) / dc.max(1.0)).clamp(-1.0, 1.0));
        put(&self.pass_pan, (pass_pan / pass.max(1e-4)).clamp(-1.0, 1.0));
        put(&self.pass, pass);
    }
}

pub(crate) fn put(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed)
}
pub(crate) fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

const A2: f32 = 110.0;

fn op(ratio: f32, level: f32, env: Env) -> OpPatch {
    OpPatch {
        ratio,
        fixed: false,
        level,
        env,
    }
}

/// The flock: algorithm 1, a slow swell; 2 at 3.5 times over 1 makes the shimmer, and the stack
/// 6 (fed back) → 5 → 4 → 3 the breath under it.
fn flock() -> Patch {
    let swell = Env::new([1.0, 0.9, 0.9, 0.0], [1.2, 2.0, 1.0, 1.5]);
    Patch {
        algorithm: ALG1,
        ops: [
            op(1.0, 0.7, swell),
            op(3.5, 1.6, swell),
            op(1.003, 0.45, swell),
            op(1.0, 1.1, swell),
            op(0.5, 1.4, swell),
            op(7.13, 1.0, swell),
        ],
        feedback: 2.2,
    }
}

/// A bird passing: algorithm 5, its third pair silent; 6 fed back hard is air, heard through 5; 2 → 1
/// a faint wooden edge. It swells and falls in about a third of a second.
fn passing() -> Patch {
    let by = Env::new([1.0, 0.0, 0.0, 0.0], [0.07, 0.12, 0.1, 0.06]);
    let quiet = Env::new([0.0; 4], [1.0; 4]);
    Patch {
        algorithm: ALG5,
        ops: [
            op(1.0, 0.25, by),
            op(1.41, 1.2, by),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
            op(4.0, 1.0, by),
            op(2.0, 3.0, by),
        ],
        feedback: 3.0,
    }
}

/// Your bird's wingbeat: 2 → 1 at 1 : 1.41 (wood), the index falling faster than the note.
fn wingbeat() -> Patch {
    let pluck = Env::new([1.0, 0.0, 0.0, 0.0], [0.002, 0.05, 0.05, 0.02]);
    let bite = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.015, 0.05, 0.01]);
    let quiet = Env::new([0.0; 4], [1.0; 4]);
    Patch {
        algorithm: ALG1,
        ops: [
            op(1.0, 0.9, pluck),
            op(1.41, 2.5, bite),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
        ],
        feedback: 0.0,
    }
}

/// The sound of a murmuration, on the instrument.
pub(crate) struct Wind {
    ears: Arc<Ears>,
    fm: Fm,
    chord: Option<[Key; 2]>,
    lv: [Glide; 6],
    noise: Noise,
    phase: f32,
    beats: u32,
    /// Passing notes and wingbeats still held, with the seconds left until each is let go.
    held: Vec<(Key, f32)>,
}

impl Wind {
    pub(crate) fn new(ears: Arc<Ears>) -> Wind {
        Wind {
            ears,
            fm: Fm::new(vec![flock(), passing(), wingbeat()]),
            chord: None,
            lv: [Glide::default(); 6],
            noise: Noise::new(0x1234_5678),
            phase: 0.0,
            beats: 0,
            held: Vec::with_capacity(16),
        }
    }
}

/// The notes a passing bird can be: A pentatonic, two octaves up.
const PASS: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
/// Your bird's four strokes: E, D, E, G above A4.
const BEAT: [f32; 4] = [7.0, 5.0, 7.0, 10.0];

impl Synth for Wind {
    fn render(&mut self, frames: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let target = [
            get(&self.ears.murmur),
            get(&self.ears.pass).min(1.5),
            get(&self.ears.wings),
            get(&self.ears.pan),
            get(&self.ears.pass_pan),
            get(&self.ears.rush),
        ];
        let beat = get(&self.ears.rate).max(1.0);
        let g = Glide::rate(0.05, sr);
        if self.chord.is_none() {
            self.chord = Some([
                self.fm.note(0, A2, 0.0, 0.0),
                self.fm.note(0, semis(A2, 7.0), 0.0, 0.0),
            ]);
        }
        for frame in frames.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [murmur, pass, wings, pan, pass_pan, rush] = self.lv.map(|l| l.v);
            // The flock: louder the more of it there is, brighter the more birds are round you.
            self.fm.depth = 0.4 + 0.8 * murmur + 0.5 * rush.min(1.0);
            if let Some([a, b]) = self.chord {
                self.fm.shape(a, 0.45 * murmur, pan * 0.7 - 0.15);
                self.fm.shape(b, 0.35 * murmur, pan * 0.7 + 0.15);
            }
            // A bird passing close: one note each, more the more pass, never so many the chord is lost.
            if self.fm.sounding() < 14 && self.noise.uniform() < pass * 22.0 / sr {
                let deg = PASS[(self.noise.uniform() * 5.0) as usize % 5];
                let hz = semis(A2 * 4.0, deg);
                let side = (pass_pan + (self.noise.uniform() - 0.5) * 0.8).clamp(-1.0, 1.0);
                let amp = 0.10 + 0.12 * self.noise.uniform();
                let k = self.fm.note(1, hz, amp, side);
                self.held.push((k, 0.2));
            }
            // Your bird: a pluck at the top of each stroke.
            let before = self.phase;
            self.phase = (self.phase + beat / sr) % 1.0;
            if self.phase < before && wings > 0.05 && self.fm.sounding() < 16 {
                self.beats = self.beats.wrapping_add(1);
                let hz = semis(A2 * 4.0, BEAT[self.beats as usize % 4]);
                let k = self.fm.note(2, hz, 0.35 * wings.min(1.0), 0.0);
                self.held.push((k, 0.05));
            }
            let mut i = 0;
            while i < self.held.len() {
                self.held[i].1 -= 1.0 / sr;
                if self.held[i].1 <= 0.0 {
                    self.fm.release(self.held[i].0);
                    self.held.swap_remove(i);
                } else {
                    i += 1;
                }
            }
            let (l, r) = self.fm.tick(sr);
            out(frame, soft(l * 1.7), soft(r * 1.7));
        }
        // Keep the phase near what the picture shows.
        let seen = get(&self.ears.phase) / TAU;
        if (seen - self.phase).abs() > 0.25 {
            self.phase = seen.rem_euclid(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flock at its busiest (near, many passing, flying): the sound keeps well within real time,
    /// with every voice of the instrument sounding.
    #[test]
    fn a_busy_flock_sounds_in_well_under_real_time() {
        let ears = Arc::new(Ears::default());
        for (a, v) in [
            (&ears.murmur, 1.0),
            (&ears.pass, 1.5),
            (&ears.rush, 1.6),
            (&ears.wings, 0.65),
            (&ears.rate, 10.0),
        ] {
            put(a, v);
        }
        let mut wind = Wind::new(ears);
        let mut out = vec![0.0f32; 2 * 48_000];
        wind.render(&mut out, 2, 48_000.0);
        let t = std::time::Instant::now();
        wind.render(&mut out, 2, 48_000.0);
        let took = t.elapsed().as_secs_f32();
        assert!(wind.fm.sounding() >= 10, "{} voices", wind.fm.sounding());
        assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        assert!(out.iter().any(|s| s.abs() > 0.05), "it sounds");
        // A release build takes about a twentieth of real time on one cloud core (Nov 30); a debug
        // build several times that.
        assert!(took < 1.0, "a second of sound took {took} s");
        eprintln!("a busy second of sound: {:.1} ms", took * 1000.0);
    }
}
