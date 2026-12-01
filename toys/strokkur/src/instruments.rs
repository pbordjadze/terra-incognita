//! The players of the soundtrack, each as the thing it is: struck bodies as their modes (a drum skin's
//! inharmonic ratios, a gong's, two blocks of hardwood), the shamisen as a plucked string whose buzzing bridge
//! (the sawari) is a bend in the string's return, the noh flute's shriek (hishigi) as a breathy tone climbing,
//! and the studio's wind machine, a slatted drum turned against canvas, as noise swept by its turning.

use std::f32::consts::TAU;
use toy_kit::voice::rest;

/// The most modes a body rings with (the gong's nine).
const MODES: usize = 9;

/// A struck body: its modes ringing down, and the strike's own noise. Fixed size, so the audio thread
/// never allocates or frees one.
pub struct Hit {
    modes: [[f32; 4]; MODES], // freq Hz, amplitude, decay a sample, phase
    n: usize,
    glide: f32,
    glide_k: f32,
    noise: f32,
    noise_k: f32,
    noise_lp: f32,
    lp: f32,
    delay: u32,
    age: u32,
}

impl Hit {
    /// `spec`: (ratio, amplitude, seconds to fall by 60 dB) for each mode over `f0`.
    fn new(f0: f32, gain: f32, spec: &[(f32, f32, f32)], rate: f32) -> Hit {
        let mut modes = [[0.0; 4]; MODES];
        let n = spec.len().min(MODES);
        for (m, &(r, a, t60)) in modes.iter_mut().zip(spec) {
            *m = [f0 * r, a * gain, (-6.9 / (t60 * rate)).exp(), 0.0];
        }
        Hit {
            modes,
            n,
            glide: 0.0,
            glide_k: 1.0,
            noise: 0.0,
            noise_k: 0.0,
            noise_lp: 0.2,
            lp: 0.0,
            delay: 0,
            age: 0,
        }
    }
    fn glide(mut self, g: f32, secs: f32, rate: f32) -> Hit {
        self.glide = g;
        self.glide_k = (-1.0 / (secs * rate)).exp();
        self
    }
    fn noise(mut self, amp: f32, secs: f32, lp: f32, rate: f32) -> Hit {
        self.noise = amp;
        self.noise_k = (-6.9 / (secs * rate)).exp();
        self.noise_lp = lp;
        self
    }
    /// Waits `secs` before it sounds.
    pub fn after(mut self, secs: f32, rate: f32) -> Hit {
        self.delay = (secs * rate) as u32;
        self
    }

    pub fn done(&self) -> bool {
        self.delay == 0
            && self.noise < 1e-4
            && self.modes[..self.n].iter().all(|m| m[1].abs() < 1e-4)
    }

    pub fn next(&mut self, speed: f32, white: f32, rate: f32) -> f32 {
        if self.delay > 0 {
            self.delay -= 1;
            return 0.0;
        }
        self.age += 1;
        let bend = 1.0 + self.glide;
        self.glide = rest(self.glide * self.glide_k);
        let mut y = 0.0;
        for m in &mut self.modes[..self.n] {
            m[3] += TAU * m[0] * bend * speed / rate;
            if m[3] > TAU {
                m[3] -= TAU;
            }
            y += m[1] * m[3].sin();
            m[1] = rest(m[1] * m[2]);
        }
        self.lp = rest(self.lp + self.noise_lp * (white - self.lp));
        y += self.lp * self.noise;
        self.noise = rest(self.noise * self.noise_k);
        y
    }
}

/// The big barrel drum, struck soft: deep, its pitch sagging as the skin settles. `pitch` 1 is its own.
pub fn odaiko(strength: f32, pitch: f32, rate: f32) -> Hit {
    let spec = [
        (1.0, 1.0, 1.3),
        (1.59, 0.5, 0.6),
        (2.14, 0.32, 0.42),
        (2.3, 0.24, 0.35),
        (2.65, 0.18, 0.3),
        (2.92, 0.11, 0.22),
        (3.16, 0.08, 0.18),
    ];
    Hit::new(54.0 * pitch, 0.55 * strength, &spec, rate)
        .glide(0.14, 0.09, rate)
        .noise(0.5 * strength, 0.035, 0.06, rate)
}

/// A tap on the drum's wooden rim: far down, small.
pub fn ka(strength: f32, rate: f32) -> Hit {
    Hit::new(
        780.0,
        0.12 * strength,
        &[(1.0, 1.0, 0.06), (1.71, 0.6, 0.05), (2.62, 0.3, 0.03)],
        rate,
    )
    .noise(0.12 * strength, 0.008, 0.4, rate)
}

/// The gong (dora): a long shimmering ring, two of its modes a breath apart so it beats.
pub fn dora(strength: f32, pitch: f32, rate: f32) -> Hit {
    let spec = [
        (1.0, 0.8, 5.5),
        (1.006, 0.6, 5.0),
        (1.47, 0.55, 4.2),
        (1.98, 0.45, 3.6),
        (2.43, 0.4, 3.1),
        (2.91, 0.3, 2.6),
        (3.57, 0.25, 2.0),
        (4.12, 0.18, 1.6),
        (5.3, 0.12, 1.1),
    ];
    Hit::new(92.0 * pitch, 0.32 * strength, &spec, rate)
        .glide(-0.035, 0.6, rate)
        .noise(0.25 * strength, 0.05, 0.25, rate)
}

/// The clappers (hyōshigi): two blocks of hardwood struck together, a hard double crack.
pub fn hyoshigi(strength: f32, later: f32, rate: f32) -> [Hit; 2] {
    let spec = [
        (1.0, 1.0, 0.07),
        (1.65, 0.7, 0.05),
        (2.48, 0.5, 0.035),
        (3.6, 0.3, 0.02),
    ];
    let one = |d: f32, f: f32| {
        Hit::new(f, 0.4 * strength, &spec, rate)
            .noise(0.5 * strength, 0.006, 0.7, rate)
            .after(later + d, rate)
    };
    [one(0.0, 1650.0), one(0.013, 1720.0)]
}

/// A bubble bursting at the surface: a short tone that rises as it goes (a bubble's ring rises in pitch as
/// it nears the surface).
pub fn plop(strength: f32, f: f32, rate: f32) -> Hit {
    Hit::new(
        f,
        0.35 * strength,
        &[(1.0, 1.0, 0.07), (2.03, 0.15, 0.04)],
        rate,
    )
    .glide(-0.45, 0.025, rate)
}

/// The shamisen, plucked with its big plectrum: a string whose bridge buzzes against the neck (sawari).
/// The longest string's line (D3 at 96 kHz is 654 samples).
const LINE: usize = 1024;

pub struct Pluck {
    line: [f32; LINE],
    n: usize,
    at: usize,
    life: u32,
    gain: f32,
}

impl Pluck {
    pub fn new(f: f32, gain: f32, seed: &mut u32, rate: f32) -> Pluck {
        let n = ((rate / f) as usize).clamp(4, LINE);
        let mut line = [0.0; LINE];
        for (k, l) in line.iter_mut().enumerate().take(n) {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            let w = (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            // the plectrum strikes near the end: the burst is bright, and a little lopsided
            let shape = 1.0 - (k as f32 / n as f32 - 0.15).abs();
            *l = w * 0.6 + shape * 0.5;
        }
        Pluck {
            line,
            n,
            at: 0,
            life: (rate * 2.5) as u32,
            gain,
        }
    }
    pub fn done(&self) -> bool {
        self.life == 0
    }
    pub fn sample(&mut self) -> f32 {
        if self.life == 0 {
            return 0.0;
        }
        self.life -= 1;
        let n = self.n;
        let a = self.line[self.at];
        let b = self.line[(self.at + 1) % n];
        let mut y = 0.5 * (a + b) * 0.996;
        // the sawari: past a little, the string touches the neck and is bent back
        if y > 0.18 {
            y = 0.18 + (y - 0.18) * 0.35;
        }
        self.line[self.at] = rest(y);
        self.at = (self.at + 1) % n;
        a * self.gain
    }
}

/// The noh flute's shriek: breath climbing to a piercing high note as the bulge rises, cut off at the burst.
pub struct Flute {
    t: f32,
    dur: f32,
    phase: f32,
    lp: f32,
    pub gone: bool,
    cut_at: f32,
}

impl Flute {
    pub fn new(dur: f32) -> Flute {
        Flute {
            t: 0.0,
            dur: dur.max(0.3),
            phase: 0.0,
            lp: 0.0,
            gone: false,
            cut_at: 0.0,
        }
    }
    pub fn cut(&mut self) {
        if !self.gone {
            self.gone = true;
            self.cut_at = self.t;
        }
    }
    pub fn finished(&self) -> bool {
        (self.gone && self.t > self.cut_at + 0.15) || self.t > self.dur + 1.5
    }
    /// `pace`: the scene's seconds to each of the reader's (its rise keeps to the bulge's); `speed`: the pitch.
    pub fn next(&mut self, white: f32, speed: f32, pace: f32, rate: f32) -> f32 {
        if self.finished() {
            return 0.0;
        }
        self.t += pace / rate;
        let k = (self.t / self.dur).min(1.0);
        let f = 1150.0 + 1500.0 * k * k + 18.0 * (self.t * 31.0).sin();
        self.phase = (self.phase + TAU * f * speed / rate) % TAU;
        self.lp += 0.3 * (white - self.lp);
        let env = (k * 3.0).min(1.0)
            * if self.gone {
                (1.0 - (self.t - self.cut_at) / 0.15).max(0.0)
            } else {
                1.0
            };
        env * 0.1 * (self.phase.sin() + 0.18 * (2.0 * self.phase).sin() + 0.6 * self.lp)
    }
}

/// The wind machine: canvas over a turning drum of slats, its swish rising and falling as each slat passes.
#[derive(Default)]
pub struct WindMachine {
    turn: f32,
    bp: [f32; 2],
}

impl WindMachine {
    pub fn next(&mut self, white: f32, level: f32, speed: f32, rate: f32) -> f32 {
        let rps = 0.5 + 1.6 * level;
        self.turn = (self.turn + rps * speed / rate) % 1.0;
        let slat = (self.turn * 8.0 * TAU).sin() * 0.5 + 0.5;
        // a band of noise swept up and down with the slats (a state-variable filter: low, band)
        let fc = 450.0 + 1000.0 * slat * level;
        let f = 2.0 * (std::f32::consts::PI * fc / rate).sin();
        let high = white - self.bp[0] - 0.5 * self.bp[1];
        self.bp[1] = rest(self.bp[1] + f * high);
        self.bp[0] = rest(self.bp[0] + f * self.bp[1]);
        self.bp[1] * level * (0.5 + 0.5 * slat) * 0.35
    }
}
