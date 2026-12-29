//! The sound, as a Havana cartoon of 1960 might have carried it: a small son band on a 35 mm optical track
//! (its highs gone above a few kilohertz, its hiss), and the band plays the chase. The claves keep the son
//! clave, three and two, all the time. The fish's taxi is a güiro: every beat of its tail one ridge of the
//! scraper, fifty to seventy a second, so the faster it sculls, the higher the scrape. Its glide is a
//! charanga flute that sings higher the higher it flies. Each time its tail goes back in and it flies on,
//! the bongos slap, and the longer the run of flights the more of the band comes in: bongos, the tres'
//! montuno, the marímbula's bass, the bell. A float passed is a note of the tres, higher each time; the
//! best passed, a flute's run. The frigatebird folding is a muted trumpet falling; the dolphinfish's take
//! is the marímbula's low tongue. Everything is made here from the simulation; nothing is recorded.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, rest, soft, Ear, Glide, Noise, Svf};
use toy_kit::Synth;

/// A thing struck or begun, from the simulation.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// the tail back in: bongo slap; on a crest, the bell and the timbal too
    Again {
        crest: bool,
    },
    /// into the sea, this fast (m/s)
    Splash {
        v: f32,
    },
    /// off the water
    Launch,
    /// a float: the n-th
    Float {
        n: u32,
    },
    Best,
    Fold,
    Missed,
    Lunge,
    TakenBelow,
    TakenAbove,
    /// a finger's first touch starts a round: the claves' double knock
    Start,
}

const MAX_HITS: usize = 32;

struct Queue {
    hits: [Option<Hit>; MAX_HITS],
    n: usize,
}

/// What the sound hears continuously.
#[derive(Default)]
struct Ears {
    /// the tail's beat (Hz) while it taxis, else 0
    taxi: Ear,
    /// the fish's height over the water while it glides (m), else -1
    glide: Ear,
    /// flights in a row
    chain: Ear,
    /// 1 while a round runs (the band plays), 0 once it is over
    playing: Ear,
}

#[derive(Clone)]
pub struct Sound {
    q: Arc<Mutex<Queue>>,
    ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Sound {
        let ears = Ears::default();
        ears.glide.set(-1.0);
        Sound {
            q: Arc::new(Mutex::new(Queue {
                hits: [None; MAX_HITS],
                n: 0,
            })),
            ears: Arc::new(ears),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.q.lock() {
            if q.n < MAX_HITS {
                let n = q.n;
                q.hits[n] = Some(h);
                q.n += 1;
            }
        }
    }
    pub fn hear(&self, taxi: f32, glide: f32, chain: u32, playing: bool) {
        self.ears.taxi.set(taxi);
        self.ears.glide.set(glide);
        self.ears.chain.set(chain as f32);
        self.ears.playing.set(if playing { 1.0 } else { 0.0 });
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.clone()))
    }
}

/// A struck thing's sound: up to four partials ringing down, and a burst of noise through a band.
#[derive(Clone, Copy, Default)]
struct Ping {
    re: [f32; 4],
    im: [f32; 4],
    cos: [f32; 4],
    sin: [f32; 4],
    decay: [f32; 4],
    noise: f32,
    noise_decay: f32,
    band: f32,
    q: f32,
    svf: Svf,
    l: f32,
    r: f32,
    /// a falling pitch (the trumpet, the gulp): its partials turned a little slower each sample
    fall: f32,
}

impl Ping {
    fn live(&self) -> bool {
        self.noise > 1e-5 || self.re.iter().chain(self.im.iter()).any(|v| v.abs() > 1e-5)
    }
}

/// One played note's recipe: partials (ratio to the root, amplitude, seconds to ring down), noise.
struct Kind {
    parts: [(f32, f32, f32); 4],
    noise: f32,
    noise_tau: f32,
    band: f32,
    q: f32,
}

const CLAVE: Kind = Kind {
    parts: [
        (1.0, 0.5, 0.06),
        (2.71, 0.15, 0.03),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.15,
    noise_tau: 0.004,
    band: 3000.0,
    q: 2.0,
};
const BONGO: Kind = Kind {
    parts: [
        (1.0, 0.45, 0.12),
        (1.59, 0.25, 0.07),
        (2.14, 0.12, 0.05),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.3,
    noise_tau: 0.008,
    band: 1800.0,
    q: 1.2,
};
const CONGA: Kind = Kind {
    parts: [
        (1.0, 0.6, 0.3),
        (1.5, 0.2, 0.15),
        (2.3, 0.08, 0.08),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.2,
    noise_tau: 0.01,
    band: 900.0,
    q: 1.0,
};
const BELL: Kind = Kind {
    parts: [
        (1.0, 0.35, 0.35),
        (1.51, 0.3, 0.3),
        (2.33, 0.12, 0.15),
        (3.1, 0.06, 0.1),
    ],
    noise: 0.05,
    noise_tau: 0.003,
    band: 4000.0,
    q: 2.0,
};
const TRES: Kind = Kind {
    // three courses of doubled steel strings: each note two strings a little apart
    parts: [
        (1.0, 0.3, 0.9),
        (1.004, 0.3, 0.8),
        (2.0, 0.15, 0.5),
        (3.0, 0.08, 0.3),
    ],
    noise: 0.08,
    noise_tau: 0.003,
    band: 2500.0,
    q: 1.5,
};
const MARIMBULA: Kind = Kind {
    // a box of tuned steel tongues, plucked: a low thump with a tongue's inharmonic ring
    parts: [
        (1.0, 0.7, 0.6),
        (2.76, 0.15, 0.25),
        (5.4, 0.05, 0.1),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.15,
    noise_tau: 0.02,
    band: 300.0,
    q: 1.0,
};
const TIMBAL: Kind = Kind {
    parts: [
        (1.0, 0.3, 0.25),
        (1.73, 0.15, 0.15),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.5,
    noise_tau: 0.05,
    band: 2600.0,
    q: 0.8,
};
const WATER: Kind = Kind {
    parts: [
        (1.0, 0.1, 0.1),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
    ],
    noise: 0.8,
    noise_tau: 0.12,
    band: 1100.0,
    q: 0.7,
};

const PINGS: usize = 24;

/// The son clave, three and two, in eighths of a two-bar cycle (sixteen eighths).
const CLAVE_AT: [u32; 5] = [0, 3, 6, 10, 12];
/// The tres' montuno: eighths of each bar it plucks, and the chord tones (semitones over the bar's root).
const MONTUNO: [(u32, f32); 5] = [(1, 7.0), (3, 12.0), (4, 4.0), (6, 7.0), (7, 16.0)];
/// I IV V IV in C.
const ROOTS: [f32; 4] = [0.0, 5.0, 7.0, 5.0];
/// C major's pentatonic, for the flute and the floats.
const PENTA: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

const TEMPO: f32 = 104.0;
const C4: f32 = 261.63;

fn note(semis: f32) -> f32 {
    C4 * (semis / 12.0).exp2()
}

struct Band {
    sound: Sound,
    rate: f32,
    pings: [Ping; PINGS],
    next: usize,
    noise: Noise,
    track: Track,
    /// eighths into the two-bar cycle, and the fraction of the next
    eighth: u32,
    frac: f32,
    /// the güiro: its ridge phase, its level, the scraper's band
    guiro_phase: f32,
    guiro_burst: f32,
    guiro_amp: Glide,
    guiro_svf: Svf,
    /// the flute: phase, pitch and level gliding, its breath's band
    flute_phase: f32,
    flute_hz: Glide,
    flute_amp: Glide,
    flute_svf: Svf,
    vib: f32,
    /// a flourish under way: semitone steps queued for the flute, the time to the next
    run: [f32; 8],
    run_n: usize,
    run_wait: f32,
    run_amp: f32,
    band_amp: Glide,
    seed: AtomicU32,
}

impl Band {
    fn new(sound: Sound) -> Band {
        Band {
            sound,
            rate: 48_000.0,
            pings: [Ping::default(); PINGS],
            next: 0,
            noise: Noise::new(0xF15F),
            track: Track::new(6500.0, 0.004),
            eighth: 0,
            frac: 0.0,
            guiro_phase: 0.0,
            guiro_burst: 0.0,
            guiro_amp: Glide::default(),
            guiro_svf: Svf::default(),
            flute_phase: 0.0,
            flute_hz: Glide { v: 784.0 },
            flute_amp: Glide::default(),
            flute_svf: Svf::default(),
            vib: 0.0,
            run: [0.0; 8],
            run_n: 0,
            run_wait: 0.0,
            run_amp: 0.0,
            band_amp: Glide::default(),
            seed: AtomicU32::new(1),
        }
    }

    fn strike(&mut self, k: &Kind, hz: f32, amp: f32, at: f32, fall: f32) {
        let sr = self.rate;
        let p = &mut self.pings[self.next];
        self.next = (self.next + 1) % PINGS;
        for i in 0..4 {
            let (ratio, a, tau) = k.parts[i];
            let w = TAU * hz * ratio / sr;
            p.re[i] = 0.0;
            p.im[i] = if ratio > 0.0 && w < 3.0 { a * amp } else { 0.0 };
            p.cos[i] = w.cos();
            p.sin[i] = w.sin();
            p.decay[i] = if tau > 0.0 {
                (-1.0 / (tau * sr)).exp()
            } else {
                0.0
            };
        }
        p.noise = k.noise * amp;
        p.noise_decay = (-1.0 / (k.noise_tau * sr)).exp();
        p.band = k.band;
        p.q = k.q;
        p.svf = Svf::default();
        let (l, r) = pan(at);
        p.l = l;
        p.r = r;
        p.fall = fall;
    }

    fn flourish(&mut self, steps: &[f32]) {
        let n = steps.len().min(8);
        self.run[..n].copy_from_slice(&steps[..n]);
        self.run_n = n;
        self.run_wait = 0.0;
        self.run_amp = 1.0;
    }

    fn take_hits(&mut self) {
        let mut got = [None; MAX_HITS];
        let n = match self.sound.q.try_lock() {
            Ok(mut q) => {
                let n = q.n;
                got[..n].copy_from_slice(&q.hits[..n]);
                q.n = 0;
                n
            }
            Err(_) => 0,
        };
        for h in got.iter().take(n).flatten() {
            self.play(*h);
        }
    }

    fn play(&mut self, h: Hit) {
        match h {
            Hit::Again { crest } => {
                self.strike(&BONGO, 410.0, 0.9, 0.2, 0.0);
                if crest {
                    // the hit: the timbal's rimshot, the bell, and the tres' chord rung at once
                    self.strike(&TIMBAL, 520.0, 1.0, -0.3, 0.0);
                    self.strike(&BELL, 1180.0, 0.8, 0.35, 0.0);
                    for semis in [12.0, 16.0, 19.0] {
                        self.strike(&TRES, note(semis), 0.55, 0.1, 0.0);
                    }
                }
            }
            Hit::Splash { v } => {
                // in without its tail: a conga's open tone falling away, a bloop, and the water
                let a = (v / 15.0).clamp(0.5, 1.2);
                self.strike(&CONGA, 262.0, a * 1.1, -0.1, 0.99994);
                self.strike(&WATER, 600.0, a * 0.8, 0.0, 0.0);
            }
            Hit::Launch => {}
            Hit::Float { n } => {
                let k = (n as usize).min(14);
                let semis = PENTA[k % 5] + 12.0 * (k / 5) as f32;
                self.strike(&TRES, note(semis), 0.8, 0.4, 0.0);
            }
            Hit::Best => self.flourish(&[24.0, 26.0, 28.0, 31.0, 33.0, 36.0]),
            Hit::Fold => self.strike(&TIMBAL, 330.0, 0.3, 0.5, 0.0),
            Hit::Missed => {
                self.strike(&CLAVE, 2200.0, 0.7, 0.5, 0.0);
                self.strike(&CLAVE, 2600.0, 0.5, 0.6, 0.0);
            }
            Hit::Lunge => self.strike(&MARIMBULA, 98.0, 0.7, -0.4, 0.0),
            Hit::TakenBelow => {
                self.strike(&MARIMBULA, 73.4, 1.0, -0.2, 0.9999);
                self.strike(&WATER, 400.0, 1.0, 0.0, 0.0);
                self.strike(&CONGA, 147.0, 0.8, -0.2, 0.0);
            }
            Hit::TakenAbove => {
                self.flourish(&[19.0, 24.0, 28.0, 31.0, 36.0, 40.0, 43.0, 48.0]);
                self.strike(&TIMBAL, 600.0, 0.6, 0.4, 0.0);
            }
            Hit::Start => {
                self.strike(&CLAVE, 2500.0, 0.8, 0.0, 0.0);
                self.strike(&CONGA, 220.0, 0.5, 0.0, 0.0);
            }
        }
    }

    /// The band's next eighth: what each player plays on it, as far as the run of flights lets them in.
    fn on_eighth(&mut self) {
        let chain = self.sound.ears.chain.get();
        let e = self.eighth;
        let bar = (e / 8) as usize;
        let in_bar = e % 8;
        let amp = self.band_amp.v;
        if amp < 0.01 {
            return;
        }
        if CLAVE_AT.contains(&e) {
            self.strike(&CLAVE, 2500.0, 0.55 * amp, -0.3, 0.0);
        }
        if chain >= 1.0 {
            // the bongos' martillo: every eighth, the open stroke on the fourth
            let (hz, a) = match in_bar % 4 {
                0 => (420.0, 0.35),
                3 => (300.0, 0.4),
                _ => (430.0, 0.18),
            };
            self.strike(&BONGO, hz, a * amp, 0.3, 0.0);
        }
        // which chord the bar is on (I IV V IV over four bars, counted by the cycle)
        let root = ROOTS[(bar + 2 * (self.seed.load(Ordering::Relaxed) as usize % 2)) % 4];
        if chain >= 2.0 {
            for &(at, semis) in &MONTUNO {
                if in_bar == at {
                    self.strike(&TRES, note(root + semis), 0.3 * amp, 0.15, 0.0);
                }
            }
        }
        if chain >= 3.0 && (in_bar == 3 || in_bar == 7) {
            // the bass anticipates: on the and of two, and on four
            self.strike(&MARIMBULA, note(root - 24.0), 0.55 * amp, -0.15, 0.0);
        }
        if chain >= 4.0 && in_bar.is_multiple_of(2) {
            let hz = if in_bar == 0 { 900.0 } else { 1020.0 };
            self.strike(&BELL, hz, 0.22 * amp, 0.45, 0.0);
        }
        if e == 15 {
            self.seed.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn pings(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let sr = self.rate;
        for i in 0..PINGS {
            if !self.pings[i].live() {
                continue;
            }
            let n = self.noise.white();
            let p = &mut self.pings[i];
            let mut s = 0.0;
            for k in 0..4 {
                if p.fall > 0.0 {
                    // a falling pitch: the turn each sample a hair smaller
                    let (c, sn) = (p.cos[k], p.sin[k] * p.fall);
                    p.sin[k] = sn;
                    p.cos[k] = (1.0 - sn * sn).max(0.0).sqrt().copysign(c);
                }
                let re = rest((p.re[k] * p.cos[k] - p.im[k] * p.sin[k]) * p.decay[k]);
                p.im[k] = rest((p.re[k] * p.sin[k] + p.im[k] * p.cos[k]) * p.decay[k]);
                p.re[k] = re;
                s += p.im[k];
            }
            let b = p.svf.tick(n * p.noise, p.band, p.q, sr).band;
            p.noise = rest(p.noise * p.noise_decay);
            s += b;
            l += s * p.l;
            r += s * p.r;
        }
        (l, r)
    }

    fn guiro(&mut self) -> f32 {
        let sr = self.rate;
        let hz = self.sound.ears.taxi.get();
        let a = self.guiro_amp.to(if hz > 0.0 { 1.0 } else { 0.0 }, 0.002);
        if a < 1e-4 && self.guiro_burst < 1e-4 {
            self.guiro_burst = 0.0;
            return 0.0;
        }
        self.guiro_phase += hz.max(40.0) / sr;
        if self.guiro_phase >= 1.0 {
            self.guiro_phase -= 1.0;
            // a ridge of the scraper
            self.guiro_burst = 1.0;
        }
        let n = self.noise.white() * self.guiro_burst;
        self.guiro_burst = rest(self.guiro_burst * (-1.0 / (0.0025 * sr)).exp());
        let band = 2400.0 + 18.0 * hz;
        let y = self.guiro_svf.tick(n, band, 3.0, sr).band;
        y * a * 0.55
    }

    fn flute(&mut self) -> f32 {
        let sr = self.rate;
        let h = self.sound.ears.glide.get();
        // a flourish takes the flute over while it lasts
        let (want_hz, want_amp) = if self.run_amp > 0.0 {
            self.run_wait -= 1.0 / sr;
            if self.run_wait <= 0.0 {
                if self.run_n > 0 {
                    let s = self.run[0];
                    self.run.copy_within(1.., 0);
                    self.run_n -= 1;
                    self.flute_hz.v = note(s);
                    self.run_wait = 0.07;
                } else {
                    self.run_amp = 0.0;
                }
            }
            (self.flute_hz.v, 0.7)
        } else if h >= 0.0 {
            // the higher it flies, the higher the note: the pentatonic two octaves up from G
            let k = ((h / 6.5).clamp(0.0, 1.0) * 9.0) as usize;
            let semis = 19.0 + PENTA[k % 5] + 12.0 * (k / 5) as f32;
            (note(semis), 0.5)
        } else {
            (self.flute_hz.v, 0.0)
        };
        let hz = self.flute_hz.to(want_hz, 0.0015);
        let a = self.flute_amp.to(want_amp, 0.0008);
        if a < 1e-4 {
            self.flute_amp.v = 0.0;
            return 0.0;
        }
        self.vib += 5.5 / sr;
        if self.vib > 1.0 {
            self.vib -= 1.0;
        }
        let f = hz * (1.0 + 0.006 * (TAU * self.vib).sin());
        self.flute_phase += f / sr;
        if self.flute_phase > 1.0 {
            self.flute_phase -= 1.0;
        }
        let ph = TAU * self.flute_phase;
        let tone = ph.sin() + 0.18 * (2.0 * ph).sin() + 0.05 * (3.0 * ph).sin();
        let breath = self
            .flute_svf
            .tick(self.noise.white(), f * 2.0, 2.5, sr)
            .band;
        (tone * 0.22 + breath * 0.05) * a
    }
}

impl Synth for Band {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
        }
        self.take_hits();
        let sr = self.rate;
        let frames = out.len() / channels.max(1);
        let per_eighth = 60.0 / TEMPO / 2.0;
        let playing = self.sound.ears.playing.get();
        for f in 0..frames {
            self.band_amp.to(0.3 + 0.7 * playing, 0.00005);
            self.frac += 1.0 / (sr * per_eighth);
            if self.frac >= 1.0 {
                self.frac -= 1.0;
                self.eighth = (self.eighth + 1) % 16;
                self.on_eighth();
            }
            let (pl, pr) = self.pings();
            let g = self.guiro();
            let fl = self.flute();
            // one optical track: the band is mono on film
            let m = soft(self.track.tick((pl + pr) * 0.7 + g + fl * 0.9, sr) * 0.9);
            if channels >= 2 {
                out[f * channels] = m;
                out[f * channels + 1] = m;
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = m;
            }
        }
    }
}
