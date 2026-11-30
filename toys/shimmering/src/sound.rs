//! Shimmering's sound, after its style's own: Calculated Movements (Larry Cuba, 1985) has "Sound
//! Composition: Larry Simon, Rand Wetherwax, Craig Harris", and "separate electronic sound scores
//! underline the different nature of the odd and even episodes" (William Moritz). The instruments are
//! not named, so the two voices here are the two common electronic means of its year, given in turn as
//! its episodes were: each wave of flips across the comb is an episode, odd ones rung on six-operator FM
//! (`voice::fm`), even ones plucked on an analog modular (`voice::analog`). The hornet is a buzz on the
//! modular in both. `docs/voices.md` says what is attested.

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, Vco, Wave};
use toy_kit::voice::fm::{Env, Fm, OpPatch, Patch, ALG5};
use toy_kit::voice::{pan, put, semis, soft, Ear, Glide, Noise, Strike};
use toy_kit::Synth;

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// Flips begun (counted up, never reset) and where the last ones were across the comb.
    pub flips: Ear,
    pub flip_x: Ear,
    /// The share of the comb's bees that flipped in the last tenth of a second.
    pub surge: Ear,
    /// The hornet: where it is across the screen (-1..1), how fast it flies, and how hard it is fleeing.
    pub hornet_x: Ear,
    pub hornet_v: Ear,
    pub fleeing: Ear,
}

/// A wave ends when the comb has been still this long (seconds), and the next one is a new episode.
const QUIET: f32 = 0.6;
const E3: f32 = 164.81;
const SCALE: [f32; 6] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0];

fn op(ratio: f32, level: f32, env: Env) -> OpPatch {
    OpPatch {
        ratio,
        fixed: false,
        level,
        env,
    }
}

/// A small bell: algorithm 5's three pairs, 1 : 3.5 and 1 : 1 and 1 : 7, all short.
fn bell() -> Patch {
    let ring = Env::new([1.0, 0.0, 0.0, 0.0], [0.002, 0.35, 0.1, 0.08]);
    let bite = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.06, 0.1, 0.04]);
    Patch {
        algorithm: ALG5,
        ops: [
            op(1.0, 0.8, ring),
            op(3.5, 1.8, bite),
            op(2.0, 0.35, ring),
            op(1.0, 1.0, bite),
            op(4.0, 0.15, ring),
            op(7.0, 1.2, bite),
        ],
        feedback: 0.3,
    }
}

struct Pluck {
    vco: Vco,
    lp: Ladder,
    env: Strike,
    hz: f32,
    pan: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    fm: Fm,
    plucks: [Pluck; 6],
    next: usize,
    held: Vec<(toy_kit::voice::fm::Key, f32)>,
    buzz: Vco,
    buzz_lp: Ladder,
    wobble: f32,
    noise: Noise,
    flips: f32,
    quiet: f32,
    episode: u32,
    owed: f32,
    lv: [Glide; 4],
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        let pluck = || Pluck {
            vco: Vco::default(),
            lp: Ladder::default(),
            env: Strike::default(),
            hz: 440.0,
            pan: 0.0,
        };
        Sound {
            ears,
            fm: Fm::new(vec![bell()]),
            plucks: [pluck(), pluck(), pluck(), pluck(), pluck(), pluck()],
            next: 0,
            held: Vec::with_capacity(16),
            buzz: Vco::default(),
            buzz_lp: Ladder::default(),
            wobble: 0.0,
            noise: Noise::new(0xbee5),
            flips: 0.0,
            quiet: QUIET,
            episode: 0,
            owed: 0.0,
            lv: [Glide::default(); 4],
        }
    }

    fn note(&mut self, x: f32, height: f32) {
        let deg = SCALE[(self.noise.uniform() * SCALE.len() as f32) as usize % SCALE.len()];
        let hz = semis(E3 * 2.0, deg + 12.0 * height.floor());
        let side = (x + (self.noise.uniform() - 0.5) * 0.5).clamp(-1.0, 1.0);
        if self.episode % 2 == 1 {
            if self.fm.sounding() < 16 {
                let k = self.fm.note(0, hz, 0.22, side);
                self.held.push((k, 0.03));
            }
        } else {
            let p = &mut self.plucks[self.next];
            p.hz = hz;
            p.pan = side;
            p.env.start(0.002, 0.25);
            self.next = (self.next + 1) % self.plucks.len();
        }
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = &self.ears;
        // the flips since the last buffer, each owed a note (a few notes stand for many bees)
        let flips = e.flips.get();
        let new = (flips - self.flips).max(0.0);
        self.flips = flips;
        let x = e.flip_x.get();
        let surge = e.surge.get();
        let dur = out.len() as f32 / channels.max(1) as f32 / sr;
        if new > 0.0 {
            if self.quiet >= QUIET {
                self.episode += 1;
            }
            self.quiet = 0.0;
            self.owed += (new / 40.0).min(6.0);
        } else {
            self.quiet += dur;
        }
        let target = [
            e.hornet_x.get(),
            (e.hornet_v.get() / 40.0).min(1.0),
            (e.fleeing.get()).min(1.0),
            surge,
        ];
        let g = Glide::rate(0.05, sr);
        let per = self.owed / (dur * sr).max(1.0);
        for frame in out.chunks_mut(channels) {
            for (k, t) in target.iter().enumerate() {
                self.lv[k].to(*t, g);
            }
            let [hx, hv, flee, surge] = self.lv.map(|l| l.v);
            if self.owed > 0.0 && self.noise.uniform() < per * 3.0 {
                self.owed -= 1.0;
                self.note(x, (surge * 8.0).min(1.0));
            }
            let (mut l, mut r) = self.fm.tick(sr);
            for p in self.plucks.iter_mut() {
                if p.env.sounding() {
                    let env = p.env.tick(sr);
                    let y = p.lp.tick(
                        p.vco.tick(Wave::Pulse(25), p.hz, sr),
                        400.0 + 4000.0 * env,
                        0.3,
                        sr,
                    ) * env
                        * 0.3;
                    let (gl, gr) = pan(p.pan);
                    l += y * gl;
                    r += y * gr;
                }
            }
            // the hornet: a saw buzz, wavering, higher as it flees
            self.wobble += 6.0 / sr;
            let wob = toy_kit::voice::sine(self.wobble) * 0.02;
            let hz = 150.0 * (1.0 + wob) * (1.0 + 0.5 * flee);
            let buzz = self.buzz_lp.tick(
                self.buzz.tick(Wave::Saw, hz, sr),
                700.0 + 1200.0 * hv,
                0.2,
                sr,
            ) * (0.03 + 0.12 * hv);
            let (gl, gr) = pan(hx);
            l += buzz * gl;
            r += buzz * gr;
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
            put(frame, soft(l * 2.6), soft(r * 2.6));
        }
        self.owed = self.owed.max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_take_turns_between_the_two_voices() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut out = vec![0.0f32; 2 * 4800];
        ears.flips.set(200.0);
        ears.surge.set(0.05);
        s.render(&mut out, 2, 48_000.0);
        assert_eq!(s.episode, 1);
        assert!(out.iter().any(|v| v.abs() > 0.02));
        for _ in 0..10 {
            s.render(&mut out, 2, 48_000.0);
        }
        ears.flips.set(400.0);
        s.render(&mut out, 2, 48_000.0);
        assert_eq!(s.episode, 2, "a new wave after a quiet spell");
        assert!(out.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }
}
