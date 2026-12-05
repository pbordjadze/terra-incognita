//! The pieces a toy's sound is built from, so each toy can voice its simulation in its style's own
//! period means (painting-company, the period voices): what the simulation tells the sound (`Ear`),
//! noise, filters, an FM operator, an envelope, a pan, and the period media a sound passed through
//! (`media`). Everything here runs on the audio thread: no allocation, no locks, no clock, no thread,
//! so it is the same on the iPhone, Android and the web.

use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

pub mod analog;
pub mod fm;
pub mod media;
pub mod music;
pub mod optical;

/// A number the simulation writes and the sound reads, without a lock (an f32 in an atomic).
#[derive(Default, Debug)]
pub struct Ear(AtomicU32);

impl Ear {
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    /// Adds to a count of events the sound has not yet taken (the simulation's side).
    pub fn add(&self, v: f32) {
        let _ = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |b| {
                Some((f32::from_bits(b) + v).to_bits())
            });
    }
    /// Takes the count so far and leaves zero (the sound's side): events never pile up past what an
    /// f32 counts exactly, however long the toy is open.
    pub fn take(&self) -> f32 {
        f32::from_bits(self.0.swap(0f32.to_bits(), Ordering::Relaxed))
    }
}

/// A level that glides toward its target, so a sound never steps (`rate` per sample, 0..1).
#[derive(Default, Clone, Copy, Debug)]
pub struct Glide {
    pub v: f32,
}

impl Glide {
    pub fn to(&mut self, target: f32, rate: f32) -> f32 {
        // (a target the scene let fall to a speck is silence: arriving at a subnormal one would sit there)
        let target = rest(target);
        self.v = settled(self.v + (target - self.v) * rate);
        // arrived: no lingering in subnormal numbers, which are slow on x86
        if (target - self.v).abs() < 1e-9 {
            self.v = target;
        }
        self.v
    }
    /// The per-sample rate that covers most of a change in `seconds` at `sr`.
    pub fn rate(seconds: f32, sr: f32) -> f32 {
        1.0 - (-1.0 / (seconds.max(1e-4) * sr)).exp()
    }
}

/// White noise from a xorshift (the same every run, so a plan's sound is the same every check).
#[derive(Clone, Copy, Debug)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Noise {
        Noise(seed.max(1))
    }
    /// 0..1.
    pub fn uniform(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    /// -1..1.
    pub fn white(&mut self) -> f32 {
        self.uniform() * 2.0 - 1.0
    }
}

/// Pinkish noise: three one-pole filters of white noise, summed (Paul Kellet's economy method).
#[derive(Default, Clone, Copy, Debug)]
pub struct Pink([f32; 3]);

impl Pink {
    pub fn tick(&mut self, white: f32) -> f32 {
        self.0[0] = rest(0.997 * self.0[0] + 0.03 * white);
        self.0[1] = rest(0.96 * self.0[1] + 0.12 * white);
        self.0[2] = rest(0.6 * self.0[2] + 0.4 * white);
        self.0 = self.0.map(settled);
        self.0[0] + self.0[1] + self.0[2] * 0.5
    }
}

/// `exp(-t / tau)`, an envelope's fall, or exactly zero once it is past hearing (46 time constants, -400 dB):
/// past 87 the exp itself is a subnormal number, slow to make and to multiply by (a drum or a hammer's thump
/// whose short fall is still computed while the note's longer one rings, Pāhoehoe and Hatchlings, Dec 2026).
#[inline]
pub fn fall(t: f32, tau: f32) -> f32 {
    let x = t / tau;
    if x > 46.0 {
        0.0
    } else {
        (-x).exp()
    }
}

/// `x`, or exactly zero once it is too small to hear (-400 dB): a recursion fed silence comes to rest there
/// instead of in subnormal numbers, which f32 can sit in for good and x86 computes many times slower.
#[inline]
pub fn rest(x: f32) -> f32 {
    if x.abs() < 1e-20 {
        0.0
    } else {
        x
    }
}

/// A one-pole low-pass (`hz` its corner).
#[derive(Default, Clone, Copy, Debug)]
pub struct OnePole(pub f32);

impl OnePole {
    pub fn low(&mut self, x: f32, hz: f32, sr: f32) -> f32 {
        let k = 1.0 - (-TAU * hz / sr).exp();
        self.0 = settled(rest(self.0 + (x - self.0) * k));
        self.0
    }
}

/// A state-variable filter (Chamberlin): its low, band and high outputs from one step.
#[derive(Default, Clone, Copy, Debug)]
pub struct Svf {
    low: f32,
    band: f32,
}

pub struct SvfOut {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Svf {
    /// `q` is the damping: 2 broad, 0.1 ringing. The corner is held low enough for the filter to stay
    /// stable at this damping and sample rate (Chamberlin's form needs f < 2 - q, kept well under).
    pub fn tick(&mut self, x: f32, hz: f32, q: f32, sr: f32) -> SvfOut {
        let q = q.clamp(0.01, 1.9);
        let hz = if hz.is_finite() { hz.max(0.0) } else { 0.0 };
        let f = (2.0 * (PI * hz.min(sr * 0.2) / sr).sin()).min(0.8 * (2.0 - q));
        let low = self.low + f * self.band;
        let high = x - low - q * self.band;
        let band = f * high + self.band;
        (self.low, self.band) = (settled(rest(low)), settled(rest(band)));
        SvfOut { low, band, high }
    }
}

/// A sine read from a table, as the DX7 read its from ROM: `cycles` in turns (any real number).
pub fn sine(cycles: f32) -> f32 {
    const N: usize = 4096;
    // (in static storage, not the heap: the first call may come on an audio thread, which must never allocate)
    static TABLE: std::sync::OnceLock<[f32; N + 1]> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| std::array::from_fn(|i| (TAU * i as f32 / N as f32).sin()));
    let x = (cycles - cycles.floor()) * N as f32;
    let i = (x as usize).min(N - 1);
    let f = x - i as f32;
    t[i] + (t[i + 1] - t[i]) * f
}

/// One FM operator in the Chowning / Yamaha manner: a sine whose phase is pushed by `pm` (radians)
/// and, with `fb`, by the mean of its own last two outputs (the DX7's feedback, which at its top is
/// noise). Its sine comes from `sine`'s table, built on first use (make an `Op` sound once before the
/// audio thread needs it, or let `fm::Fm::new` do it).
#[derive(Default, Clone, Copy, Debug)]
pub struct Op {
    phase: f32,
    y: [f32; 2],
}

impl Op {
    pub fn tick(&mut self, hz: f32, pm: f32, fb: f32, sr: f32) -> f32 {
        self.phase = settled((self.phase + hz / sr).fract());
        let y = sine(self.phase + (pm + fb * 0.5 * (self.y[0] + self.y[1])) / TAU);
        self.y = [settled(y), self.y[0]];
        y
    }
    pub fn reset(&mut self) {
        *self = Op::default();
    }
}

/// A struck envelope: a short linear attack, then an exponential fall of 60 dB in `decay` seconds.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    t: f32,
    attack: f32,
    decay: f32,
}

impl Default for Strike {
    fn default() -> Self {
        Strike {
            t: f32::INFINITY,
            attack: 0.002,
            decay: 1.0,
        }
    }
}

impl Strike {
    pub fn start(&mut self, attack: f32, decay: f32) {
        *self = Strike {
            t: 0.0,
            attack: attack.max(1e-4),
            decay: decay.max(1e-3),
        };
    }
    pub fn tick(&mut self, sr: f32) -> f32 {
        if !self.t.is_finite() {
            return 0.0;
        }
        let a = (self.t / self.attack).min(1.0);
        let e = a * (-6.9 * self.t / self.decay).exp();
        self.t += 1.0 / sr;
        if self.t > self.decay * 1.3 {
            self.t = f32::INFINITY;
        }
        e
    }
    pub fn sounding(&self) -> bool {
        self.t.is_finite()
    }
    /// Seconds since the strike (infinite when silent).
    pub fn age(&self) -> f32 {
        self.t
    }
}

/// Constant-power pan: (left, right) gains for `pan` -1 (left) .. 1 (right).
pub fn pan(p: f32) -> (f32, f32) {
    let a = (p.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    (a.cos(), a.sin())
}

/// A filter's or oscillator's state after a step: itself, or 0 if it stopped being a number. One NaN or
/// infinity handed in (a cutoff worked out from a simulation that divided by zero) would otherwise stay in
/// the state for good, and the toy's sound with it, until the app was closed; this way it is one bad sample.
#[inline]
pub fn settled(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

/// A soft limit that never clips (x / (1 + |x|)).
pub fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

/// Writes one stereo sample to a frame of `channels` (mono gets their mean; extra channels silence).
pub fn put(frame: &mut [f32], l: f32, r: f32) {
    match frame.len() {
        0 => {}
        1 => frame[0] = 0.5 * (l + r),
        _ => {
            frame[0] = l;
            frame[1] = r;
            for c in frame.iter_mut().skip(2) {
                *c = 0.0;
            }
        }
    }
}

/// Equal temperament: `semis` semitones above `hz`.
pub fn semis(hz: f32, semis: f32) -> f32 {
    hz * 2f32.powf(semis / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fed silence, no recursion ever holds a subnormal number (in f32, `y += (0 - y) * k` stops moving once
    /// `y * k` rounds to nothing, and stays there for good): a toy left quiet would pay for subnormal
    /// arithmetic every sample, many times the cost on x86 (the web on a PC, which can't flush them in
    /// hardware). Each comes to rest at exactly zero (`rest`).
    #[test]
    fn fed_silence_no_recursion_holds_a_subnormal() {
        let sr = 48_000.0;
        let quiet = 48_000 * 20;
        let ok = |what: &str, v: &[f32]| {
            assert!(!v.iter().any(|x| x.is_subnormal()), "{what} holds {v:?}");
        };
        for hz in [5.0, 40.0, 400.0, 4000.0] {
            let mut lp = OnePole::default();
            lp.low(1.0, hz, sr);
            for _ in 0..quiet {
                lp.low(0.0, hz, sr);
                ok("a one-pole", &[lp.0]);
            }
            assert_eq!(lp.0, 0.0, "a one-pole at {hz} Hz comes to rest");
            for q in [0.05, 0.5, 1.9] {
                let mut f = Svf::default();
                f.tick(1.0, hz, q, sr);
                for _ in 0..quiet {
                    f.tick(0.0, hz, q, sr);
                    ok("a state-variable filter", &[f.low, f.band]);
                }
            }
        }
        let mut p = Pink::default();
        p.tick(1.0);
        for _ in 0..quiet {
            p.tick(0.0);
            ok("pink noise's filters", &p.0);
        }
        let mut t = optical::Track::new(3000.0, 0.0);
        t.tick(1.0, sr);
        for _ in 0..quiet {
            let y = t.tick(0.0, sr);
            ok("an optical track", &[y]);
        }
        let mut pd = optical::Pendulum::new(220.0, 0.5);
        pd.push(1.0);
        for _ in 0..quiet {
            pd.tick(sr);
            ok("a pendulum", &[pd.swing()]);
        }
        assert_eq!(pd.swing(), 0.0, "a pendulum comes to rest");
    }

    #[test]
    fn noise_is_repeatable_and_centred() {
        let (mut a, mut b) = (Noise::new(7), Noise::new(7));
        let mut sum = 0.0;
        for _ in 0..10_000 {
            let x = a.white();
            assert_eq!(x, b.white());
            assert!((-1.0..=1.0).contains(&x));
            sum += x;
        }
        assert!((sum / 10_000.0f32).abs() < 0.05);
    }

    #[test]
    fn an_operator_without_modulation_is_a_sine() {
        let mut op = Op::default();
        let sr = 48_000.0;
        let ys: Vec<f32> = (0..480).map(|_| op.tick(100.0, 0.0, 0.0, sr)).collect();
        for (i, y) in ys.iter().enumerate() {
            let want = (TAU * 100.0 * (i + 1) as f32 / sr).sin();
            assert!((y - want).abs() < 1e-3, "{i}: {y} vs {want}");
        }
    }

    #[test]
    fn a_strike_rises_and_rings_out() {
        let mut s = Strike::default();
        assert_eq!(s.tick(48_000.0), 0.0);
        s.start(0.001, 0.1);
        let peak = (0..480).map(|_| s.tick(48_000.0)).fold(0.0f32, f32::max);
        assert!(peak > 0.8);
        for _ in 0..48_000 {
            s.tick(48_000.0);
        }
        assert!(!s.sounding());
    }

    #[test]
    fn an_svf_stays_stable_at_low_rates() {
        for sr in [16_000.0, 22_050.0, 24_000.0, 48_000.0] {
            let (mut f, mut n) = (Svf::default(), Noise::new(3));
            let peak = (0..48_000)
                .map(|_| f.tick(n.white(), 5000.0, 1.2, sr).band.abs())
                .fold(0.0f32, f32::max);
            assert!(peak.is_finite() && peak < 10.0, "{sr}: {peak}");
        }
    }

    #[test]
    fn an_ear_counts_events_until_taken() {
        let e = Ear::default();
        e.add(3.0);
        e.add(2.0);
        assert_eq!(e.take(), 5.0);
        assert_eq!(e.take(), 0.0);
    }

    #[test]
    fn pan_keeps_power() {
        for p in [-1.0, -0.3, 0.0, 0.6, 1.0] {
            let (l, r) = pan(p);
            assert!((l * l + r * r - 1.0).abs() < 1e-5);
        }
        assert!(pan(-1.0).1 < 1e-6);
    }
}
