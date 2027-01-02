//! The sound: snowy tree crickets, and a cartoon studio's band of 1936 keeping their time, on the print's
//! optical track.
//!
//! - **A chirp** is the insect's own (Walker's Singing Insects of North America, at 25 °C): a pure tone at
//!   2.7 kHz in pulses about 52 a second, five or eight to a chirp, grouped 2, 3, 3. The pulses slow with
//!   the chirps as the night cools (here in step with Dolbear's rate), and the tone falls a little with them.
//! - **The field** is the crickets around you, each its own place left to right; **the next field over** is
//!   Dolbear's: "the same rate ... but with a different beat", far off and quieter.
//! - **The band** (an invention, in the manner of the Fleischer studio's band of the mid-1930s: a string bass,
//!   brushes and a vibraphone) plays only while the chorus is in unison, on its beat, so its tempo is the
//!   crickets' and slows as the night cools; when the chorus comes apart the band drops out.
//! - A phone round a big screen plays only its own cricket (the room is the chorus); the screen plays the
//!   field, the next field and the band, never the phones' crickets. Alone, one device plays all of it.
//!
//! The simulation hands over events through a fixed ring under a lock the audio thread only ever tries;
//! nothing on the audio thread allocates.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, optical::Track, Noise, OnePole, Strike};
use toy_kit::Synth;

/// One chirp to sound: how soon (s), its pulses, the pulses' rate (Hz), the tone (Hz), loudness, place.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChirpSound {
    pub delay: f32,
    pub pulses: u8,
    pub rate: f32,
    pub tone: f32,
    pub amp: f32,
    pub pan: f32,
    /// far off: duller and smeared (the next field)
    pub far: bool,
}

const RING: usize = 48;
const VOICES: usize = 28;
/// The bass's longest string (samples), made in `prepare`.
const STRING_MOST: usize = 4096;

#[derive(Clone, Copy)]
struct Shared {
    chirps: [ChirpSound; RING],
    n: usize,
    /// beats of the band since last taken (each a beat of the chorus), and the band's level 0..1
    beats: u32,
    band: f32,
    /// how much of the band's tune (the vibraphone) plays, 0..1
    tune: f32,
    /// the night's quiet (0 dusk .. 1 late) for the air
    night: f32,
    air: f32,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            chirps: [ChirpSound::default(); RING],
            n: 0,
            beats: 0,
            band: 0.0,
            tune: 0.0,
            night: 0.0,
            air: 0.0,
        }
    }
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn chirp(&self, c: ChirpSound) {
        if let Ok(mut s) = self.0.lock() {
            if s.n < RING {
                let n = s.n;
                s.chirps[n] = c;
                s.n += 1;
            }
        }
    }
    /// A beat of the chorus (for the band).
    pub fn beat(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.beats = s.beats.saturating_add(1).min(4);
        }
    }
    /// How much band (0..1), of its tune (0..1), and how much air (0..1).
    pub fn set(&self, band: f32, tune: f32, air: f32, night: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.band = band;
            s.tune = tune;
            s.air = air;
            s.night = night;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            voices: [Chirping::default(); VOICES],
            beat_no: 0,
            band: 0.0,
            tune: 0.0,
            air: 0.0,
            bass: Vec::new(),
            bass_i: 0,
            bass_len: 1,
            bass_env: Strike::default(),
            vibe: [Bell::default(); 3],
            brush: Strike::default(),
            brush_lp: OnePole::default(),
            noise: Noise::new(0x51E7_C0DE),
            air_lp: [OnePole::default(); 2],
            track: [Track::new(7000.0, 0.0025), Track::new(7000.0, 0.0025)],
            t: 0.0,
            sr: 48000.0,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Chirping {
    c: ChirpSound,
    /// seconds since it began (negative: still to come), the tone's phase
    t: f32,
    ph: f32,
    on: bool,
    /// a far chirp's pulses smeared by the distance
    smear: f32,
}

/// Where in a chirp's pulse train `t` is: the envelope 0..1 (pulses grouped 2, 3, 3 or 2, 3).
fn pulse_env(t: f32, pulses: u8, rate: f32) -> Option<f32> {
    if t < 0.0 {
        return Some(0.0);
    }
    let p = 1.0 / rate.max(5.0);
    // the gaps between the groups are a little longer than within one
    let starts = |i: u8| -> f32 {
        let groups_before = match i {
            0..=1 => 0.0,
            2..=4 => 1.0,
            _ => 2.0,
        };
        i as f32 * p + groups_before * p * 0.45
    };
    let last = starts(pulses.saturating_sub(1)) + p * 0.7;
    if t > last {
        return None;
    }
    for i in 0..pulses {
        let s = starts(i);
        let u = (t - s) / (p * 0.62);
        if (0.0..1.0).contains(&u) {
            // a pulse: up quickly, down slower, as a wing's teeth catch and let go, rounded at both ends
            // so the tone stays nearly pure (a hard edge would splash it up the spectrum)
            let e = if u < 0.3 { u / 0.3 } else { (1.0 - u) / 0.7 };
            let e = 0.5 - 0.5 * (e * std::f32::consts::PI).cos();
            return Some(e);
        }
    }
    Some(0.0)
}

#[derive(Clone, Copy, Default)]
struct Bell {
    env: Strike,
    hz: f32,
    ph: [f32; 2],
    amp: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    voices: [Chirping; VOICES],
    beat_no: u32,
    band: f32,
    tune: f32,
    air: f32,
    /// the string bass, plucked (a delay line made in `prepare`)
    bass: Vec<f32>,
    bass_i: usize,
    bass_len: usize,
    bass_env: Strike,
    vibe: [Bell; 3],
    brush: Strike,
    brush_lp: OnePole,
    noise: Noise,
    air_lp: [OnePole; 2],
    /// the print's optical track, left and right (the band, the air and the chirps all pass through it)
    track: [Track; 2],
    t: f64,
    sr: f32,
}

/// The band's tune (an invention): four bars in F, I–vi–ii–V, a vibraphone note every second beat and the
/// bass on beats one and three.
const BASS: [[f32; 2]; 4] = [
    [87.31, 130.81],
    [73.42, 110.0],
    [98.0, 146.83],
    [65.41, 98.0],
];
const TUNE: [f32; 8] = [440.0, 523.25, 587.33, 523.25, 466.16, 392.0, 349.23, 392.0];

impl Voice {
    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        for i in 0..s.n {
            let c = s.chirps[i];
            if let Some(v) = self.voices.iter_mut().find(|v| !v.on) {
                *v = Chirping {
                    c,
                    t: -c.delay,
                    ph: 0.0,
                    on: true,
                    smear: 0.0,
                };
            }
        }
        s.n = 0;
        let beats = std::mem::take(&mut s.beats);
        self.band = s.band;
        self.tune = s.tune;
        self.air = s.air;
        drop(s);
        for _ in 0..beats {
            self.on_beat();
        }
    }

    fn on_beat(&mut self) {
        if self.band < 0.02 {
            self.beat_no = 0;
            return;
        }
        let bar = ((self.beat_no / 4) % 4) as usize;
        let b = self.beat_no % 4;
        if b == 0 || b == 2 {
            let hz = BASS[bar][(b / 2) as usize];
            self.pluck(hz);
        }
        if b % 2 == 1 && self.tune > 0.02 {
            let note = TUNE[((self.beat_no / 2) % 8) as usize];
            let i = self
                .vibe
                .iter()
                .position(|v| !v.env.sounding())
                .unwrap_or(0);
            if let Some(v) = self.vibe.get_mut(i) {
                v.env.start(0.004, 2.2);
                v.hz = note;
                v.amp = 0.30 * self.tune.min(1.0);
            }
        }
        self.brush.start(0.01, 0.16);
        self.beat_no = self.beat_no.wrapping_add(1);
    }

    fn pluck(&mut self, hz: f32) {
        if self.bass.is_empty() {
            return;
        }
        self.bass_len = ((self.sr / hz) as usize).clamp(2, STRING_MOST - 1);
        for i in 0..self.bass_len {
            self.bass[i] = self.noise.white() * 0.5;
        }
        self.bass_i = 0;
        self.bass_env.start(0.002, 1.6);
    }

    fn chirps(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for v in &mut self.voices {
            if !v.on {
                continue;
            }
            v.t += 1.0 / sr;
            let Some(e) = pulse_env(v.t, v.c.pulses, v.c.rate) else {
                v.on = false;
                continue;
            };
            let e = if v.c.far {
                v.smear += (e - v.smear) * (1.0 - (-1.0 / (0.012 * sr)).exp());
                v.smear = voice::settled(v.smear);
                v.smear
            } else {
                e
            };
            if e <= 1e-5 {
                continue;
            }
            // the tone sags a hair through each pulse
            let hz = v.c.tone * (1.0 - 0.01 * e);
            v.ph = (v.ph + hz / sr).fract();
            let s = voice::sine(v.ph);
            let x = s * e * v.c.amp;
            let (gl, gr) = voice::pan(v.c.pan);
            l += x * gl;
            r += x * gr;
        }
        (l, r)
    }

    fn band_tick(&mut self, sr: f32) -> f32 {
        let mut x = 0.0;
        if !self.bass.is_empty() && self.bass_env.sounding() {
            let n = self.bass_len.max(2);
            let i = self.bass_i % n;
            let j = (i + 1) % n;
            let y = (self.bass[i] + self.bass[j]) * 0.498;
            self.bass[i] = y;
            self.bass_i = j;
            x += y * self.bass_env.tick(sr) * 1.6;
        }
        let trem = 0.75 + 0.25 * voice::sine(((self.t * 5.2) % 1.0) as f32);
        for v in &mut self.vibe {
            if !v.env.sounding() {
                continue;
            }
            let e = v.env.tick(sr);
            v.ph[0] = (v.ph[0] + v.hz / sr).fract();
            v.ph[1] = (v.ph[1] + v.hz * 4.0 / sr).fract();
            let bright = (-v.env.age() * 6.0).exp();
            x += (voice::sine(v.ph[0]) + 0.3 * bright * voice::sine(v.ph[1])) * e * v.amp * trem;
        }
        let n = self.noise.white();
        let swish = n - self.brush_lp.low(n, 2500.0, sr);
        x += swish * self.brush.tick(sr) * 0.09;
        x * self.band
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.sr = rate as f32;
        if self.bass.len() != STRING_MOST {
            self.bass = vec![0.0; STRING_MOST];
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.sr = sr;
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (cl, cr) = self.chirps(sr);
            let band = self.band_tick(sr);
            // the night air: a breath of low noise under it all
            let n = self.noise.white();
            let a = self.air_lp[0].low(n, 300.0, sr);
            let a = self.air_lp[1].low(a, 300.0, sr) * self.air * 0.12;
            let m = band + a;
            let l = voice::soft(self.track[0].tick(cl + m, sr) * 1.25);
            let r = voice::soft(self.track[1].tick(cr + m, sr) * 1.25);
            voice::put(frame, l, r);
            self.t += 1.0 / rate;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chirp_has_its_pulses_and_ends() {
        let rate = 52.0;
        let mut peaks = 0;
        let mut was = 0.0;
        let mut t = 0.0;
        let mut ended = None;
        while t < 0.5 {
            match pulse_env(t, 8, rate) {
                Some(e) => {
                    if e > 0.5 && was <= 0.5 {
                        peaks += 1;
                    }
                    was = e;
                }
                None => {
                    ended = Some(t);
                    break;
                }
            }
            t += 0.0002;
        }
        assert_eq!(peaks, 8);
        let e = ended.unwrap();
        assert!(e > 0.15 && e < 0.25, "{e}");
    }
}
