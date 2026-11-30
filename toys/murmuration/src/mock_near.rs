//! Sound mockup "near" (not for merging): the same simulation heard in stereo and closer to the
//! physics. The far flock is a hush placed where it is and dulled by the air with distance; each bird
//! passing close is its own whoosh that sweeps across the ears and drops in pitch as it goes by; your
//! bird's wingbeats are a soft clap of feathers in step with the one seen.

use crate::wind::{get, Ears};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use toy_kit::Synth;

struct Grain {
    t: f32,
    len: f32,
    pan0: f32,
    pan1: f32,
    f0: f32,
    f1: f32,
    amp: f32,
    s: [f32; 2],
}

pub(crate) struct Near {
    ears: Arc<Ears>,
    seed: u32,
    pink: [[f32; 3]; 2],
    lp: [f32; 2],
    bp: [[f32; 2]; 2],
    wing: [f32; 2],
    lv: [f32; 6],
    phase: f32,
    clap: f32,
    grains: Vec<Grain>,
}

fn svf(s: &mut [f32; 2], x: f32, f: f32, q: f32) -> f32 {
    let low = s[0] + f * s[1];
    let high = x - low - q * s[1];
    let band = f * high + s[1];
    s[0] = low;
    s[1] = band;
    band
}

impl Near {
    pub(crate) fn new(ears: Arc<Ears>) -> Near {
        Near {
            ears,
            seed: 0x2468_ace1,
            pink: [[0.0; 3]; 2],
            lp: [0.0; 2],
            bp: [[0.0; 2]; 2],
            wing: [0.0; 2],
            lv: [0.0; 6],
            phase: 0.0,
            clap: 0.0,
            grains: Vec::new(),
        }
    }
    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }
    fn noise(&mut self) -> f32 {
        self.rnd() * 2.0 - 1.0
    }
}

impl Synth for Near {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let fr = |hz: f32| 2.0 * (PI * hz.min(sr * 0.2) / sr).sin();
        let target = [
            get(&self.ears.murmur),
            get(&self.ears.pass),
            get(&self.ears.wings),
            get(&self.ears.pan),
            get(&self.ears.pass_pan),
            get(&self.ears.dist),
        ];
        let beat = get(&self.ears.rate).max(1.0);
        for frame in out.chunks_mut(channels) {
            for k in 0..6 {
                self.lv[k] += (target[k] - self.lv[k]) * 0.0004;
            }
            let [murmur, pass, wings, pan, pass_pan, dist] = self.lv;
            // The far flock: decorrelated pink noise in each ear, dulled by distance (air absorbs the
            // highs), placed by constant-power pan.
            let cutoff = (5200.0 * (60.0 / dist.max(1.0)).powf(0.8)).clamp(500.0, 7000.0);
            let mut hush = [0.0f32; 2];
            for (ch, h) in hush.iter_mut().enumerate() {
                let w = self.noise();
                let p = &mut self.pink[ch];
                p[0] = 0.997 * p[0] + 0.03 * w;
                p[1] = 0.96 * p[1] + 0.12 * w;
                p[2] = 0.6 * p[2] + 0.4 * w;
                let pink = p[0] + p[1] + p[2] * 0.5;
                let band = svf(&mut self.bp[ch], pink, fr(480.0), 0.9);
                self.lp[ch] += (band - self.lp[ch]) * (1.0 - (-TAU * cutoff / sr).exp());
                *h = self.lp[ch] * murmur * 0.55;
            }
            let a = (pan * 0.8 + 1.0) * PI / 4.0;
            let (gl, gr) = (a.cos(), a.sin());
            let mut l = hush[0] * gl * 1.2 + hush[1] * 0.25;
            let mut r = hush[1] * gr * 1.2 + hush[0] * 0.25;
            // Close passes: one whoosh per bird, more of them the more birds pass and the faster.
            if self.grains.len() < 24 && self.rnd() < pass * 26.0 / sr {
                let side = (pass_pan + (self.rnd() - 0.5) * 0.9).clamp(-1.0, 1.0);
                let len = 0.22 + 0.35 * self.rnd();
                let f0 = 1800.0 + 2200.0 * self.rnd();
                let pan1 = (-side * 0.6 + (self.rnd() - 0.5) * 0.4).clamp(-1.0, 1.0);
                let amp = 0.10 + 0.14 * self.rnd();
                self.grains.push(Grain {
                    t: 0.0,
                    len,
                    pan0: side,
                    pan1,
                    f0,
                    f1: f0 * 0.45,
                    amp,
                    s: [0.0; 2],
                });
            }
            let mut gs = std::mem::take(&mut self.grains);
            for g in gs.iter_mut() {
                let x = g.t / g.len;
                let env = (PI * x).sin().powi(2) * (1.0 - x * 0.4);
                let f = g.f0 + (g.f1 - g.f0) * x;
                let w = self.noise();
                let v = svf(&mut g.s, w, fr(f), 0.7) * env * g.amp;
                let p = g.pan0 + (g.pan1 - g.pan0) * x;
                let a = (p + 1.0) * PI / 4.0;
                l += v * a.cos();
                r += v * a.sin();
                g.t += 1.0 / sr;
            }
            gs.retain(|g| g.t < g.len);
            self.grains = gs;
            // Your bird: a clap of feathers at the top of each stroke, and the air of the downstroke.
            let before = self.phase;
            self.phase = (self.phase + beat / sr) % 1.0;
            if self.phase < before {
                self.clap = 1.0;
            }
            self.clap *= 1.0 - 60.0 / sr;
            let w = self.noise();
            let down = (0.5 - 0.5 * (self.phase * TAU).cos()).powi(3);
            let air = svf(&mut self.wing, w, fr(2600.0), 1.3) * (down * 0.6 + self.clap * 1.4);
            let v = air * wings * 0.16;
            l += v;
            r += v;
            let (l, r) = (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0));
            if channels >= 2 {
                frame[0] = l;
                frame[1] = r;
                for c in frame.iter_mut().skip(2) {
                    *c = 0.0;
                }
            } else {
                frame[0] = 0.5 * (l + r);
            }
        }
    }
}
