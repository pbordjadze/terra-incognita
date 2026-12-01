//! The show's music, as an utsushi-e show had it, "with narration and percussion" (*narimono-iri*) and the
//! shamisen (SOURCES.md), played by what happens on the screen:
//!
//! - a finger lights a lantern: the hyoshigi clappers strike at once (the fire-watchman's *kachi-kachi*);
//! - while it is held the shamisen plays *kizami*, quick repeated strokes, faster and higher up the
//!   *miyako-bushi* scale as the air inside heats, until it pulls, when a flute takes up a long note;
//! - let go and it lifts: the shamisen slides up the string (*suri-age*) and the flute rises with it; let go
//!   too soon: the slide falls (*suri-sage*) onto a dead stroke on the skin;
//! - the crowd lets one go: a short phrase; a slide is pushed through a gate: a dry wooden clack;
//! - a crown catches fire: the big drum's *dorodoro* roll and the noh flute's shriek (*hishigi*);
//! - and under it all, the wind aloft as breath through a flute, the drum's soft beat, a stray note.
//!
//! The shamisen is a plucked string (Karplus–Strong) whose string buzzes on the *sawari* at the nut (a
//! one-sided limit in its loop), each pluck with the plectrum's slap on the cat-skin; the rest are noise and
//! resonators.

use crate::rng::Rng;
use crate::troupe::Cue;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The shamisen's open string (D3) and the miyako-bushi (in) scale above it, in semitones.
const ROOT: f32 = 146.83;
const SCALE: [f32; 5] = [0.0, 1.0, 5.0, 7.0, 8.0];

fn degree(k: i32) -> f32 {
    let o = k.div_euclid(5);
    let d = k.rem_euclid(5) as usize;
    ROOT * 2f32.powf((SCALE[d] + 12.0 * o as f32) / 12.0)
}

/// A shamisen stroke: pitch (Hz), how loud, pan, sliding to `to` over `glide` s (0: no slide), bright 0..1.
#[derive(Clone, Copy, Debug)]
struct Note {
    f: f32,
    amp: f32,
    pan: f32,
    to: f32,
    glide: f32,
    bright: f32,
}

/// A plain stroke.
fn note(f: f32, amp: f32, pan: f32, bright: f32) -> Ev {
    Ev::Pluck(Note {
        f,
        amp,
        pan,
        to: f,
        glide: 0.0,
        bright,
    })
}

/// A stroke whose finger slides along the string (suri).
fn suri(f: f32, to: f32, glide: f32, amp: f32, pan: f32, bright: f32) -> Ev {
    Ev::Pluck(Note {
        f,
        amp,
        pan,
        to,
        glide,
        bright,
    })
}

#[derive(Clone, Copy, Debug)]
enum Ev {
    /// a shamisen stroke
    Pluck(Note),
    /// the hyoshigi's clap
    Clap { amp: f32, pan: f32 },
    /// a slide's wooden clack in the gate
    Clack { amp: f32, pan: f32 },
    /// the big drum, once
    Drum { amp: f32, pan: f32 },
    /// a flute: from f0 to f1 over `dur` s, held that long
    Flute {
        f0: f32,
        f1: f32,
        dur: f32,
        amp: f32,
        pan: f32,
    },
    /// cloth drawn over a lens
    Swish { amp: f32, pan: f32 },
}

#[derive(Default)]
struct Shared {
    queue: Vec<(f32, Ev)>,
    held: Option<(f32, f32, f32)>,
    wind: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    fn push(s: &mut Shared, delay: f32, e: Ev) {
        if s.queue.len() < 256 {
            s.queue.push((delay, e));
        }
    }

    /// What the troupe did this frame.
    pub fn cues(&self, cues: &[Cue]) {
        let Ok(mut s) = self.0.lock() else { return };
        for c in cues {
            Self::cue(&mut s, *c);
        }
    }

    fn cue(s: &mut Shared, c: Cue) {
        match c {
            Cue::Lit { pan, finger: false } => Self::push(s, 0.0, Ev::Clap { amp: 0.7, pan }),
            Cue::Lit { pan, finger: true } => {
                // the clappers at once, twice, and the open string under them
                Self::push(s, 0.0, Ev::Clap { amp: 0.9, pan });
                Self::push(s, 0.11, Ev::Clap { amp: 0.72, pan });
                Self::push(s, 0.0, note(degree(0), 0.7, pan, 0.9));
            }
            Cue::Clack { pan } => Self::push(s, 0.0, Ev::Clack { amp: 0.35, pan }),
            Cue::Rises { pan, finger: false } => {
                // the crowd lets one go: a short phrase, quiet, from where it is
                for (k, d) in [(4, 0.0), (5, 0.16), (7, 0.32)] {
                    Self::push(s, d, note(degree(k), 0.8, pan, 0.6));
                }
            }
            Cue::Rises { pan, finger: true } => {
                let (f, to) = (degree(3), degree(8));
                Self::push(s, 0.0, suri(f, to, 0.7, 0.75, pan, 0.8));
                let (f0, f1) = (degree(8), degree(13));
                Self::push(
                    s,
                    0.05,
                    Ev::Flute {
                        f0,
                        f1,
                        dur: 2.6,
                        amp: 0.32,
                        pan,
                    },
                );
                Self::push(s, 0.9, note(to, 0.35, pan, 0.6));
            }
            Cue::Pulls { pan } => {
                // it pulls: the clappers struck hard and quick, the big drum once, a bright high string
                Self::push(s, 0.0, Ev::Clap { amp: 1.0, pan });
                Self::push(s, 0.07, Ev::Clap { amp: 0.85, pan });
                Self::push(s, 0.0, Ev::Drum { amp: 0.45, pan });
                Self::push(s, 0.12, note(degree(7), 0.6, pan, 1.0));
                Self::push(s, 0.3, note(degree(9), 0.45, pan, 1.0));
            }
            Cue::Sags { pan } => {
                Self::push(
                    s,
                    0.0,
                    suri(degree(5), degree(0) * 0.94, 0.55, 0.7, pan, 0.5),
                );
                Self::push(s, 0.6, note(degree(-1), 0.5, pan, 0.1));
                Self::push(s, 0.6, Ev::Drum { amp: 0.4, pan });
            }
            Cue::Catches { pan } => {
                // dorodoro: the big drum rolled, swelling and ebbing; the noh flute's shriek over it
                for k in 0..36 {
                    let amp = 0.25 + 0.35 * (k as f32 / 36.0 * 3.1).sin().abs();
                    Self::push(
                        s,
                        k as f32 / 12.5,
                        Ev::Drum {
                            amp,
                            pan: pan * 0.5,
                        },
                    );
                }
                Self::push(
                    s,
                    0.2,
                    Ev::Flute {
                        f0: 2600.0,
                        f1: 3100.0,
                        dur: 0.9,
                        amp: 0.22,
                        pan,
                    },
                );
            }
            Cue::Out { pan } => Self::push(s, 0.0, Ev::Swish { amp: 0.12, pan }),
        }
    }

    /// What lasts: a lantern in a finger's hands (heat as a share of what it needs, pan, fill), the wind aloft.
    pub fn state(&self, held: Option<(f32, f32, f32)>, highest: f32, gust: f32, wind_on: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.held = held;
            s.wind = if wind_on {
                (crate::sky::wind_at(highest, gust, true) / 5.0).clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// A state-variable filter (Chamberlin), for noises and resonators.
#[derive(Clone, Copy, Default)]
struct Svf {
    low: f32,
    band: f32,
}

impl Svf {
    /// One sample through at `f` Hz with damping `q` (smaller rings longer); returns (low, band, high).
    fn run(&mut self, x: f32, f: f32, q: f32, rate: f32) -> (f32, f32, f32) {
        let k = (2.0 * (std::f32::consts::PI * f / rate).sin()).min(1.5);
        // (each state comes to rest at zero, never in slow subnormal numbers, once fed silence)
        self.low = rest(self.low + k * self.band);
        let high = x - self.low - q * self.band;
        self.band = rest(self.band + k * high);
        (self.low, self.band, high)
    }
}

const STRING_MAX: usize = 2400;

/// One shamisen string sounding.
struct Pluck {
    buf: Vec<f32>,
    pos: usize,
    len: f32,
    to: f32,
    glide: f32,
    amp: f32,
    pan: f32,
    bright: f32,
    age: f32,
    last: f32,
    /// the plectrum's slap on the skin
    skin: Svf,
    slap: f32,
    /// the DC the sawari's one-sided buzz pushes into the loop, taken out again
    dc: f32,
    on: bool,
}

struct Flute {
    phase: f32,
    f0: f32,
    f1: f32,
    dur: f32,
    age: f32,
    amp: f32,
    pan: f32,
    breath: Svf,
}

/// A short struck thing: a few decaying partials and a puff of noise through a resonator.
struct Strike {
    parts: [(f32, f32, f32); 3],
    phase: [f32; 3],
    noise: f32,
    nf: f32,
    nq: f32,
    tau: f32,
    age: f32,
    amp: f32,
    pan: f32,
    drop: f32,
    svf: Svf,
}

struct Band {
    shared: Arc<Mutex<Shared>>,
    clock: f64,
    waiting: Vec<(f64, Ev)>,
    strings: Vec<Pluck>,
    flutes: Vec<Flute>,
    strikes: Vec<Strike>,
    rng: Rng,
    held: Option<(f32, f32, f32)>,
    wind: f32,
    wind_now: f32,
    wind_svf: Svf,
    /// the last output's DC, each side
    hp: [f32; 2],
    next_kizami: f64,
    kizami_k: u32,
    pulled: bool,
    next_beat: f64,
    next_note: f64,
}

impl Band {
    fn new(shared: Arc<Mutex<Shared>>) -> Band {
        Band {
            shared,
            clock: 0.0,
            waiting: Vec::with_capacity(512),
            strings: (0..14)
                .map(|_| Pluck {
                    buf: vec![0.0; STRING_MAX],
                    pos: 0,
                    len: 100.0,
                    to: 100.0,
                    glide: 0.0,
                    amp: 0.0,
                    pan: 0.0,
                    bright: 0.5,
                    age: 0.0,
                    last: 0.0,
                    skin: Svf::default(),
                    slap: 0.0,
                    dc: 0.0,
                    on: false,
                })
                .collect(),
            flutes: Vec::with_capacity(8),
            strikes: Vec::with_capacity(64),
            rng: Rng::new(0x5A31),
            held: None,
            wind: 0.0,
            wind_now: 0.0,
            wind_svf: Svf::default(),
            hp: [0.0; 2],
            next_kizami: 0.0,
            kizami_k: 0,
            pulled: false,
            next_beat: 1.2,
            next_note: 3.0,
        }
    }

    /// A shamisen stroke: the quietest string gives way to it.
    fn pluck(&mut self, n: Note, rate: f32) {
        let level = |s: &Pluck| if s.on { s.amp * (-s.age).exp() } else { -1.0 };
        let i = (0..self.strings.len())
            .min_by(|&a, &b| level(&self.strings[a]).total_cmp(&level(&self.strings[b])))
            .unwrap_or(0);
        let len = (rate / n.f).clamp(8.0, STRING_MAX as f32 - 4.0);
        let s = &mut self.strings[i];
        s.len = len;
        s.to = (rate / n.to).clamp(8.0, STRING_MAX as f32 - 4.0);
        s.glide = n.glide;
        s.amp = n.amp;
        s.pan = n.pan;
        s.bright = n.bright;
        s.age = 0.0;
        s.on = true;
        s.slap = n.amp;
        // the bachi strikes near the bridge: a sharp, bright burst into the string
        let fill = len as usize + 2;
        let mut lp = 0.0;
        for k in 0..STRING_MAX {
            s.buf[k] = 0.0;
            if k < fill {
                let x = self.rng.f() * 2.0 - 1.0;
                lp += (x - lp) * (0.35 + 0.6 * n.bright);
                s.buf[k] = lp;
            }
        }
        s.pos = fill;
    }

    fn start(&mut self, e: Ev, rate: f32) {
        match e {
            Ev::Pluck(n) => self.pluck(n, rate),
            Ev::Clap { amp, pan } => self.strike(
                [
                    (2350.0, 1.0, 0.035),
                    (3420.0, 0.7, 0.025),
                    (5150.0, 0.35, 0.015),
                ],
                (0.6, 2800.0, 0.6),
                0.04,
                amp,
                pan,
                0.0,
            ),
            Ev::Clack { amp, pan } => self.strike(
                [
                    (820.0, 0.5, 0.02),
                    (1630.0, 0.35, 0.012),
                    (2900.0, 0.15, 0.008),
                ],
                (1.0, 1100.0, 0.9),
                0.02,
                amp,
                pan,
                0.0,
            ),
            Ev::Drum { amp, pan } => self.strike(
                [(92.0, 1.0, 0.45), (151.0, 0.35, 0.25), (233.0, 0.12, 0.12)],
                (0.5, 140.0, 0.7),
                0.12,
                amp,
                pan,
                0.25,
            ),
            Ev::Swish { amp, pan } => self.strike(
                [(0.0, 0.0, 0.01); 3],
                (1.0, 2400.0, 1.4),
                0.18,
                amp,
                pan,
                0.0,
            ),
            Ev::Flute {
                f0,
                f1,
                dur,
                amp,
                pan,
            } => {
                if self.flutes.len() < 6 {
                    self.flutes.push(Flute {
                        phase: 0.0,
                        f0,
                        f1,
                        dur,
                        age: 0.0,
                        amp,
                        pan,
                        breath: Svf::default(),
                    });
                }
            }
        }
    }

    fn strike(
        &mut self,
        parts: [(f32, f32, f32); 3],
        noise: (f32, f32, f32),
        tau: f32,
        amp: f32,
        pan: f32,
        drop: f32,
    ) {
        if self.strikes.len() < 60 {
            self.strikes.push(Strike {
                parts,
                phase: [0.0; 3],
                noise: noise.0,
                nf: noise.1,
                nq: noise.2,
                tau,
                age: 0.0,
                amp,
                pan,
                drop,
                svf: Svf::default(),
            });
        }
    }

    /// The music's own clock: the held lantern's kizami, the drum's soft beat, a stray note now and then.
    fn tick(&mut self, rate: f32) {
        let now = self.clock;
        if let Some((heat, pan, _fill)) = self.held {
            if now >= self.next_kizami {
                let speed = 3.0 + 9.0 * heat.min(1.0);
                self.next_kizami = now + 1.0 / speed as f64;
                self.kizami_k += 1;
                // up the scale with the heat; every other stroke back to the open string, as kizami goes
                let step = (heat * 7.0).floor() as i32;
                let f = if self.kizami_k.is_multiple_of(2) {
                    degree(step + 2)
                } else {
                    degree(0)
                };
                let amp = 0.22 + 0.25 * heat.min(1.0);
                self.start(note(f, amp, pan, 0.5 + 0.4 * heat.min(1.0)), rate);
                if heat >= 1.0 && !self.pulled {
                    self.pulled = true;
                    let (a, b) = (degree(10), degree(10));
                    self.start(
                        Ev::Flute {
                            f0: a * 0.97,
                            f1: b,
                            dur: 6.0,
                            amp: 0.2,
                            pan,
                        },
                        rate,
                    );
                }
            }
        } else {
            self.pulled = false;
            self.next_kizami = now;
        }
        if now >= self.next_beat {
            self.next_beat = now + 2.4 + self.rng.f() as f64 * 0.6;
            self.start(
                Ev::Drum {
                    amp: 0.3,
                    pan: -0.1,
                },
                rate,
            );
        }
        if now >= self.next_note {
            self.next_note = now + 2.5 + self.rng.f() as f64 * 3.5;
            let k = (self.rng.f() * 6.0) as i32 + 3;
            let f = degree(k);
            self.start(note(f, 0.6, 0.2, 0.5), rate);
        }
    }
}

impl Synth for Band {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ratef = rate as f32;
        if let Ok(mut s) = self.shared.try_lock() {
            for (d, e) in s.queue.drain(..) {
                self.waiting.push((self.clock + d as f64, e));
            }
            self.held = s.held;
            self.wind = s.wind;
        }
        let dt = 1.0 / ratef;
        let frames = out.len() / channels.max(1);
        for n in 0..frames {
            if n % 32 == 0 {
                let now = self.clock;
                let mut k = 0;
                while k < self.waiting.len() {
                    if self.waiting[k].0 <= now {
                        let e = self.waiting.swap_remove(k).1;
                        self.start(e, ratef);
                    } else {
                        k += 1;
                    }
                }
                self.tick(ratef);
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            let mut put = |x: f32, pan: f32| {
                let pan = pan.clamp(-1.0, 1.0);
                l += x * (0.5 - 0.5 * pan).sqrt();
                r += x * (0.5 + 0.5 * pan).sqrt();
            };
            for s in self.strings.iter_mut().filter(|s| s.on) {
                put(string(s, ratef, dt), s.pan);
            }
            for f in &mut self.flutes {
                put(flute(f, &mut self.rng, ratef, dt), f.pan);
            }
            self.flutes.retain(|f| f.age < f.dur + 0.5);
            for s in &mut self.strikes {
                put(strike(s, &mut self.rng, ratef, dt), s.pan);
            }
            self.strikes.retain(|s| s.age < s.tau * 7.0 + 0.05);
            // the wind aloft as breath across a flute's mouth
            self.wind_now += (self.wind - self.wind_now) * (dt / 0.8);
            if self.wind_now.abs() < 1e-6 {
                // no creeping into denormals once the wind is off
                self.wind_now = self.wind;
            }
            let nz = self.rng.f() * 2.0 - 1.0;
            let wf = 520.0 + 380.0 * self.wind_now + 90.0 * (self.clock as f32 * 0.31).sin();
            let (_, band, _) = self.wind_svf.run(nz, wf, 0.35, ratef);
            put(
                band * 0.2 * self.wind_now * self.wind_now,
                -0.3 + 0.6 * (self.clock as f32 * 0.07).sin(),
            );
            if !(l.is_finite() && r.is_finite()) {
                // a voice gone wrong: drop the sample and the filter's memory, so the band plays on
                self.hp = [0.0; 2];
                l = 0.0;
                r = 0.0;
            }
            self.hp[0] = rest(self.hp[0] + (l - self.hp[0]) * 0.0015);
            self.hp[1] = rest(self.hp[1] + (r - self.hp[1]) * 0.0015);
            let (l, r) = (
                ((l - self.hp[0]) * 0.8).tanh(),
                ((r - self.hp[1]) * 0.8).tanh(),
            );
            for c in 0..channels {
                out[n * channels + c] = if c % 2 == 0 { l } else { r };
            }
            self.clock += dt as f64;
        }
    }
}

/// One sample of a string: the Karplus–Strong loop with its slide, the sawari's buzz and the skin's slap.
fn string(s: &mut Pluck, rate: f32, dt: f32) -> f32 {
    s.age += dt;
    if s.glide > 0.0 {
        let k = (dt / s.glide).min(1.0) * 3.0;
        s.len += (s.to - s.len) * k.min(1.0);
    }
    let n = STRING_MAX;
    let read = (s.pos as f32 - s.len).rem_euclid(n as f32);
    let i0 = read.floor() as usize % n;
    let i1 = (i0 + 1) % n;
    let fr = read - read.floor();
    let x = s.buf[i0] * (1.0 - fr) + s.buf[i1] * fr;
    // the loop's loss: a gentle lowpass (brighter strings keep their highs longer)
    let damp = 0.5 + 0.18 * s.bright;
    let mut y = (x * damp + s.last * (1.0 - damp)) * 0.9985;
    s.last = rest(x);
    // the sawari: the string grazes the nut's ridge on one side and buzzes
    let th = 0.18;
    if y > th {
        y = th + (y - th) * 0.35;
    }
    s.dc = rest(s.dc + (y - s.dc) * 0.004);
    y = rest(y - s.dc);
    s.buf[s.pos % n] = y;
    s.pos = (s.pos + 1) % n;
    let (_, slap, _) = s.skin.run(
        s.slap * (if s.age < 0.003 { 1.0 } else { 0.0 }),
        210.0,
        0.12,
        rate,
    );
    let env = (-s.age / 1.6).exp();
    if s.age > 6.0 {
        s.on = false;
    }
    (y * s.amp * 1.6 + slap * 0.6) * env
}

fn flute(f: &mut Flute, rng: &mut Rng, rate: f32, dt: f32) -> f32 {
    f.age += dt;
    let u = (f.age / f.dur).clamp(0.0, 1.0);
    let s = u * u * (3.0 - 2.0 * u);
    let vib = 1.0 + 0.012 * (f.age * 5.3).sin() * u;
    let fr = f.f0 * (f.f1 / f.f0).powf(s) * vib;
    f.phase = (f.phase + fr * dt).fract();
    let tone = (f.phase * std::f32::consts::TAU).sin()
        + 0.25 * (f.phase * 2.0 * std::f32::consts::TAU).sin();
    let (_, breath, _) = f.breath.run(rng.f() * 2.0 - 1.0, fr, 0.4, rate);
    let env = (f.age / 0.12).min(1.0) * ((f.dur + 0.4 - f.age) / 0.4).clamp(0.0, 1.0);
    (tone * 0.7 + breath * 0.9) * env * f.amp
}

fn strike(s: &mut Strike, rng: &mut Rng, rate: f32, dt: f32) -> f32 {
    s.age += dt;
    let mut y = 0.0;
    let fall = 1.0 - s.drop * (s.age / 0.3).min(1.0);
    for k in 0..3 {
        let (f, a, tau) = s.parts[k];
        if f <= 0.0 {
            continue;
        }
        s.phase[k] = (s.phase[k] + f * fall * dt).fract();
        y += (s.phase[k] * std::f32::consts::TAU).sin() * a * (-s.age / tau).exp();
    }
    let (_, band, _) = s.svf.run(rng.f() * 2.0 - 1.0, s.nf, s.nq, rate);
    y += band * s.noise * (-s.age / s.tau).exp();
    y * s.amp
}
