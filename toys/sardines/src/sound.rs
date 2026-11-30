//! What a diver hears under the bait ball, softly: the sea's hush, each gannet's hit a muffled thump (divers
//! hear "cannons firing", African Birdlife), and now and then a dolphin's whistle, rising.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Default)]
struct Shared {
    thumps: Vec<f32>,
    whistles: u32,
    busy: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    /// A gannet hit the water this hard (m/s).
    pub fn thump(&self, speed: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.thumps.len() < 8 {
                s.thumps.push((speed / 25.0).clamp(0.2, 1.0));
            }
        }
    }
    pub fn whistle(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.whistles = s.whistles.saturating_add(1).min(2);
        }
    }
    /// How much is going on (0..1): the hush's swell.
    pub fn busy(&self, b: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.busy = b;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            seed: 0x051A_D1E5,
            lp: [0.0; 4],
            hits: Vec::new(),
            calls: Vec::new(),
            busy: 0.0,
            t: 0.0,
        })
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    seed: u32,
    lp: [f32; 4],
    /// thumps sounding: age (s), loudness, its own low-pass state
    hits: Vec<[f32; 3]>,
    /// whistles sounding: age (s), start pitch
    /// whistles: how long sounding (s), the base pitch (Hz), the phase (rad)
    calls: Vec<[f32; 3]>,
    busy: f32,
    t: f64,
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
        let mut busy = self.busy;
        if let Ok(mut s) = self.shared.lock() {
            for a in s.thumps.drain(..) {
                self.hits.push([0.0, a, 0.0]);
            }
            for _ in 0..s.whistles {
                let p = 7000.0 + 3000.0 * (self.t.sin() as f32).abs();
                self.calls.push([0.0, p, 0.0]);
            }
            s.whistles = 0;
            busy = s.busy;
        }
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / rate as f32;
        let k = 1.0 - (-dt / 0.5).exp();
        let a1 = (std::f64::consts::TAU * 300.0 / rate) as f32;
        let a2 = (std::f64::consts::TAU * 90.0 / rate) as f32;
        for f in 0..frames {
            self.busy += (busy - self.busy) * k;
            let n = self.noise();
            // the hush: noise under a few hundred hertz, slowly swelling
            self.lp[0] += (n - self.lp[0]) * a1;
            self.lp[1] += (self.lp[0] - self.lp[1]) * a1;
            let swell = 0.7 + 0.3 * ((self.t * 0.23).sin() as f32);
            let mut s = self.lp[1] * 0.5 * swell * (0.5 + 0.5 * self.busy);
            // thumps: a burst of noise through a low filter, falling away in a fifth of a second
            for h in &mut self.hits {
                h[0] += dt;
                let env = (-h[0] / 0.09).exp() * h[1];
                h[2] += (n * 2.5 - h[2]) * a2 * 2.0;
                s += h[2] * env * 1.4 + (std::f32::consts::TAU * 55.0 * h[0]).sin() * env * 0.25;
            }
            self.hits.retain(|h| h[0] < 0.6);
            for c in &mut self.calls {
                c[0] += dt;
                let len = 0.55;
                let x = c[0] / len;
                let env = (x * (1.0 - x)).max(0.0) * 4.0;
                let pitch = c[1] * (1.0 + 0.5 * x + 0.08 * (x * 25.0).sin());
                c[2] = (c[2] + std::f32::consts::TAU * pitch * dt) % std::f32::consts::TAU;
                s += c[2].sin() * env * 0.018;
            }
            self.calls.retain(|c| c[0] < 0.55);
            self.t += dt as f64;
            let s = s.clamp(-1.0, 1.0);
            for ch in 0..channels {
                out[f * channels + ch] = s;
            }
        }
    }
}
