//! The sound, as Maurice Blackburn scored *A Phantasy* (NFB, 1948–52): saxophones and "animated sound", the
//! synthetic notes McLaren and Evelyn Lambart shot a frame at a time from striped cards onto the
//! soundtrack, "thought of in units of 1/24 of a second", all on one optical track.
//!
//! - The roars are the saxophones: each stag a growled saxophone (stag 0 a tenor, stag 1 an alto, as
//!   Blackburn's three were soprano, alto and tenor), its reed tone bent through a vocal tract that
//!   lengthens as the stag pulls its larynx down its neck, so the formants fall through the roar (Reby et
//!   al. 2005), the growl a flutter of the tongue. A tired stag's roar is shorter, softer, flatter.
//! - Everything else is animated sound: cards of soft stripes (a sine) or hard stripes (a square) held for
//!   whole frames, loud as the shutter is wide. The count-in is three cards and a longer one for go; the
//!   hooves are low cards a frame long; the antlers' clash a clatter of hard cards a frame each; a round
//!   won, a little run of cards up the winner's scale.
//! - Under it, the glen: wind, and now and then a far stag roaring on the hill.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, rest, settled, soft, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// Stag `i` roars this hard (0..1); `far` for a stag away on the hill.
    Roar {
        i: usize,
        strength: f32,
    },
    Far,
    /// A card phrase.
    Beat {
        last: bool,
    },
    Step {
        i: usize,
        hard: f32,
    },
    Clash {
        hard: f32,
    },
    /// A heave in the lock: a grunt and the antlers' clatter.
    Shove {
        i: usize,
        hard: f32,
    },
    /// A roar cut off: a broken cough.
    Choke {
        i: usize,
    },
    /// Hooves slipping in the lock: a scrape and a knock.
    Slip {
        i: usize,
    },
    Point {
        i: usize,
    },
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// how hard each stag is pushing in the lock (a held, straining grunt)
    strain: [f32; 2],
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn new() -> Sound {
        let s = Sound::default();
        if let Ok(mut g) = s.0.lock() {
            g.hits.reserve(MAX_HITS);
        }
        s
    }
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn strain(&self, k: [f64; 2]) {
        if let Ok(mut s) = self.0.lock() {
            s.strain = [k[0] as f32, k[1] as f32];
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One growled saxophone: a reed's tone through two falling formants.
#[derive(Clone, Copy, Default)]
struct Sax {
    phase: f32,
    t: f32,
    len: f32,
    hz: f32,
    amp: f32,
    pan: f32,
    f: [Svf; 3],
    growl: OnePole,
    on: bool,
}

impl Sax {
    /// A short bark from the same reed: a grunt as it heaves, or a cough as a roar breaks.
    fn bark(&mut self, hz: f32, len: f32, amp: f32, pan: f32) {
        self.on = true;
        self.t = 0.0;
        self.len = len;
        self.hz = hz;
        self.amp = amp;
        self.pan = pan;
    }

    fn start(&mut self, hz: f32, strength: f32, pan: f32) {
        self.on = true;
        self.t = 0.0;
        self.len = 0.55 + 0.45 * strength;
        self.hz = hz * (0.94 + 0.06 * strength);
        self.amp = 0.28 + 0.4 * strength;
        self.pan = pan;
    }

    fn tick(&mut self, noise: &mut Noise, sr: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.t += 1.0 / sr;
        let u = self.t / self.len;
        if u >= 1.25 {
            self.on = false;
            self.f = [Svf::default(); 3];
            return 0.0;
        }
        // the roar rises at once, holds, and dies in a groan as the breath runs out
        let env = (self.t / 0.05).min(1.0)
            * if u < 0.7 {
                1.0
            } else {
                (1.25 - u).max(0.0) / 0.55
            };
        // the pitch sags through the roar; the tongue flutters
        let hz = self.hz * (1.06 - 0.16 * u.min(1.0));
        let g = self.growl.low(noise.white(), 32.0, sr) * 9.0;
        let flutter = 0.72 + 0.28 * g.clamp(-1.0, 1.0);
        self.phase = settled((self.phase + hz / sr).fract());
        // the reed: a bright, nearly closed pulse
        let p = self.phase;
        let reed = if p < 0.32 {
            (TAU * p / 0.64).sin()
        } else {
            -0.25
        };
        // the larynx pulled down: the formants fall through the first part of the roar
        let fall = (u * 2.2).min(1.0);
        let f1 = 620.0 - 230.0 * fall;
        let f2 = 1450.0 - 420.0 * fall;
        let a = self.f[0].tick(reed, f1, 0.35, sr).band;
        let b = self.f[1].tick(reed, f2, 0.3, sr).band;
        let body = self.f[2].tick(reed, hz * 2.0, 1.2, sr).low;
        let y = (a * 1.0 + b * 0.55 + body * 0.35) * env * flutter * self.amp;
        rest(y)
    }
}

/// An animated-sound card held for a number of frames: soft stripes (a sine) or hard (a square).
#[derive(Clone, Copy, Default)]
struct Card {
    hz: f32,
    frames: f32,
    amp: f32,
    hard: bool,
    pan: f32,
    /// frames before it starts
    after: f32,
}

const CARDS: usize = 24;

pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    hits: [Option<Hit>; MAX_HITS],
    sax: [Sax; 3],
    cards: [Card; CARDS],
    card_phase: [f32; CARDS],
    card_t: [f32; CARDS],
    noise: Noise,
    wind: [OnePole; 2],
    wind_lvl: Glide,
    track: [Track; 2],
    strain: [Glide; 2],
    strain_osc: [f32; 2],
    strain_f: [Svf; 2],
    far_t: f32,
    far_wait: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            hits: [None; MAX_HITS],
            sax: [Sax::default(); 3],
            cards: [Card::default(); CARDS],
            card_phase: [0.0; CARDS],
            card_t: [0.0; CARDS],
            noise: Noise::new(0x5eed_2117),
            wind: [OnePole::default(); 2],
            wind_lvl: Glide::default(),
            track: [Track::new(5200.0, 0.006); 2],
            strain: [Glide::default(); 2],
            strain_osc: [0.0; 2],
            strain_f: [Svf::default(); 2],
            far_t: 0.0,
            far_wait: 5.0,
        }
    }

    fn card(&mut self, c: Card) {
        if let Some(k) = (0..CARDS).find(|&k| self.cards[k].frames <= 0.0) {
            self.cards[k] = c;
            self.card_phase[k] = 0.0;
            self.card_t[k] = 0.0;
        }
    }

    fn take(&mut self) {
        let mut strain = None;
        let mut n = 0;
        if let Ok(mut s) = self.shared.try_lock() {
            for h in s.hits.drain(..) {
                if n < MAX_HITS {
                    self.hits[n] = Some(h);
                    n += 1;
                }
            }
            strain = Some(s.strain);
        }
        if let Some(k) = strain {
            self.strain_osc = k;
        }
        for k in 0..n {
            if let Some(h) = self.hits[k].take() {
                self.play(h);
            }
        }
    }

    /// The lock's sounds: a heave's grunt and clatter, a choked roar, slipping hooves.
    fn play_lock(&mut self, h: Hit) {
        let side = |i: usize| if i == 0 { -0.35 } else { 0.35 };
        match h {
            Hit::Shove { i, hard } => {
                // a grunt from deep in the chest, and the antlers clattering as they grind
                let hz = if i == 0 { 77.8 } else { 103.8 };
                self.sax[i.min(1)].bark(hz, 0.22 + 0.12 * hard, 0.25 + 0.35 * hard, side(i));
                for k in 0..3 {
                    let r = self.noise.uniform();
                    self.card(Card {
                        hz: 800.0 + 700.0 * r,
                        frames: 1.0,
                        amp: (0.03 + 0.06 * hard) * (1.0 - 0.25 * k as f32),
                        hard: true,
                        pan: side(i) * 0.5 + (r - 0.5) * 0.3,
                        after: k as f32 * (1.0 + (r * 2.0).floor()),
                    });
                }
            }
            Hit::Choke { i } => {
                let hz = if i == 0 { 92.0 } else { 123.0 };
                self.sax[i.min(1)].bark(hz, 0.16, 0.3, side(i));
            }
            Hit::Slip { i } => {
                for (k, hz) in [52.0f32, 46.0].iter().enumerate() {
                    self.card(Card {
                        hz: *hz,
                        frames: 2.0,
                        amp: 0.12,
                        hard: true,
                        pan: side(i),
                        after: k as f32 * 2.0,
                    });
                }
            }
            _ => {}
        }
    }

    fn play(&mut self, h: Hit) {
        let side = |i: usize| if i == 0 { -0.35 } else { 0.35 };
        match h {
            Hit::Roar { i, strength } => {
                let hz = if i == 0 { 116.5 } else { 155.6 };
                self.sax[i.min(1)].start(hz, strength.clamp(0.0, 1.0), side(i));
            }
            Hit::Far => self.sax[2].start(98.0, 0.25, 0.7),
            Hit::Beat { last } => self.card(Card {
                hz: if last { 587.3 } else { 392.0 },
                frames: if last { 6.0 } else { 3.0 },
                amp: 0.16,
                hard: false,
                pan: 0.0,
                after: 0.0,
            }),
            Hit::Step { i, hard } => self.card(Card {
                hz: 58.0 + 10.0 * hard,
                frames: 1.0,
                amp: 0.1 + 0.18 * hard,
                hard: false,
                pan: side(i),
                after: 0.0,
            }),
            Hit::Clash { hard } => {
                for k in 0..5 {
                    let r = self.noise.uniform();
                    self.card(Card {
                        hz: 700.0 + 900.0 * r,
                        frames: 1.0,
                        amp: 0.09 * hard * (1.0 - 0.15 * k as f32),
                        hard: true,
                        pan: (r - 0.5) * 0.4,
                        after: k as f32 * (1.0 + (r * 2.0).floor()),
                    });
                }
            }
            Hit::Shove { .. } | Hit::Choke { .. } | Hit::Slip { .. } => self.play_lock(h),
            Hit::Point { i } => {
                let base = if i == 0 { 233.1 } else { 311.1 };
                for (k, st) in [0.0f32, 4.0, 7.0, 12.0].iter().enumerate() {
                    self.card(Card {
                        hz: base * 2f32.powf(st / 12.0),
                        frames: if k == 3 { 8.0 } else { 3.0 },
                        amp: 0.1,
                        hard: false,
                        pan: side(i) * 0.6,
                        after: 4.0 * k as f32,
                    });
                }
            }
        }
    }

    fn cards(&mut self, sr: f32) -> (f32, f32) {
        let frame = 1.0 / 24.0;
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..CARDS {
            let c = self.cards[k];
            if c.frames <= 0.0 {
                continue;
            }
            self.card_t[k] += 1.0 / sr;
            let t = self.card_t[k] - c.after * frame;
            if t < 0.0 {
                continue;
            }
            if t >= c.frames * frame {
                self.cards[k].frames = 0.0;
                continue;
            }
            self.card_phase[k] = (self.card_phase[k] + c.hz / sr).fract();
            let p = self.card_phase[k];
            let y = if c.hard {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            } else {
                (TAU * p).sin()
            };
            // the shutter's width held for the card's frames, with the printer's click at its edges
            let (gl, gr) = pan(c.pan);
            l += y * c.amp * gl;
            r += y * c.amp * gr;
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.max(8000.0) as f32;
        let ch = channels.max(1);
        self.take();
        for frame in out.chunks_mut(ch) {
            // a far stag now and then
            self.far_t += 1.0 / sr;
            if self.far_t > self.far_wait {
                self.far_t = 0.0;
                self.far_wait = 7.0 + 8.0 * self.noise.uniform();
                self.play(Hit::Far);
            }
            let (mut l, mut r) = self.cards(sr);
            for i in 0..3 {
                let y = self.sax[i].tick(&mut self.noise, sr);
                let (gl, gr) = pan(self.sax[i].pan);
                let k = if i == 2 { 0.25 } else { 1.0 };
                l += y * gl * k;
                r += y * gr * k;
            }
            // the strain of the lock: a low held groan from each stag as it pushes
            for i in 0..2 {
                let s = self.strain[i].to(self.strain_osc[i], Glide::rate(0.08, sr));
                if s > 0.0 {
                    let n = self.noise.white();
                    let y = self.strain_f[i]
                        .tick(n, 140.0 + 40.0 * i as f32, 0.12, sr)
                        .band;
                    let (gl, gr) = pan(if i == 0 { -0.3 } else { 0.3 });
                    l += y * s * 0.16 * gl;
                    r += y * s * 0.16 * gr;
                }
            }
            // wind over the glen, slowly gusting
            let gust = self.wind_lvl.to(0.5 + 0.5 * self.noise.uniform(), 0.00002);
            let wl = self.wind[0].low(self.noise.white(), 300.0, sr);
            let wr = self.wind[1].low(self.noise.white(), 340.0, sr);
            l += wl * 0.06 * gust;
            r += wr * 0.06 * gust;
            let l = self.track[0].tick(soft(l * 1.2), sr);
            let r = self.track[1].tick(soft(r * 1.2), sr);
            put(frame, l, r);
        }
    }
}
