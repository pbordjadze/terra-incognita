//! The sound: each boulder rings its own modes, struck by a steel hammer, recorded as the Kinetograph's
//! men recorded Dickson's violin in 1894, into a horn onto a brown wax cylinder.
//!
//! A struck boulder is a free elastic body: it rings in the modes of Lamb's sphere (`modes.rs`) at its own
//! size's pitch, each mode split into close lines by its irregular shape, so the lines beat. Where the
//! hammer lands sets how much of each mode it wakes (a mode's pattern over the surface); how hard sets the
//! contact's length (Hertz: the harder, the shorter, the brighter). A rock wedged among the others has
//! its modes choked to a hundredth of a second: a thud, a knock in its body. A finger held on a ringing
//! rock damps it. The hammer's own steel chinks. The rest is the place: wind in the oaks, High Falls
//! through the trees, a wood thrush, and other visitors' hammers far up the field.
//!
//! Then the record: all of it through the recording horn's resonances onto a cylinder turning 120 times a
//! minute (its wow), the cutting stylus's limit (soft), the wax's hiss and the groove's crackle.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

use crate::modes::MODES;

/// A strike, as the sim tells the audio thread.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Rock {
        /// the rock's own number (to damp it later) and its seed (its shape's lines)
        id: u32,
        seed: u32,
        /// its lowest mode (Hz), how far from a sphere, whether it rings
        freq: f32,
        odd: f32,
        ring: bool,
        /// how hard (0..1), where it sits (-1 left .. 1 right), how near (1 at hand, smaller far)
        vel: f32,
        pan: f32,
        near: f32,
        /// where on the rock (a unit direction in its own frame)
        at: [f32; 3],
        /// a steel hammer (else a wooden mallet)
        steel: bool,
    },
    /// a hand laid on the rock: it stops ringing
    Damp { id: u32 },
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One line: a phasor turned each sample, and its decay.
#[derive(Clone, Copy, Default)]
struct Line {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Line {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, phase: f32) -> Line {
        let w = TAU * freq / rate;
        Line {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// The most lines a strike sounds: eight modes, three lines each, the steel's chink and the body's thump.
const MAX_LINES: usize = 28;
const MAX_NOTES: usize = 16;

struct Note {
    lines: [Line; MAX_LINES],
    len: usize,
    id: u32,
    gain: f32,
    /// a hand on it: the gain falls each sample by this (1 while free)
    damp: f32,
    /// the knock of the contact: a short burst through the body's low resonance
    knock: f32,
    knock_decay: f32,
    knock_bp: Biquad,
    age: f32,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn new(b: [f32; 3], a: [f32; 3]) -> Biquad {
        Biquad {
            b: [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
            a: [a[1] / a[0], a[2] / a[0]],
            z: [0.0; 2],
        }
    }
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let al = w.sin() / (2.0 * q);
        Biquad::new([al, 0.0, -al], [1.0 + al, -2.0 * w.cos(), 1.0 - al])
    }
    fn lowpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let (al, c) = (w.sin() / (2.0 * q), w.cos());
        Biquad::new(
            [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0],
            [1.0 + al, -2.0 * c, 1.0 - al],
        )
    }
    fn highpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let (al, c) = (w.sin() / (2.0 * q), w.cos());
        Biquad::new(
            [(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0],
            [1.0 + al, -2.0 * c, 1.0 - al],
        )
    }
    /// A peaking resonance (RBJ), `db` up at `f`.
    fn peak(f: f32, q: f32, db: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let a = 10f32.powf(db / 40.0);
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        Biquad::new(
            [1.0 + al * a, -2.0 * c, 1.0 - al * a],
            [1.0 + al / a, -2.0 * c, 1.0 - al / a],
        )
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// The place, and the record it is cut onto.
struct World {
    wind_lp: Biquad,
    falls_bp: Biquad,
    gust: f32,
    gust_to: f32,
    brown: f32,
    /// the thrush: seconds to its next phrase, the note it is on, its two voices' phases
    thrush_in: f32,
    thrush: [ThrushNote; 6],
    thrush_len: usize,
    thrush_t: f32,
    ph: [f32; 2],
    /// far hammers: seconds to the next
    /// the record: the horn, the band, the wow's delay line, the hiss
    horn: [Biquad; 3],
    hp: Biquad,
    lp: [Biquad; 2],
    hiss_hp: Biquad,
    delay: [f32; 512],
    write: usize,
    wow: f32,
    flutter: f32,
}

#[derive(Clone, Copy, Default)]
struct ThrushNote {
    start: f32,
    len: f32,
    f0: f32,
    f1: f32,
    /// the second voice of its syrinx, as a ratio of the first
    duet: f32,
    trill: f32,
}

impl World {
    fn new(rate: f32) -> World {
        World {
            wind_lp: Biquad::lowpass(380.0, 0.6, rate),
            falls_bp: Biquad::bandpass(700.0, 0.5, rate),
            gust: 0.4,
            gust_to: 0.4,
            brown: 0.0,
            thrush_in: 3.5,
            thrush: [ThrushNote::default(); 6],
            thrush_len: 0,
            thrush_t: 0.0,
            ph: [0.0; 2],
            horn: [
                Biquad::peak(640.0, 2.2, 3.5, rate),
                Biquad::peak(1500.0, 2.8, 4.0, rate),
                Biquad::peak(3100.0, 3.0, 1.5, rate),
            ],
            hp: Biquad::highpass(170.0, 0.7, rate),
            lp: [
                Biquad::lowpass(5600.0, 0.7, rate),
                Biquad::lowpass(6400.0, 0.55, rate),
            ],
            hiss_hp: Biquad::highpass(2500.0, 0.7, rate),
            delay: [0.0; 512],
            write: 0,
            wow: 0.0,
            flutter: 0.0,
        }
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    world: Option<World>,
    rate: f32,
    seed: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            world: None,
            rate: 0.0,
            seed: 0x0778_1890,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take_hits(&mut self) {
        // never wait on the main thread: what can't be taken now is taken next block
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Rock {
                    id,
                    seed,
                    freq,
                    odd,
                    ring,
                    vel,
                    pan: _,
                    near,
                    at,
                    steel,
                } => self.strike(Strike {
                    id,
                    seed,
                    freq,
                    odd,
                    ring,
                    vel,
                    near,
                    at,
                    steel,
                }),
                Hit::Damp { id } => {
                    for n in self.notes.iter_mut().filter(|n| n.id == id) {
                        n.damp = (-1.0 / (0.05 * self.rate)).exp();
                    }
                }
            }
        }
        self.pending.clear();
    }

    fn strike(&mut self, s: Strike) {
        let rate = self.rate;
        let vel = s.vel.clamp(0.05, 1.0);
        // the contact's length (s): steel on stone a tenth of a millisecond, shorter the harder (Hertz,
        // as the velocity to the minus one fifth); a wooden mallet's ten times as long
        let tc = if s.steel { 1.3e-4 } else { 1.1e-3 } * vel.powf(-0.2);
        let mut lines = [Line::default(); MAX_LINES];
        let mut len = 0;
        let modes = if s.ring { 8 } else { 4 };
        for (m, &(x, _, l)) in MODES.iter().take(modes).enumerate() {
            let fm = s.freq * x / MODES[0].0;
            // each mode's pattern: how much of it this point on the surface wakes
            let h = s.seed.wrapping_add(m as u32 * 0x2545);
            let axis =
                crate::field::norm([unit(h) - 0.5, unit(h ^ 0x1) - 0.5, unit(h ^ 0x2) - 0.5]);
            let c = crate::field::dot(axis, s.at).abs();
            let pattern = 0.25 + 0.75 * c.powi(l.max(1) as i32);
            // the half-sine contact's spectrum at this pitch
            let u = 2.0 * fm * tc;
            let contact = if (u - 1.0).abs() < 1e-3 {
                std::f32::consts::FRAC_PI_4
            } else {
                ((std::f32::consts::PI * fm * tc).cos() / (1.0 - u * u)).abs()
            };
            let base = 1.0 / (1.0 + 0.45 * m as f32);
            // a free boulder rings for a second or more, its higher modes less; a wedged one is choked
            let tau = if s.ring {
                1.5 * (1000.0 / fm).powf(0.85)
            } else {
                0.012 + 0.01 * unit(h ^ 7)
            };
            let split = (2 * l as usize + 1).min(3);
            for k in 0..split {
                if len >= MAX_LINES {
                    break;
                }
                let off = (unit(h ^ (k as u32 * 77 + 5)) * 2.0 - 1.0) * (0.004 + 0.05 * s.odd);
                let f = fm * (1.0 + off);
                if f > 0.42 * rate {
                    continue;
                }
                let amp = base * pattern * contact * (0.6 + 0.4 * unit(h ^ (k as u32 + 30)));
                let phase = self.noise() * 3.1;
                lines[len] = Line::new(
                    f,
                    amp / split as f32,
                    tau * (0.85 + 0.3 * unit(h ^ k as u32)),
                    rate,
                    phase,
                );
                len += 1;
            }
        }
        len = self.extras(&s, vel, &mut lines, len);
        // a fresh note ducks the others a little, so a storm of strikes never piles up
        for n in &mut self.notes {
            n.gain *= 0.82;
        }
        let gain = vel * s.near * if s.ring { 0.85 } else { 1.0 };
        let note = Note {
            lines,
            len,
            id: s.id,
            gain,
            damp: 1.0,
            knock: if s.ring { 0.25 } else { 1.8 } * if s.steel { 0.7 } else { 1.0 },
            knock_decay: (-1.0 / (if s.ring { 0.006 } else { 0.011 } * rate)).exp(),
            knock_bp: Biquad::bandpass(
                if s.ring { 900.0 } else { 520.0 } * (0.8 + 0.4 * unit(s.seed ^ 9)),
                1.4,
                rate,
            ),
            age: 0.0,
        };
        if self.notes.len() >= MAX_NOTES {
            // the quietest gives way
            let old = (0..self.notes.len())
                .min_by(|&a, &b| self.notes[a].gain.total_cmp(&self.notes[b].gain))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(note);
    }

    /// The lines every blow adds to its rock's modes: the steel's chink and the block's thump.
    fn extras(
        &mut self,
        s: &Strike,
        vel: f32,
        lines: &mut [Line; MAX_LINES],
        mut len: usize,
    ) -> usize {
        let rate = self.rate;
        // the hammer's own steel: a short chink high up
        if s.steel && len + 2 <= MAX_LINES {
            for (r, a) in [(5630.0, 0.10), (8240.0, 0.06)] {
                if r < 0.42 * rate {
                    let ph = self.noise() * 3.1;
                    lines[len] =
                        Line::new(r * (1.0 + 0.01 * self.noise()), a * vel, 0.022, rate, ph);
                    len += 1;
                }
            }
        }
        // the whole block knocked on the rocks it rests on: a low, short thump under every blow, the heavier
        // the lower; all a dead rock has besides its knock, under a ringer's bell only a touch
        if len < MAX_LINES {
            let f = (s.freq * 0.13).clamp(140.0, 360.0);
            let (a, tau) = if s.ring { (0.34, 0.055) } else { (0.6, 0.05) };
            let ph = self.noise() * 3.1;
            lines[len] = Line::new(f, a * vel.sqrt(), tau, rate, ph);
            len += 1;
            // and the block's rocking on its supports a fifth and an octave below, which the horn
            // only just takes: the strike's weight, felt more than heard
            if len < MAX_LINES {
                let ph = self.noise() * 3.1;
                lines[len] = Line::new(f * 1.5, a * 0.5 * vel.sqrt(), tau * 0.8, rate, ph);
                len += 1;
            }
        }
        len
    }

    /// The place's own sounds for one sample.
    fn world(&mut self, dt: f32) -> f32 {
        let wn = self.noise();
        let bn = self.noise();
        let tn = self.noise();
        let Some(w) = self.world.as_mut() else {
            return 0.0;
        };
        // gusts wander toward a new strength every few seconds
        if self.seed.is_multiple_of(96_000) {
            w.gust_to = 0.2 + 0.8 * unit(self.seed);
        }
        w.gust += (w.gust_to - w.gust) * dt * 0.4;
        let wind = w.wind_lp.run(wn) * 0.012 * w.gust;
        w.brown = (w.brown + bn * 0.02) * 0.995;
        let falls = w.falls_bp.run(w.brown) * 0.035;
        // the wood thrush: a phrase every ten seconds or so, two voices at once in its trill
        let mut bird = 0.0;
        w.thrush_in -= dt;
        if w.thrush_in <= 0.0 {
            w.thrush_in = 8.0 + 9.0 * unit(self.seed ^ 0x7);
            w.thrush_t = 0.0;
            let mut t = 0.0;
            let base = 1700.0 + 500.0 * unit(self.seed ^ 0x8);
            let n = 3 + (unit(self.seed ^ 0x9) * 2.0) as usize;
            for k in 0..n {
                let f = base * [1.0, 1.26, 1.12, 1.5, 1.33][k % 5];
                let last = k + 1 == n;
                w.thrush[k] = ThrushNote {
                    start: t,
                    len: if last { 0.45 } else { 0.16 },
                    f0: f,
                    f1: if last { f * 1.6 } else { f * 0.96 },
                    duet: if last { 1.41 } else { 0.0 },
                    trill: if last { 38.0 } else { 0.0 },
                };
                t += w.thrush[k].len + 0.06;
            }
            w.thrush_len = n;
        }
        w.thrush_t += dt;
        for n in &w.thrush[..w.thrush_len] {
            let u = (w.thrush_t - n.start) / n.len;
            if (0.0..1.0).contains(&u) {
                let env = (u * (1.0 - u) * 4.0).powf(1.5);
                let f = n.f0 + (n.f1 - n.f0) * u;
                w.ph[0] = (w.ph[0] + f * dt).fract();
                w.ph[1] = (w.ph[1] + f * n.duet * dt).fract();
                let trill = if n.trill > 0.0 {
                    0.5 + 0.5 * (TAU * n.trill * w.thrush_t).sin()
                } else {
                    1.0
                };
                bird += env * trill * (TAU * w.ph[0]).sin() * 0.03;
                if n.duet > 0.0 {
                    bird += env * (1.0 - trill) * (TAU * w.ph[1]).sin() * 0.02;
                }
            }
        }
        let _ = tn;
        wind + falls + bird
    }

    /// Cuts a sample onto the cylinder: the horn, the band, the wow, the stylus's limit, the wax's hiss.
    fn record(&mut self, x: f32, dt: f32) -> f32 {
        let hiss = self.noise();
        let crack = self.noise();
        let Some(w) = self.world.as_mut() else {
            return x;
        };
        let mut y = x;
        for h in &mut w.horn {
            y = h.run(y);
        }
        y = w.hp.run(y);
        // the wow: the mandrel turning 120 times a minute, a little out of round; delay line read moving
        w.wow = (w.wow + dt * 120.0 / 60.0).fract();
        w.flutter = (w.flutter + dt * 11.0).fract();
        w.delay[w.write] = y;
        let lag = 90.0 + 14.0 * (TAU * w.wow).sin() + 1.5 * (TAU * w.flutter).sin();
        let r = w.write as f32 - lag;
        let r = if r < 0.0 { r + 512.0 } else { r };
        let i = r as usize % 512;
        let f = r - r.floor();
        let y = w.delay[i] * (1.0 - f) + w.delay[(i + 1) % 512] * f;
        w.write = (w.write + 1) % 512;
        // the stylus can cut only so deep: loud strikes round off
        let y = y.tanh() * 0.92;
        let y = w.lp[0].run(y);
        let mut y = w.lp[1].run(y);
        y += w.hiss_hp.run(hiss) * 0.0035;
        if crack > 0.99993 {
            y += 0.02 * (hiss.signum());
        }
        y
    }
}

/// A strike, unpacked.
struct Strike {
    id: u32,
    seed: u32,
    freq: f32,
    odd: f32,
    ring: bool,
    vel: f32,
    near: f32,
    at: [f32; 3],
    steel: bool,
}

fn unit(x: u32) -> f32 {
    crate::field::unit(x)
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let rate = rate as f32;
        if (rate - self.rate).abs() > 0.5 || self.world.is_none() {
            self.rate = rate;
            self.world = Some(World::new(rate));
            self.notes.clear();
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 || self.world.is_none() {
            // a rate not told ahead: rebuilt here (the World holds no heap of its own)
            self.rate = rate as f32;
            self.world = Some(World::new(self.rate));
        }
        self.take_hits();
        let dt = 1.0 / self.rate;
        let channels = channels.max(1);
        for frame in out.chunks_mut(channels) {
            let mut x = 0.0;
            for n in &mut self.notes {
                let mut s = 0.0;
                for l in &mut n.lines[..n.len] {
                    s += l.tick();
                }
                if n.knock > 1e-4 {
                    let k = n.knock;
                    n.knock *= n.knock_decay;
                    // (borrowing the voice's noise would need &mut self: a cheap hash of the age instead)
                    let r = unit((n.age * 48_000.0) as u32 ^ n.id) * 2.0 - 1.0;
                    s += n.knock_bp.run(r * k) * 0.6;
                } else {
                    n.knock = 0.0;
                }
                n.gain = rest(n.gain * n.damp);
                x += s * n.gain;
                n.age += dt;
            }
            x += self.world(dt);
            let y = self.record(x, dt);
            for c in frame.iter_mut() {
                *c = y;
            }
        }
        // the rung-down notes go (no allocation: retain keeps the room)
        self.notes.retain(|n| {
            n.gain > 1e-5
                && (n.age < 0.3
                    || n.lines[..n.len]
                        .iter()
                        .any(|l| l.re.abs() + l.im.abs() > 1e-5))
        });
    }
}
