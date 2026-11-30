//! The tapes and the hall's machinery, in the means Vortex had in 1957: sounds fixed on magnetic tape and
//! played back at other speeds or backwards, loops of tape spliced end to end (Henry Jacobs' "asymtodic
//! rhythms": loops of different lengths running together, regular and never quite repeating), oscillators,
//! a spring reverb, and the Morrison Planetarium's ring of speakers round the dome, which a hand lever (the
//! "motorman control") could turn the sound around in either direction at any speed (SOURCES.md).
//!
//! Everything here is recorded (synthesised) once, when the toy starts, on the main thread; the audio thread
//! only plays it back.

use std::f32::consts::{PI, TAU};

/// The rate the tapes are recorded at (Hz).
pub const TAPE_HZ: f32 = 48_000.0;

/// The tapes on the shelf.
pub struct Tapes {
    /// two loops of the stream running under the boat, of different lengths
    pub river_a: Vec<f32>,
    pub river_b: Vec<f32>,
    /// one drip, struck and ringing (every stalactite plays it at its own speed)
    pub drip: Vec<f32>,
    /// an oar knocking the hull and the splash after
    pub oar: Vec<f32>,
    /// a voice in the dark, a few vowels
    pub voice: Vec<f32>,
    /// a plucked thread (played backwards for a catch)
    pub pluck: Vec<f32>,
}

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// A two-pole resonator (a band-pass), its centre movable per sample.
#[derive(Default, Clone, Copy)]
struct Reso {
    y1: f32,
    y2: f32,
}
impl Reso {
    fn run(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        let w = TAU * hz / TAPE_HZ;
        let r = (1.0 - w / (2.0 * q)).clamp(0.0, 0.9999);
        let y = x * (1.0 - r) + 2.0 * r * w.cos() * self.y1 - r * r * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

fn seconds(s: f32) -> usize {
    (s * TAPE_HZ) as usize
}

/// Splices a loop's end into its start so it runs round without a click.
fn splice(mut v: Vec<f32>, fade_s: f32) -> Vec<f32> {
    let n = seconds(fade_s).min(v.len() / 3);
    let len = v.len() - n;
    for i in 0..n {
        let u = i as f32 / n as f32;
        v[i] = v[i] * u + v[len + i] * (1.0 - u);
    }
    v.truncate(len);
    v
}

fn normalise(mut v: Vec<f32>, peak: f32) -> Vec<f32> {
    let m = v.iter().fold(0.0f32, |a, x| a.max(x.abs())).max(1e-6);
    for x in &mut v {
        *x *= peak / m;
    }
    v
}

/// The stream: a low rush, and bubbles gurgling in a few hollows, their notes wandering.
fn river(len_s: f32, seed: u32) -> Vec<f32> {
    let mut n = Noise(seed);
    let mut out = Vec::with_capacity(seconds(len_s + 0.3));
    let (mut lo, mut lo2) = (0.0f32, 0.0f32);
    let mut res = [Reso::default(); 5];
    let mut hz = [310.0f32, 420.0, 560.0, 700.0, 880.0];
    let mut amp = [0.0f32; 5];
    for _ in 0..seconds(len_s + 0.3) {
        let x = n.next();
        lo += 0.02 * (x - lo);
        lo2 += 0.02 * (lo - lo2);
        let mut g = 0.0;
        for k in 0..5 {
            // a bubble now and then in each hollow, its note sliding up as it rises
            if n.next() > 0.99993 {
                amp[k] = 0.6 + 0.4 * n.next().abs();
                hz[k] = 260.0 + 160.0 * k as f32 + 60.0 * n.next();
            }
            amp[k] *= 0.9997;
            hz[k] *= 1.000_012;
            g += res[k].run(x, hz[k], 30.0) * amp[k];
        }
        out.push(lo2 * 9.0 + g * 1.2);
    }
    normalise(splice(out, 0.3), 0.8)
}

/// A drop hitting the pool: a click and a little bubble whose note rises as it rings.
fn drip() -> Vec<f32> {
    let n = seconds(0.45);
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / TAPE_HZ;
            let hz = 900.0 * (1.0 + 2.2 * (1.0 - (-t / 0.03).exp()));
            ph += TAU * hz / TAPE_HZ;
            let click = if i < 40 { 1.0 - i as f32 / 40.0 } else { 0.0 };
            ph.sin() * (-t / 0.05).exp() * (t / 0.002).min(1.0) + click * 0.4
        })
        .collect()
}

/// The oar: a hollow wooden knock (a few modes of the hull) and the splash after.
fn oar() -> Vec<f32> {
    let mut nz = Noise(77);
    let modes = [(118.0, 0.30), (263.0, 0.16), (447.0, 0.09), (790.0, 0.05)];
    let mut splash = Reso::default();
    let n = seconds(1.2);
    let v = (0..n)
        .map(|i| {
            let t = i as f32 / TAPE_HZ;
            let knock: f32 = modes
                .iter()
                .map(|&(hz, tau)| (TAU * hz * t).sin() * (-t / tau).exp())
                .sum();
            let s = (t - 0.06).max(0.0);
            let wash = splash.run(nz.next(), 1400.0 - 500.0 * s, 1.2)
                * (s / 0.05).min(1.0)
                * (-s / 0.28).exp();
            knock * (t / 0.001).min(1.0) + wash * 1.8
        })
        .collect();
    normalise(v, 0.9)
}

/// A voice: a few vowels sung low on one breath ("oh", "ah", "oo"), glottal pulses through three formants.
fn voice() -> Vec<f32> {
    let n = seconds(1.5);
    let vowels = [
        [450.0, 800.0, 2830.0],
        [730.0, 1090.0, 2440.0],
        [300.0, 870.0, 2240.0],
    ];
    let mut f = [Reso::default(); 3];
    let mut ph = 0.0f32;
    let mut nz = Noise(5);
    let v = (0..n)
        .map(|i| {
            let t = i as f32 / TAPE_HZ;
            let hz = 118.0 * (1.0 + 0.012 * (TAU * 5.1 * t).sin()) * (1.0 - 0.05 * t);
            ph += hz / TAPE_HZ;
            let pulse = if ph.fract() < hz / TAPE_HZ { 1.0 } else { 0.0 } + 0.02 * nz.next();
            ph = ph.fract();
            let u = (t / 1.5 * 2.0).min(1.999);
            let (a, b) = (vowels[u as usize], vowels[u as usize + 1]);
            let w = u.fract();
            let mut s = 0.0;
            for k in 0..3 {
                let fk = a[k] + (b[k] - a[k]) * w;
                s += f[k].run(pulse, fk, 8.0 + 4.0 * k as f32) / (1.0 + k as f32);
            }
            s * (t / 0.08).min(1.0) * ((1.5 - t) / 0.3).clamp(0.0, 1.0)
        })
        .collect();
    normalise(v, 0.9)
}

/// A thread plucked (Karplus–Strong: a burst of noise round a short delay, each pass a little duller).
fn pluck() -> Vec<f32> {
    let mut nz = Noise(31);
    let period = (TAPE_HZ / 660.0) as usize;
    let mut line: Vec<f32> = (0..period).map(|_| nz.next()).collect();
    let n = seconds(0.9);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let a = line[i % period];
        let b = line[(i + 1) % period];
        let y = 0.497 * (a + b);
        line[i % period] = y;
        out.push(a);
    }
    normalise(out, 0.9)
}

impl Tapes {
    pub fn record() -> Tapes {
        Tapes {
            river_a: river(3.7, 0x51ab),
            river_b: river(5.3, 0x7f02),
            drip: drip(),
            oar: oar(),
            voice: voice(),
            pluck: pluck(),
        }
    }

    pub fn get(&self, which: Reel) -> &[f32] {
        match which {
            Reel::RiverA => &self.river_a,
            Reel::RiverB => &self.river_b,
            Reel::Drip => &self.drip,
            Reel::Oar => &self.oar,
            Reel::Voice => &self.voice,
            Reel::Pluck => &self.pluck,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reel {
    RiverA,
    RiverB,
    Drip,
    Oar,
    Voice,
    Pluck,
}

/// A tape read at a fractional position, between samples.
pub fn read(tape: &[f32], pos: f64) -> f32 {
    if tape.is_empty() || !pos.is_finite() || pos < 0.0 {
        return 0.0;
    }
    let i = pos as usize;
    if i + 1 >= tape.len() {
        return 0.0;
    }
    let w = (pos - i as f64) as f32;
    tape[i] * (1.0 - w) + tape[i + 1] * w
}

/// The ring of speakers round the dome: twelve, one every 30 degrees, the sound going to the two the lever's
/// wiper rests between (dipping a little as it crosses from one contact to the next), each speaker heard from
/// its own side, the ones behind duller. Gains for (front left, front right, back left, back right) of a sound
/// at azimuth `az` (radians, 0 ahead, positive to the right).
pub fn ring(az: f32) -> [f32; 4] {
    let n = 12.0;
    let s = (az.rem_euclid(TAU) / TAU) * n;
    let i0 = s.floor();
    let w = s - i0;
    let gap = 1.0 - 0.22 * (w * PI).sin().powi(8);
    let mut g = [0.0f32; 4];
    for (k, gain) in [(i0, (w * PI * 0.5).cos()), (i0 + 1.0, (w * PI * 0.5).sin())] {
        let th = k / n * TAU;
        let (l, r) = (
            (0.5 * (1.0 - th.sin())).sqrt(),
            (0.5 * (1.0 + th.sin())).sqrt(),
        );
        let back = if th.cos() < -0.01 { 2 } else { 0 };
        g[back] += gain * gap * l;
        g[back + 1] += gain * gap * r;
    }
    g
}

/// A spring reverb, one channel: the spring's dispersion (a chain of all-passes, which smears a click into
/// the spring's "boing") inside a feedback delay as long as the spring, duller each time round.
pub struct Spring {
    line: Vec<f32>,
    at: usize,
    ap: [f32; 10],
    lp: f32,
}

impl Spring {
    pub fn new(len_s: f32) -> Spring {
        Spring {
            line: vec![0.0; seconds(len_s).max(8)],
            at: 0,
            ap: [0.0; 10],
            lp: 0.0,
        }
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let out = self.line[self.at];
        let mut y = x + out * 0.74;
        // first-order all-passes: each delays the lows a little more than the highs
        for z in &mut self.ap {
            let a = -0.62;
            let v = y - a * *z;
            let o = a * v + *z;
            *z = v;
            y = o;
        }
        self.lp += 0.35 * (y - self.lp);
        self.line[self.at] = self.lp.clamp(-4.0, 4.0);
        self.at = (self.at + 1) % self.line.len();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tapes_are_recorded_and_finite() {
        let t = Tapes::record();
        for reel in [
            Reel::RiverA,
            Reel::RiverB,
            Reel::Drip,
            Reel::Oar,
            Reel::Voice,
            Reel::Pluck,
        ] {
            let v = t.get(reel);
            assert!(v.len() > 1000);
            assert!(v.iter().all(|x| x.is_finite() && x.abs() <= 1.5));
        }
        assert_ne!(t.river_a.len(), t.river_b.len());
    }

    #[test]
    fn the_ring_turns_a_sound_round() {
        let ahead = ring(0.0);
        let right = ring(PI * 0.5);
        let behind = ring(PI);
        assert!((ahead[0] - ahead[1]).abs() < 1e-3 && ahead[2] == 0.0);
        assert!(right[1] + right[3] > (right[0] + right[2]) * 3.0);
        assert!(behind[2] + behind[3] > behind[0] + behind[1]);
    }

    #[test]
    fn reading_past_the_end_is_silence() {
        assert_eq!(read(&[1.0, 2.0], 5.0), 0.0);
        assert_eq!(read(&[1.0, 2.0], f64::NAN), 0.0);
    }
}
