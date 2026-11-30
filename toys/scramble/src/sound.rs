//! What the crossing sounds like from the roof: the crowd's murmur, as loud as there are people crossing
//! and waiting, and while the walk light is lit the guidance tones Japan's accessible signals play, call
//! and answer from the two ends about every 1.5 seconds: a chick's "piyo" and "piyo-piyo" one way, a
//! cuckoo's "kakkō" and "ka-kakkō" the other (SOURCES.md; synthesised, quiet).

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Default, Clone, Copy)]
struct Levels {
    crowd: f32,
    walk: bool,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    /// How many cross and wait, whether the walk light is lit, whether the reader walks one.
    pub fn set(&self, crossing: f32, waiting: f32, walk: bool, yours: bool) {
        let crowd =
            ((crossing + 0.5 * waiting) / 900.0).sqrt().min(1.2) * if yours { 1.1 } else { 1.0 };
        if let Ok(mut l) = self.0.lock() {
            *l = Levels { crowd, walk };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            crowd: 0.0,
            seed: 0x5C2A_3B1E,
            lp: [0.0; 2],
            hp: 0.0,
            t: 0.0,
            walk_t: -1.0,
        })
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    crowd: f32,
    seed: u32,
    lp: [f32; 2],
    hp: f32,
    t: f64,
    /// seconds since the walk light lit, or below 0 while it is dark
    walk_t: f64,
}

/// The guidance tones, one every 1.5 s in turn: chirps for piyo, two falling notes for kakkō.
fn tone(k: usize, s: f32) -> f32 {
    let chirp = |s: f32| {
        if !(0.0..0.09).contains(&s) {
            return 0.0;
        }
        let f = 2400.0 + 9000.0 * s;
        (TAU * f * s).sin() * (1.0 - s / 0.09) * (s / 0.01).min(1.0)
    };
    let note = |s: f32, f: f32, l: f32| {
        if !(0.0..l).contains(&s) {
            return 0.0;
        }
        (TAU * f * s).sin() * (1.0 - s / l).powf(0.5) * (s / 0.01).min(1.0)
    };
    match k % 4 {
        0 => chirp(s),
        1 => chirp(s) + chirp(s - 0.14),
        2 => note(s, 1070.0, 0.16) + note(s - 0.2, 860.0, 0.3),
        _ => note(s, 1070.0, 0.08) + note(s - 0.11, 1070.0, 0.14) + note(s - 0.31, 860.0, 0.3),
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let want = self.shared.lock().map(|l| *l).unwrap_or_default();
        let frames = out.len() / channels.max(1);
        let k = 1.0 - (-1.0 / (0.25 * rate)).exp() as f32;
        let a = (std::f64::consts::TAU * 700.0 / rate) as f32;
        for f in 0..frames {
            self.crowd += (want.crowd - self.crowd) * k;
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            let n = (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            // a murmur: noise under 700 Hz, its deepest part taken off
            self.lp[0] += (n - self.lp[0]) * a;
            self.lp[1] += (self.lp[0] - self.lp[1]) * a;
            self.hp += (self.lp[1] - self.hp) * 0.002;
            let murmur = (self.lp[1] - self.hp) * 0.9 * self.crowd;
            self.t += 1.0 / rate;
            if want.walk {
                if self.walk_t < 0.0 {
                    self.walk_t = 0.0;
                }
                self.walk_t += 1.0 / rate;
            } else {
                self.walk_t = -1.0;
            }
            let mut guide = 0.0;
            if self.walk_t >= 0.0 {
                let i = (self.walk_t / 1.5) as usize;
                let s = (self.walk_t - i as f64 * 1.5) as f32;
                guide = tone(i, s) * 0.045;
            }
            let s = (murmur + guide).clamp(-1.0, 1.0);
            for ch in 0..channels {
                out[f * channels + ch] = s;
            }
        }
    }
}
