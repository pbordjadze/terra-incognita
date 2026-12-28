//! The sound, as a Soviet animated film's optical track of 1962 would carry it: one channel, a narrow band,
//! the grain's hiss. On it, the two shores' music and the noises of the works:
//!
//! - the Large Aral is a Karakalpak qobyz, the bowed horsehair fiddle of the zhyraus of Moynaq's country: its
//!   drone as full as the southern sea is, thinning to a scrape as the sea goes;
//! - the Small Aral is a Kazakh dombra, strummed in a kuy's running figure while Aralsk's boats are out after
//!   fish, silent while there are none;
//! - the rivers run as water where they still reach the sea, the wind over the dry seabed rises with how much
//!   of it lies bare, and a dust storm passes as a gust;
//! - a canal's gate shut is a wooden board dropped home, opened a dry clack; the dike goes on in thuds and
//!   bursts in a roar; a ship coming to rest on the sand groans, and a ship knocked rings.
//!
//! Drawn from noise, strings and sines here, not recorded (SOURCES.md, "The sound").

use crate::life::Happening;
use crate::sea::Event;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track as Optical;
use toy_kit::voice::{pan, put, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

const MAX_EVENTS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Sea(Event),
    Life(Happening),
    Knock { aground: bool },
}

#[derive(Default)]
pub struct Ears {
    pub cues: Vec<Cue>,
    /// How full the Large Aral and the Small are (0..1 of 1960), what the rivers bring (0..1 of their own),
    /// how much seabed lies bare (0..1), whether the boats are out, the storms' strength.
    pub south: f32,
    pub north: f32,
    pub amu: f32,
    pub syr: f32,
    pub bare: f32,
    pub boats: bool,
    pub storm: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    pub fn tell(&self, cues: &[Cue], set: impl FnOnce(&mut Ears)) {
        if let Ok(mut e) = self.0.lock() {
            for c in cues {
                if e.cues.len() < MAX_EVENTS {
                    e.cues.push(*c);
                }
            }
            set(&mut e);
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Track::new(self.0.clone()))
    }
}

/// A plucked string (Karplus–Strong), its line made once at its longest.
struct String {
    line: Vec<f32>,
    n: usize,
    at: usize,
    amp: f32,
    last: f32,
}

const LONGEST: usize = 2400;

impl String {
    fn new() -> String {
        String {
            line: vec![0.0; LONGEST],
            n: 200,
            at: 0,
            amp: 0.0,
            last: 0.0,
        }
    }

    fn pluck(&mut self, hz: f32, amp: f32, sr: f32, noise: &mut Noise) {
        self.n = ((sr / hz.max(30.0)) as usize).clamp(8, LONGEST);
        let mut lp = 0.0;
        for i in 0..self.n {
            lp = 0.8 * lp + 0.2 * noise.white();
            self.line[i] = lp * 1.6;
        }
        self.at = 0;
        self.amp = amp;
    }

    fn tick(&mut self) -> f32 {
        if self.amp <= 1e-5 {
            return 0.0;
        }
        let i = self.at;
        let j = (i + 1) % self.n;
        let y = self.line[i];
        // the averaging that dies the string away, a little bright (a dombra's gut strings)
        self.line[i] = 0.4985 * (y + self.line[j]) * 0.999 + 0.0015 * self.last;
        self.last = y;
        self.at = j;
        self.amp *= 0.99996;
        y * self.amp
    }
}

/// A struck sound: a sine falling in pitch, or a metallic ring (FM), with its envelope.
#[derive(Clone, Copy, Default)]
struct Hit {
    phase: [f32; 2],
    hz: f32,
    fall: f32,
    ratio: f32,
    index: f32,
    amp: f32,
    decay: f32,
    noise: f32,
    nhz: f32,
    pan: f32,
}

struct Track {
    ears: Arc<Mutex<Ears>>,
    cues: Vec<Cue>,
    noise: Noise,
    pink: Pink,
    strings: Vec<String>,
    next_string: usize,
    hits: [Hit; 12],
    filt: [Svf; 16],
    lp: [OnePole; 3],
    bow: [f32; 2],
    bow_amp: f32,
    south: f32,
    north: f32,
    amu: f32,
    syr: f32,
    bare: f32,
    boats: bool,
    storm: f32,
    roar: f32,
    gust: f32,
    /// Water let down each river by a gate shut, dying away.
    rush: [f32; 2],
    strum_t: f32,
    strum_i: usize,
    optical: [Optical; 2],
}

/// The dombra's figure: notes (semitones over D3) on the strum's beats, the second string a fourth over the
/// first (a dombra's usual tuning).
const FIGURE: [i32; 8] = [0, 5, 7, 5, 3, 5, 0, -2];
const D3: f32 = 146.83;

impl Track {
    fn new(ears: Arc<Mutex<Ears>>) -> Track {
        Track {
            ears,
            cues: Vec::with_capacity(MAX_EVENTS),
            noise: Noise::new(0x0a2a_1960),
            pink: Pink::default(),
            strings: (0..8).map(|_| String::new()).collect(),
            next_string: 0,
            hits: [Hit::default(); 12],
            filt: Default::default(),
            lp: Default::default(),
            bow: [0.0; 2],
            bow_amp: 0.0,
            south: 1.0,
            north: 1.0,
            amu: 0.1,
            syr: 0.3,
            bare: 0.0,
            boats: false,
            storm: 0.0,
            roar: 0.0,
            rush: [0.0; 2],
            gust: 0.0,
            strum_t: 0.0,
            strum_i: 0,
            optical: [Optical::new(6500.0, 0.004), Optical::new(6500.0, 0.004)],
        }
    }

    fn pluck(&mut self, hz: f32, amp: f32, sr: f32) {
        let i = self.next_string;
        self.next_string = (i + 1) % self.strings.len();
        self.strings[i].pluck(hz, amp, sr, &mut self.noise);
    }

    fn hit(&mut self, h: Hit) {
        let i = self
            .hits
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.amp.total_cmp(&b.1.amp))
            .map_or(0, |(i, _)| i);
        self.hits[i] = h;
    }

    fn cue(&mut self, c: Cue, sr: f32) {
        let thud = |hz: f32, amp: f32| Hit {
            hz,
            fall: 0.6,
            amp,
            decay: 9.0,
            noise: 0.5,
            nhz: 380.0,
            ..Hit::default()
        };
        match c {
            Cue::Sea(Event::Gate { river, open, .. }) => {
                let p = if river == 0 { -0.25 } else { 0.5 };
                if open {
                    self.hit(Hit {
                        hz: 300.0,
                        fall: 0.9,
                        amp: 0.25,
                        decay: 30.0,
                        noise: 0.8,
                        nhz: 1700.0,
                        pan: p,
                        ..Hit::default()
                    });
                    self.pluck(D3 * 0.75, 0.35, sr);
                } else {
                    self.hit(Hit {
                        pan: p,
                        ..thud(110.0, 0.5)
                    });
                    self.rush[river.min(1)] = 1.0;
                    self.pluck(D3 * 2.0, 0.45, sr);
                    self.pluck(D3 * 1.5, 0.3, sr);
                }
            }
            Cue::Sea(Event::DikePiece(_)) => self.hit(Hit {
                pan: 0.35,
                ..thud(62.0, 0.45)
            }),
            Cue::Sea(Event::DikeDone) => {
                self.hit(Hit {
                    pan: 0.35,
                    decay: 4.0,
                    ..thud(48.0, 0.6)
                });
                for (i, s) in [0.0, 7.0, 12.0].iter().enumerate() {
                    self.pluck(D3 * 2f32.powf(s / 12.0), 0.35 - 0.06 * i as f32, sr);
                }
            }
            Cue::Sea(Event::DikeBurst) => self.roar = 1.0,
            Cue::Sea(Event::Parted(..)) => self.hit(Hit {
                hz: 55.0,
                ratio: 1.41,
                index: 3.0,
                amp: 0.3,
                decay: 1.5,
                pan: 0.2,
                ..Hit::default()
            }),
            Cue::Sea(Event::Met(..)) => self.hit(Hit {
                hz: 330.0,
                ratio: 2.0,
                index: 0.8,
                amp: 0.15,
                decay: 2.0,
                ..Hit::default()
            }),
            Cue::Life(h) => self.life(h),
            Cue::Knock { aground } => self.hit(Hit {
                hz: if aground { 180.0 } else { 240.0 },
                ratio: 2.76,
                index: 2.5,
                amp: 0.4,
                decay: if aground { 1.4 } else { 3.0 },
                noise: 0.3,
                nhz: 2400.0,
                pan: -0.4,
                ..Hit::default()
            }),
        }
    }

    /// The ships, the fish and the storms.
    fn life(&mut self, h: Happening) {
        match h {
            Happening::Aground(i) => self.hit(Hit {
                hz: 62.0 + 9.0 * i as f32,
                fall: 0.15,
                ratio: 1.41,
                index: 4.0,
                amp: 0.4,
                decay: 1.1,
                noise: 0.2,
                nhz: 200.0,
                pan: -0.4,
                ..Hit::default()
            }),
            Happening::Afloat(_) => self.hit(Hit {
                hz: 392.0,
                ratio: 3.5,
                index: 1.5,
                amp: 0.18,
                decay: 2.5,
                pan: -0.4,
                ..Hit::default()
            }),
            Happening::FishDied(b) => self.hit(Hit {
                hz: 880.0,
                fall: 6.0,
                amp: 0.08,
                decay: 9.0,
                pan: if b == 0 { 0.5 } else { -0.3 },
                ..Hit::default()
            }),
            Happening::FishBack(b) => self.hit(Hit {
                hz: 660.0,
                fall: -2.0,
                amp: 0.06,
                decay: 14.0,
                pan: if b == 0 { 0.5 } else { -0.3 },
                ..Hit::default()
            }),
            Happening::Storm(s) => self.gust = (self.gust + 0.6 * s).min(1.0),
        }
    }

    fn take(&mut self, sr: f32) {
        let mut cues = std::mem::take(&mut self.cues);
        if let Ok(mut e) = self.ears.try_lock() {
            cues.append(&mut e.cues);
            self.south = e.south;
            self.north = e.north;
            self.amu = e.amu;
            self.syr = e.syr;
            self.bare = e.bare;
            self.boats = e.boats;
            self.storm = e.storm;
        }
        for c in cues.drain(..) {
            self.cue(c, sr);
        }
        self.cues = cues;
    }

    /// The qobyz's drone: a bowed string's sawtooth through the horsehair and the gourd's two resonances; the
    /// bow's pressure wavering, the overtones thinning as the southern sea goes.
    fn qobyz(&mut self, sr: f32) -> f32 {
        let target = 0.1 * (0.12 + 0.88 * self.south);
        self.bow_amp += (target - self.bow_amp) * 0.00005;
        let jitter = 1.0 + 0.004 * self.noise.white();
        let hz = [98.0, 146.83];
        let mut x = 0.0;
        let bright = 0.25 + 0.75 * self.south;
        for (k, h) in hz.iter().enumerate() {
            self.bow[k] = (self.bow[k] + h * jitter / sr).fract();
            let saw = 2.0 * self.bow[k] - 1.0;
            x += saw * if k == 0 { 1.0 } else { 0.45 };
        }
        let scrape = self.noise.white() * (1.0 - self.south) * 0.6;
        let x = x * bright + scrape;
        let a = self.filt[0].tick(x, 700.0, 4.0, sr).band;
        let b = self.filt[1].tick(x, 1900.0, 5.0, sr).band;
        let c = self.lp[0].low(x, 400.0 + 2600.0 * bright, sr);
        (0.5 * c + 0.9 * a + 0.5 * b) * self.bow_amp
    }

    /// The dombra's running figure while the boats are out.
    fn dombra(&mut self, sr: f32) {
        if !self.boats {
            return;
        }
        self.strum_t += 1.0 / sr;
        let beat = 1.0 / (0.8 + 0.8 * self.north);
        if self.strum_t < beat {
            return;
        }
        self.strum_t -= beat;
        let i = self.strum_i;
        self.strum_i = (i + 1) % FIGURE.len();
        let note = D3 * 2f32.powf(FIGURE[i] as f32 / 12.0);
        let accent = if i.is_multiple_of(2) { 1.0 } else { 0.6 };
        let amp = 0.22 * accent * (0.3 + 0.7 * self.north);
        self.pluck(note, amp, sr);
        if i.is_multiple_of(8) {
            self.pluck(note * 4.0 / 3.0, amp * 0.6, sr);
        }
    }

    fn hits(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..self.hits.len() {
            let h = self.hits[k];
            if h.amp < 1e-4 {
                continue;
            }
            let hz = h.hz.max(20.0);
            let mut ph = h.phase;
            ph[1] = (ph[1] + hz * h.ratio.max(0.0) / sr).fract();
            let m = if h.ratio > 0.0 {
                (ph[1] * TAU).sin() * h.index * h.amp.sqrt()
            } else {
                0.0
            };
            ph[0] = (ph[0] + hz / sr).fract();
            let tone = (ph[0] * TAU + m).sin();
            let n = self.noise.white();
            let nb = self.filt[4 + k].tick(n, h.nhz.max(40.0), 1.5, sr).band;
            let x = (tone * (1.0 - h.noise) + nb * h.noise * 2.0) * h.amp;
            let (pl, pr) = pan(h.pan);
            l += x * pl;
            r += x * pr;
            let hit = &mut self.hits[k];
            hit.phase = ph;
            hit.amp *= (-h.decay / sr).exp();
            hit.hz *= (-h.fall / sr).exp();
        }
        (l, r)
    }
}

impl Synth for Track {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if channels == 0 || sr <= 0.0 {
            return;
        }
        self.take(sr);
        for frame in out.chunks_mut(channels) {
            self.dombra(sr);
            let drone = self.qobyz(sr);
            let mut dombra = 0.0;
            for s in self.strings.iter_mut() {
                dombra += s.tick();
            }
            let pink = self.pink.tick(self.noise.white());
            // the rivers' water
            for r in self.rush.iter_mut() {
                *r *= 1.0 - 1.4 / sr;
            }
            let amu = self.filt[2].tick(pink, 900.0, 0.9, sr).band
                * (self.amu.sqrt() * 0.12 + self.rush[0] * 0.5);
            let syr = self.filt[3].tick(pink, 1300.0, 0.9, sr).band
                * (self.syr.sqrt() * 0.10 + self.rush[1] * 0.5);
            // the wind over the bare seabed, and the gusts of a storm
            self.gust *= 1.0 - 1.2 / sr;
            self.roar *= 1.0 - 0.9 / sr;
            let wind_amt = 0.02 * self.bare + 0.12 * self.gust + 0.02 * self.storm.min(1.0);
            let wind = self.lp[1].low(pink, 250.0 + 900.0 * self.gust, sr) * wind_amt * 2.5;
            let roar = self.lp[2].low(self.noise.white(), 500.0, sr) * self.roar * 0.6;
            let (hl, hr) = self.hits(sr);
            let (al, ar) = pan(-0.3);
            let (sl, sr2) = pan(0.55);
            let (dl, dr) = pan(0.45);
            let l = drone * 0.9 + amu * al + syr * sl + dombra * dl + wind + roar * 0.8 + hl;
            let r = drone * 0.7 + amu * ar + syr * sr2 + dombra * dr + wind + roar + hr;
            // the optical track: one band, hiss; then gently limited
            let l = self.optical[0].tick(l, sr);
            let r = self.optical[1].tick(r, sr);
            // the limiter tops out at 0.64 (-3.9 dBFS), so a film's encoded true peaks stay near -3 dBFS
            put(frame, 0.64 * (l * 3.4).tanh(), 0.64 * (r * 3.4).tanh());
        }
    }
}
