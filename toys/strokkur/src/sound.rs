//! The soundtrack, as a Japanese short of 1952 would have carried it: one optical track, mono, its band narrow
//! (nothing much under 90 Hz or over 5.5 kHz), a hiss under everything, now and then a crackle, the faint
//! 96 Hz of the sprockets (24 frames, four perforations each) and a slow wow. On it, players and the
//! effects studio: the big drum (odaiko) for each bubble collapsing in the pipe, its rim for the trap's far
//! knocks, a roll and the noh flute's shriek climbing as the pool bulges, the clappers' crack and the gong at
//! the burst, a water roar while the fountain stands, the wind machine for the steam, bubbles plopping, and a
//! shamisen plucked when a finger throws soap (its note from where the finger is, in the miyako-bushi scale).
//! Slowed time (a held finger) slows the projector: everything drops in pitch.

use crate::instruments::{dora, hyoshigi, ka, odaiko, plop, Flute, Hit, Pluck, WindMachine};
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Collapse {
        depth: f32,
        strength: f32,
    },
    Knock,
    Bulge {
        dur: f32,
    },
    Burst {
        height: f32,
    },
    Drain,
    Boil {
        strength: f32,
    },
    /// a finger threw soap: the shamisen's note (0..1 across the glass)
    Pluck {
        across: f32,
    },
    Soap,
}

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    roar: f32,
    wind: f32,
    rain: f32,
    speed: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < 64 {
                s.cues.push(c);
            }
        }
    }
    /// The fountain's roar (0..1), the steam's wind (0..1), water falling back (0..1), the projector's speed.
    pub fn set(&self, roar: f32, wind: f32, rain: f32, speed: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.roar = roar;
            s.wind = wind;
            s.rain = rain;
            s.speed = speed;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track {
            shared: self.0.clone(),
            hits: Vec::new(),
            plucks: Vec::new(),
            flute: None,
            roll: None,
            wind: WindMachine::default(),
            seed: 0x51_7A_C0,
            roar: [0.0; 3],
            levels: [0.0; 4],
            band: [0.0; 4],
            wow: vec![0.0; 2048],
            wow_at: 0,
            t: 0.0,
            hum: 0.0,
            crackle: 0.0,
        })
    }
}

/// A roll on the big drum, quickening as the bulge rises.
struct Roll {
    t: f32,
    dur: f32,
    next: f32,
}

struct Track {
    shared: Arc<Mutex<Shared>>,
    hits: Vec<Hit>,
    plucks: Vec<Pluck>,
    flute: Option<Flute>,
    roll: Option<Roll>,
    wind: WindMachine,
    seed: u32,
    roar: [f32; 3],
    /// roar, wind, rain, speed as heard now (eased)
    levels: [f32; 4],
    band: [f32; 4],
    wow: Vec<f32>,
    wow_at: usize,
    t: f64,
    hum: f32,
    crackle: f32,
}

/// The miyako-bushi scale (D, E-flat, G, A, B-flat), over two octaves from D3.
const MIYAKO: [f32; 10] = [
    146.8, 155.6, 196.0, 220.0, 233.1, 293.7, 311.1, 392.0, 440.0, 466.2,
];

impl Track {
    fn white(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take(&mut self, c: Cue, rate: f32) {
        match c {
            Cue::Collapse { depth, strength } => {
                // deeper collapses, lower drum
                let pitch = 1.25 - 0.04 * depth;
                self.hits.push(odaiko(0.6 + 0.6 * strength, pitch, rate));
            }
            Cue::Knock => self.hits.push(ka(0.7, rate)),
            Cue::Bulge { dur } => {
                self.roll = Some(Roll {
                    t: 0.0,
                    dur,
                    next: 0.0,
                });
                self.flute = Some(Flute::new(dur));
            }
            Cue::Burst { height } => {
                let k = (height / 25.0).clamp(0.4, 1.6);
                self.hits.extend(hyoshigi(1.0, 0.0, rate));
                self.hits.push(dora(0.7 + 0.4 * k, 1.0 / k.sqrt(), rate));
                self.hits.push(odaiko(1.4, 0.85, rate));
                self.roll = None;
                if let Some(f) = &mut self.flute {
                    f.cut();
                }
            }
            Cue::Drain => self.hits.push(odaiko(0.5, 0.7, rate)),
            Cue::Boil { strength } => {
                let f = 380.0 + 520.0 * (self.white() * 0.5 + 0.5);
                self.hits.push(plop(0.5 + strength, f, rate));
            }
            Cue::Pluck { across } => {
                let i = ((across.clamp(0.0, 0.999)) * MIYAKO.len() as f32) as usize;
                let mut seed = self.seed;
                self.plucks
                    .push(Pluck::new(MIYAKO[i], 0.55, &mut seed, rate));
                self.seed = seed | 1;
                // the plectrum's slap on the skin
                self.hits.push(ka(1.6, rate));
            }
            Cue::Soap => {
                for k in 0..5 {
                    let f = 600.0 + 700.0 * (self.white() * 0.5 + 0.5);
                    let mut h = plop(0.6, f, rate);
                    h = h.after(0.03 + 0.06 * k as f32, rate);
                    self.hits.push(h);
                }
            }
        }
    }

    fn roll(&mut self, rate: f32) {
        let Some(r) = &mut self.roll else { return };
        r.t += 1.0 / rate;
        r.next -= 1.0 / rate;
        if r.next <= 0.0 {
            let k = (r.t / r.dur).min(1.0);
            r.next = 0.15 - 0.105 * k;
            let s = 0.25 + 0.75 * k * k;
            self.hits.push(odaiko(s, 1.1 + 0.15 * k, rate));
        }
        if self.roll.as_ref().is_some_and(|r| r.t > r.dur + 0.4) {
            self.roll = None;
        }
    }

    /// The optical track: band-limited, a little saturated, hissing, its speed wavering.
    fn optical(&mut self, x: f32, rate: f32) -> f32 {
        // 90 Hz up, 5.5 kHz down (two poles each)
        let hp = 1.0 - (std::f32::consts::TAU * 90.0 / rate);
        self.band[0] = hp * (self.band[0] + x - self.band[1]);
        self.band[1] = x;
        let lpk = 1.0 - (-std::f32::consts::TAU * 5500.0 / rate).exp();
        self.band[2] += lpk * (self.band[0] - self.band[2]);
        self.band[3] += lpk * (self.band[2] - self.band[3]);
        let mut y = self.band[3];
        // the wow: read back from a moment ago, the moment wavering
        let n = self.wow.len();
        self.wow[self.wow_at] = y;
        let lag = 300.0 + 22.0 * (self.t as f32 * std::f32::consts::TAU * 0.55).sin();
        let p = (self.wow_at as f32 - lag).rem_euclid(n as f32);
        let i = p as usize;
        let fr = p - i as f32;
        y = self.wow[i] * (1.0 - fr) + self.wow[(i + 1) % n] * fr;
        self.wow_at = (self.wow_at + 1) % n;
        // the emulsion's own sounds
        let w = self.white();
        self.hum = (self.hum + 96.0 / rate) % 1.0;
        self.crackle *= 0.9;
        if w > 0.99985 {
            self.crackle = 0.25;
        }
        let hiss = w * 0.006;
        let hum = (self.hum * std::f32::consts::TAU).sin() * 0.003;
        soft(y * 1.4) + hiss + hum + self.crackle * self.white()
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        let (cues, target) = match self.shared.lock() {
            Ok(mut s) => (
                std::mem::take(&mut s.cues),
                [s.roar, s.wind, s.rain, s.speed],
            ),
            Err(_) => (Vec::new(), [0.0, 0.0, 0.0, 1.0]),
        };
        for c in cues {
            self.take(c, rate);
        }
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            for k in 0..4 {
                self.levels[k] +=
                    (target[k].max(if k == 3 { 0.3 } else { 0.0 }) - self.levels[k]) * 0.0006;
            }
            let [roar, wind, rain, speed] = self.levels;
            self.roll(rate);
            let w = self.white();
            let mut x = 0.0;
            for h in &mut self.hits {
                x += h.next(speed, w, rate);
            }
            for p in &mut self.plucks {
                x += p.sample();
            }
            if let Some(fl) = &mut self.flute {
                x += fl.next(w, speed, rate);
            }
            // the fountain's roar: deep noise, and its hiss
            self.roar[0] += 0.02 * speed * (w - self.roar[0]);
            self.roar[1] += 0.02 * speed * (self.roar[0] - self.roar[1]);
            self.roar[2] += 0.25 * (w - self.roar[2]);
            x += roar * (self.roar[1] * 5.0 + (w - self.roar[2]) * 0.12);
            // water falling back on the pool: a patter
            if w > 1.0 - 0.004 * rain {
                let f = 900.0 + 1400.0 * (self.white() * 0.5 + 0.5);
                if self.hits.len() < 60 {
                    self.hits.push(plop(0.25 * rain, f, rate));
                }
            }
            x += self.wind.next(w, wind, speed, rate);
            let y = self.optical(x * 0.8, rate);
            if channels >= 1 {
                for c in 0..channels {
                    out[f * channels + c] = if c < 2 { y } else { 0.0 };
                }
            }
            self.t += 1.0 / rate as f64;
        }
        self.hits.retain(|h| !h.done());
        self.plucks.retain(|p| !p.done());
        if self.flute.as_ref().is_some_and(|f| f.finished()) {
            self.flute = None;
        }
    }
}

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
