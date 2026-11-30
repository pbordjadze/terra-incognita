//! What the grove sounds like: a soft papery patter, quicker and fuller the more of them are in the air
//! (Calvert, Brower and Lawton heard the tempo of the butterflies' collisions with each other and the
//! boughs rise as the cloud set them flying), and the wind of a gust.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Default, Clone, Copy)]
struct Levels {
    flying: f32,
    gust: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    /// The share of them flying (0..1) and the gust (0..1).
    pub fn set(&self, flying: f32, gust: f32) {
        if let Ok(mut l) = self.0.lock() {
            *l = Levels { flying, gust };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            seed: 0x0B5E_7A11,
            hp: [0.0; 2],
            wind: [0.0; 2],
            env: 0.0,
        })
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    seed: u32,
    hp: [f32; 2],
    wind: [f32; 2],
    env: f32,
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let want = self.shared.lock().map(|l| *l).unwrap_or_default();
        let frames = out.len() / channels.max(1);
        let k = 1.0 - (-1.0 / (0.1 * rate)).exp() as f32;
        let decay = (-1.0 / (0.004 * rate)).exp() as f32;
        for f in 0..frames {
            self.now.flying += (want.flying - self.now.flying) * k;
            self.now.gust += (want.gust - self.now.gust) * k;
            // a wing's tick now and then: more of them the more are flying
            let rate_hz = 6.0 + 900.0 * self.now.flying.sqrt();
            if (self.noise() * 0.5 + 0.5) < rate_hz / rate as f32 {
                self.env = 0.4 + 0.6 * (self.noise() * 0.5 + 0.5);
            }
            self.env *= decay;
            let n = self.noise();
            // high-passed: papery
            self.hp[0] += (n - self.hp[0]) * 0.35;
            let tick = (n - self.hp[0]) * self.env * 0.16 * (0.25 + self.now.flying.sqrt());
            // the gust: low, breathy
            let m = self.noise();
            self.wind[0] += (m - self.wind[0]) * 0.02;
            self.wind[1] += (self.wind[0] - self.wind[1]) * 0.02;
            let wind = self.wind[1] * 5.0 * self.now.gust;
            let s = (tick + wind).clamp(-1.0, 1.0);
            for ch in 0..channels {
                out[f * channels + ch] = s;
            }
        }
    }
}
