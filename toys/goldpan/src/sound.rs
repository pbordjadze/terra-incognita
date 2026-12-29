//! The sound: the Mutoscope itself and the pan. The machine was silent but for its own works, so what
//! plays is what a parlour patron heard at the hood (the crank's gears and the cards riffling past the
//! stop, fourteen a second) and, made live from the simulation, what the panner heard: the steel pan
//! ringing in its own modes under the grit of a shake, the water running to the lip, pebbles plopping into
//! the creek, a nugget's knock, and the brass weights going onto the scale. All of it struck and filtered
//! here (`toy_kit::voice`), nothing recorded (SOURCES.md, "The sound").

use std::f32::consts::TAU;
use std::sync::Arc;
use toy_kit::voice::{rest, settled, Ear, Glide, Noise, OnePole, Pink, Svf};

/// What the toy tells the sound.
#[derive(Default)]
pub struct Ears {
    pub shake: Ear,
    pub run: Ear,
    pub washed: Ear,
    pub pebbles: Ear,
    pub gold: Ear,
    pub nugget: Ear,
    pub clink: Ear,
    pub pour: Ear,
    pub scoop: Ear,
    /// how much of the bed is left to rattle (0..1)
    pub bed: Ear,
    /// the crank's cards a second
    pub cards: Ear,
}

/// A struck mode: a two-pole resonance at `hz` falling 60 dB in `t60` seconds.
#[derive(Clone, Copy, Default)]
struct Mode {
    hz: f32,
    t60: f32,
    gain: f32,
    sr: f32,
    a1: f32,
    a2: f32,
    y: [f32; 2],
}

impl Mode {
    const fn new(hz: f32, t60: f32, gain: f32) -> Mode {
        Mode {
            hz,
            t60,
            gain,
            sr: 0.0,
            a1: 0.0,
            a2: 0.0,
            y: [0.0; 2],
        }
    }
    fn tick(&mut self, x: f32, sr: f32) -> f32 {
        if sr != self.sr {
            self.sr = sr;
            let w = TAU * self.hz.min(sr * 0.45) / sr;
            let r = (-6.9 / (self.t60 * sr)).exp();
            self.a1 = 2.0 * r * w.cos();
            self.a2 = -r * r;
        }
        let y = x * self.gain + self.a1 * self.y[0] + self.a2 * self.y[1];
        self.y = [settled(rest(y)), self.y[0]];
        y
    }
}

/// The steel pan's modes (a thin dish about 40 cm across: our reading, not measured), and the brass weights'.
const PAN: [Mode; 5] = [
    Mode::new(212.0, 0.5, 0.5),
    Mode::new(498.0, 0.42, 0.9),
    Mode::new(921.0, 0.33, 0.7),
    Mode::new(1530.0, 0.25, 0.5),
    Mode::new(2370.0, 0.18, 0.35),
];
const BRASS: [Mode; 4] = [
    Mode::new(2640.0, 0.55, 0.8),
    Mode::new(4170.0, 0.4, 0.6),
    Mode::new(5980.0, 0.3, 0.4),
    Mode::new(7460.0, 0.22, 0.25),
];

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    pink: Pink,
    pan: [Mode; 5],
    brass: [Mode; 4],
    water: Svf,
    hiss: Svf,
    grit: Svf,
    click: Svf,
    shake: Glide,
    run: Glide,
    /// events waiting to be played over the next samples: (count, seconds left to spread them over)
    pending: [(f32, f32); 6],
    /// the plop of a pebble: its age (s) and how hard
    plops: [(f32, f32); 4],
    pour_t: f32,
    scoop_t: f32,
    knock: f32,
    crank: f32,
    click_env: f32,
    low: OnePole,
    /// the washes' and the grit's top, held under the hiss of static
    top: OnePole,
    top2: OnePole,
    /// bubbles a wash carries: age (s) and pitch
    bubbles: [(f32, f32); 6],
    slosh: f32,
}

/// The kinds of event spread over time (indices into `pending`).
const WASH: usize = 0;
const PEBBLE: usize = 1;
const GOLD: usize = 2;
const CLINK: usize = 3;

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            noise: Noise::new(0x60_1D),
            pink: Pink::default(),
            pan: PAN,
            brass: BRASS,
            water: Svf::default(),
            hiss: Svf::default(),
            grit: Svf::default(),
            click: Svf::default(),
            shake: Glide::default(),
            run: Glide::default(),
            pending: [(0.0, 0.0); 6],
            plops: [(1.0, 0.0); 4],
            pour_t: 9.0,
            scoop_t: 9.0,
            knock: 0.0,
            crank: 0.0,
            click_env: 0.0,
            low: OnePole::default(),
            top: OnePole::default(),
            top2: OnePole::default(),
            bubbles: [(1.0, 800.0); 6],
            slosh: 0.0,
        }
    }

    /// Takes what the toy told since the last block.
    fn hear(&mut self) {
        let e = &self.ears;
        for (k, n, over) in [
            (WASH, e.washed.take(), 0.08),
            (PEBBLE, e.pebbles.take(), 0.12),
            (GOLD, e.gold.take(), 0.1),
            (CLINK, e.clink.take(), 0.01),
        ] {
            if n > 0.0 {
                self.pending[k].0 = (self.pending[k].0 + n).min(60.0);
                self.pending[k].1 = over;
            }
        }
        if e.nugget.take() > 0.0 {
            self.knock = 1.0;
        }
        if e.pour.take() > 0.0 {
            self.pour_t = 0.0;
        }
        if e.scoop.take() > 0.0 {
            self.scoop_t = 0.0;
        }
    }

    /// Whether one of `k`'s waiting events falls on this sample.
    fn due(&mut self, k: usize, dt: f32) -> bool {
        let (n, left) = self.pending[k];
        if n < 0.5 {
            return false;
        }
        let p = (n * dt / left.max(dt)).min(1.0);
        self.pending[k].1 = (left - dt).max(dt);
        if self.noise.uniform() < p {
            self.pending[k].0 -= 1.0;
            true
        } else {
            false
        }
    }

    /// Sand washing over the lip: a rush of water and grit, and the bubbles it carries down, with the
    /// shake's grit, held low (water and gravel, never the hiss of static).
    fn wash(&mut self, pk: f32, run: f32, wob: f32, grit: f32, dt: f32, sr: f32) -> f32 {
        let mut wash = 0.0;
        if self.due(WASH, dt) {
            wash = 0.8;
            if let Some(b) = self.bubbles.iter_mut().find(|b| b.0 > 0.05) {
                *b = (0.0, 500.0 + 1100.0 * self.noise.uniform());
            }
        }
        let hiss = self
            .hiss
            .tick(pk * (0.15 * run + wash), 520.0 + 260.0 * wob, 0.7, sr)
            .band
            * 0.55;
        let mut bubble = 0.0;
        for b in self.bubbles.iter_mut() {
            if b.0 < 0.05 {
                // a bubble's ring rises as it shrinks toward the surface
                let f = b.1 * (1.0 + 4.0 * b.0);
                bubble += (TAU * f * b.0).sin() * (-b.0 / 0.012).exp() * 0.12;
                b.0 += dt;
            }
        }
        // (twice low-passed: water and gravel, never the hiss of static)
        let hiss = self.top.low(hiss + grit + bubble, 2000.0, sr);
        let hiss = self.top2.low(hiss, 2400.0, sr) * 1.3;
        hiss
    }

    fn sample(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let shake = self.shake.to(self.ears.shake.get().clamp(0.0, 1.6), 0.002);
        let run = self.run.to(self.ears.run.get().clamp(0.0, 1.0), 0.0006);
        let bed = self.ears.bed.get().clamp(0.0, 1.0);
        let w = self.noise.white();
        let pk = self.pink.tick(w);
        // the shake: grains knocking the steel, as many as the shake is hard, rarer as the bed thins
        let mut hit = 0.0;
        let rate = 900.0 * shake * (0.2 + 0.8 * bed.sqrt());
        if self.noise.uniform() < rate * dt {
            hit = self.noise.signed_unit() * (0.15 + 0.35 * self.noise.uniform());
        }
        // the sand's grit under the shake: pink, not white, so it is sand in water and not static
        let grit = self
            .grit
            .tick(pk * shake * (0.3 + 0.7 * bed), 1500.0, 1.1, sr)
            .band
            * 0.3;
        // a nugget knocking the steel, once, as it shows
        if self.knock > 0.0 {
            hit += 1.6 * self.knock;
            self.knock = 0.0;
        }
        // gold going over the lip: small dull ticks, no ring to speak of
        if self.due(GOLD, dt) {
            hit += 0.25;
        }
        let mut ring = 0.0;
        for m in self.pan.iter_mut() {
            ring += m.tick(hit, sr);
        }
        // the water: running to the lip, and its slosh
        self.slosh = (self.slosh + dt * (1.7 + 2.0 * run)).fract();
        let wob = 0.75 + 0.25 * (self.slosh * TAU).sin();
        let water = self.water.tick(pk, 380.0 + 900.0 * run * wob, 0.9, sr).band
            * (0.02 + 0.22 * run)
            * wob;
        let hiss = self.wash(pk, run, wob, grit, dt, sr);
        // pebbles into the creek: a falling bloop
        if self.due(PEBBLE, dt) {
            if let Some(p) = self.plops.iter_mut().find(|p| p.0 > 0.08) {
                *p = (0.0, 0.5 + 0.5 * self.noise.uniform());
            }
        }
        let mut plop = 0.0;
        for p in self.plops.iter_mut() {
            if p.0 < 0.08 {
                let f = 700.0 - 4500.0 * p.0;
                plop += (TAU * f * p.0).sin() * (-p.0 / 0.02).exp() * p.1 * 0.35;
                p.0 += dt;
            }
        }
        // the weights going onto the scale's pan
        let clink_in = if self.due(CLINK, dt) { 0.6 } else { 0.0 };
        let mut clink = 0.0;
        for m in self.brass.iter_mut() {
            clink += m.tick(clink_in, sr);
        }
        // the gold poured into the poke; the new scoop shovelled in
        let pour = if self.pour_t < 0.6 {
            self.pour_t += dt;
            (self.pour_t * 5.0).min(1.0) * (1.0 - self.pour_t / 0.6)
        } else {
            0.0
        };
        let scoop = if self.scoop_t < 1.1 {
            self.scoop_t += dt;
            (1.0 - self.scoop_t / 1.1).max(0.0)
        } else {
            0.0
        };
        let fill = if self.noise.uniform() < (pour * 300.0 + scoop * 600.0) * dt {
            self.noise.signed_unit() * (0.1 * pour + 0.3 * scoop)
        } else {
            0.0
        };
        // the crank: the cards riffling past the stop, each a dry tick of card on brass, and the gears
        let cards = self.ears.cards.get().clamp(0.0, 30.0);
        self.crank += cards * dt;
        if self.crank >= 1.0 {
            self.crank -= 1.0;
            self.click_env = 1.0;
        }
        self.click_env = rest(self.click_env * (-dt / 0.0025).exp());
        let tick = self.click.tick(w * self.click_env, 2400.0, 0.7, sr).band * 0.12;
        let gear = self.low.low(w * 0.5, 90.0, sr) * 0.04;
        ring * 0.045 + water + hiss + plop + clink * 0.1 + fill + tick + gear
    }
}

trait Signed {
    fn signed_unit(&mut self) -> f32;
}
impl Signed for Noise {
    fn signed_unit(&mut self) -> f32 {
        self.uniform() * 2.0 - 1.0
    }
}

impl toy_kit::Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if channels == 0 {
            return;
        }
        // (a rate that isn't one would make every step infinite and every voice NaN, for good)
        if !(rate.is_finite() && rate >= 1000.0) {
            out.fill(0.0);
            return;
        }
        self.hear();
        let sr = rate as f32;
        for f in out.chunks_mut(channels) {
            let s = toy_kit::voice::soft(self.sample(sr) * 0.42) * 0.9;
            toy_kit::voice::put(f, s, s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toy_kit::Synth;

    fn rms(shake: f32, run: f32) -> f32 {
        let ears = Arc::new(Ears::default());
        ears.shake.set(shake);
        ears.run.set(run);
        ears.bed.set(1.0);
        ears.cards.set(14.0);
        let mut s = Sound::new(ears);
        let mut out = vec![0.0; 2 * 48000];
        s.render(&mut out, 2, 48000.0);
        s.render(&mut out, 2, 48000.0);
        (out.iter().map(|x| x * x).sum::<f32>() / out.len() as f32).sqrt()
    }

    #[test]
    fn a_shake_is_louder_than_the_water_and_stillness_is_quiet() {
        let db = |x: f32| 20.0 * x.max(1e-9).log10();
        let (still, shaken, washed) = (rms(0.0, 0.0), rms(1.0, 0.0), rms(0.0, 0.7));
        println!(
            "still {:.1} dB, shaken {:.1} dB, washed {:.1} dB",
            db(still),
            db(shaken),
            db(washed)
        );
        assert!(db(still) < -30.0);
        assert!(shaken > washed);
    }
}
