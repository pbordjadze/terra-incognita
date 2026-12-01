//! What a knock in the ice sounds like where you stand: the ice sheet floating on deep water is a plate
//! that carries bending (flexural) waves, and their speed depends on their pitch. The dispersion relation
//! for a floating elastic plate on deep water (Bennetts 2025, eq. 13b, with the water deep enough that
//! tanh(κH) = 1):
//!
//! ```text
//! (D κ⁴ + ρw g − m ω²) κ = ρw ω²,   D = E h³ / 12(1 − ν²),  m = ρi h
//! ```
//!
//! gives, for metre-thick ice, group speeds from about 400 m/s at 10 Hz up to some 2,300 m/s near 500 Hz,
//! where the thin-plate law gives way (the phase speed can't pass the ice's shear wave; capped here as a
//! smooth limit at 1,750 m/s). A knock's high notes arrive first, all together (a ping), then its lower
//! and lower notes, ever more spread the farther it came: a falling "pew", a "bwowop". By stationary phase,
//! at time τ after a knock x metres off you hear the frequency whose group speed is x/τ, as loud as the
//! knock's spectrum there over the square root of how fast that frequency sweeps by.

use std::f32::consts::TAU;

const E: f32 = 9.0e9;
const NU: f32 = 0.33;
const RHO_I: f32 = 917.0;
const RHO_W: f32 = 1000.0;
const G: f32 = 9.81;
/// The ice (m).
const H: f32 = 1.0;
/// The phase speed's ceiling (m/s): about the ice's shear wave.
const C_CAP: f32 = 1750.0;
/// The lowest pitch followed (Hz): below it the knock is over.
const F_LO: f32 = 9.0;
/// Pitch-dependent loss in the ice, per Hz per metre (drawn: the far knocks lose their top).
const LOSS: f32 = 1.2e-6;
/// How many speeds the table holds.
const N: usize = 768;

/// For each arriving speed (from the slowest followed to the fastest), the pitch heard then and how
/// loud the sweep is there.
pub struct Table {
    pub v_lo: f32,
    pub v_hi: f32,
    f: Vec<f32>,
    g: Vec<f32>,
    sine: Vec<f32>,
}

/// ω for wavenumber κ, the phase speed capped.
fn omega(k: f32) -> f32 {
    let d = E * H * H * H / (12.0 * (1.0 - NU * NU));
    let m = RHO_I * H;
    let w = ((d * k.powi(4) + RHO_W * G) * k / (RHO_W + m * k)).sqrt();
    let c = w / k;
    let c2 = (c.powi(-4) + C_CAP.powi(-4)).powf(-0.25);
    c2 * k
}

impl Table {
    pub fn new() -> Table {
        // along the wavenumbers: pitch and group speed, up to the group speed's peak
        let mut fs = Vec::new();
        let mut vs = Vec::new();
        let mut k = 0.01f32;
        while k < 40.0 {
            let dk = k * 0.002;
            let vg = (omega(k + dk) - omega(k - dk)) / (2.0 * dk);
            let f = omega(k) / TAU;
            if f >= F_LO * 0.8 {
                if let Some(&last) = vs.last() {
                    if vg <= last {
                        break;
                    }
                }
                fs.push(f);
                vs.push(vg);
            }
            k *= 1.004;
        }
        let v_lo = vs.first().copied().unwrap_or(400.0);
        let v_hi = vs.last().copied().unwrap_or(2000.0);
        let mut f = Vec::with_capacity(N);
        let mut g = Vec::with_capacity(N);
        let mut j = 0;
        for i in 0..N {
            let v = v_lo + (v_hi - v_lo) * i as f32 / (N - 1) as f32;
            while j + 2 < vs.len() && vs[j + 1] < v {
                j += 1;
            }
            let (va, vb) = (vs[j], vs[j + 1].max(vs[j] + 1e-3));
            let u = ((v - va) / (vb - va)).clamp(0.0, 1.0);
            let fi = fs[j] + (fs[j + 1] - fs[j]) * u;
            // how fast the speed changes with pitch: slow near the peak, where the notes pile up
            let dvdf = ((vb - va) / (fs[j + 1] - fs[j]).max(1e-3)).max(0.6);
            f.push(fi);
            g.push(v / dvdf.sqrt());
        }
        let top = g.iter().copied().fold(1e-6, f32::max);
        for x in g.iter_mut() {
            *x /= top;
        }
        let sine = (0..2048).map(|i| (i as f32 / 2048.0 * TAU).sin()).collect();
        Table {
            v_lo,
            v_hi,
            f,
            g,
            sine,
        }
    }

    /// The pitch (Hz) and loudness heard when the waves arriving travel at `v` m/s.
    pub fn at(&self, v: f32) -> (f32, f32) {
        let u =
            ((v - self.v_lo) / (self.v_hi - self.v_lo) * (N - 1) as f32).clamp(0.0, (N - 1) as f32);
        let i = (u as usize).min(N - 2);
        let a = u - i as f32;
        (
            self.f[i] + (self.f[i + 1] - self.f[i]) * a,
            self.g[i] + (self.g[i + 1] - self.g[i]) * a,
        )
    }

    pub fn sin(&self, phase: f32) -> f32 {
        self.sine[((phase.rem_euclid(1.0)) * 2048.0) as usize & 2047]
    }
}

impl Default for Table {
    fn default() -> Self {
        Table::new()
    }
}

/// What made the knock, which sets its spectrum: a stone's sharp touch is bright, a crack's break is
/// broad and heavy, a shove of the ridge heavier still.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    Bright,
    Broad,
    Heavy,
}

/// One knock heard through the ice.
pub struct Arrival {
    x: f32,
    amp: f32,
    src: Source,
    tau: f32,
    phase: f32,
    /// whether the high notes outrun the low (the switch); if not, everything arrives at once
    disperse: bool,
    pub done: bool,
    seed: u32,
}

impl Arrival {
    pub fn new(x: f32, amp: f32, src: Source, disperse: bool, seed: u32) -> Arrival {
        Arrival {
            x: x.max(1.5),
            amp,
            src,
            tau: 0.0,
            phase: 0.0,
            disperse,
            done: false,
            seed: seed | 1,
        }
    }

    /// A rough loudness, to choose which to drop when too many sound at once.
    pub fn weight(&self) -> f32 {
        self.amp / (1.0 + self.x / 30.0) / (1.0 + self.tau)
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 8_388_608.0 - 1.0
    }

    /// The next sample.
    pub fn next(&mut self, t: &Table, dt: f32) -> f32 {
        self.tau += dt;
        let near = 1.0 / (1.0 + self.x / 400.0);
        if !self.disperse {
            // every pitch at one speed: one short knock, a thud with a click on it
            let t0 = self.x / 1800.0;
            let u = self.tau - t0;
            if u < 0.0 {
                return 0.0;
            }
            if u > 0.25 {
                self.done = true;
            }
            let thud = t.sin(u * 70.0) * (-u / 0.05).exp();
            let click = self.noise() * (-u / 0.004).exp();
            return self.amp * near * (0.9 * thud + 0.5 * click);
        }
        let v = self.x / self.tau.max(1e-4);
        if v > t.v_hi * 1.25 {
            return 0.0;
        }
        // the first arrival: the pitches above the peak all together, a short bright ping
        let ping = {
            let u = self.tau - self.x / (t.v_hi * 1.25);
            if (0.0..0.03).contains(&u) {
                self.noise() * (-u / 0.002).exp() * 0.06 * (-self.x / 250.0).exp()
            } else {
                0.0
            }
        };
        if v > t.v_hi {
            return self.amp * near * ping;
        }
        if v < t.v_lo {
            self.done = true;
            return 0.0;
        }
        let (f, g) = t.at(v);
        let spectrum = match self.src {
            Source::Bright => 1.0 / (1.0 + (60.0 / f).powi(2)),
            Source::Broad => (f / 120.0).powf(-0.25).min(1.6),
            Source::Heavy => (f / 60.0).powf(-0.6).min(2.2),
        };
        let loss = (-LOSS * f * self.x).exp();
        // the onset eases in over a few milliseconds from the ping
        let ease = ((t.v_hi - v) / (0.02 * t.v_hi)).min(1.0);
        self.phase += f * dt;
        let ph = self.phase;
        // the ice buzzes as it bends: the bend's overtones with it
        let tone = t.sin(ph)
            + 0.6 * t.sin(2.0 * ph)
            + 0.45 * t.sin(3.0 * ph)
            + 0.3 * t.sin(4.0 * ph)
            + 0.2 * t.sin(5.0 * ph);
        let spread = (60.0 / self.x).sqrt().min(1.0);
        self.amp * near * (ping + tone * g * spectrum * loss * ease * spread * 3.6)
    }
}
