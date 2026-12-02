//! Six-operator FM in the manner of Yamaha's DX7 (1983): each voice six sine operators, wired by one
//! of the instrument's algorithms, one operator fed back on itself through the mean of its last two
//! outputs, a four-stage envelope per operator, no filter anywhere, and sixteen voices at most (a new
//! note takes the oldest). A toy's simulation plays it: its notes, and what a player's mod wheel would
//! do (`Fm::depth`, scaling every modulator).
//! Facts and what is our own reading: `docs/voices.md` › Growth.

use super::{pan, Op};

/// How a voice's six operators are wired (operator 1 is index 0).
#[derive(Clone, Copy, Debug)]
pub struct Algorithm {
    /// For each operator, the operators that modulate it.
    pub mods: [&'static [usize]; 6],
    /// The operators heard.
    pub carriers: &'static [usize],
    /// The one operator fed back on itself.
    pub feedback: usize,
}

/// Algorithm 1: 2 → 1, and 6 (fed back) → 5 → 4 → 3; 1 and 3 heard.
pub const ALG1: Algorithm = Algorithm {
    mods: [&[1], &[], &[3], &[4], &[5], &[]],
    carriers: &[0, 2],
    feedback: 5,
};
/// Algorithm 5: three pairs, 2 → 1, 4 → 3, 6 (fed back) → 5; 1, 3 and 5 heard.
pub const ALG5: Algorithm = Algorithm {
    mods: [&[1], &[], &[3], &[], &[5], &[]],
    carriers: &[0, 2, 4],
    feedback: 5,
};
/// Algorithm 32: all six heard, 6 fed back (an organ of sines).
pub const ALG32: Algorithm = Algorithm {
    mods: [&[], &[], &[], &[], &[], &[]],
    carriers: &[0, 1, 2, 3, 4, 5],
    feedback: 5,
};

/// A four-stage envelope: from silence toward `levels[0]` at `times[0]` (seconds to most of the way),
/// then `levels[1]`, then `levels[2]`, held there while the key is down; on release, toward
/// `levels[3]` at `times[3]` (keep it 0: a voice is freed when every envelope has died).
#[derive(Clone, Copy, Debug)]
pub struct Env {
    pub levels: [f32; 4],
    pub times: [f32; 4],
}

impl Env {
    pub const fn new(levels: [f32; 4], times: [f32; 4]) -> Env {
        Env { levels, times }
    }
}

/// One operator's settings.
#[derive(Clone, Copy, Debug)]
pub struct OpPatch {
    /// Frequency as a ratio of the note's (`fixed` false) or in Hz (`fixed` true).
    pub ratio: f32,
    pub fixed: bool,
    /// Output: for a carrier its loudness 0..1; for a modulator its index in radians.
    pub level: f32,
    pub env: Env,
}

/// A patch: an algorithm, six operators, the feedback's amount (radians).
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub algorithm: Algorithm,
    pub ops: [OpPatch; 6],
    pub feedback: f32,
}

#[derive(Clone, Copy, Debug, Default)]
struct EnvState {
    stage: u8,
    v: f32,
    /// The stage's per-sample step, worked out once when the stage begins (`k_for` the stage + 1).
    k: f32,
    k_for: u8,
}

#[derive(Clone, Copy, Debug)]
struct Voice {
    patch: usize,
    hz: f32,
    amp: f32,
    pan: f32,
    down: bool,
    age: f32,
    ops: [Op; 6],
    env: [EnvState; 6],
    held: f32,
}

/// The instrument: sixteen voices, the patches it can play.
pub struct Fm {
    pub patches: Vec<Patch>,
    voices: Vec<Voice>,
    /// The mod wheel: every modulator's index is scaled by it (1 as patched).
    pub depth: f32,
    next_id: u64,
    ids: Vec<u64>,
}

pub const VOICES: usize = 16;

/// A note's handle, to release it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key(u64);

impl Fm {
    /// Every patch must have a modulator numbered above its carrier (as the DX7's algorithms all do:
    /// the operators sound from 6 down to 1), and at least one patch.
    pub fn new(patches: Vec<Patch>) -> Fm {
        assert!(!patches.is_empty(), "an instrument needs a patch");
        for p in &patches {
            for (k, mods) in p.algorithm.mods.iter().enumerate() {
                assert!(
                    mods.iter().all(|m| *m > k && *m < 6),
                    "operator {} modulated from below",
                    k + 1
                );
            }
        }
        super::sine(0.0); // the sine table, built here rather than on the audio thread
        Fm {
            patches,
            voices: Vec::with_capacity(VOICES),
            depth: 1.0,
            next_id: 0,
            ids: Vec::with_capacity(VOICES),
        }
    }

    /// Plays `patch` at `hz`, loudness `amp`, placed at `pan` (-1..1) on the desk; held until `release`.
    /// With all sixteen sounding, the oldest let go of stops, or if every one is held, the oldest.
    pub fn note(&mut self, patch: usize, hz: f32, amp: f32, pan: f32) -> Key {
        if self.voices.len() >= VOICES {
            let i = self.voices.iter().position(|v| !v.down).unwrap_or(0);
            self.voices.remove(i);
            self.ids.remove(i);
        }
        let patch = patch.min(self.patches.len().saturating_sub(1));
        self.next_id += 1;
        self.voices.push(Voice {
            patch,
            hz,
            amp,
            pan,
            down: true,
            age: 0.0,
            ops: [Op::default(); 6],
            env: [EnvState::default(); 6],
            held: 0.0,
        });
        self.ids.push(self.next_id);
        Key(self.next_id)
    }

    pub fn release(&mut self, key: Key) {
        if let Some(i) = self.ids.iter().position(|k| *k == key.0) {
            self.voices[i].down = false;
        }
    }

    /// Changes a held note's loudness and place (a player's expression pedal and the desk's pan).
    pub fn shape(&mut self, key: Key, amp: f32, pan: f32) {
        if let Some(i) = self.ids.iter().position(|k| *k == key.0) {
            self.voices[i].amp = amp;
            self.voices[i].pan = pan;
        }
    }

    pub fn sounding(&self) -> usize {
        self.voices.len()
    }

    /// One sample, stereo.
    pub fn tick(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let depth = self.depth;
        for v in self.voices.iter_mut() {
            let p = &self.patches[v.patch];
            let mut levels = [0.0f32; 6];
            for (k, op) in p.ops.iter().enumerate() {
                levels[k] = step_env(&mut v.env[k], &op.env, v.down, sr);
            }
            // Operators from 6 down to 1: in these algorithms a modulator's number is above its
            // carrier's, so each one's output is ready when its carrier needs it.
            let mut out = [0.0f32; 6];
            for k in (0..6).rev() {
                let op = &p.ops[k];
                // An operator patched silent costs nothing (as unused operators in a patch).
                if op.level == 0.0 {
                    continue;
                }
                let hz = if op.fixed { op.ratio } else { v.hz * op.ratio };
                let pm: f32 = p.algorithm.mods[k].iter().map(|m| out[*m]).sum();
                let fb = if k == p.algorithm.feedback {
                    p.feedback
                } else {
                    0.0
                };
                let y = v.ops[k].tick(hz, pm, fb, sr) * op.level * levels[k];
                out[k] = if p.algorithm.carriers.contains(&k) {
                    y
                } else {
                    y * depth
                };
            }
            let s: f32 = p.algorithm.carriers.iter().map(|c| out[*c]).sum::<f32>() * v.amp
                / p.algorithm.carriers.len() as f32;
            let (gl, gr) = pan(v.pan);
            l += s * gl;
            r += s * gr;
            v.held = levels.iter().cloned().fold(0.0, f32::max);
            v.age += 1.0 / sr;
        }
        // A voice whose every envelope has died after its release is free.
        let mut i = 0;
        while i < self.voices.len() {
            if !self.voices[i].down && self.voices[i].held < 1e-4 && self.voices[i].age > 0.01 {
                self.voices.remove(i);
                self.ids.remove(i);
            } else {
                i += 1;
            }
        }
        (l, r)
    }
}

fn step_env(s: &mut EnvState, e: &Env, down: bool, sr: f32) -> f32 {
    if !down && s.stage < 3 {
        s.stage = 3;
    }
    let st = s.stage as usize;
    let target = e.levels[st];
    if s.k_for != s.stage + 1 {
        s.k = 1.0 - (-1.0 / (e.times[st].max(1e-4) * sr)).exp();
        s.k_for = s.stage + 1;
    }
    s.v += (target - s.v) * s.k;
    if st < 2 && (s.v - target).abs() < 0.01 * target.abs().max(0.05) {
        s.stage += 1;
    }
    s.v
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENV: Env = Env::new([1.0, 0.7, 0.7, 0.0], [0.002, 0.05, 0.05, 0.02]);

    fn sine() -> Patch {
        let quiet = OpPatch {
            ratio: 1.0,
            fixed: false,
            level: 0.0,
            env: ENV,
        };
        let mut ops = [quiet; 6];
        ops[0].level = 1.0;
        Patch {
            algorithm: ALG1,
            ops,
            feedback: 0.0,
        }
    }

    #[test]
    fn a_note_sounds_and_a_released_one_frees_its_voice() {
        let mut fm = Fm::new(vec![sine()]);
        let k = fm.note(0, 440.0, 1.0, 0.0);
        let peak = (0..4800)
            .map(|_| fm.tick(48_000.0).0.abs())
            .fold(0.0, f32::max);
        assert!(peak > 0.3, "{peak}");
        fm.release(k);
        for _ in 0..48_000 {
            fm.tick(48_000.0);
        }
        assert_eq!(fm.sounding(), 0);
    }

    #[test]
    fn a_held_note_outlives_released_ones() {
        let mut fm = Fm::new(vec![sine()]);
        let drone = fm.note(0, 110.0, 0.1, 0.0);
        for i in 0..40 {
            let k = fm.note(0, 200.0 + i as f32, 0.1, 0.0);
            fm.release(k);
        }
        assert!(fm.ids.contains(&drone.0));
    }

    /// A patch index past the bank panicked on the audio thread; it takes the last patch (steam press:
    /// regression).
    #[test]
    fn a_patch_past_the_bank_takes_the_last() {
        let mut fm = Fm::new(vec![sine()]);
        fm.note(5, 220.0, 0.5, 0.0);
        fm.note(usize::MAX, 330.0, 0.5, 0.0);
        let peak = (0..4800)
            .map(|_| fm.tick(48_000.0).0.abs())
            .fold(0.0, f32::max);
        assert!(peak.is_finite() && peak > 0.1, "{peak}");
    }

    #[test]
    fn sixteen_voices_at_most() {
        let mut fm = Fm::new(vec![sine()]);
        for i in 0..20 {
            fm.note(0, 200.0 + i as f32, 0.1, 0.0);
        }
        assert_eq!(fm.sounding(), VOICES);
    }

    #[test]
    fn feedback_at_its_top_is_noisy() {
        // A fed-back operator alone: at a little feedback a near sine, at a lot a rough tone whose
        // samples no longer follow one sine.
        let run = |fb: f32| {
            let mut op = Op::default();
            let ys: Vec<f32> = (0..4800)
                .map(|_| op.tick(220.0, 0.0, fb, 48_000.0))
                .collect();
            let d: f32 = ys.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            d / ys.len() as f32
        };
        assert!(run(2.5) > 2.0 * run(0.2));
    }
}
