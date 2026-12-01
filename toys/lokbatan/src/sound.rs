//! The sound, as a Soviet sound-on-film track of 1933 would carry it (Oil Symphony, Azfilm's, had a
//! composer, Sergei Paniev; most Soviet studios then recorded on Shorin's variable-area system): one
//! channel, a narrow band, a track that clips hard when overloaded, its hiss and the crackle of dust
//! on it, and the faint buzz of the sprocket holes beside it. On it, the mugham trio's instruments and
//! the noises themselves:
//!
//! - every dome that tears rings for a moment as the open bubble's cavity does (Divoux et al. 2008:
//!   its wavelength about 2.8 times the bubble's length, plus 1.6 cm, dying in a few periods), and a
//!   tar answers it, plucked on the nearest note of Shur (three tetrachords of tone, semitone, tone);
//! - a finger held on the cone is a kamancha bowing up the scale as the pressure gathers;
//! - a big burp, or a block of breccia landing, is a stroke on the naghara; an eruption a roll on it,
//!   and the roar of the burning gas.
//!
//! Drawn from noise, strings and sines here, not recorded.

use crate::mud::Event;
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The most events queued for the ear.
const MAX_EVENTS: usize = 24;

/// What the sim tells the ear (`lib.rs` sets it each frame).
#[derive(Default)]
pub struct Ears {
    pub events: Vec<Event>,
    /// A finger's pressure on the cone (0..1), the flame (0..1), the gas coming up (1 at rest).
    pub pressure: f32,
    pub flame: f32,
    pub surge: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    /// Passes on this frame's events and levels (the events queue until the ear takes them).
    pub fn tell(&self, events: &mut Vec<Event>, pressure: f32, flame: f32, surge: f32) {
        if let Ok(mut e) = self.0.lock() {
            for ev in events.drain(..) {
                if e.events.len() < MAX_EVENTS {
                    e.events.push(ev);
                }
            }
            e.pressure = pressure;
            e.flame = flame;
            e.surge = surge;
        } else {
            events.clear();
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

/// Shur on D: the notes (semitones from D) of three tetrachords of tone, semitone, tone, chained.
const SHUR: [i32; 11] = [-5, -3, -2, 0, 2, 3, 5, 7, 8, 10, 12];
const D3: f32 = 146.83;
const SOUND: f32 = 343.0;

/// The nearest note of Shur to `f`, folded into the tar's middle.
pub fn shur(f: f32) -> f32 {
    let mut f = f.max(20.0);
    while f > 600.0 {
        f *= 0.5;
    }
    while f < 140.0 {
        f *= 2.0;
    }
    let semis = 12.0 * (f / D3).log2();
    let mut best = (f32::MAX, D3);
    for oct in [0, 12] {
        for s in SHUR {
            let n = (s + oct) as f32;
            if (n - semis).abs() < best.0 {
                best = ((n - semis).abs(), D3 * 2f32.powf(n / 12.0));
            }
        }
    }
    best.1
}

/// The ring of an opened bubble `len` metres long (Divoux et al. 2008), in Hz.
pub fn cavity(len: f32) -> f32 {
    SOUND / (0.016 + 2.8 * len.max(0.004))
}

struct Pluck {
    line: Vec<f32>,
    n: usize,
    at: usize,
    amp: f32,
    last: f32,
    age: f32,
}

struct Ring {
    phase: f32,
    freq: f32,
    amp: f32,
    decay: f32,
}

struct Drum {
    phase: [f32; 2],
    age: f32,
    amp: f32,
    freq: f32,
}

struct Track {
    ears: Arc<Mutex<Ears>>,
    /// events taken from `ears`, to be heard this buffer
    events: Vec<Event>,
    rng: u32,
    plucks: Vec<Pluck>,
    rings: Vec<Ring>,
    drums: Vec<Drum>,
    /// The bow: its phase, its pitch now (Hz) and its two body filters; the roar's filter.
    bow: (f32, f32, [[f32; 2]; 2]),
    roar: [f32; 3],
    pressure: f32,
    flame: f32,
    surge: f32,
    roll: f32,
    erupt_t: f32,
    /// The track: its band filters, the crackle's countdown, the sprocket's phase.
    band: [f32; 6],
    crackle: f32,
    sprocket: f32,
    level: f32,
}

impl Track {
    fn new(ears: Arc<Mutex<Ears>>) -> Track {
        Track {
            ears,
            events: Vec::with_capacity(MAX_EVENTS),
            rng: 0x10cb_a7a1,
            plucks: (0..6)
                .map(|_| Pluck {
                    line: vec![0.0; 1200],
                    n: 100,
                    at: 0,
                    amp: 0.0,
                    last: 0.0,
                    age: 9.0,
                })
                .collect(),
            rings: Vec::with_capacity(16),
            drums: Vec::with_capacity(12),
            bow: (0.0, D3, [[0.0; 2]; 2]),
            roar: [0.0; 3],
            pressure: 0.0,
            flame: 0.0,
            surge: 1.0,
            roll: 0.0,
            erupt_t: 99.0,
            band: [0.0; 6],
            crackle: 0.3,
            sprocket: 0.0,
            level: 0.0,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    fn hear(&mut self, rate: f32) {
        // drained into our own Vec, made once: nothing allocated or freed here on the audio thread, and
        // the shared one keeps its room for the main thread
        if let Ok(mut e) = self.ears.try_lock() {
            self.events.append(&mut e.events);
            self.pressure = e.pressure;
            self.flame = e.flame;
            self.surge = e.surge;
        }
        for i in 0..self.events.len() {
            match self.events[i] {
                Event::Plop { size, big, .. } => self.plop(size, big, rate),
                Event::Erupt => {
                    self.erupt_t = 0.0;
                    self.drum(0.7, 135.0);
                }
                Event::Thump { size, .. } => self.drum((size * 2.5).min(0.35), 150.0),
            }
        }
        self.events.clear();
    }

    fn plop(&mut self, size: f32, big: bool, rate: f32) {
        let f = cavity(size);
        let periods = 3.0 + 18.0 * size;
        // a crowd of plops shares the track: each quieter the more are sounding
        let crowd = 1.0 / (1.0 + 0.35 * self.rings.len() as f32);
        let size = size * crowd.sqrt();
        if self.rings.len() < 10 {
            self.rings.push(Ring {
                phase: 0.0,
                freq: f,
                amp: (0.2 + 1.6 * size).min(0.6) * crowd,
                decay: f / periods,
            });
        }
        if size > 0.04 && self.plucks.iter().filter(|p| p.age < 0.15).count() < 2 {
            let note = shur(f);
            self.pluck(note, (0.4 + 1.5 * size).min(0.85), rate);
        }
        if big {
            self.drum(0.55, 160.0);
        }
    }

    /// A tar's string plucked with a brass plectrum: a burst of bright noise round a delay line.
    fn pluck(&mut self, f: f32, amp: f32, rate: f32) {
        let k = (0..self.plucks.len())
            .max_by(|&a, &b| self.plucks[a].age.total_cmp(&self.plucks[b].age))
            .unwrap_or(0);
        let n = ((rate / f) as usize).clamp(8, 1199);
        let mut fill = [0.0f32; 1200];
        let mut prev = 0.0;
        for x in fill.iter_mut().take(n) {
            let r = self.rand() * 2.0 - 1.0;
            *x = r - 0.3 * prev;
            prev = r;
        }
        let p = &mut self.plucks[k];
        p.line[..n].copy_from_slice(&fill[..n]);
        p.n = n;
        p.at = 0;
        p.amp = amp;
        p.last = 0.0;
        p.age = 0.0;
    }

    fn drum(&mut self, amp: f32, freq: f32) {
        if self.drums.len() >= 12 {
            self.drums.remove(0);
        }
        let j = self.rand();
        self.drums.push(Drum {
            phase: [0.0; 2],
            age: 0.0,
            amp,
            freq: freq * (0.95 + 0.1 * j),
        });
    }
}

fn svf(s: &mut [f32; 2], x: f32, f: f32, q: f32) -> (f32, f32) {
    let low = s[1] + f * s[0];
    let high = x - low - q * s[0];
    let band = f * high + s[0];
    s[0] = band;
    s[1] = low;
    (band, low)
}

impl Track {
    /// The instruments, one sample.
    fn voices(&mut self, dt: f32) -> f32 {
        let mut x = 0.0;
        for p in &mut self.plucks {
            if p.age > 4.0 {
                continue;
            }
            p.age += dt;
            let i = p.at;
            let j = (i + 1) % p.n;
            let y = 0.4985 * (p.line[i] + p.line[j]);
            p.line[i] = y;
            p.at = j;
            // the skin belly: a little lift of the low body
            p.last += 0.25 * (y - p.last);
            x += (y + 0.6 * p.last) * p.amp * 0.5;
        }
        for r in &mut self.rings {
            r.phase = (r.phase + r.freq * dt).fract();
            x += (r.phase * std::f32::consts::TAU).sin() * r.amp;
            r.amp *= (-r.decay * dt).exp();
        }
        self.rings.retain(|r| r.amp > 1e-3);
        for d in &mut self.drums {
            d.age += dt;
            let bend = d.freq * (1.0 + 0.5 * (-d.age * 30.0).exp());
            d.phase[0] = (d.phase[0] + bend * dt).fract();
            d.phase[1] = (d.phase[1] + bend * 1.59 * dt).fract();
            let env = d.amp * (-d.age * 7.0).exp();
            x += env
                * ((d.phase[0] * std::f32::consts::TAU).sin()
                    + 0.4 * (d.phase[1] * std::f32::consts::TAU).sin());
        }
        self.drums.retain(|d| d.age < 1.2);
        x
    }

    /// The kamancha: a bowed string through its skin body, up Shur with the pressure.
    fn kamancha(&mut self, dt: f32) -> f32 {
        let want = if self.pressure > 0.0 {
            let deg = (self.pressure * 7.0) as usize;
            D3 * 2f32.powf(SHUR[(3 + deg).min(SHUR.len() - 1)] as f32 / 12.0)
        } else {
            D3
        };
        // a mugham glide: slides into the note
        self.bow.1 += (want - self.bow.1) * (dt * 9.0).min(1.0);
        let vib = 1.0 + 0.006 * (self.erupt_t * 34.0 + self.bow.0 * 0.0).sin();
        self.bow.0 = (self.bow.0 + self.bow.1 * vib * dt).fract();
        let saw = 2.0 * self.bow.0 - 1.0;
        let (b1, _) = svf(&mut self.bow.2[0], saw, 0.09, 0.3);
        let (b2, _) = svf(&mut self.bow.2[1], saw, 0.2, 0.4);
        let level = (self.pressure * 0.9 + 0.25 * self.flame).min(1.0);
        (b1 * 0.6 + b2 * 0.35) * level * 0.28
    }

    /// The eruption: a roll on the naghara that quickens then slows, and the burning gas's roar.
    fn eruption(&mut self, dt: f32) -> f32 {
        self.erupt_t += dt;
        let t = self.erupt_t;
        if t < 10.0 {
            let rate = if t < 3.0 {
                5.0 + 4.0 * t
            } else {
                17.0 * (1.0 - (t - 3.0) / 7.0) + 2.0
            };
            self.roll += rate * dt;
            if self.roll >= 1.0 {
                self.roll -= 1.0;
                let a = 0.08 + 0.08 * (1.0 - t / 10.0);
                self.drum(a, 140.0);
            }
        }
        let n = self.rand() * 2.0 - 1.0;
        self.roar[0] += 0.02 * (n - self.roar[0]);
        self.roar[1] += 0.12 * (n - self.roar[1]);
        let crack = if self.rand() < 0.002 * self.flame {
            0.8
        } else {
            0.0
        };
        (self.roar[0] * 2.0 + self.roar[1] * 0.2 + crack) * self.flame * 0.12
    }

    /// The optical track: clipped, hissing, crackling, buzzing at the sprockets, and all of it heard
    /// through the reproducer's narrow band, which leaves nothing much above 4.5 kHz.
    fn track(&mut self, x: f32, dt: f32) -> f32 {
        // variable area clips flat when the light slit is overfilled
        let mut y = x.clamp(-0.9, 0.9);
        y += 0.03 * (self.rand() * 2.0 - 1.0);
        self.crackle -= dt;
        if self.crackle <= 0.0 {
            self.crackle = 0.15 + 0.8 * self.rand();
            y += 0.5 * (self.rand() - 0.5);
        }
        // four perforations a frame at 24 frames: 96 Hz
        self.sprocket = (self.sprocket + 96.0 * dt).fract();
        y += 0.008 * (self.sprocket * std::f32::consts::TAU).sin().signum();
        // four poles down from 4.5 kHz (24 dB an octave)
        let lp = 1.0 - (-dt * std::f32::consts::TAU * 4500.0).exp();
        for k in 0..4 {
            let prev = if k == 0 { y } else { self.band[k - 1] };
            self.band[k] += lp * (prev - self.band[k]);
        }
        // and two poles up from 120 Hz: the track was thin in the bass
        let hp = 1.0 - (-dt * std::f32::consts::TAU * 120.0).exp();
        self.band[4] += hp * (self.band[3] - self.band[4]);
        let y = self.band[3] - self.band[4];
        self.band[5] += hp * (y - self.band[5]);
        y - self.band[5]
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        self.hear(rate);
        let dt = 1.0 / rate;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let x = self.voices(dt) + self.kamancha(dt) + self.eruption(dt);
            let y = self.track(x * 1.25, dt);
            // a fade in at the start, so the first buffer doesn't click
            self.level = (self.level + dt * 2.0).min(1.0);
            let y = (y * self.level).clamp(-0.98, 0.98);
            // one channel, as the film had
            for s in frame.iter_mut() {
                *s = y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_land_on_shur() {
        let n = shur(400.0);
        let semis = 12.0 * (n / D3).log2();
        assert!((semis - semis.round()).abs() < 1e-3);
        assert!(SHUR
            .iter()
            .any(|&s| (s as f32 - semis).abs() < 1e-3 || (s as f32 + 12.0 - semis).abs() < 1e-3));
    }

    #[test]
    fn a_bigger_bubble_rings_lower() {
        assert!(cavity(0.4) < cavity(0.1));
        // a 20 cm bubble: about 590 Hz
        assert!((cavity(0.2) - 595.0).abs() < 15.0);
    }
}

#[cfg(test)]
mod levels {
    use super::*;

    fn rms(ears: Ears, secs: f32) -> f32 {
        let s = Sound::default();
        if let Ok(mut e) = s.0.lock() {
            *e = ears;
        }
        let mut syn = s.synth();
        let mut buf = vec![0.0f32; (48_000.0 * secs) as usize];
        syn.render(&mut buf, 1, 48_000.0);
        let tail = &buf[buf.len() / 2..];
        (tail.iter().map(|x| x * x).sum::<f32>() / tail.len() as f32).sqrt()
    }

    #[test]
    fn print_levels() {
        let db = |x: f32| 20.0 * x.max(1e-9).log10();
        let quiet = rms(Ears::default(), 2.0);
        let held = rms(
            Ears {
                pressure: 1.0,
                ..Ears::default()
            },
            2.0,
        );
        let fire = rms(
            Ears {
                flame: 1.0,
                ..Ears::default()
            },
            2.0,
        );
        let erupt = rms(
            Ears {
                events: vec![Event::Erupt],
                ..Ears::default()
            },
            4.0,
        );
        eprintln!(
            "quiet {:.1} held {:.1} fire {:.1} roll {:.1}",
            db(quiet),
            db(held),
            db(fire),
            db(erupt)
        );
    }
}
