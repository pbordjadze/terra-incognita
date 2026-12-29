//! The courtyard's sound, made live from the game. The heart of it is the box itself: the dice knocking on
//! its wooden floor and walls and on each other as they tumble, every checker set down with a wooden clack
//! (a fuller one onto a pile), a hit's checker knocked to the bar, and at the end the box slammed shut on
//! the checkers inside it. Around it, the city's own music, Tbilisi's duduki as its courtyards and taverns
//! played it: a soloist over a drone player's steady note (the dam, held on circular breath) and a doli
//! (the double-headed drum) under them. The duduki calls each throw as players call it, the two numbers as
//! two notes of the mode (six-five a falling half step, as "shesh-besh" falls), a double as four; the doli
//! answers a hit; a game won ends in a falling phrase and the slam. Crickets in the courtyard at night.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, settled, soft, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something heard.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A die on the box's wood: the floor (0), a wall (1) or the other die (2); how hard (0 to 1), where.
    Knock { kind: u8, vel: f32, pan: f32 },
    /// A checker set down on `pile` others.
    Clack { vel: f32, pan: f32, pile: u8 },
    /// A checker picked up off its point.
    Lift { pan: f32 },
    /// The box slammed shut.
    Slam,
    /// The throw called: the two dice (a double is called four times).
    Call { dice: [u8; 2] },
    /// The doli: a deep stroke (`low`) or a sharp one at the rim.
    Doli { low: bool, vel: f32 },
    /// A game won: the falling phrase.
    Cadence,
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// the drone's level wanted (0 to 1), and a checker sliding under a finger (pt/s)
    drone: f32,
    slide: f32,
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
    pub fn set(&self, drone: f32, slide: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.drone = if drone.is_finite() {
                drone.clamp(0.0, 1.0)
            } else {
                0.0
            };
            s.slide = if slide.is_finite() {
                slide.clamp(0.0, 3000.0)
            } else {
                0.0
            };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A decaying sinusoid, turned each sample by a rotation (cheap enough for dozens).
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Mode {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Mode {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Mode {
            re: 0.0,
            im: amp,
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau.max(1e-4) * rate)).exp(),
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

const MODES: usize = 8;

/// A struck body: its modes, a burst of noise (the contact), where it sits.
struct Body {
    modes: [Mode; MODES],
    n: usize,
    burst: f32,
    burst_decay: f32,
    burst_hz: f32,
    lp: OnePole,
    pan: f32,
    age: f32,
    life: f32,
}

impl Body {
    fn tick(&mut self, noise: &mut Noise, rate: f32) -> f32 {
        let mut y = 0.0;
        for m in &mut self.modes[..self.n] {
            y += m.tick();
        }
        if self.burst > 1e-5 {
            let n = self.lp.low(noise.white(), self.burst_hz, rate);
            y += n * self.burst;
            self.burst *= self.burst_decay;
        } else {
            self.burst = 0.0;
        }
        self.age += 1.0 / rate;
        y
    }
}

/// The mode, as the city's duduki players play in it: a bayati-like scale (a three-quarter step above the
/// tonic), the semitones above A below middle C for each die's number.
const DEGREES: [f32; 7] = [0.0, 0.0, 1.5, 3.0, 5.0, 7.0, 8.0];
const TONIC: f32 = 220.0;

/// A note for the soloist: semitones above the tonic, its start (s from now) and length.
#[derive(Clone, Copy)]
struct Note {
    semis: f32,
    at: f32,
    len: f32,
    loud: f32,
}

const MAX_NOTES: usize = 24;

/// A reed's voice (the duduki's double reed on a near-cylindrical bore: its odd partials strong), through
/// its body's resonances.
#[derive(Default)]
struct Reed {
    phase: f32,
    hz: f32,
    level: f32,
    vib: f32,
    f1: Svf,
    f2: Svf,
    lp: OnePole,
    breath: OnePole,
}

impl Reed {
    fn tick(
        &mut self,
        target_hz: f32,
        target_level: f32,
        glide: f32,
        noise: &mut Noise,
        rate: f32,
    ) -> f32 {
        self.hz += (target_hz - self.hz) * glide;
        self.level = rest(self.level + (target_level - self.level) * 0.0015);
        self.vib = (self.vib + 5.3 / rate).fract();
        let hz = self.hz * (1.0 + 0.004 * (self.vib * TAU).sin() * self.level.min(1.0));
        self.phase = settled((self.phase + hz / rate).fract());
        // a soft square: odd partials, rounded
        let s = (self.phase * TAU).sin();
        let sq = soft(s * 3.2) * 1.3;
        let b = self.breath.low(noise.white(), 2400.0, rate) * 0.18;
        let x = (sq + b) * self.level;
        let body = self.f1.tick(x, 620.0, 0.9, rate).band * 1.2
            + self.f2.tick(x, 1350.0, 1.2, rate).band * 0.6;
        self.lp.low(x * 0.35 + body, 2600.0, rate)
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    bodies: Vec<Body>,
    notes: Vec<Note>,
    lead: Reed,
    dam: Reed,
    noise: Noise,
    drone: f32,
    slide: f32,
    slide_lp: OnePole,
    slide_bp: Svf,
    /// crickets: time to the next chirp, pulses left in it, the pulse's phase
    cricket: [f32; 3],
    room: [f32; 2],
    rate: f32,
    t: f32,
}

const MAX_BODIES: usize = 40;

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            bodies: Vec::with_capacity(MAX_BODIES),
            notes: Vec::with_capacity(MAX_NOTES),
            lead: Reed::default(),
            dam: Reed::default(),
            noise: Noise::new(0x6E61_7264),
            drone: 0.0,
            slide: 0.0,
            slide_lp: OnePole::default(),
            slide_bp: Svf::default(),
            cricket: [1.0, 0.0, 0.0],
            room: [0.0; 2],
            rate: 48_000.0,
            t: 0.0,
        }
    }

    /// A body struck: `modes` as (Hz, amplitude, decay s), a contact burst.
    fn strike(
        &mut self,
        modes: &[(f32, f32, f32)],
        burst: f32,
        burst_ms: f32,
        burst_hz: f32,
        p: f32,
    ) {
        if self.bodies.len() >= MAX_BODIES {
            // the oldest gives way
            self.bodies.remove(0);
        }
        let rate = self.rate;
        let mut ms = [Mode::default(); MODES];
        let n = modes.len().min(MODES);
        let mut life = 0.0f32;
        for (k, &(f, a, tau)) in modes.iter().take(n).enumerate() {
            ms[k] = Mode::new(f, a, tau, rate);
            life = life.max(tau * 7.0);
        }
        self.bodies.push(Body {
            modes: ms,
            n,
            burst,
            burst_decay: (-1.0 / (burst_ms.max(0.1) * 0.001 * rate)).exp(),
            burst_hz,
            lp: OnePole::default(),
            pan: p,
            age: 0.0,
            life: life.max(burst_ms * 0.008),
        });
    }

    fn take(&mut self, h: Hit) {
        match h {
            Hit::Knock { kind, vel, pan } => self.knock(kind, vel, pan),
            Hit::Clack { vel, pan, pile } => self.clack(vel, pan, pile),
            Hit::Lift { pan } => {
                self.strike(
                    &[(1500.0, 0.06, 0.006), (2400.0, 0.04, 0.004)],
                    0.12,
                    6.0,
                    3500.0,
                    pan,
                );
            }
            Hit::Slam => self.slam(),
            Hit::Doli { low, vel } => {
                let v = vel.clamp(0.0, 1.0);
                if low {
                    self.strike(
                        &[
                            (86.0, 0.9 * v, 0.22),
                            (137.0, 0.4 * v, 0.12),
                            (184.0, 0.2 * v, 0.07),
                        ],
                        0.25 * v,
                        4.0,
                        900.0,
                        -0.15,
                    );
                } else {
                    self.strike(
                        &[
                            (460.0, 0.35 * v, 0.05),
                            (730.0, 0.25 * v, 0.035),
                            (1150.0, 0.15 * v, 0.02),
                        ],
                        0.5 * v,
                        5.0,
                        5500.0,
                        0.15,
                    );
                }
            }
            Hit::Call { dice } => self.call(dice),
            Hit::Cadence => {
                let start = self.notes_end();
                for (k, s) in [8.0, 7.0, 5.0, 3.0, 1.5, 3.0, 1.5, 0.0].iter().enumerate() {
                    let len = if k == 7 { 1.6 } else { 0.28 };
                    self.note(*s, start + k as f32 * 0.3, len, 1.0);
                }
            }
        }
    }

    /// A die on the box's wood: its own click, and the box's low modes answering (the floor's lower than
    /// a wall's), or only the click on the other die.
    fn knock(&mut self, kind: u8, vel: f32, pan: f32) {
        let r = self.noise.uniform();
        let v = vel.clamp(0.0, 1.0);
        let (box_hz, click) = match kind {
            0 => (180.0, 3200.0),
            1 => (330.0, 2600.0),
            _ => (0.0, 4200.0),
        };
        let w = 1.0 + 0.06 * (r - 0.5);
        let m = [
            (click * w, 0.25 * v, 0.006),
            (click * 1.53 * w, 0.15 * v, 0.004),
            (box_hz * w, 0.32 * v, 0.05),
            (box_hz * 2.31 * w, 0.2 * v, 0.03),
            (box_hz * 4.1 * w, 0.12 * v, 0.018),
        ];
        let n = if box_hz > 0.0 { 5 } else { 2 };
        self.strike(&m[..n], 0.35 * v, 3.0, 5000.0, pan);
    }

    /// Wood on wood: a bright knock; onto a pile, a second higher one and less of the box.
    fn clack(&mut self, vel: f32, pan: f32, pile: u8) {
        let r = self.noise.uniform();
        let v = vel.clamp(0.0, 1.0);
        let w = 1.0 + 0.05 * (r - 0.5);
        let floor = if pile == 0 { 1.0 } else { 0.5 };
        let m = [
            (1150.0 * w, 0.4 * v, 0.012),
            (1820.0 * w, 0.25 * v, 0.009),
            (2950.0 * w, 0.14 * v, 0.006),
            (240.0 * w, 0.3 * v * floor, 0.05),
            (560.0 * w, 0.18 * v * floor, 0.03),
            (if pile > 0 { 3600.0 } else { 700.0 } * w, 0.12 * v, 0.008),
        ];
        self.strike(&m, 0.3 * v, 2.0, 6000.0, pan);
    }

    /// The lid down on the box: the box's cavity and boards, the checkers inside rattling.
    fn slam(&mut self) {
        self.strike(
            &[
                (92.0, 0.9, 0.12),
                (148.0, 0.6, 0.09),
                (231.0, 0.45, 0.06),
                (410.0, 0.3, 0.04),
                (760.0, 0.2, 0.025),
            ],
            0.9,
            8.0,
            2600.0,
            0.0,
        );
        for k in 0..7 {
            let n = self.noise.uniform();
            let at = 0.012 + k as f32 * 0.011 + n * 0.01;
            let f = 1100.0 + 900.0 * n;
            self.strike(
                &[(f, 0.12 / (1.0 + k as f32), 0.01 + at)],
                0.05,
                1.5,
                6000.0,
                (n - 0.5) * 0.6,
            );
        }
    }

    /// The throw called: the higher number first after a grace from a step above, the second held; a
    /// double four times.
    fn call(&mut self, dice: [u8; 2]) {
        let [a, b] = [dice[0].clamp(1, 6) as usize, dice[1].clamp(1, 6) as usize];
        let (hi, lo) = (a.max(b), a.min(b));
        let start = self.notes_end();
        if hi == lo {
            for k in 0..4 {
                let len = if k == 3 { 0.55 } else { 0.2 };
                self.note(DEGREES[hi], start + k as f32 * 0.22, len, 0.9);
            }
        } else {
            self.note(DEGREES[hi] + 2.0, start, 0.06, 0.6);
            self.note(DEGREES[hi], start + 0.06, 0.3, 0.9);
            self.note(DEGREES[lo], start + 0.38, 0.55, 0.85);
        }
    }

    fn notes_end(&self) -> f32 {
        self.notes.iter().map(|n| n.at + n.len).fold(0.0, f32::max)
    }

    fn note(&mut self, semis: f32, at: f32, len: f32, loud: f32) {
        if self.notes.len() < MAX_NOTES {
            self.notes.push(Note {
                semis,
                at,
                len,
                loud,
            });
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let rate = (rate as f32).max(8000.0);
        self.rate = rate;
        if let Ok(mut s) = self.shared.try_lock() {
            self.pending.extend(s.hits.drain(..));
            self.drone = s.drone;
            self.slide = s.slide;
        }
        // (the hits a block takes: `take` builds its modes on the stack; `Vec`s here never pass their room)
        while let Some(h) = self.pending.pop() {
            self.take(h);
        }
        let dt = 1.0 / rate;
        for frame in out.chunks_mut(ch) {
            self.t += dt;
            // the soloist: the note sounding now, if any
            let mut target = 0.0;
            let mut hz = self.lead.hz.max(TONIC);
            for n in &mut self.notes {
                n.at -= dt;
                if n.at <= 0.0 && n.at + n.len > 0.0 {
                    target = n.loud;
                    hz = TONIC * 2f32.powf(n.semis / 12.0);
                }
            }
            self.notes.retain(|n| n.at + n.len > -0.3);
            let lead = self
                .lead
                .tick(hz, target * 0.5, 0.004, &mut self.noise, rate);
            let dam = self
                .dam
                .tick(TONIC * 0.5, self.drone * 0.2, 0.01, &mut self.noise, rate);
            // the struck things
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for b in &mut self.bodies {
                let y = b.tick(&mut self.noise, rate);
                let (gl, gr) = pan(b.pan);
                l += y * gl;
                r += y * gr;
            }
            // a checker slid under a finger: a dry scrape on the wood
            let sl = (self.slide / 900.0).min(1.0);
            let scrape = self
                .slide_bp
                .tick(self.noise.white(), 900.0 + 900.0 * sl, 1.2, rate)
                .band;
            let scrape = self.slide_lp.low(scrape * sl * 0.12, 3000.0, rate);
            // crickets
            let mut cr = 0.0;
            self.cricket[0] -= dt;
            if self.cricket[0] <= 0.0 {
                if self.cricket[1] <= 0.0 {
                    self.cricket[1] = 3.0;
                }
                self.cricket[2] += dt;
                let ph = self.cricket[2];
                if ph < 0.018 {
                    cr = (ph * 4600.0 * TAU).sin()
                        * (ph / 0.018 * std::f32::consts::PI).sin()
                        * 0.012;
                } else if ph > 0.034 {
                    self.cricket[2] = 0.0;
                    self.cricket[1] -= 1.0;
                    if self.cricket[1] <= 0.0 {
                        self.cricket[0] = 0.9 + self.noise.uniform() * 1.4;
                    }
                }
            }
            let mid = lead * 0.8 + dam * 0.7 + scrape;
            // a little of the courtyard's walls
            let wet = [self.room[0], self.room[1]];
            self.room = [
                rest(self.room[0] * 0.6 + (l + mid) * 0.08),
                rest(self.room[1] * 0.6 + (r + mid) * 0.08),
            ];
            let out_l = soft((l + mid + cr + wet[1] * 0.5) * 0.9);
            let out_r = soft((r + mid + cr * 0.7 + wet[0] * 0.5) * 0.9);
            toy_kit::voice::put(frame, settled(out_l), settled(out_r));
        }
        let life_ok = |b: &Body| b.age < b.life;
        self.bodies.retain(life_ok);
    }
}
