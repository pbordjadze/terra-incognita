//! The sound: a 78 rpm record of the late 1940s, the kind Harry Smith ran his films to (he cut No. 2 to a
//! Dizzy Gillespie side; Chano Pozo's congas were on Gillespie's Afro-Cuban records of 1947–48), played by
//! the lava. Nothing is recorded: everything is made here, then pressed through the record's voice (mono,
//! no lows below about 90 Hz or highs above about 5 kHz, a little wow from the turntable, saturation, and
//! the shellac's hiss and crackle with a tick each turn).
//!
//! - a breakout is a hand drum struck: a conga's open tone, pitched by the toe's size (the quinto high, the
//!   tumba low), on the next eighth of a tumbao at 116 a minute; a finger's breakout sounds at once.
//! - the crust cooling is a brushed snare, as busy as the lava skinning over, with glassy tinkles: crust
//!   chilling sheds flakes of glass that pop and crackle (USGS HVO).
//! - steam and laze hiss; water on hot lava sizzles; a delta's slump is a low drum and a rumble.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, rest};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a conga: `size` 0 small (quinto) .. 1 big (tumba); `now`: not held to the beat
    Drum { size: f32, amp: f32, now: bool },
    /// a crack in cold ground: a dry knock on the drum's rim
    Rim { amp: f32 },
    /// water on hot lava
    Sizzle { amp: f32 },
    /// a slice of the delta into the sea
    Slump,
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// the crust cooling: how many toes are chilling through red now (0..)
    brush: f32,
    /// steam rising now (0..)
    hiss: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < 64 {
                s.hits.push(h);
            }
        }
    }
    pub fn levels(&self, brush: f32, hiss: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.brush = brush;
            s.hiss = hiss;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Record {
            shared: self.0.clone(),
            clock: 0.0,
            held: Vec::with_capacity(64),
            drums: Vec::with_capacity(24),
            pings: Vec::with_capacity(32),
            bursts: Vec::with_capacity(16),
            seed: 0x7A11_A5E7,
            brush: 0.0,
            hiss: 0.0,
            f: Filters::default(),
        })
    }
}

/// A drum's tumbao: eighths at 116 a minute.
const EIGHTH: f64 = 60.0 / 116.0 / 2.0;

struct Drum {
    f0: f32,
    t: f32,
    amp: f32,
    tau: f32,
    p1: f32,
    p2: f32,
    slap: f32,
}

struct Ping {
    f: f32,
    t: f32,
    amp: f32,
    tau: f32,
    p: f32,
}

/// A burst of noise: a sizzle (bright) or a slump's rumble (dark).
struct Burst {
    t: f32,
    amp: f32,
    tau: f32,
    dark: bool,
    lp: f32,
}

/// A low-pass biquad (Butterworth, RBJ's cookbook), its coefficients made when the rate is first known.
#[derive(Default, Clone, Copy)]
struct Biquad {
    c: [f32; 5],
    z: [f32; 2],
    dt: f32,
}

impl Biquad {
    fn low_pass(&mut self, x: f32, fc: f32, dt: f32) -> f32 {
        if self.dt != dt {
            self.dt = dt;
            let w = std::f32::consts::TAU * (fc * dt).min(0.45);
            let (sn, cs) = w.sin_cos();
            let al = sn / std::f32::consts::SQRT_2;
            let a0 = 1.0 + al;
            let b1 = (1.0 - cs) / a0;
            self.c = [b1 * 0.5, b1, b1 * 0.5, -2.0 * cs / a0, (1.0 - al) / a0];
        }
        let [b0, b1, b2, a1, a2] = self.c;
        let y = b0 * x + self.z[0];
        self.z[0] = b1 * x - a1 * y + self.z[1];
        self.z[1] = b2 * x - a2 * y;
        y
    }
}

#[derive(Default)]
struct Filters {
    brush_lp: f32,
    brush_hp: f32,
    hiss_lp: f32,
    hiss_hp: f32,
    surface: f32,
    rec_hp: f32,
    rec_hp_in: f32,
    rec_lp: [Biquad; 2],
    slap_lp: f32,
}

struct Record {
    shared: Arc<Mutex<Shared>>,
    clock: f64,
    held: Vec<(f64, Hit)>,
    drums: Vec<Drum>,
    pings: Vec<Ping>,
    bursts: Vec<Burst>,
    seed: u32,
    brush: f32,
    hiss: f32,
    f: Filters,
}

impl Record {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
    fn uni(&mut self) -> f32 {
        self.noise() * 0.5 + 0.5
    }

    fn take(&mut self) {
        // never wait for the main thread on the audio thread
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        let now = self.clock;
        for h in s.hits.drain(..) {
            let at = match h {
                // the lava's own drums fall on the next beat that has none yet
                Hit::Drum { now: false, .. } => {
                    let mut at = (now / EIGHTH).floor() * EIGHTH + EIGHTH;
                    while self.held.iter().any(|(a, _)| (*a - at).abs() < 1e-6)
                        && at < now + 4.0 * EIGHTH
                    {
                        at += EIGHTH;
                    }
                    at
                }
                _ => now,
            };
            let same = self
                .held
                .iter()
                .filter(|(a, _)| (*a - at).abs() < 1e-6)
                .count();
            if self.held.len() < 64
                && same < 1 + usize::from(matches!(h, Hit::Drum { now: true, .. }))
            {
                self.held.push((at, h));
            }
        }
        // (levels eased toward a silent scene come to rest at zero, never in slow subnormal numbers)
        self.brush = rest(self.brush + (s.brush - self.brush) * 0.2);
        self.hiss = rest(self.hiss + (s.hiss - self.hiss) * 0.2);
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Drum { size, amp, .. } => {
                // quinto about 350 Hz, conga 260, tumba 200, a little loose in tuning as hand drums are
                let f0 = 350.0
                    * (200.0f32 / 350.0).powf(size.clamp(0.0, 1.0))
                    * (1.0 + self.noise() * 0.02);
                if self.drums.len() < 20 {
                    self.drums.push(Drum {
                        f0,
                        t: 0.0,
                        amp,
                        tau: 0.16 + 0.16 * size,
                        p1: 0.0,
                        p2: 0.0,
                        slap: 0.5 * (1.0 - size),
                    });
                }
            }
            Hit::Rim { amp } => {
                if self.drums.len() < 20 {
                    self.drums.push(Drum {
                        f0: 820.0,
                        t: 0.0,
                        amp: amp * 0.7,
                        tau: 0.03,
                        p1: 0.0,
                        p2: 0.0,
                        slap: 1.0,
                    });
                }
            }
            Hit::Sizzle { amp } => {
                if self.bursts.len() < 14 {
                    self.bursts.push(Burst {
                        t: 0.0,
                        amp,
                        tau: 0.35,
                        dark: false,
                        lp: 0.0,
                    });
                }
            }
            Hit::Slump if self.drums.len() < 24 => {
                self.drums.push(Drum {
                    f0: 98.0,
                    t: 0.0,
                    amp: 1.0,
                    tau: 0.7,
                    p1: 0.0,
                    p2: 0.0,
                    slap: 0.0,
                });
                if self.bursts.len() < 14 {
                    self.bursts.push(Burst {
                        t: 0.0,
                        amp: 1.2,
                        tau: 1.8,
                        dark: true,
                        lp: 0.0,
                    });
                }
            }
            Hit::Slump => {} // the drums are full: a slump among so many is not missed
        }
    }

    fn due(&mut self) {
        let now = self.clock;
        let mut i = 0;
        while i < self.held.len() {
            if self.held[i].0 <= now {
                let (_, h) = self.held.swap_remove(i);
                self.start(h);
            } else {
                i += 1;
            }
        }
    }

    /// One sample of the drums, wow applied to their pitch.
    fn drums(&mut self, dt: f32, wow: f32) -> f32 {
        let mut y = 0.0;
        let mut i = 0;
        while i < self.drums.len() {
            let n = self.noise();
            let d = &mut self.drums[i];
            let f = d.f0 * (1.0 + 0.5 * fall(d.t, 0.012)) * wow;
            d.p1 = (d.p1 + f * dt).fract();
            d.p2 = (d.p2 + f * 1.52 * dt).fract();
            let env = (d.t / 0.0015).min(1.0) * fall(d.t, d.tau);
            let tone = (d.p1 * std::f32::consts::TAU).sin()
                + 0.35 * (d.p2 * std::f32::consts::TAU).sin() * fall(d.t, 0.05);
            let slap = n * d.slap * fall(d.t, 0.012);
            y += d.amp * (env * tone * 0.8 + slap * 0.9);
            d.t += dt;
            if d.t > d.tau * 7.0 {
                self.drums.swap_remove(i);
            } else {
                i += 1;
            }
        }
        y
    }

    fn pings(&mut self, dt: f32, wow: f32) -> f32 {
        // glass flakes popping off the cooling crust: more as more crust is chilling
        let rate = (self.brush * 1.0).min(9.0);
        if self.uni() < rate * dt && self.pings.len() < 30 {
            let f = 2200.0 + 2800.0 * self.uni();
            let amp = 0.04 + 0.08 * self.uni();
            let tau = 0.02 + 0.05 * self.uni();
            self.pings.push(Ping {
                f,
                t: 0.0,
                amp,
                tau,
                p: 0.0,
            });
        }
        let mut y = 0.0;
        let mut i = 0;
        while i < self.pings.len() {
            let p = &mut self.pings[i];
            p.p = (p.p + p.f * wow * dt).fract();
            let ph = p.p * std::f32::consts::TAU;
            y += p.amp * fall(p.t, p.tau) * (ph.sin() + 0.5 * (ph * 2.76).sin());
            p.t += dt;
            if p.t > p.tau * 6.0 {
                self.pings.swap_remove(i);
            } else {
                i += 1;
            }
        }
        y
    }

    /// The brushed snare: sweeps of filtered noise on the beat, as busy as the crust is chilling.
    fn brush(&mut self, dt: f32) -> f32 {
        let n = self.noise();
        let a = 1.0 - (-std::f32::consts::TAU * 4500.0 * dt).exp();
        self.f.brush_lp += a * (n - self.f.brush_lp);
        self.f.brush_hp += (1.0 - (-std::f32::consts::TAU * 1200.0 * dt).exp())
            * (self.f.brush_lp - self.f.brush_hp);
        let band = self.f.brush_lp - self.f.brush_hp;
        // a drummer's brush, not a clock: some beats a long sweep, some a short one, some a tap, some
        // left out, and every few bars a breath
        let pos = self.clock / (EIGHTH * 2.0);
        let n_beat = pos.floor() as u32;
        let beat = pos.fract() as f32;
        let h = |s: u32| {
            let mut x = n_beat.wrapping_mul(0x9E37_79B9) ^ s.wrapping_mul(0x85EB_CA6B);
            x ^= x >> 15;
            x = x.wrapping_mul(0x2C1B_3C6D);
            x ^= x >> 12;
            (x & 0xFFFF) as f32 / 65535.0
        };
        let (h1, h2) = (h(1), h(2));
        let breath = (n_beat / 4) % 4 == 3 && h(3) < 0.7;
        let sweep = if breath || h1 < 0.3 {
            0.0
        } else if h1 < 0.55 {
            0.45 * (-beat * 14.0).exp()
        } else {
            let len = 0.4 + 0.6 * h2;
            let u = (beat / len).min(1.0);
            (u * std::f32::consts::PI).sin().powi(2) * (0.4 + 0.5 * h2)
        };
        band * sweep * (self.brush * 0.05).min(0.32)
    }

    fn hiss(&mut self, dt: f32) -> f32 {
        let n = self.noise();
        self.f.hiss_lp +=
            (1.0 - (-std::f32::consts::TAU * 6000.0 * dt).exp()) * (n - self.f.hiss_lp);
        self.f.hiss_hp += (1.0 - (-std::f32::consts::TAU * 1800.0 * dt).exp())
            * (self.f.hiss_lp - self.f.hiss_hp);
        let bright = self.f.hiss_lp - self.f.hiss_hp;
        let mut y = bright * (self.hiss * 0.012).min(0.12);
        let mut i = 0;
        while i < self.bursts.len() {
            let m = self.noise();
            let b = &mut self.bursts[i];
            let env = (b.t / 0.01).min(1.0) * fall(b.t, b.tau);
            if b.dark {
                b.lp += (1.0 - (-std::f32::consts::TAU * 180.0 * dt).exp()) * (m - b.lp);
                y += b.lp * env * b.amp * 2.5;
            } else {
                // a sizzle crackles: the noise gated in little spits
                let spit = if m > 0.2 { 1.0 } else { 0.35 };
                y += bright * env * b.amp * spit * 1.3;
            }
            b.t += dt;
            if b.t > b.tau * 6.0 {
                self.bursts.swap_remove(i);
            } else {
                i += 1;
            }
        }
        y
    }

    /// The record's own voice: its surface, its narrow band, its saturation.
    fn press(&mut self, x: f32, dt: f32) -> f32 {
        let n = self.noise();
        self.f.surface +=
            (1.0 - (-std::f32::consts::TAU * 3000.0 * dt).exp()) * (n - self.f.surface);
        let mut s = self.f.surface * 0.012;
        if self.uni() < 14.0 * dt {
            s += self.noise() * 0.12 * self.uni();
        }
        let turn = (self.clock * 78.0 / 60.0).fract();
        if turn < dt as f64 * 1.5 {
            s += 0.06;
        }
        let y = x + s;
        // about 90 Hz to 5 kHz
        let hp = y - self.f.rec_hp_in + self.f.rec_hp * (1.0 - std::f32::consts::TAU * 90.0 * dt);
        self.f.rec_hp_in = y;
        self.f.rec_hp = hp;
        // the groove holds little above 5 kHz: two Butterworth sections, 24 dB an octave
        let mut v = hp;
        for b in self.f.rec_lp.iter_mut() {
            v = b.low_pass(v, 4800.0, dt);
        }
        let v = v * 1.4;
        v / (1.0 + v.abs())
    }
}

impl Synth for Record {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let ch = channels.max(1);
        let dt = (1.0 / rate.max(1.0)) as f32;
        for frame in out.chunks_mut(ch) {
            self.due();
            let wow = 1.0 + 0.0035 * ((self.clock * 1.3 * std::f64::consts::TAU).sin() as f32);
            let mut x = self.drums(dt, wow) * 0.5;
            x += self.pings(dt, wow);
            x += self.brush(dt);
            x += self.hiss(dt);
            let n = self.noise();
            self.f.slap_lp += 0.1 * (n - self.f.slap_lp);
            let y = self.press(x, dt) * 0.66;
            // a 78 is one channel
            for s in frame.iter_mut() {
                *s = y;
            }
            self.clock += dt as f64;
        }
    }
}
