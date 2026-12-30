//! The drums' sound, made from their modes the long way: a struck membrane rings in its Bessel modes, each
//! excited as much as the mode's shape moves where the bachi lands (`J_m(j_mn r)`), as much as the
//! stroke's contact (a half-sine push a few milliseconds long, shorter when harder) has in it at that
//! mode's frequency, and as much as the mode radiates (the breathing ones most). The two heads of the
//! ō-daiko ring its lowest mode as a pair, the heads together and the heads apart (Obata and Tesima's
//! measurements, after Rossing: 168 and 193 Hz on a humid day, 202 and 227 on a dry one), so a stroke
//! beats. A hard stroke stretches the hide and the pitch falls back as it rings (tension modulation). The
//! rim (ka) is the shell's wood and the head's edge; a stroke whose bachi stays on the head is pressed dead.
//!
//! Timing: a finger's stroke starts in the next block the audio thread renders; the toy's own strokes
//! (the ji, the sensei's call) are sent ahead with their time and start on their sample (`Clock`), so the
//! picture and the sound agree whatever the frames do.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, settled, Noise};
use toy_kit::Synth;

/// Which drum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    /// the big drum on its stand
    Odaiko,
    /// the rope-braced high drum that keeps the ji
    Shime,
}

/// Where on the drum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// the head (don)
    Don,
    /// the rim (ka)
    Ka,
}

/// One stroke for the audio thread.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// the sample it sounds at (the synth's count), or None: at once
    pub at: Option<u64>,
    pub drum: Drum,
    pub kind: Kind,
    /// how hard, 0..1
    pub vel: f32,
    /// where on the head from its centre, 0..1
    pub r: f32,
    /// the bachi left on the head: the stroke pressed dead
    pub dead: bool,
    /// -1 left .. 1 right
    pub pan: f32,
}

const QUEUE: usize = 96;

/// What the toy and the audio thread share: the strokes on their way, the samples played, the rate, and the
/// drums' switches.
pub struct Shared {
    queue: Mutex<(usize, [Option<Hit>; QUEUE])>,
    played: AtomicU64,
    rate: AtomicU32,
    /// the two heads ring as a pair (a switch)
    pub two_heads: AtomicBool,
    /// the hide dry (a switch: off, Sado's sea air slackens it and every drum sounds lower)
    pub dry: AtomicBool,
}

impl Shared {
    pub fn new() -> Arc<Shared> {
        Arc::new(Shared {
            queue: Mutex::new((0, [None; QUEUE])),
            played: AtomicU64::new(0),
            rate: AtomicU32::new(48_000f32.to_bits()),
            two_heads: AtomicBool::new(true),
            dry: AtomicBool::new(true),
        })
    }

    /// Sends a stroke (dropped if the queue is full: ninety-six strokes waiting is a pile-up anyway).
    pub fn send(&self, h: Hit) {
        if let Ok(mut q) = self.queue.lock() {
            let (n, slots) = &mut *q;
            if *n < QUEUE {
                slots[*n] = Some(h);
                *n += 1;
            }
        }
    }

    /// The audio's clock as the toy reads it: samples played and the rate.
    pub fn clock(&self) -> (u64, f32) {
        (
            self.played.load(Ordering::Relaxed),
            f32::from_bits(self.rate.load(Ordering::Relaxed)),
        )
    }
}

/// The toy's side of the clock: where its time stands against the audio's samples, so a stroke planned for
/// time `t` is sent for its sample.
#[derive(Default)]
pub struct Clock {
    /// toy time minus audio time (s), the freshest seen
    offset: Option<f64>,
}

impl Clock {
    /// Told each frame: the toy's time and the audio's count. A count read just after a block is fresh, one
    /// read late in a block stale, so the lowest offset is the truest: take a lower one at once, drift up
    /// slowly, and start again after a jump (a pause, a new synth).
    pub fn tick(&mut self, t: f64, shared: &Shared) {
        let (played, rate) = shared.clock();
        let o = t - played as f64 / rate.max(1.0) as f64;
        self.offset = Some(match self.offset {
            Some(off) if (o - off).abs() < 0.25 => {
                if o < off {
                    o
                } else {
                    off + (o - off) * 0.02
                }
            }
            _ => o,
        });
    }

    /// The sample a stroke planned for toy time `t` sounds at (None: at once).
    pub fn sample(&self, t: f64, shared: &Shared) -> Option<u64> {
        let off = self.offset?;
        let (_, rate) = shared.clock();
        let s = (t - off) * rate as f64;
        (s.is_finite() && s > 0.0).then_some(s as u64)
    }
}

/// The most modes a drum rings with.
const MODES: usize = 12;

/// A membrane mode: (radial nodal lines m, j_mn, Hz on the measured drum, seconds to fall 60 dB).
type ModeSpec = (u32, f32, f32, f32);

/// The ō-daiko: Obata and Tesima's (0,1) pair, (1,1) and (2,1) as measured (dry), and the modes above as an
/// ideal membrane spaces them over the (2,1) (our reading). The second (0,1) is the heads moving apart.
const ODAIKO: [ModeSpec; 11] = [
    (0, 2.405, 202.0, 0.95),
    (0, 2.405, 227.0, 1.5),
    (1, 3.832, 333.0, 1.2),
    (2, 5.136, 468.0, 0.8),
    (0, 5.520, 503.0, 0.55),
    (3, 6.380, 581.0, 0.6),
    (1, 7.016, 639.0, 0.45),
    (4, 7.588, 691.0, 0.4),
    (2, 8.417, 767.0, 0.32),
    (0, 8.654, 789.0, 0.28),
    (5, 8.771, 800.0, 0.3),
];

/// Kodo's big drum is larger than the 50–100 cm drums Rossing describes: every mode lower by its size (our
/// reading).
const ODAIKO_SIZE: f32 = 0.62;

/// The shime-daiko: a small head braced very tight, its lowest mode high (our reading: no measurement
/// found), lightly loaded by its shallow body, ringing short.
const SHIME: [ModeSpec; 9] = [
    (0, 2.405, 392.0, 0.32),
    (0, 2.405, 446.0, 0.42),
    (1, 3.832, 668.0, 0.4),
    (2, 5.136, 884.0, 0.3),
    (0, 5.520, 951.0, 0.22),
    (3, 6.380, 1090.0, 0.22),
    (1, 7.016, 1199.0, 0.18),
    (4, 7.588, 1297.0, 0.16),
    (2, 8.417, 1438.0, 0.12),
];

/// The rims' wood (Hz, amplitude, seconds): the ō-daiko's keyaki shell, the shime's hoop.
const ODAIKO_RIM: [(f32, f32, f32); 4] = [
    (1180.0, 1.0, 0.09),
    (1910.0, 0.6, 0.06),
    (2870.0, 0.4, 0.04),
    (640.0, 0.3, 0.12),
];
const SHIME_RIM: [(f32, f32, f32); 4] = [
    (2240.0, 1.0, 0.05),
    (3410.0, 0.7, 0.035),
    (4980.0, 0.35, 0.025),
    (1530.0, 0.3, 0.06),
];

/// A drum's body as a stroke sounds it: its modes, its size, its rim's wood, the contact's length, the click.
type Body = (
    &'static [ModeSpec],
    f32,
    &'static [(f32, f32, f32)],
    f32,
    f32,
);

/// J_m(x) by its series (x up to about 12 here, where forty terms are plenty).
pub fn bessel_j(m: u32, x: f32) -> f32 {
    let x = x as f64;
    let half = x * 0.5;
    let mut term = 1.0;
    for k in 1..=m {
        term *= half / k as f64;
    }
    let mut sum = term;
    let q = -half * half;
    for k in 1..40 {
        term *= q / (k as f64 * (k + m) as f64);
        sum += term;
        if term.abs() < 1e-12 {
            break;
        }
    }
    sum as f32
}

/// What a half-sine push `tau` seconds long has in it at `f` Hz, against what it has at none.
fn contact(f: f32, tau: f32) -> f32 {
    let a = 2.0 * f * tau;
    if (a - 1.0).abs() < 1e-3 {
        return std::f32::consts::FRAC_PI_4;
    }
    ((std::f32::consts::PI * f * tau).cos() / (1.0 - a * a)).abs()
}

#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    hz: f32,
    /// the fall a sample
    k: f32,
}

/// One ringing stroke.
#[derive(Clone, Copy)]
struct Voice {
    modes: [Mode; MODES],
    n: usize,
    /// the pitch's stretch now (fraction) and its fall a sample
    glide: f32,
    glide_k: f32,
    /// the bachi's click: its level and fall
    click: f32,
    click_k: f32,
    click_hz: f32,
    bp: [f32; 2],
    gain: f32,
    pan: (f32, f32),
    age: u32,
    live: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            modes: [Mode::default(); MODES],
            n: 0,
            glide: 0.0,
            glide_k: 0.0,
            click: 0.0,
            click_k: 0.0,
            click_hz: 3000.0,
            bp: [0.0; 2],
            gain: 1.0,
            pan: (0.7, 0.7),
            age: 0,
            live: false,
        }
    }
}

impl Voice {
    /// The stroke's modes, as the drum and the place and force of the stroke excite them.
    fn strike(h: &Hit, rate: f32, two_heads: bool, dry: bool) -> Voice {
        let mut v = Voice::default();
        let vel = h.vel.clamp(0.05, 1.0);
        // the hide: humid air slackens it (Obata and Tesima: 168/193 Hz humid against 202/227 dry)
        let hide = if dry { 1.0 } else { 168.0 / 202.0 };
        let (spec, size, rim, tau, click_hz): Body = match h.drum {
            Drum::Odaiko => (
                &ODAIKO,
                ODAIKO_SIZE,
                &ODAIKO_RIM,
                0.0045 - 0.002 * vel,
                2600.0,
            ),
            Drum::Shime => (&SHIME, 1.0, &SHIME_RIM, 0.0016 - 0.0006 * vel, 4200.0),
        };
        // the dead stroke: the bachi pressed into the head damps it at once
        let damp = if h.dead { 0.12 } else { 1.0 };
        let r = match h.kind {
            Kind::Don => h.r.clamp(0.0, 0.8),
            Kind::Ka => 0.96,
        };
        let head = match h.kind {
            Kind::Don => 1.0,
            Kind::Ka => 0.16,
        };
        let mut n = 0;
        for (i, &(m, j, hz, t60)) in spec.iter().enumerate() {
            // with one head, the pair is one mode (the second left out)
            if i == 1 && !two_heads {
                continue;
            }
            let f = hz * size * hide;
            let shape = bessel_j(m, j * r).abs();
            let radiate = match m {
                0 => 1.0,
                1 => 0.55,
                _ => 0.3,
            };
            // the heads moving apart push the air two ways at once: heard weaker than the heads together
            let pair = if i == 1 { 0.32 } else { 1.0 };
            let amp = head * shape * contact(f, tau) * radiate * pair;
            v.modes[n] = Mode {
                re: 0.0,
                im: amp,
                hz: f,
                k: (-6.9 / (t60 * damp * rate)).exp(),
            };
            n += 1;
        }
        if h.kind == Kind::Ka {
            for &(hz, a, t60) in rim {
                if n >= MODES {
                    break;
                }
                v.modes[n] = Mode {
                    re: 0.0,
                    im: a * 0.55,
                    hz,
                    k: (-6.9 / (t60 * rate)).exp(),
                };
                n += 1;
            }
        }
        v.n = n;
        // a hard stroke stretches the hide: up to a few percent sharp, falling back in a tenth of a second
        v.glide = match h.drum {
            Drum::Odaiko => 0.07,
            Drum::Shime => 0.025,
        } * vel
            * vel
            * head;
        v.glide_k = (-1.0 / (0.11 * rate)).exp();
        v.click = 0.08 + 0.25 * vel;
        v.click_k = (-1.0 / (0.004 * rate)).exp();
        v.click_hz = click_hz;
        v.gain = vel
            * vel.sqrt()
            * match h.drum {
                Drum::Odaiko => 1.0,
                Drum::Shime => 0.42,
            };
        v.pan = pan(h.pan);
        v.live = true;
        v
    }

    fn tick(&mut self, rate: f32, white: f32) -> f32 {
        let bend = 1.0 + self.glide;
        self.glide = rest(self.glide * self.glide_k);
        let w0 = std::f32::consts::TAU / rate * bend;
        let mut y = 0.0;
        for m in &mut self.modes[..self.n] {
            // a phasor turned by the mode's frequency and shrunk by its fall (small-angle rotation, kept
            // on the circle by the fall's renormalising)
            let w = w0 * m.hz;
            let (s, c) = (w.sin(), w.cos());
            let re = (m.re * c - m.im * s) * m.k;
            let im = (m.re * s + m.im * c) * m.k;
            m.re = rest(re);
            m.im = rest(im);
            y += m.im;
        }
        // the bachi's click: noise through a resonance at the wood's pitch
        let g = std::f32::consts::TAU * self.click_hz / rate;
        let q = 0.25;
        self.bp[0] += g * self.bp[1];
        self.bp[1] += g * (white * self.click - self.bp[0] - q * self.bp[1]);
        self.bp[0] = settled(rest(self.bp[0]));
        self.bp[1] = settled(rest(self.bp[1]));
        self.click = rest(self.click * self.click_k);
        self.age += 1;
        if self.age > 2000 && self.age.is_multiple_of(512) {
            let e: f32 = self.modes[..self.n]
                .iter()
                .map(|m| m.re * m.re + m.im * m.im)
                .sum();
            if e < 1e-9 {
                self.live = false;
            }
        }
        (y + self.bp[0] * 0.5) * self.gain
    }
}

/// The most strokes ringing at once: past it the oldest is let go.
const VOICES: usize = 14;

/// A small open-air room: Ogi's stage among the pines, one echo off the hill behind and a short tail
/// (comb and all-pass filters, Schroeder's way), sized for the rate in `prepare`.
struct Air {
    /// each comb: its line, where it is, its feedback, and the low-pass in its loop (the air and the pines
    /// take the highs first, so the tail darkens instead of ringing)
    combs: [(Vec<f32>, usize, f32, f32); 4],
    alls: [(Vec<f32>, usize); 2],
    echo: (Vec<f32>, usize),
    lp: f32,
}

impl Air {
    fn new(rate: f32) -> Air {
        let n = |ms: f32| ((ms * 0.001 * rate) as usize).max(8);
        let comb = |ms: f32, g: f32| (vec![0.0; n(ms)], 0, g, 0.0);
        Air {
            combs: [
                comb(29.7, 0.7),
                comb(37.1, 0.68),
                comb(41.1, 0.67),
                comb(43.7, 0.65),
            ],
            alls: [(vec![0.0; n(5.0)], 0), (vec![0.0; n(1.7)], 0)],
            echo: (vec![0.0; n(118.0)], 0),
            lp: 0.0,
        }
    }

    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, i, g, lp) in &mut self.combs {
            let d = buf[*i];
            *lp = rest(d * 0.6 + *lp * 0.4);
            buf[*i] = rest(x + *lp * *g);
            *i = (*i + 1) % buf.len();
            y += d;
        }
        y *= 0.25;
        for (buf, i) in &mut self.alls {
            let d = buf[*i];
            let w = y + d * 0.5;
            buf[*i] = rest(w);
            *i = (*i + 1) % buf.len();
            y = d - w * 0.5;
        }
        // the hill's echo, darker
        let (buf, i) = &mut self.echo;
        let e = buf[*i];
        buf[*i] = x;
        *i = (*i + 1) % buf.len();
        self.lp = rest(self.lp + (e - self.lp) * 0.25);
        settled(y + self.lp * 0.35)
    }
}

pub struct Sound {
    shared: Arc<Shared>,
    voices: [Voice; VOICES],
    noise: Noise,
    air: Air,
    rate: f32,
    played: u64,
    /// strokes waiting for their sample
    pending: [Option<Hit>; QUEUE],
    /// the loudness follower that tucks the old strokes under a pile-up
    level: f32,
}

impl Sound {
    pub fn new(shared: Arc<Shared>) -> Sound {
        Sound {
            shared,
            voices: [Voice::default(); VOICES],
            noise: Noise::new(0x7A1C0),
            air: Air::new(48_000.0),
            rate: 48_000.0,
            played: 0,
            pending: [None; QUEUE],
            level: 0.0,
        }
    }

    fn start(&mut self, h: &Hit) {
        let two = self.shared.two_heads.load(Ordering::Relaxed);
        let dry = self.shared.dry.load(Ordering::Relaxed);
        let v = Voice::strike(h, self.rate, two, dry);
        // a free voice, or the oldest
        let i = self.voices.iter().position(|v| !v.live).unwrap_or_else(|| {
            let mut best = 0;
            for (i, v) in self.voices.iter().enumerate() {
                if v.age > self.voices[best].age {
                    best = i;
                }
            }
            best
        });
        // the strokes still ringing step back a little under the new one (a pile-up never builds to mud)
        for o in self.voices.iter_mut().filter(|o| o.live) {
            o.gain *= 0.86;
        }
        self.voices[i] = v;
    }

    /// Takes what the toy sent: a stroke for now starts now, one for later waits for its sample.
    fn take(&mut self) {
        let mut got = [None; QUEUE];
        {
            let Ok(mut q) = self.shared.queue.try_lock() else {
                return;
            };
            let (n, slots) = &mut *q;
            for (g, s) in got.iter_mut().zip(slots.iter_mut()).take(*n) {
                *g = s.take();
            }
            *n = 0;
        }
        for h in got.iter().flatten() {
            match h.at {
                Some(at) if at > self.played => {
                    if let Some(p) = self.pending.iter_mut().find(|p| p.is_none()) {
                        *p = Some(*h);
                    }
                }
                _ => self.start(h),
            }
        }
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        let r = rate as f32;
        if (r - self.rate).abs() > 1.0 {
            self.rate = r;
            self.air = Air::new(r);
            self.voices = [Voice::default(); VOICES];
        }
        self.shared.rate.store(r.to_bits(), Ordering::Relaxed);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let r = rate as f32;
        if (r - self.rate).abs() > 1.0 {
            // a rate it wasn't told: carry on at it (the room keeps its old size until `prepare`)
            self.rate = r;
            self.shared.rate.store(r.to_bits(), Ordering::Relaxed);
        }
        self.take();
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            // strokes whose sample has come
            for i in 0..QUEUE {
                if let Some(h) = self.pending[i] {
                    if h.at.is_none_or(|a| a <= self.played) {
                        self.pending[i] = None;
                        self.start(&h);
                    }
                }
            }
            let white = self.noise.white();
            let (mut l, mut rr) = (0.0, 0.0);
            for v in self.voices.iter_mut().filter(|v| v.live) {
                let y = v.tick(self.rate, white);
                l += y * v.pan.0;
                rr += y * v.pan.1;
            }
            let wet = self.air.tick((l + rr) * 0.5);
            let mut a = (l + wet * 0.22) * 1.4;
            let mut b = (rr + wet * 0.22) * 1.4;
            // a gentle limiter riding the loudest moments, then a soft knee: never a clip
            let peak = a.abs().max(b.abs());
            self.level = if peak > self.level {
                peak
            } else {
                rest(self.level * 0.99965)
            };
            let g = if self.level > 0.8 {
                0.8 / self.level
            } else {
                1.0
            };
            a = (a * g).tanh();
            b = (b * g).tanh();
            toy_kit::voice::put(frame, settled(a), settled(b));
            self.played += 1;
        }
        self.shared.played.store(self.played, Ordering::Relaxed);
        let _ = channels;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bessel_zeros() {
        assert!(bessel_j(0, 2.405).abs() < 1e-3);
        assert!(bessel_j(1, 3.832).abs() < 1e-3);
        assert!((bessel_j(0, 0.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_stroke_sounds_and_stops() {
        let shared = Shared::new();
        let mut s = Sound::new(shared.clone());
        s.prepare(48_000.0);
        shared.send(Hit {
            at: None,
            drum: Drum::Odaiko,
            kind: Kind::Don,
            vel: 1.0,
            r: 0.2,
            dead: false,
            pan: 0.0,
        });
        let mut buf = vec![0.0; 2 * 4800];
        s.render(&mut buf, 2, 48_000.0);
        let peak = buf.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(peak > 0.05 && peak < 1.0, "peak {peak}");
        for _ in 0..100 {
            s.render(&mut buf, 2, 48_000.0);
        }
        assert!(buf.iter().all(|x| x.abs() < 1e-3));
    }
}
