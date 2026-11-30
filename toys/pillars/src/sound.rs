//! The sound, in the voice of Berlin in 1930: Friedrich Trautwein's Trautonium, first heard at the
//! Hochschule für Musik's "Neue Musik Berlin 1930" in June 1930 (Sala and Hindemith; Hindemith went on to
//! write trios for three of them, bass, middle and high), the summer the Light Prop went to Paris. A Trautonium's tone is a neon tube's relaxation oscillation (a capacitor charging until the
//! gas fires, then dumping: a rounded sawtooth), shaped by two resonant circuits in parallel, its pitch set by
//! where a finger presses a wire to a metal rail (so it glides, and the finger's pressure is its loudness).
//!
//! - Each of the three brightest pillars is one Trautonium, bass, middle and high by nearness, its note by
//!   where the boat lies (a quartal scale on the wire), its loudness by how much light the pillar holds, its
//!   formants by the lamp's colour; the wind leaning the pillars bends their notes, as a finger slides on the
//!   wire, and a turbulent air shakes them.
//! - Each crystal that flashes is a tick of the same neon oscillator, higher the higher up the sky it flashed.
//! - The switching (a boat's lamps, the drum's phases) is a relay's click, the Light Prop's own sound.
//! - Under it all each lit boat's diesel generator, at the 1500 turns a minute of Hokkaido's 50 Hz mains, each a
//!   little off the others so they beat.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// One flash's tick: when (s from now), its pitch (Hz), loudness and side.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    pub delay: f32,
    pub hz: f32,
    pub amp: f32,
    pub pan: f32,
}

/// What one Trautonium should play now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wire {
    pub hz: f32,
    pub level: f32,
    pub formant: f32,
    pub pan: f32,
    /// the finger's tremor (0..1)
    pub shake: f32,
}

/// A boat's generator: how loud, where, and its own speed (near 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Engine {
    pub level: f32,
    pub pan: f32,
    pub rate: f32,
}

#[derive(Default)]
struct Shared {
    ticks: Vec<Tick>,
    clicks: Vec<(f32, f32)>,
    wires: [Wire; 3],
    engines: [Engine; crate::fleet::MAX_BOATS],
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn tick(&self, ticks: &[Tick]) {
        if let Ok(mut s) = self.0.lock() {
            let room = 96usize.saturating_sub(s.ticks.len());
            s.ticks.extend(ticks.iter().take(room));
        }
    }
    /// A relay's click: loudness, side.
    pub fn click(&self, amp: f32, pan: f32) {
        if let Ok(mut s) = self.0.lock() {
            if s.clicks.len() < 16 {
                s.clicks.push((amp, pan));
            }
        }
    }
    pub fn play(&self, wires: [Wire; 3], engines: &[Engine]) {
        if let Ok(mut s) = self.0.lock() {
            s.wires = wires;
            for (i, e) in s.engines.iter_mut().enumerate() {
                *e = engines.get(i).copied().unwrap_or_default();
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            clock: 0.0,
            seed: 0x7EA1_2930,
            waiting: Vec::with_capacity(128),
            live: Vec::with_capacity(48),
            clicks: Vec::with_capacity(16),
            tubes: [Tube::default(); 3],
            wires: [Wire::default(); 3],
            engines: [Engine::default(); crate::fleet::MAX_BOATS],
            gen: [GenState::default(); crate::fleet::MAX_BOATS],
            room: [0.0; 2],
            dc: [0.0; 2],
        })
    }
}

/// A neon tube's relaxation oscillator with its two resonant circuits.
#[derive(Clone, Copy, Default)]
struct Tube {
    phase: f32,
    hz: f32,
    level: f32,
    formant: f32,
    vib: f32,
    f1: [f32; 2],
    f2: [f32; 2],
}

#[derive(Clone, Copy, Default)]
struct GenState {
    phase: f32,
    level: f32,
    lp: f32,
}

struct Live {
    k: Tick,
    t: f32,
    phase: f32,
    bp: [f32; 2],
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    clock: f64,
    seed: u32,
    waiting: Vec<(f64, Tick)>,
    live: Vec<Live>,
    clicks: Vec<(f32, f32, f32)>,
    tubes: [Tube; 3],
    wires: [Wire; 3],
    engines: [Engine; crate::fleet::MAX_BOATS],
    gen: [GenState; crate::fleet::MAX_BOATS],
    room: [f32; 2],
    dc: [f32; 2],
}

/// The tube's wave: the capacitor's charging curve, then the discharge.
fn neon(phase: f32) -> f32 {
    const C: f32 = 2.4;
    let y = (1.0 - (-C * phase).exp()) / (1.0 - (-C).exp());
    y * 2.0 - 1.0
}

/// A state-variable filter's band pass (`f` = 2 sin(pi fc / rate), `q` damping).
fn svf(s: &mut [f32; 2], x: f32, f: f32, q: f32) -> f32 {
    let low = s[1] + f * s[0];
    let high = x - low - q * s[0];
    let band = f * high + s[0];
    s[0] = band;
    s[1] = low;
    band
}

fn coef(hz: f32, rate: f32) -> f32 {
    (2.0 * (std::f32::consts::PI * hz / rate).min(1.2).sin()).min(1.6)
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take(&mut self) {
        // never wait on the main thread here: a busy lock leaves the news for the next buffer
        if let Ok(mut s) = self.shared.try_lock() {
            let now = self.clock;
            for k in s.ticks.drain(..) {
                if self.waiting.len() < self.waiting.capacity() {
                    self.waiting.push((now + k.delay as f64, k));
                }
            }
            for (a, p) in s.clicks.drain(..) {
                if self.clicks.len() < self.clicks.capacity() {
                    self.clicks.push((a, p, 0.0));
                }
            }
            self.wires = s.wires;
            self.engines = s.engines;
        }
    }

    fn start_due(&mut self) {
        let mut i = 0;
        while i < self.waiting.len() {
            if self.waiting[i].0 <= self.clock {
                let (_, k) = self.waiting.swap_remove(i);
                if self.live.len() < self.live.capacity() {
                    self.live.push(Live {
                        k,
                        t: 0.0,
                        phase: 0.0,
                        bp: [0.0; 2],
                    });
                }
            } else {
                i += 1;
            }
        }
    }

    /// The three Trautoniums.
    fn tubes(&mut self, rate: f32, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..3 {
            let w = self.wires[i];
            let tb = &mut self.tubes[i];
            // the finger slides along the wire (a glide), and presses harder or lighter
            let glide = 1.0 - (-dt / 0.09).exp();
            if tb.hz <= 0.0 {
                tb.hz = w.hz.max(20.0);
            }
            tb.hz += (w.hz.max(20.0) - tb.hz) * glide;
            tb.level += (w.level - tb.level) * (1.0 - (-dt / 0.15).exp());
            tb.formant += (w.formant.max(200.0) - tb.formant) * glide;
            tb.vib = (tb.vib + 5.3 * dt).fract();
            let wob = 1.0
                + (tb.vib * std::f32::consts::TAU).sin()
                    * (0.004 + 0.02 * w.shake)
                    * tb.level.sqrt();
            tb.phase = (tb.phase + tb.hz * wob * dt).fract();
            if tb.level < 1e-4 {
                continue;
            }
            let x = neon(tb.phase);
            let a = svf(&mut tb.f1, x, coef(tb.formant, rate), 0.22);
            let b = svf(&mut tb.f2, x, coef(tb.formant * 2.6, rate), 0.3);
            let s = (a * 0.8 + b * 0.45 + x * 0.12) * tb.level;
            l += s * (1.0 - w.pan) * 0.5;
            r += s * (1.0 + w.pan) * 0.5;
        }
        (l, r)
    }

    /// The flashes' ticks.
    fn ticks(&mut self, rate: f32, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let mut i = 0;
        while i < self.live.len() {
            let v = &mut self.live[i];
            v.phase = (v.phase + v.k.hz * dt).fract();
            let env = (v.t / 0.002).min(1.0) * (-v.t / 0.05).exp();
            let s = svf(&mut v.bp, neon(v.phase), coef(v.k.hz * 2.0, rate), 0.35) * env * v.k.amp;
            l += s * (1.0 - v.k.pan) * 0.5;
            r += s * (1.0 + v.k.pan) * 0.5;
            v.t += dt;
            if v.t > 0.35 {
                self.live.swap_remove(i);
            } else {
                i += 1;
            }
        }
        (l, r)
    }

    /// The relays' clicks: a contact's snap and the armature's knock.
    fn clicks(&mut self, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let mut i = 0;
        while i < self.clicks.len() {
            let n = self.noise();
            let (amp, pan, t) = self.clicks[i];
            let snap = n * (-t / 0.0015).exp();
            let knock = (t * 190.0 * std::f32::consts::TAU).sin() * (-t / 0.012).exp() * 0.8;
            let s = (snap + knock) * amp;
            l += s * (1.0 - pan) * 0.5;
            r += s * (1.0 + pan) * 0.5;
            self.clicks[i].2 = t + dt;
            if t > 0.08 {
                self.clicks.swap_remove(i);
            } else {
                i += 1;
            }
        }
        (l, r)
    }

    /// The boats' generators, far off over the water: firing at 75 a second, a turn every 25th of a second.
    fn engines(&mut self, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..self.engines.len() {
            let e = self.engines[i];
            let g = &mut self.gen[i];
            g.level += (e.level - g.level) * (1.0 - (-dt / 0.6).exp());
            if g.level < 1e-4 {
                continue;
            }
            g.phase = (g.phase + 25.0 * e.rate.max(0.5) * dt).fract();
            let turn = g.phase * std::f32::consts::TAU;
            // three firings a turn, one a little weaker, through the hull and a kilometre of air
            let x = (3.0 * turn).sin().max(0.0).powi(3) * (1.0 + 0.3 * turn.sin()) - 0.25;
            g.lp += (x - g.lp) * 0.04;
            let s = g.lp * g.level;
            l += s * (1.0 - e.pan) * 0.5;
            r += s * (1.0 + e.pan) * 0.5;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let dt = (1.0 / rate) as f32;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.start_due();
            let (tl, tr) = self.tubes(rate as f32, dt);
            let (kl, kr) = self.ticks(rate as f32, dt);
            let (cl, cr) = self.clicks(dt);
            let (el, er) = self.engines(dt);
            let mut l = tl + kl + cl + el;
            let mut r = tr + kr + cr + er;
            // no standing offset: the tubes' and engines' waves are lopsided
            self.dc[0] += (l - self.dc[0]) * 0.0008;
            self.dc[1] += (r - self.dc[1]) * 0.0008;
            l -= self.dc[0];
            r -= self.dc[1];
            // a little of each side, dulled, in the other: one room, not two headphones
            self.room[0] += (l - self.room[0]) * 0.0015;
            self.room[1] += (r - self.room[1]) * 0.0015;
            l += self.room[1] * 0.6;
            r += self.room[0] * 0.6;
            let (ol, or) = (soft(l), soft(r));
            if channels >= 2 {
                out[f * channels] = ol;
                out[f * channels + 1] = or;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (ol + or) * 0.5;
            }
            self.clock += dt as f64;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_plays_and_stays_finite() {
        let s = Sound::default();
        let mut v = s.synth();
        let wire = Wire {
            hz: 147.0,
            level: 0.3,
            formant: 1200.0,
            pan: 0.2,
            shake: 0.5,
        };
        s.play(
            [wire; 3],
            &[Engine {
                level: 0.1,
                pan: 0.0,
                rate: 1.0,
            }],
        );
        s.tick(&[Tick {
            delay: 0.0,
            hz: 880.0,
            amp: 0.2,
            pan: 0.0,
        }]);
        s.click(0.3, 0.0);
        let mut buf = vec![0.0f32; 4800];
        let mut peak = 0.0f32;
        for _ in 0..20 {
            v.render(&mut buf, 2, 48000.0);
            for x in &buf {
                assert!(x.is_finite());
                peak = peak.max(x.abs());
            }
        }
        assert!(peak > 0.05, "{peak}");
    }
}
