//! The water's surface: rings from raindrops and footsteps, and the wind's waves.
//!
//! A ring is a few wave trains, each at its own wavelength travelling at its own group speed by the
//! dispersion of capillary–gravity waves on water a few centimetres deep, ω² = (g k + σ k³ / ρ) tanh(k h):
//! the short ripples outrun the long ones, so a ring spreads into a train with its finest crests in front
//! (SOURCES.md). The wind's waves are a Fourier synthesis, as Blinn and Newell made their "wavy or bumpy"
//! textures: a handful of sinusoids spread round the wind's direction, each at its own speed.

use crate::salt::FLOOD_M;

const G: f32 = 9.81;
/// Surface tension over density (m³/s²): clean water's 0.072 N/m over 1000 kg/m³.
const SIGMA: f32 = 7.2e-5;

/// ω (rad/s) and the group speed (m/s) of a wave of wavenumber `k` (rad/m) on water `h` deep.
/// The wind waves' clock wraps round every this many seconds (see `synthesise`), so it stays precise as an
/// f32 however long the toy is open.
pub const WAVE_PERIOD: f64 = 256.0;
/// The gusts' pattern (frame.wgsl: noise of 64 cells a side, at 6.9 m and 2.3 m a cell) repeats every this
/// many metres along each axis, so their drift wraps round without a jump.
pub const GUST_PERIOD: f64 = 6.9 * 64.0;

pub fn dispersion(k: f32, h: f32) -> (f32, f32) {
    let w = |k: f32| {
        ((G * k + SIGMA * k * k * k) * (k * h).tanh())
            .max(0.0)
            .sqrt()
    };
    let dk = k * 1e-3;
    (w(k), (w(k + dk) - w(k - dk)) / (2.0 * dk))
}

/// The wave trains of a raindrop's ring and a footstep's: wavelengths (m) and their shares of the slope.
const DROP: [(f32, f32); 4] = [(0.012, 0.5), (0.02, 0.9), (0.035, 0.9), (0.06, 0.6)];
const STEP: [(f32, f32); 4] = [(0.03, 0.35), (0.055, 0.7), (0.1, 1.0), (0.19, 0.8)];

/// Rings the shader holds at once.
pub const RINGS: usize = 32;

#[derive(Clone, Copy)]
pub struct Ring {
    pub at: [f32; 2],
    pub age: f32,
    /// the ring's slope; a raindrop's is small
    pub slope: f32,
    pub drop: bool,
}

pub struct Water {
    pub rings: Vec<Ring>,
    /// the trains' (k, ω, group speed, share) for a drop's ring then a step's
    pub comps: [[f32; 4]; 8],
    /// the wind's waves (kx, kz, ω, slope), for a wind blowing along +z turned by `wind_dir`
    pub waves: [[f32; 4]; 16],
    pub wind_dir: f32,
    /// the wind now, 0..1, as it gusts
    pub wind: f32,
    gust_t: f32,
    seed: u32,
}

impl Water {
    pub fn new(seed: u32) -> Water {
        let mut comps = [[0.0; 4]; 8];
        for (i, (l, share)) in DROP.iter().chain(STEP.iter()).enumerate() {
            let k = std::f32::consts::TAU / l;
            let (w, cg) = dispersion(k, FLOOD_M);
            comps[i] = [k, w, cg, *share];
        }
        let mut s = Water {
            rings: Vec::new(),
            comps,
            waves: [[0.0; 4]; 16],
            wind_dir: 0.5,
            wind: 0.3,
            gust_t: 0.0,
            seed: seed | 1,
        };
        s.synthesise();
        s
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    /// The wind's spectrum: sixteen waves from 2 to 25 cm, spread ±50° round the wind, slopes falling with
    /// wavelength.
    fn synthesise(&mut self) {
        for i in 0..16 {
            let f = i as f32 / 15.0;
            let l = 0.02 * (12.5f32).powf(f) * (0.9 + 0.2 * self.rand());
            let k = std::f32::consts::TAU / l;
            let a = self.wind_dir + (self.rand() - 0.5) * 1.75;
            let (w, _) = dispersion(k, FLOOD_M);
            // each frequency a whole number of turns in `WAVE_PERIOD`, so the clock the shader is sent can
            // wrap round without a jump in any wave (a shift of at most 0.012 rad/s)
            let step = std::f32::consts::TAU / WAVE_PERIOD as f32;
            let w = (w / step).round().max(1.0) * step;
            self.waves[i] = [a.sin() * k, a.cos() * k, w, 0.028 * (1.0 - 0.45 * f)];
        }
    }

    /// The wind's direction on the ground, downwind.
    pub fn downwind(&self) -> [f32; 2] {
        [self.wind_dir.sin(), self.wind_dir.cos()]
    }

    pub fn add(&mut self, r: Ring) {
        if self.rings.len() >= RINGS {
            // the oldest raindrop's ring goes first, then the oldest of all
            let i = self
                .rings
                .iter()
                .enumerate()
                .filter(|(_, r)| r.drop)
                .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                .or_else(|| {
                    self.rings
                        .iter()
                        .enumerate()
                        .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                })
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.rings.swap_remove(i);
        }
        self.rings.push(r);
    }

    /// Time moves: rings age and go, the wind gusts (`calm` its rule switched off; `rain` adds to it).
    pub fn step(&mut self, dt: f32, wind_on: bool, rain: f32) {
        for r in &mut self.rings {
            r.age += dt;
        }
        self.rings
            .retain(|r| r.age < if r.drop { 4.0 } else { 18.0 });
        self.gust_t += dt;
        let t = self.gust_t;
        let breath = 0.5 + 0.3 * (t * 0.21).sin() + 0.2 * (t * 0.53 + 1.0).sin();
        let target = if wind_on {
            (0.25 + 0.55 * breath + 0.4 * rain).min(1.0)
        } else {
            0.0
        };
        self.wind += (target - self.wind) * (1.0 - (-dt / 1.2).exp());
    }

    /// The trains as the shader reads them, and the rings (x, z, age, slope; a drop's slope below zero).
    pub fn rings_uniform(&self) -> [[f32; 4]; RINGS] {
        let mut out = [[0.0; 4]; RINGS];
        for (o, r) in out.iter_mut().zip(&self.rings) {
            *o = [
                r.at[0],
                r.at[1],
                r.age,
                if r.drop { -r.slope } else { r.slope },
            ];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_ripples_outrun_long_ones() {
        let (_, short) = dispersion(std::f32::consts::TAU / 0.01, FLOOD_M);
        let (_, mid) = dispersion(std::f32::consts::TAU / 0.1, FLOOD_M);
        // capillary ripples' group speed rises as they shorten; gravity's on shallow water tends to √(gh)
        assert!(short > mid, "{short} {mid}");
        assert!(mid < (G * FLOOD_M).sqrt());
    }
}
