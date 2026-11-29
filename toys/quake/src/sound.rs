//! What the place you stand hears: the ground's rumble as the waves pass, low noise as loud as the shaking
//! there, and, when the alert goes out, two soft notes (the phones in every pocket).

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Default, Clone, Copy)]
struct Levels {
    rumble: f32,
    chime: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    /// The rumble (0..1) and the alert's chime (1 as it goes out, falling to 0).
    pub fn set(&self, rumble: f32, chime: f32) {
        if let Ok(mut l) = self.0.lock() {
            *l = Levels { rumble, chime };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            seed: 0x5EE5_1A1C,
            lp: [0.0; 3],
            t: 0.0,
        })
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    seed: u32,
    lp: [f32; 3],
    t: f64,
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let want = self.shared.lock().map(|l| *l).unwrap_or_default();
        let frames = out.len() / channels.max(1);
        let k = 1.0 - (-1.0 / (0.03 * rate)).exp() as f32;
        for f in 0..frames {
            self.now.rumble += (want.rumble - self.now.rumble) * k;
            self.now.chime += (want.chime - self.now.chime) * k;
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 17;
            self.seed ^= self.seed << 5;
            let n = (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            // three one-pole low-passes: a deep rumble, under 60 Hz or so
            let a = (std::f64::consts::TAU * 45.0 / rate) as f32;
            self.lp[0] += (n - self.lp[0]) * a;
            self.lp[1] += (self.lp[0] - self.lp[1]) * a;
            self.lp[2] += (self.lp[1] - self.lp[2]) * a;
            let rumble = self.lp[2] * 9.0 * self.now.rumble.min(1.0);
            self.t += 1.0 / rate;
            let c = self.now.chime;
            let note = if (self.t * 2.5).fract() < 0.5 {
                880.0
            } else {
                660.0
            };
            let chime = (std::f64::consts::TAU * note * self.t).sin() as f32 * 0.12 * c * c;
            let s = (rumble + chime).clamp(-1.0, 1.0);
            for ch in 0..channels {
                out[f * channels + ch] = s;
            }
        }
    }
}
