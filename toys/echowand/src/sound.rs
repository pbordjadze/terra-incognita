//! The sound: the boatman's flugelhorn (`horn.rs`, modelled), the Echowand sending it back across the
//! lake, the valley's own long reverberation, the water against the boat, and all of it on a 1937 sound
//! film's optical track.
//!
//! The echo is the shore itself (`lake.rs`, from OpenStreetMap): every 10 m of shore that faces the boat
//! sends back its share, rock strongly, wooded slope weakly, at the time sound takes to go there and back
//! at 343 m/s. Summed, the shore abreast of the stop gives one strong return from the bare rock 294 m away,
//! 1.71 s after the note, and a few far fainter ones (the Brentenwand to the south-west, the sound crossing
//! the lake twice), which is why the echo there is said to be single, and only rarely double. On the way
//! the air takes the top off (ISO 9613-1's absorption at 20 °C and 70% humidity, more for the longer
//! paths), and the rough rock smears each return over some milliseconds.
//!
//! What is drawn: the echo's level against the horn's (a real echo from 294 m is some 40 dB under the horn
//! at the player's ear, heard because the lake is so quiet; here it is 6 dB under before the air and the rock take their share, for a phone's speaker).

use crate::horn::Horn;
use crate::lake;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, settled, Noise, Pink};
use toy_kit::Synth;

/// What the sim asks of the sound.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// blow partial `k` (a new note, or a slur if the horn is sounding)
    Blow {
        k: u8,
        vel: f32,
    },
    /// a new tongued note on a sounding horn
    Tongue {
        k: u8,
        vel: f32,
    },
    Stop,
    /// drop every cue still waiting (the reader takes the horn from the boatman)
    Cancel,
}

/// A cue and the audio's sample it is due at: None for a finger's, which sounds at once.
#[derive(Clone, Copy, Debug)]
struct Due {
    cue: Cue,
    at: Option<u64>,
}

/// The audio's clock, as the sim reads it: samples rendered so far and the rate (Hz, as bits).
#[derive(Default)]
struct Ears {
    samples: AtomicU64,
    rate: AtomicU64,
}

const MAX_CUES: usize = 32;

#[derive(Default)]
struct Shared {
    cues: Vec<Due>,
}

/// The rules the sound follows, switched from the sheet.
#[derive(Default)]
pub struct Rules {
    pub wall: AtomicBool,
    pub speed: AtomicBool,
    pub air: AtomicBool,
}

#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub rules: Arc<Rules>,
    ears: Arc<Ears>,
    /// the sim's clock minus the audio's (s), smoothed, once known; and the sim's time at the last `clock`
    offset: Option<f64>,
    now: f64,
}

impl Default for Sound {
    fn default() -> Sound {
        let rules = Rules::default();
        rules.wall.store(true, Ordering::Relaxed);
        rules.speed.store(true, Ordering::Relaxed);
        rules.air.store(true, Ordering::Relaxed);
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                cues: Vec::with_capacity(MAX_CUES),
            })),
            rules: Arc::new(rules),
            ears: Arc::new(Ears {
                samples: AtomicU64::new(0),
                rate: AtomicU64::new(48_000f64.to_bits()),
            }),
            offset: None,
            now: 0.0,
        }
    }
}

impl Sound {
    /// The sim's clock reads `t` now (each frame, before cueing): how it stands against the audio's, so a cue
    /// `lead` seconds ahead lands on its own sample, not on whenever the audio next takes the queue.
    pub fn clock(&mut self, t: f64) {
        if !t.is_finite() {
            return;
        }
        let rate = f64::from_bits(self.ears.rate.load(Ordering::Relaxed)).max(1000.0);
        let raw = t - self.ears.samples.load(Ordering::Relaxed) as f64 / rate;
        self.offset = Some(match self.offset {
            // a jump (a pause, a relaunch, a new rate) is taken at once; a block's jitter is smoothed away
            Some(o) if (raw - o).abs() < 0.25 => o + 0.02 * (raw - o),
            _ => raw,
        });
        self.now = t;
    }

    /// `cue`, due `lead` seconds after the frame the sim last told `clock` (0: at once, as a finger's).
    pub fn cue(&self, cue: Cue, lead: f64) {
        let rate = f64::from_bits(self.ears.rate.load(Ordering::Relaxed)).max(1000.0);
        let at = self
            .offset
            .filter(|_| lead > 0.0)
            .map(|o| ((self.now + lead.min(1.0) - o) * rate).max(0.0) as u64);
        if let Ok(mut s) = self.shared.lock() {
            if s.cues.len() < MAX_CUES {
                s.cues.push(Due { cue, at });
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        let mut v = Voice::new(self.shared.clone(), self.rules.clone(), self.ears.clone());
        v.build(48_000.0);
        Box::new(v)
    }
}

/// The longest echo kept (s): the farthest tap and its smear.
const ECHO_S: f32 = 7.4;
/// The rough rock's smear of one return: offsets (s) and weights.
const SMEAR: [(f32, f32); 3] = [(0.0, 0.55), (0.0071, 0.3), (0.0173, 0.2)];
/// The echo's level against the horn's (drawn: see the header).
const ECHO_LEVEL: f32 = 0.5;
/// The valley's reverberation: four delay lines (s) and its decay to -60 dB (s).
const VALLEY: [f32; 4] = [0.0891, 0.1129, 0.1373, 0.1667];
const VALLEY_T60: f32 = 2.6;

/// ISO 9613-1 air absorption at 20 °C, 70% RH (dB/km) by octave from 125 Hz to 8 kHz.
const ABSORB: [(f32, f32); 7] = [
    (125.0, 0.34),
    (250.0, 1.13),
    (500.0, 2.80),
    (1000.0, 4.98),
    (2000.0, 9.02),
    (4000.0, 22.9),
    (8000.0, 76.6),
];

/// The corner (Hz) of a one-pole standing in for the air over `metres`: where the loss reaches 3 dB.
pub fn air_corner(metres: f32) -> f32 {
    let km = metres / 1000.0;
    let mut prev = ABSORB[0];
    for &(f, db) in &ABSORB {
        if db * km >= 3.0 {
            let (f0, d0) = prev;
            let t = ((3.0 / km - d0) / (db - d0)).clamp(0.0, 1.0);
            return f0 * (f / f0).powf(t);
        }
        prev = (f, db);
    }
    12_000.0
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    rules: Arc<Rules>,
    ears: Arc<Ears>,
    /// samples rendered so far
    n: u64,
    waiting: [(Cue, u32); MAX_CUES],
    n_waiting: usize,
    horn: Horn,
    echo: Vec<f32>,
    ew: usize,
    taps: [f32; lake::TAPS.len()],
    /// each tap's one-pole coefficient through its air, and with the air switched off
    tap_k: [[f32; 2]; lake::TAPS.len()],
    tap_pan: [(f32, f32); lake::TAPS.len()],
    /// the valley's gain a pass and its lowpass coefficient
    vg: [f32; 4],
    vk: f32,
    valley: [Vec<f32>; 4],
    vw: [usize; 4],
    vlp: [f32; 4],
    built: f32,
    noise: Noise,
    pink: Pink,
    /// the water against the hull: when the next slap comes (samples) and the one sounding
    lap_in: u32,
    lap: f32,
    lap_bp: [f32; 2],
    track: [f32; 4],
    track_k: [f32; 2],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, rules: Arc<Rules>, ears: Arc<Ears>) -> Voice {
        Voice {
            shared,
            rules,
            ears,
            n: 0,
            waiting: [(Cue::Stop, 0); MAX_CUES],
            n_waiting: 0,
            horn: Horn::default(),
            echo: Vec::new(),
            ew: 0,
            taps: [0.0; lake::TAPS.len()],
            tap_k: [[0.0; 2]; lake::TAPS.len()],
            tap_pan: [(0.0, 0.0); lake::TAPS.len()],
            vg: [0.0; 4],
            vk: 0.0,
            valley: Default::default(),
            vw: [0; 4],
            vlp: [0.0; 4],
            built: 0.0,
            noise: Noise::new(0x0EC4_0A11),
            pink: Pink::default(),
            lap_in: 20_000,
            lap: 0.0,
            lap_bp: [0.0; 2],
            track: [0.0; 4],
            track_k: [0.0; 2],
        }
    }

    /// The lines for `rate` (off the audio thread).
    fn build(&mut self, rate: f32) {
        self.echo = vec![0.0; (ECHO_S * rate) as usize + 8];
        self.ew = 0;
        for (i, d) in VALLEY.iter().enumerate() {
            self.valley[i] = vec![0.0; (d * rate) as usize + 1];
            self.vw[i] = 0;
        }
        for (i, &(d, _, bearing)) in lake::TAPS.iter().enumerate() {
            let one = |hz: f32| 1.0 - (-TAU * hz.min(0.45 * rate) / rate).exp();
            self.tap_k[i] = [
                one(air_corner(d as f32 * lake::SOUND as f32)),
                one(12_000.0),
            ];
            // where it comes from, seen from the boat facing the wall
            let az = (bearing - lake::WALL_BEARING) as f32;
            self.tap_pan[i] = pan(az.sin().clamp(-1.0, 1.0) * 0.8);
        }
        for i in 0..4 {
            self.vg[i] = 10f32.powf(-3.0 * VALLEY[i] / VALLEY_T60);
        }
        // the forest and the air take the top off each time round
        self.track_k = [
            1.0 - (-TAU * 6500.0 / rate).exp(),
            1.0 - (-TAU * 60.0 / rate).exp(),
        ];
        self.vk = 1.0 - (-TAU * 3500.0 / rate).exp();
        self.built = rate;
    }

    fn take(&mut self, rate: f32) {
        if let Ok(mut s) = self.shared.try_lock() {
            for d in s.cues.drain(..) {
                if matches!(d.cue, Cue::Cancel) {
                    self.n_waiting = 0;
                } else if self.n_waiting < MAX_CUES {
                    // counted down from this block's first sample (a cue already due sounds at once)
                    let wait =
                        d.at.map_or(0, |at| at.saturating_sub(self.n))
                            .min(rate as u64);
                    self.waiting[self.n_waiting] = (d.cue, wait as u32);
                    self.n_waiting += 1;
                }
            }
        }
    }

    fn run_cues(&mut self) {
        let mut i = 0;
        while i < self.n_waiting {
            if self.waiting[i].1 == 0 {
                match self.waiting[i].0 {
                    Cue::Blow { k, vel } => self.horn.blow(k, vel),
                    Cue::Tongue { k, vel } => {
                        self.horn.tongue();
                        self.horn.blow(k, vel);
                    }
                    Cue::Stop => self.horn.stop(),
                    Cue::Cancel => {}
                }
                self.n_waiting -= 1;
                self.waiting[i] = self.waiting[self.n_waiting];
            } else {
                self.waiting[i].1 -= 1;
                i += 1;
            }
        }
    }

    /// The echo of what went in: every tap of the shore, smeared, through its air.
    fn echo_out(&mut self, rate: f32, wall: bool, speed: bool, air: bool) -> (f32, f32) {
        let n = self.echo.len();
        if !wall || n < 4 {
            return (0.0, 0.0);
        }
        let (mut l, mut r) = (0.0, 0.0);
        for (i, &(d, g, _)) in lake::TAPS.iter().enumerate() {
            // with sound taking no time, the shore answers with the note itself
            let d = if speed { d as f32 } else { 0.002 };
            let mut x = 0.0;
            for (off, w) in SMEAR {
                let back = ((d + off) * rate) as usize;
                if back >= n {
                    continue;
                }
                x += w * self.echo[(self.ew + n - back) % n];
            }
            let k = self.tap_k[i][usize::from(!air)];
            self.taps[i] = settled(rest(self.taps[i] + k * (x - self.taps[i])));
            let y = self.taps[i] * g as f32;
            let (gl, gr) = self.tap_pan[i];
            l += y * gl;
            r += y * gr;
        }
        (l * ECHO_LEVEL, r * ECHO_LEVEL)
    }

    /// The valley's long reverberation: a feedback delay network, its lines mixed by a Hadamard matrix.
    fn valley(&mut self, x: f32) -> (f32, f32) {
        let mut o = [0.0f32; 4];
        for i in 0..4 {
            let len = self.valley[i].len();
            if len == 0 {
                return (0.0, 0.0);
            }
            o[i] = self.valley[i][self.vw[i]];
        }
        let m = [
            o[0] + o[1] + o[2] + o[3],
            o[0] - o[1] + o[2] - o[3],
            o[0] + o[1] - o[2] - o[3],
            o[0] - o[1] - o[2] + o[3],
        ];
        for i in 0..4 {
            let len = self.valley[i].len();
            self.vlp[i] = rest(self.vlp[i] + self.vk * (0.5 * m[i] * self.vg[i] - self.vlp[i]));
            self.valley[i][self.vw[i]] = settled(self.vlp[i] + x);
            self.vw[i] = (self.vw[i] + 1) % len;
        }
        (o[0] + o[2], o[1] + o[3])
    }

    /// The water slapping the hull now and then.
    fn lap(&mut self, rate: f32) -> f32 {
        if self.lap_in == 0 {
            self.lap = 0.5 + 0.5 * self.noise.uniform();
            self.lap_in = ((1.1 + 2.2 * self.noise.uniform()) * rate) as u32;
        } else {
            self.lap_in -= 1;
        }
        self.lap = rest(self.lap * (-1.0 / (0.06 * rate)).exp());
        let w = self.noise.white() * self.lap;
        // a hollow wooden hull: a band round 420 Hz
        let f = TAU * 420.0 / rate;
        let q = 3.0;
        let y = w - self.lap_bp[0] / q - self.lap_bp[1];
        self.lap_bp[0] = rest(self.lap_bp[0] + f * y);
        self.lap_bp[1] = rest(self.lap_bp[1] + f * self.lap_bp[0]);
        self.lap_bp[0] * 0.05
    }

    /// The 1937 optical track: its band (about 60 Hz to 6.5 kHz), its toe and shoulder, its ground noise.
    fn track(&mut self, l: f32, r: f32) -> (f32, f32) {
        let hiss = self.pink.tick(self.noise.white()) * 0.0035;
        let mut out = [l + hiss, r + hiss];
        let (lo, hi) = (self.track_k[0], self.track_k[1]);
        for c in 0..2 {
            self.track[c] = rest(self.track[c] + lo * (out[c] - self.track[c]));
            self.track[c + 2] = rest(self.track[c + 2] + hi * (self.track[c] - self.track[c + 2]));
            let y = self.track[c] - self.track[c + 2];
            // the film's curve: soft at the top, never a hard clip
            out[c] = 0.97 * y / (1.0 + y * y).sqrt();
        }
        (out[0], out[1])
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if (rate as f32 - self.built).abs() > 0.5 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if channels == 0 || rate < 1000.0 {
            return;
        }
        // (at a rate it wasn't prepared for, the lines stay as built and the delays follow the rate in
        // samples; the filters' corners shift with it until `prepare`)
        self.take(rate);
        let wall = self.rules.wall.load(Ordering::Relaxed);
        let speed = self.rules.speed.load(Ordering::Relaxed);
        let air = self.rules.air.load(Ordering::Relaxed);
        for frame in out.chunks_mut(channels) {
            self.run_cues();
            let h = settled(self.horn.tick(rate));
            let n = self.echo.len();
            if n > 0 {
                self.echo[self.ew] = h;
                self.ew = (self.ew + 1) % n;
            }
            let (el, er) = self.echo_out(rate, wall, speed, air);
            let (vl, vr) = self.valley(0.05 * h + 0.25 * (el + er));
            let lap = self.lap(rate);
            // the boatman stands right of the middle, close
            let (hl, hr) = pan(0.25);
            let l = 1.1 * (h * hl + el + 0.5 * vl) + lap;
            let r = 1.1 * (h * hr + er + 0.5 * vr) + lap * 0.8;
            let (l, r) = self.track(l, r);
            put(frame, l, r);
        }
        self.n += (out.len() / channels) as u64;
        self.ears.samples.store(self.n, Ordering::Relaxed);
        self.ears
            .rate
            .store(f64::from(rate).to_bits(), Ordering::Relaxed);
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    #[test]
    fn a_cue_lands_on_its_own_sample_whenever_the_audio_takes_it() {
        let mut s = Sound::default();
        s.ears.samples.store(48_000, Ordering::Relaxed);
        s.clock(5.0);
        s.cue(Cue::Blow { k: 3, vel: 0.6 }, 0.03);
        // the audio takes the queue a block (1024 samples) after the frame: the note still waits for its sample
        let mut v = Voice::new(s.shared.clone(), s.rules.clone(), s.ears.clone());
        v.n = 48_000 + 1024;
        v.take(48_000.0);
        assert_eq!(v.n_waiting, 1);
        let due = 48_000 + (0.03f64 * 48_000.0).round() as u32;
        assert!((v.waiting[0].1 as i64 - (due - 48_000 - 1024) as i64).abs() <= 1);
        // a finger's sounds at once
        s.cue(Cue::Stop, 0.0);
        v.take(48_000.0);
        assert_eq!(v.waiting[1].1, 0);
    }
}
