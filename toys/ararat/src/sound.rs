//! The sound, as an Armenfilm cartoon of the early 1980s might have carried it on its optical track: a duduk
//! and its dam (the drone the second player holds), and the period's Soviet synthesizer. Driven by the air:
//! the wind is the dam, bowed louder and brighter as it blows harder, with its breath of noise; each forming
//! cloud edge swells a duophonic synth chord (Formanta's Polivoks, 1982, two saws through a filter that
//! opens as the plates condense); each evaporating edge is a hiss; a held finger breathes, and the duduk
//! plays while it does, higher the higher it breathes. All of it through a 35 mm optical track's narrow
//! band and its hiss.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The duduk's mode: A, B, C, D, E, F, G♯ (an A minor with a raised seventh), in Hz from A3.
const MODE: [f32; 8] = [220.0, 246.9, 261.6, 293.7, 329.6, 349.2, 415.3, 440.0];
/// The dam's note (A2).
const DAM: f32 = 110.0;

#[derive(Default, Clone, Copy)]
struct Levels {
    /// the wind, 0..1
    wind: f32,
    /// the clouds forming and evaporating now, 0..1
    forming: f32,
    drying: f32,
    /// a breath held (0..1) and how high (0..1)
    breath: f32,
    height: f32,
    /// a new note struck: its count, and which step of the mode
    struck: u32,
    step: u32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Levels>>);

impl Sound {
    pub fn set(&self, wind: f32, forming: f32, drying: f32, breath: f32, height: f32) {
        if let Ok(mut l) = self.0.lock() {
            l.wind = wind;
            l.forming = forming;
            l.drying = drying;
            l.breath = breath;
            l.height = height;
        }
    }
    /// A duduk note at once: a touch, or a plate newly formed (`step` up the mode).
    pub fn strike(&self, step: u32) {
        if let Ok(mut l) = self.0.lock() {
            l.struck = l.struck.wrapping_add(1);
            l.step = step;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            now: Levels::default(),
            heard: 0,
            seed: 0x0A2A_27A7,
            ph: [0.0; 6],
            lp: [0.0; 10],
            bp: [[0.0; 2]; 3],
            duduk: 0.0,
            note: MODE[0],
            pitch: MODE[0],
            bloom: 0.0,
            t: 0.0,
        })
    }
}

struct Voice {
    shared: Arc<Mutex<Levels>>,
    now: Levels,
    heard: u32,
    seed: u32,
    ph: [f32; 6],
    lp: [f32; 10],
    bp: [[f32; 2]; 3],
    /// the duduk's loudness, the note it is heading for and the pitch it is at (it slides, as a reed does)
    duduk: f32,
    note: f32,
    pitch: f32,
    /// a struck note's swell
    bloom: f32,
    t: f64,
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// A saw at `hz`, kept from aliasing with a polyBLEP.
    fn saw(&mut self, i: usize, hz: f32, rate: f32) -> f32 {
        let dt = (hz / rate).min(0.45);
        self.ph[i] = (self.ph[i] + dt).fract();
        let p = self.ph[i];
        let mut s = 2.0 * p - 1.0;
        if p < dt {
            let x = p / dt;
            s -= x + x - x * x - 1.0;
        } else if p > 1.0 - dt {
            let x = (p - 1.0) / dt;
            s -= x * x + x + x + 1.0;
        }
        s
    }

    /// A two-pole band-pass (state-variable) at `hz` with damping `q`.
    fn band(&mut self, i: usize, x: f32, hz: f32, q: f32, rate: f32) -> f32 {
        let f = 2.0 * (std::f32::consts::PI * hz / rate).sin();
        let [low, bandv] = self.bp[i];
        let low = low + f * bandv;
        let high = x - low - q * bandv;
        let bandv = bandv + f * high;
        self.bp[i] = [low, bandv];
        bandv
    }

    fn follow(&mut self, target: Levels) {
        let k = 0.0006;
        self.now.wind += (target.wind - self.now.wind) * k;
        self.now.forming += (target.forming - self.now.forming) * k * 2.0;
        self.now.drying += (target.drying - self.now.drying) * k;
        self.now.breath += (target.breath - self.now.breath) * k * 1.5;
        self.now.height += (target.height - self.now.height) * k;
        // a level gliding to silence ends there
        for v in [
            &mut self.now.wind,
            &mut self.now.forming,
            &mut self.now.drying,
            &mut self.now.breath,
            &mut self.now.height,
        ] {
            *v = quiet(*v);
        }
        if target.struck != self.heard {
            self.heard = target.struck;
            self.note = MODE[(target.step as usize).min(MODE.len() - 1)];
            self.bloom = 1.0;
        } else if target.breath > 0.05 {
            let step = (target.height.clamp(0.0, 0.999) * MODE.len() as f32) as usize;
            self.note = MODE[step];
        }
    }

    fn sample(&mut self, rate: f32) -> (f32, f32) {
        let n = self.noise();
        let w = self.now.wind;
        // the dam: a reed's buzz on A2, darker in light wind, brighter and louder as it blows
        let dam = self.saw(0, DAM * (1.0 + 0.002 * (self.t as f32 * 0.7).sin()), rate);
        let cut = 0.02 + 0.06 * w;
        self.lp[0] += cut * (dam - self.lp[0]);
        self.lp[1] += cut * (self.lp[0] - self.lp[1]);
        let dam = self.lp[1] * (0.10 + 0.22 * w);
        // the wind's breath over it: noise bowed through the dam's own harmonics
        let gust = self.band(0, n, 220.0 + 330.0 * w, 0.08, rate) * 0.05 * w;
        let air = self.band(1, n, 700.0 + 900.0 * w, 0.6, rate) * 0.05 * w * w;
        // the plates forming: two saws a fifth apart, their filter opening with the condensing
        let f = self.now.forming;
        let s1 = self.saw(1, 164.8, rate) + self.saw(2, 247.3, rate);
        let open = 0.01 + 0.09 * f;
        self.lp[2] += open * (s1 - self.lp[2]);
        self.lp[3] += open * (self.lp[2] - self.lp[3]);
        let swell = self.lp[3] * 0.10 * f;
        // the evaporating edges: a hiss
        self.lp[4] += 0.5 * (n - self.lp[4]);
        let hiss = (n - self.lp[4]) * 0.07 * self.now.drying;
        // the duduk: a slow-speaking reed, breathy, with its vibrato, sliding between notes
        self.pitch += (self.note - self.pitch) * 0.0015;
        self.bloom = quiet(self.bloom * 0.99993);
        let speak = self.now.breath.max(self.bloom * 0.8);
        self.duduk = quiet(
            self.duduk + (speak - self.duduk) * if speak > self.duduk { 0.0004 } else { 0.00012 },
        );
        let vib = 1.0 + 0.006 * (self.t as f32 * 5.4).sin() * self.duduk;
        let reed = self.saw(3, self.pitch * vib, rate);
        let body = self.band(2, reed, self.pitch * 3.0, 0.9, rate);
        self.lp[5] += 0.12 * (reed - self.lp[5]);
        let breath = n * 0.05;
        let duduk = (self.lp[5] * 0.55 + body * 0.35 + breath) * 0.55 * self.duduk;
        let mid = dam + gust + air + swell + hiss;
        (mid + duduk * 0.9, mid * 0.92 + duduk)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let target = self.shared.lock().map(|l| *l).unwrap_or_default();
        let frames = out.len() / channels.max(1);
        let r = rate as f32;
        // the optical track: its band ends near 6 kHz
        let band = 1.0 - (-std::f32::consts::TAU * 6000.0 / r).exp();
        for fr in 0..frames {
            self.follow(target);
            let (l, rr) = self.sample(r);
            let floor = self.noise() * 0.004;
            self.lp[6] += band * (l + floor - self.lp[6]);
            self.lp[7] += band * (rr + floor - self.lp[7]);
            let (left, right) = (soft(self.lp[6] * 2.1), soft(self.lp[7] * 2.1));
            if channels >= 2 {
                out[fr * channels] = left;
                out[fr * channels + 1] = right;
                for c in 2..channels {
                    out[fr * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[fr] = 0.5 * (left + right);
            }
            self.t += 1.0 / rate;
        }
    }
}

/// A level or swell below hearing is silence: left to glide, it and what it scales sink into subnormal
/// numbers, which cost the processor many times a normal one.
fn quiet(x: f32) -> f32 {
    if x.abs() < 1e-6 {
        0.0
    } else {
        x
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
