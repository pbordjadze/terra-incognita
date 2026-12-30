//! The sound, made live from the canvas: every top's hum (its turning, the cast ridges buzzing on the cotton,
//! the sheet and the bucket under it sounding), the wobble's wah and the rim's rattle as it dies, the ring of
//! iron on iron when two strike, the canvas's thud as a top lands, the clatter of one on the alley's stones,
//! a fallen top settling as a spun coin does; the children's call, "chit-chi-no-chi", with the clappers'
//! clack; and the jinta playing outside the cinema (`band.rs`). Made from sines and noise here, nothing
//! recorded.

use crate::band::Band;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, rest, sine, Noise, OnePole, Svf};
use toy_kit::Synth;

/// The most tops heard at once, and sounds struck at once.
const TOPS: usize = 8;
const MODES: usize = 40;
const THUDS: usize = 6;
const HITS: usize = 32;

/// A top as the ear hears it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hum {
    /// rad/s (0 silent), the lean (rad), the precession (Hz), where it is (-1 left .. 1 right).
    pub spin: f32,
    pub lean: f32,
    pub precess: f32,
    pub pan: f32,
}

/// Something struck, for the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Clash {
        blow: f32,
        grind: f32,
        pan: f32,
    },
    Land {
        speed: f32,
        pan: f32,
    },
    Ground {
        pan: f32,
        /// How hard it came down (0..1).
        hard: f32,
    },
    Fell {
        pan: f32,
    },
    Wrap {
        pan: f32,
    },
    Thrown {
        pan: f32,
    },
    /// The call's words: 3 "chit", 2 "chi", 1 "no", then 0 "chi" (go).
    Call(u32),
    Point,
    Won,
    Level,
    /// The band: strike up, or stop.
    Band(bool),
}

#[derive(Default)]
pub struct Ears {
    pub hits: Vec<Hit>,
    pub hums: [Hum; TOPS],
    /// How loud the band may be (it plays under the tops).
    pub band: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    /// This frame's hits (they queue until the ear takes them) and the tops' hums.
    pub fn tell(&self, hits: &mut Vec<Hit>, hums: &[Hum; TOPS], band: f32) {
        if let Ok(mut e) = self.0.lock() {
            for h in hits.drain(..) {
                if e.hits.len() < HITS {
                    e.hits.push(h);
                }
            }
            e.hums = *hums;
            e.band = band;
        } else {
            hits.clear();
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

#[derive(Clone, Copy, Default)]
struct TopVoice {
    phase: f32,
    wob: f32,
    amp: f32,
    spin: f32,
    rattle: f32,
    body: Svf,
    scrape: Svf,
}

#[derive(Clone, Copy, Default)]
struct Mode {
    phase: f32,
    hz: f32,
    amp: f32,
    /// seconds to fall 60 dB
    decay: f32,
    pan: f32,
}

#[derive(Clone, Copy, Default)]
struct Thud {
    phase: f32,
    age: f32,
    amp: f32,
    f0: f32,
    f1: f32,
    pan: f32,
    noisy: f32,
}

#[derive(Clone, Copy, Default)]
struct Settle {
    age: f32,
    next: f32,
    pan: f32,
    on: bool,
}

#[derive(Clone, Copy, Default)]
struct Word {
    /// 0 none, 1 "chi", 2 "no"
    kind: u8,
    age: f32,
    len: f32,
    stop: bool,
    loud: f32,
    phase: f32,
    f: [Svf; 3],
}

struct Track {
    ears: Arc<Mutex<Ears>>,
    hits: [Option<Hit>; HITS],
    hums: [Hum; TOPS],
    tops: [TopVoice; TOPS],
    modes: [Mode; MODES],
    next_mode: usize,
    thuds: [Thud; THUDS],
    next_thud: usize,
    settles: [Settle; TOPS],
    word: Word,
    band: Band,
    band_level: f32,
    noise: Noise,
    room: OnePole,
}

impl Track {
    fn new(ears: Arc<Mutex<Ears>>) -> Track {
        // (the sine table, built now off the audio thread)
        let _ = sine(0.25);
        Track {
            ears,
            hits: [None; HITS],
            hums: [Hum::default(); TOPS],
            tops: [TopVoice::default(); TOPS],
            modes: [Mode::default(); MODES],
            next_mode: 0,
            thuds: [Thud::default(); THUDS],
            next_thud: 0,
            settles: [Settle::default(); TOPS],
            word: Word::default(),
            band: Band::new(),
            band_level: 0.0,
            noise: Noise::new(0xbe16),
            room: OnePole::default(),
        }
    }

    fn take(&mut self) {
        let Ok(mut e) = self.ears.try_lock() else {
            return;
        };
        let n = e.hits.len().min(HITS);
        for (k, h) in e.hits.drain(..n).enumerate() {
            self.hits[k] = Some(h);
        }
        e.hits.clear();
        self.hums = e.hums;
        self.band_level = e.band;
    }

    fn mode(&mut self, hz: f32, amp: f32, decay: f32, pan: f32) {
        self.modes[self.next_mode] = Mode {
            phase: 0.0,
            hz,
            amp,
            decay,
            pan,
        };
        self.next_mode = (self.next_mode + 1) % MODES;
    }

    fn thud(&mut self, t: Thud) {
        self.thuds[self.next_thud] = t;
        self.next_thud = (self.next_thud + 1) % THUDS;
    }

    fn strike(&mut self, h: Hit) {
        match h {
            Hit::Clash { blow, grind, pan } => {
                // a small cast-iron cone's ring: its modes stand far apart, inharmonic, and die fast
                let a = (blow * 2200.0 + grind * 9000.0).min(1.0);
                let j = self.noise.uniform() * 0.06;
                for (k, (f, d)) in [
                    (3150.0, 0.16),
                    (5230.0, 0.11),
                    (7710.0, 0.08),
                    (10_300.0, 0.05),
                ]
                .iter()
                .enumerate()
                {
                    self.mode(f * (1.0 + j), a * [0.5, 0.35, 0.25, 0.15][k], *d, pan);
                }
                // a hard blow is felt in the iron's mass too: the clank under the ring
                if blow > 3.0e-3 {
                    self.thud(Thud {
                        phase: 0.0,
                        age: 0.0,
                        amp: (blow * 60.0).min(0.9),
                        f0: 620.0,
                        f1: 340.0,
                        pan,
                        noisy: 0.6,
                    });
                }
            }
            Hit::Land { speed, pan } => self.thud(Thud {
                phase: 0.0,
                age: 0.0,
                amp: (0.35 + speed * 0.5).min(1.0),
                f0: 150.0,
                f1: 92.0,
                pan,
                noisy: 0.5,
            }),
            Hit::Ground { pan, hard } => {
                // iron on the stones: a dull ring and the clatter of it skidding
                for (f, d) in [(1850.0, 0.07), (2930.0, 0.05), (4410.0, 0.03)] {
                    self.mode(f, 0.6 * hard, d, pan);
                }
                self.thud(Thud {
                    phase: 0.0,
                    age: 0.0,
                    amp: 0.55 * hard,
                    f0: 300.0,
                    f1: 220.0,
                    pan,
                    noisy: 0.8,
                });
            }
            Hit::Fell { pan } => {
                let k = self.settles.iter().position(|s| !s.on).unwrap_or(0);
                self.settles[k] = Settle {
                    age: 0.0,
                    next: 0.0,
                    pan,
                    on: true,
                };
            }
            Hit::Wrap { pan } => self.thud(Thud {
                phase: 0.0,
                age: 0.0,
                amp: 0.12,
                f0: 900.0,
                f1: 700.0,
                pan,
                noisy: 1.0,
            }),
            Hit::Thrown { pan } => self.thud(Thud {
                phase: 0.0,
                age: 0.0,
                amp: 0.18,
                f0: 400.0,
                f1: 120.0,
                pan,
                noisy: 1.0,
            }),
            Hit::Call(n) => self.call(n),
            Hit::Point => self.band.flourish(false),
            Hit::Won => self.band.flourish(true),
            Hit::Level => {
                for f in [1230.0, 2610.0] {
                    self.mode(f, 0.3, 0.06, 0.0);
                }
            }
            Hit::Band(on) => {
                if on {
                    self.band.strike_up();
                } else {
                    self.band.stop();
                }
            }
        }
    }

    /// The call's word, and the hyōshigi's clack under it.
    fn call(&mut self, n: u32) {
        let (kind, len, stop) = match n {
            3 => (1, 0.14, true),
            2 => (1, 0.17, false),
            1 => (2, 0.2, false),
            _ => (1, 0.28, false),
        };
        self.word = Word {
            kind,
            age: 0.0,
            len,
            stop,
            loud: if n == 0 { 1.0 } else { 0.75 },
            phase: 0.0,
            f: [Svf::default(); 3],
        };
        for (f, d) in [(1240.0, 0.07), (2650.0, 0.05), (3900.0, 0.03)] {
            self.mode(f, if n == 0 { 0.7 } else { 0.45 }, d, 0.0);
        }
    }

    fn hum(&mut self, i: usize, sr: f32) -> f32 {
        let h = self.hums[i];
        let v = &mut self.tops[i];
        let target = if h.spin > 1.0 { 1.0 } else { 0.0 };
        v.amp = rest(v.amp + (target - v.amp) * (30.0 / sr).min(1.0));
        v.spin += (h.spin - v.spin) * (40.0 / sr).min(1.0);
        if v.amp < 1e-4 {
            return 0.0;
        }
        let rev = v.spin / std::f32::consts::TAU;
        v.phase += rev / sr;
        v.phase -= v.phase.floor();
        // the cast ridges ticking on the cotton: six to a turn, through the sheet and the bucket's body
        let p = v.phase;
        let buzz = sine(6.0 * p) * 0.6 + sine(12.0 * p) * 0.25 + sine(p) * 0.3;
        let body = v.body.tick(buzz, 180.0, 2.5, sr).band;
        let scrape_in = self.noise.white();
        let scrape = v
            .scrape
            .tick(scrape_in, 1400.0 + 6.0 * v.spin, 1.2, sr)
            .band;
        // the wobble: as it leans, the hum swells and falls with the precession, and the rim starts to rattle
        v.wob += h.precess.min(40.0) / sr;
        v.wob -= v.wob.floor();
        let lean = h.lean.min(0.5);
        let wah = 1.0 - (lean * 2.2).min(0.9) * (0.5 + 0.5 * sine(v.wob));
        v.rattle -= 1.0 / sr;
        let mut click = 0.0;
        if lean > 0.22 && v.rattle <= 0.0 {
            v.rattle = 1.0 / h.precess.clamp(2.0, 40.0);
            click = lean * 2.0;
        }
        let loud = (v.spin / 300.0).clamp(0.15, 1.0);
        (body * 0.9 + scrape * 0.25 * loud + buzz * 0.08) * loud * wah * v.amp * 0.5 + click
    }

    fn word(&mut self, sr: f32) -> f32 {
        let w = &mut self.word;
        if w.kind == 0 {
            return 0.0;
        }
        w.age += 1.0 / sr;
        if w.age > w.len + 0.05 {
            w.kind = 0;
            return 0.0;
        }
        let n = self.noise.white();
        // a child's voice: a buzz at about 330 Hz, falling, through the vowel's formants
        let pitch = 340.0 - 60.0 * (w.age / w.len);
        w.phase += pitch / sr;
        w.phase -= w.phase.floor();
        let buzz = 2.0 * w.phase - 1.0;
        let (f1, f2) = match w.kind {
            1 => (310.0, 2450.0),
            _ if w.age < 0.05 => (260.0, 1200.0),
            _ => (500.0, 860.0),
        };
        let consonant = w.kind == 1 && w.age < 0.045;
        let src = if consonant { n * 0.8 } else { buzz };
        let fa = w.f[0]
            .tick(src, if consonant { 4200.0 } else { f1 }, 4.0, sr)
            .band;
        let fb = w.f[1].tick(src, f2, 6.0, sr).band;
        let end = if w.stop && w.age > w.len - 0.03 {
            0.0
        } else {
            ((w.len + 0.05 - w.age) / 0.05).clamp(0.0, 1.0)
        };
        let start = (w.age / 0.01).min(1.0);
        (fa + 0.6 * fb) * start * end * w.loud * 0.45
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = (rate as f32).max(8000.0);
        self.take();
        for k in 0..HITS {
            if let Some(h) = self.hits[k].take() {
                self.strike(h);
            }
        }
        self.band.level = self.band_level;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0, 0.0);
            for i in 0..TOPS {
                let x = self.hum(i, sr);
                let (a, b) = voice::pan(self.hums[i].pan * 0.6);
                l += x * a;
                r += x * b;
            }
            for m in &mut self.modes {
                if m.amp < 1e-5 {
                    continue;
                }
                m.phase += m.hz / sr;
                m.phase -= m.phase.floor();
                let x = sine(m.phase) * m.amp;
                m.amp = rest(m.amp * (-6.9 / (m.decay * sr)).exp());
                let (a, b) = voice::pan(m.pan * 0.6);
                l += x * a * 0.5;
                r += x * b * 0.5;
            }
            for t in &mut self.thuds {
                if t.amp < 1e-5 {
                    continue;
                }
                let f = t.f1 + (t.f0 - t.f1) * (-t.age * 30.0).exp();
                t.phase += f / sr;
                t.phase -= t.phase.floor();
                let e = (-t.age / 0.09).exp();
                let n = self.noise.white();
                let x = (sine(t.phase) * (1.0 - t.noisy) + n * t.noisy * (-t.age / 0.02).exp())
                    * e
                    * t.amp;
                t.age += 1.0 / sr;
                if t.age > 0.6 {
                    t.amp = 0.0;
                }
                let (a, b) = voice::pan(t.pan * 0.6);
                l += x * a * 0.7;
                r += x * b * 0.7;
            }
            for s in 0..TOPS {
                let x = self.settle(s, sr);
                let (a, b) = voice::pan(self.settles[s].pan * 0.6);
                l += x * a;
                r += x * b;
            }
            let wd = self.word(sr);
            let bd = self.band.tick(sr) * 0.5;
            l += wd + bd;
            r += wd + bd;
            // a little of the alley's echo off the walls
            let room = self.room.low((l + r) * 0.5, 900.0, sr) * 0.15;
            voice::put(
                frame,
                voice::soft((l + room) * 1.2),
                voice::soft((r + room) * 1.2),
            );
        }
    }
}

impl Track {
    /// A fallen top settling: its rim's clicks coming faster and fainter as it lies down, as a spun coin's.
    fn settle(&mut self, s: usize, sr: f32) -> f32 {
        let st = &mut self.settles[s];
        if !st.on {
            return 0.0;
        }
        st.age += 1.0 / sr;
        st.next -= 1.0 / sr;
        let mut x = 0.0;
        if st.next <= 0.0 {
            let gap = 0.09 * (1.0 - st.age / 0.7).max(0.08);
            st.next = gap;
            x = 0.5 * (1.0 - st.age / 0.7).max(0.0);
        }
        if st.age > 0.75 {
            st.on = false;
        }
        let n = self.noise.white();
        x * (0.6 + 0.4 * n)
    }
}
