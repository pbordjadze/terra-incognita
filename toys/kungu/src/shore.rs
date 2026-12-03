//! The lake under the piano: the swarm's whine (many wings beating a little apart, so the tone beats and
//! wavers; louder and higher where a finger stirs it), the water coming in on the sand at Bukakata, a
//! fishing boat's two-stroke outboard putting across the lake, and the gust's rush. All made here, on the
//! audio thread, with nothing allocated.

use crate::sound::Ears;
use std::f32::consts::TAU;
use toy_kit::voice::{pan, rest, Noise, OnePole, Svf};

/// The whine's voices: wingbeats a few hertz apart.
const WINGS: [f32; 6] = [452.0, 463.0, 471.0, 486.0, 497.0, 509.0];

pub struct Shore {
    noise: Noise,
    phase: [f32; 6],
    /// what was last seen: the whine's level and pitch, where it sits, the boat, the wind
    whine: f32,
    whine_to: f32,
    lift: f32,
    lift_to: f32,
    whine_pan: f32,
    boat: f32,
    boat_pan: f32,
    wind: f32,
    /// the waves on the sand: time to the next, and the one coming in now
    wave_wait: f32,
    wave: f32,
    wave_age: f32,
    wash: Svf,
    gust: Svf,
    /// the outboard: where in its firing cycle, and its exhaust's thump
    fire: f32,
    thump: f32,
    exhaust: OnePole,
    waver: OnePole,
}

impl Shore {
    pub fn new() -> Shore {
        Shore {
            noise: Noise::new(0x51E5),
            phase: [0.0; 6],
            whine: 0.0,
            whine_to: 0.0,
            lift: 1.0,
            lift_to: 1.0,
            whine_pan: 0.0,
            boat: 0.0,
            boat_pan: 0.0,
            wind: 0.0,
            wave_wait: 0.5,
            wave: 0.0,
            wave_age: 10.0,
            wash: Svf::default(),
            gust: Svf::default(),
            fire: 0.0,
            thump: 0.0,
            exhaust: OnePole::default(),
            waver: OnePole::default(),
        }
    }

    /// What the simulation shows now.
    pub fn look(&mut self, e: &Ears) {
        let thick = e.thick.get().clamp(0.0, 1.0);
        let stir = e.stir.get().clamp(0.0, 1.0);
        self.whine_to = 0.012 + 0.03 * thick + 0.09 * stir;
        self.lift_to = 1.0 + 0.07 * stir;
        if stir > 0.02 {
            self.whine_pan = e.stir_pan.get();
        } else {
            self.whine_pan *= 0.999;
        }
        self.boat = e.boat.get().clamp(0.0, 1.0);
        self.boat_pan = e.boat_pan.get().clamp(-1.0, 1.0);
        self.wind = e.wind.get().clamp(0.0, 1.0);
    }

    pub fn tick(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        self.whine += (self.whine_to - self.whine) * 0.0004;
        self.lift += (self.lift_to - self.lift) * 0.0004;
        let (wl, wr) = self.wings(sr);
        let water = self.water(dt, sr);
        let motor = self.outboard(dt, sr);
        let n = self.noise.white();
        let rush = self.gust.tick(n, 500.0 + 900.0 * self.wind, 0.7, sr).band * self.wind * 0.25;
        let (ml, mr) = pan(self.boat_pan * 0.7);
        (
            wl + water + motor * ml + rush,
            wr + water * 0.9 + motor * mr + rush,
        )
    }

    /// The swarm: six thin buzzing tones a little apart, wavering together.
    fn wings(&mut self, sr: f32) -> (f32, f32) {
        let waver = self.waver.low(self.noise.white(), 3.0, sr) * 6.0;
        let mut s = 0.0;
        for (k, f) in WINGS.iter().enumerate() {
            let hz = f * self.lift * (1.0 + 0.01 * waver);
            self.phase[k] = (self.phase[k] + hz / sr).fract();
            // a wing's tone is buzzy: the fundamental and its odd partials
            let ph = self.phase[k] * TAU;
            s += ph.sin() + 0.35 * (3.0 * ph).sin() + 0.12 * (5.0 * ph).sin();
        }
        let v = rest(s * self.whine / WINGS.len() as f32);
        let (l, r) = pan(self.whine_pan * 0.6);
        (v * l, v * r)
    }

    /// The water at the sand: a wave every few seconds, its rush up the beach and its hiss back.
    fn water(&mut self, dt: f32, sr: f32) -> f32 {
        self.wave_wait -= dt;
        if self.wave_wait <= 0.0 {
            self.wave_wait = 2.6 + 2.2 * self.noise.uniform();
            self.wave = 0.6 + 0.4 * self.noise.uniform();
            self.wave_age = 0.0;
        }
        self.wave_age += dt;
        let a = self.wave_age;
        let env = (a / 0.35).min(1.0) * (-(a - 0.35).max(0.0) / 0.9).exp() * self.wave;
        let o = self
            .wash
            .tick(self.noise.white(), 700.0 + 1600.0 * env, 0.6, sr);
        rest((o.low * 0.7 + o.band * 0.3) * env * 0.12 + o.low * 0.006)
    }

    /// The outboard: a two-stroke firing about twenty times a second, its exhaust thumping through the
    /// water's distance (the high end gone).
    fn outboard(&mut self, dt: f32, sr: f32) -> f32 {
        if self.boat < 1e-3 {
            return 0.0;
        }
        self.fire += 21.0 * dt * (1.0 + 0.03 * (self.fire * 0.37).sin());
        if self.fire >= 1.0 {
            self.fire -= 1.0;
            self.thump = 0.8 + 0.4 * self.noise.uniform();
        }
        self.thump *= 0.9985;
        let x = self.noise.white() * self.thump;
        rest(self.exhaust.low(x, 380.0, sr) * self.boat * 0.5)
    }
}

impl Default for Shore {
    fn default() -> Self {
        Shore::new()
    }
}
