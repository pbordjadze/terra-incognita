//! The sound, patched by hand on a Moog modular as Sydney's first Moog player, Michael Carlos (who scored
//! *Leisure*), might have patched a storm for a Film Australia short in 1976, and heard through a 16 mm
//! optical track. All of it is the simulation's own (`rock::Heard`):
//!
//! - the rain: white noise through the four-pole ladder, opening as it falls harder, and its drops a
//!   sample-and-hold pinging the ladder near its ring, quicker the harder it rains;
//! - the falls: pink noise through the ladder with its lowest notes taken out, a roar in the middle of
//!   the band, as loud as the water pouring, placed where it pours;
//! - lightning, and a touch: thunder at once, a crack of bright noise and a rumble swept down through the
//!   ladder;
//! - the frogs (the three the park names): the trilling frog a pulse wave chopped at its trill rate, the
//!   shoemaker frog a ringing ladder struck in bursts like hammering nails, the sheep frog a saw through a
//!   filter that opens and closes on a "baa";
//! - all through a 16 mm optical track's narrow band and hiss (`voice::optical::Track`).

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, SampleHold, Vco, Wave};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, rest, soft, Ear, Glide, Noise, Pink, Strike};
use toy_kit::Synth;

#[derive(Default)]
struct Ears {
    rain: Ear,
    rain_pan: Ear,
    falls: Ear,
    falls_pan: Ear,
    thunder: Ear,
    thunder_pan: Ear,
    trills: Ear,
    taps: Ear,
    baas: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Ears>);

impl Sound {
    pub fn hear(&self, h: &crate::rock::Heard) {
        let e = &self.0;
        e.rain.set(h.rain);
        e.rain_pan.set(h.rain_pan);
        e.falls.set(h.falls);
        e.falls_pan.set(h.falls_pan);
        e.trills.add(h.calls[0] as f32);
        e.taps.add(h.calls[1] as f32);
        e.baas.add(h.calls[2] as f32);
        if h.strikes > 0 {
            self.thunder(h.strike_pan);
        }
    }
    /// Thunder at once, where a finger brought the cloud (-1 left .. 1 right).
    pub fn thunder(&self, at: f32) {
        self.0.thunder_pan.set(at);
        self.0.thunder.add(1.0);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            ears: self.0.clone(),
            noise: Noise::new(0x00A1_1CE5),
            pink: Pink::default(),
            rain: [Ladder::default(); 2],
            drops: Ladder::default(),
            hold: SampleHold::new(0x5A_1D),
            drop_hz: Glide::default(),
            falls: [Ladder::default(); 2],
            low: [0.0; 2],
            crack: 0.0,
            top: [0.0; 2],
            boom: Ladder::default(),
            boom_env: Strike::default(),
            boom_pan: 0.0,
            frogs: [Frog::default(), Frog::default(), Frog::default()],
            levels: [Glide::default(); 4],
            track: [Track::new(6500.0, 0.004), Track::new(6500.0, 0.004)],
        })
    }
}

/// One frog's patch: an oscillator, a ladder, an envelope; `kind` 0 trill, 1 hammer, 2 baa.
#[derive(Default, Clone, Copy)]
struct Frog {
    vco: Vco,
    lfo: Vco,
    ladder: Ladder,
    env: Strike,
    /// calls waiting their turn (one voice a kind, as a modular has one patch a sound)
    queued: f32,
    pan: f32,
    pitch: f32,
    /// this call's pace: its trill's chop, its hammering's blows (a second)
    rate: f32,
}

struct Voice {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    rain: [Ladder; 2],
    drops: Ladder,
    hold: SampleHold,
    drop_hz: Glide,
    falls: [Ladder; 2],
    /// the falls' lowest notes, followed to be taken out
    low: [f32; 2],
    /// the thunder's crack, smoothed
    crack: f32,
    /// the last smoothing of the output
    top: [f32; 2],
    boom: Ladder,
    boom_env: Strike,
    boom_pan: f32,
    frogs: [Frog; 3],
    /// rain, falls and their pans, gliding
    levels: [Glide; 4],
    track: [Track; 2],
}

impl Voice {
    fn frog(&mut self, kind: usize, sr: f32) -> f32 {
        let n = self.noise.uniform();
        let f = &mut self.frogs[kind];
        // a waiting call starts after a pause of its own, so the chorus never keeps time
        if !f.env.sounding() && f.queued >= 1.0 && n < 2.5 / sr {
            let m = self.noise.uniform();
            let f = &mut self.frogs[kind];
            f.queued -= 1.0;
            f.pan = m * 1.6 - 0.8;
            f.pitch = 0.92 + 0.16 * m;
            f.rate = [24.0, 7.0, 7.5][kind] * (0.8 + 0.4 * self.noise.uniform());
            let (a, d) = [(0.03, 0.9), (0.001, 1.0), (0.04, 0.6)][kind];
            f.env.start(a, d * (0.65 + 0.7 * self.noise.uniform()));
        }
        let f = &mut self.frogs[kind];
        if !f.env.sounding() {
            return 0.0;
        }
        let age = f.env.age();
        let e = f.env.tick(sr);
        match kind {
            0 => {
                // the trill: a pulse near 2 kHz chopped some 24 times a second
                let chop = if f.lfo.tick(Wave::Pulse(45), f.rate, sr) > 0.0 {
                    1.0
                } else {
                    0.08
                };
                let x = f.vco.tick(Wave::Pulse(30), 2050.0 * f.pitch, sr);
                f.ladder.tick(x, 4200.0, 0.35, sr) * e * chop * 1.0
            }
            1 => {
                // hammering: the ladder rung like a struck nail, six blows at seven a second
                let blow = (age * f.rate).fract() < 0.004 && age < 0.85;
                let kick = if blow { 6.0 } else { 0.0 };
                f.ladder.tick(kick, 1800.0 * f.pitch, 0.97, sr) * 1.3 * e.sqrt()
            }
            _ => {
                // a bleat: a saw with a nanny-goat's wobble, the ladder opening then closing on it
                let wob = 1.0 + 0.035 * f.lfo.tick(Wave::Triangle, f.rate, sr);
                let x = f.vco.tick(Wave::Saw, 520.0 * f.pitch * wob, sr);
                let open = (age / 0.12).min(1.0) * (1.0 - (age / 0.6).min(1.0)) * 4.0;
                f.ladder.tick(x, 450.0 + 2600.0 * open.min(1.0), 0.6, sr) * e * 1.1
            }
        }
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let rain = self.levels[0].v;
        let falls = self.levels[1].v;
        let (rl, rr) = pan(self.levels[2].v);
        let (fl, fr) = pan(self.levels[3].v);
        // rain: noise through the ladder, brighter as it pours
        let w = self.noise.white();
        let cut = 900.0 + 4200.0 * rain;
        let hiss_l = self.rain[0].tick(w, cut, 0.15, sr) * rain * 0.17;
        let w2 = self.noise.white();
        let hiss_r = self.rain[1].tick(w2, cut, 0.15, sr) * rain * 0.17;
        // drops on rock: sample-and-hold steps pinging the ladder, faster as it rains harder
        let (v, took) = self.hold.tick(6.0 + 110.0 * rain, sr);
        let hz = self.drop_hz.to(700.0 + 2600.0 * v, 0.02);
        let kick = if took && self.noise.uniform() < rain * 1.4 {
            3.0
        } else {
            0.0
        };
        let drop = self.drops.tick(kick, hz, 0.93, sr) * 0.18;
        let dl = (1.0 - v) * 0.6 + 0.4;
        // the falls: pink noise, its lowest notes taken out so the thunder has the bottom to itself
        let mut roar = [0.0f32; 2];
        let low_k = 1.0 - (-std::f32::consts::TAU * 240.0 / sr).exp();
        for (i, out) in roar.iter_mut().enumerate() {
            let p = self.pink.tick(self.noise.white());
            let x = self.falls[i].tick(p, 520.0 + 900.0 * falls, 0.1, sr);
            self.low[i] += (x - self.low[i]) * low_k;
            *out = (x - self.low[i]) * falls * 0.32;
        }
        let [roar_l, roar_r] = roar;
        // thunder: a crack of bright noise, then a rumble swept down
        let b = self.boom_env.tick(sr);
        let age = self.boom_env.age().min(10.0);
        let rumble = if b > 0.0 {
            let x = self.noise.white() * 3.0;
            // the crack's noise softened by the ladder's neighbour, a one-pole, so it has no fizz at the top
            let w = self.noise.white();
            self.crack += (w - self.crack) * 0.35;
            let crack = self.crack * (-age * 11.0).exp() * 0.7;
            self.boom
                .tick(x, 900.0 * (-age * 1.4).exp() + 60.0, 0.3, sr)
                * b
                * 0.9
                + crack * b
        } else {
            rest(self.boom.tick(0.0, 60.0, 0.3, sr))
        };
        let (bl, br) = pan(self.boom_pan);
        let mut l = hiss_l * rl + drop * dl * rl + roar_l * fl + rumble * bl;
        let mut r = hiss_r * rr + drop * (1.4 - dl) * rr + roar_r * fr + rumble * br;
        for kind in 0..3 {
            let y = self.frog(kind, sr);
            let (gl, gr) = pan(self.frogs[kind].pan);
            l += y * gl;
            r += y * gr;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr.is_nan() || sr <= 1000.0 {
            return;
        }
        let e = &self.ears;
        let target = [
            e.rain.get().clamp(0.0, 1.0),
            e.falls.get().clamp(0.0, 1.0),
            e.rain_pan.get().clamp(-1.0, 1.0) * 0.8,
            e.falls_pan.get().clamp(-1.0, 1.0) * 0.8,
        ];
        let thunder = e.thunder.take();
        if thunder > 0.0 {
            self.boom_pan = e.thunder_pan.get().clamp(-1.0, 1.0) * 0.7;
            self.boom_env.start(0.03, 2.6);
        }
        for (f, ear) in self.frogs.iter_mut().zip([&e.trills, &e.taps, &e.baas]) {
            f.queued = (f.queued + ear.take()).min(3.0);
        }
        let rate = Glide::rate(0.15, sr);
        for frame in out.chunks_mut(channels) {
            for (g, t) in self.levels.iter_mut().zip(target) {
                g.to(t, rate);
            }
            let (l, r) = self.sample(sr);
            // the soft knee carries the level; its ceiling held under full scale so peaks stay near -3 dB
            let l = soft(self.track[0].tick(l, sr) * 3.0) * 0.85;
            let r = soft(self.track[1].tick(r, sr) * 3.0) * 0.85;
            // the limiter's own overtones rolled off above the optical track's band
            let k = 1.0 - (-std::f32::consts::TAU * 9000.0 / sr).exp();
            self.top[0] += (l - self.top[0]) * k;
            self.top[1] += (r - self.top[1]) * k;
            put(frame, self.top[0], self.top[1]);
        }
    }
}
