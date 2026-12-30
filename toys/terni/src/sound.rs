//! The sound: the stone's own, close to, in the Forum's open air. *Notturno n. 2* was silent (the Amateur
//! Cinema Database lists it so), so nothing here is a score: what you hear is the board. A charcoal mark
//! rubbed onto marble (grit catching and letting go), a pebble set down on it (two stones' bright click and
//! a small bounce), a pebble slid along a groove, the hard scrape of a point cut through three in a row,
//! the knock of a pebble on the step for the count-in, a hand sweeping the marks away. Every sound goes out
//! into the square and comes back: the colonnade close by, the Temple of Castor and Pollux, the far side
//! of the Forum (early echoes at their distances), then a short open-air tail. Under it, very low, the
//! 16 mm projector a silent film was shown on, its claw pulling sixteen frames a second.

use crate::contest::{Contest, Happen};
use crate::scene::Layout;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::rounds::{Event, Outcome};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// One thing struck or rubbed, where (−1 left to 1 right) and how hard.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// Charcoal rubbed on the marble for `secs`.
    Rub { secs: f32, vel: f32, pan: f32 },
    /// A pebble set down; `pale` the top seat's lighter stone.
    Clack { vel: f32, pan: f32, pale: bool },
    /// A pebble slid along the stone for `secs`.
    Slide { secs: f32, pan: f32 },
    /// A point cut hard through the stone for `secs`.
    Cut { secs: f32, pan: f32 },
    /// A pebble knocked on the step.
    Knock { vel: f32, pitch: f32, pan: f32 },
    /// A hand sweeping the board.
    Sweep { secs: f32 },
    /// The stone ringing under a blow, as a slab of marble rings like a lithophone's bar: `hz` its note,
    /// after `wait` seconds.
    Ring {
        hz: f32,
        vel: f32,
        pan: f32,
        wait: f32,
    },
}

/// The step's notes: each of the nine points rings its own degree of the Dorian mode on D (the Greek
/// mode Roman music was taught in), low at the bottom player's edge, high at the top one's.
pub fn note(at: u8) -> f32 {
    const DORIAN: [f32; 9] = [
        1.0,
        9.0 / 8.0,
        32.0 / 27.0,
        4.0 / 3.0,
        3.0 / 2.0,
        27.0 / 16.0,
        16.0 / 9.0,
        2.0,
        9.0 / 4.0,
    ];
    let (row, col) = ((at.min(8) / 3) as usize, (at.min(8) % 3) as usize);
    293.66 * DORIAN[(col + 2 * (2 - row)).min(8)]
}

const MAX_HITS: usize = 32;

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

    /// What the board did, as sound.
    pub fn happen(&self, h: &Happen, c: &Contest, l: &Layout) {
        let pan = |i: u8| {
            let x = l.pts[(i as usize).min(8)][0];
            ((x / l.size[0].max(1.0)) * 2.0 - 1.0) as f32 * 0.7
        };
        let ring = |at: u8, vel: f32, wait: f32| Hit::Ring {
            hz: note(at),
            vel,
            pan: pan(at),
            wait,
        };
        match *h {
            Happen::Laid { at, .. } | Happen::Slid { to: at, .. } => self.hit(ring(at, 0.8, 0.0)),
            _ => {}
        }
        match *h {
            Happen::Laid { seat, at } => {
                if c.game.variant.moving {
                    self.hit(Hit::Clack {
                        vel: 0.9,
                        pan: pan(at),
                        pale: seat == 1,
                    });
                } else {
                    // a cross is two strokes, a ring one longer one
                    let secs = if seat == 0 { 0.13 } else { 0.28 };
                    self.hit(Hit::Rub {
                        secs,
                        vel: 0.9,
                        pan: pan(at),
                    });
                    if seat == 0 {
                        self.hit(Hit::Rub {
                            secs: -0.15,
                            vel: 0.85,
                            pan: pan(at),
                        });
                    }
                }
            }
            Happen::Slid { seat, from, to } => {
                self.hit(Hit::Slide {
                    secs: 0.22,
                    pan: 0.5 * (pan(from) + pan(to)),
                });
                self.hit(Hit::Clack {
                    vel: 0.6,
                    pan: pan(to),
                    pale: seat == 1,
                });
            }
            Happen::Lifted(at) => self.hit(Hit::Knock {
                vel: 0.35,
                pitch: 2.2,
                pan: pan(at),
            }),
            Happen::Ended {
                line: Some(line), ..
            } => {
                self.hit(Hit::Cut {
                    secs: 0.36,
                    pan: pan(line[1]),
                });
                // the line's three stones ring in turn as the point runs through them
                for (k, &at) in line.iter().enumerate() {
                    self.hit(ring(at, 1.0, 0.06 + 0.12 * k as f32));
                }
            }
            Happen::Ended { line: None, .. } => {}
            Happen::Wiped => self.hit(Hit::Sweep { secs: 0.45 }),
            Happen::Sat(s) => self.hit(Hit::Knock {
                vel: 0.5,
                pitch: 0.8,
                pan: if s == 0 { -0.1 } else { 0.1 },
            }),
            Happen::Refused => self.hit(Hit::Knock {
                vel: 0.3,
                pitch: 0.55,
                pan: 0.0,
            }),
            Happen::Round(e) => self.round(e),
        }
    }

    /// The match's own moments: the count-in, a match won.
    fn round(&self, e: Event) {
        match e {
            Event::Beat(n) => {
                self.hit(Hit::Knock {
                    vel: 0.7,
                    pitch: 1.0 + 0.12 * n.min(4) as f32,
                    pan: 0.0,
                });
                // the count-in walks down to the mode's home note: A, G, F, then D for go
                let r = [1.0f32, 32.0 / 27.0, 4.0 / 3.0, 1.5][n.min(3) as usize];
                self.hit(Hit::Ring {
                    hz: 293.66 * r,
                    vel: 0.7,
                    pan: 0.0,
                    wait: 0.0,
                });
            }
            Event::Won(Outcome::Seat(_)) => {
                // the winner's knocks on the step, and the step ringing up the mode's chord, D F A D
                for k in 0..3 {
                    self.hit(Hit::Knock {
                        vel: 0.8,
                        pitch: -(1.0 + 0.25 * k as f32),
                        pan: 0.0,
                    });
                }
                for (k, r) in [1.0f32, 32.0 / 27.0, 1.5, 2.0].into_iter().enumerate() {
                    self.hit(Hit::Ring {
                        hz: 293.66 * r,
                        vel: 1.0,
                        pan: -0.3 + 0.2 * k as f32,
                        wait: 0.22 * k as f32,
                    });
                }
            }
            _ => {}
        }
    }
}

/// A rung mode of the stone: a phasor turned each sample, and its decay.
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
        let w = TAU * freq.min(0.45 * rate) / rate;
        Mode {
            re: 0.0,
            im: amp,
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

/// A band-pass for noise (a biquad with its zeros at nothing and at the top, so only its band comes through).
#[derive(Clone, Copy, Default)]
struct Reso {
    b0: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Reso {
    fn new(f: f32, q: f32, rate: f32) -> Reso {
        let w = TAU * f.min(0.45 * rate) / rate;
        let al = w.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + al;
        Reso {
            b0: al / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - al) / a0,
            ..Reso::default()
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * (x - self.x2) - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = rest(self.y1);
        self.y1 = rest(y);
        y
    }
}

/// A rub, slide, cut or sweep: noise through resonances, caught and let go by the grit.
#[derive(Clone, Copy)]
struct Grain {
    /// seconds still to sound (and before it starts, if negative wait)
    wait: f32,
    left: f32,
    secs: f32,
    vel: f32,
    pan: f32,
    /// how often the grit catches (Hz) and how much
    catch_hz: f32,
    catch: f32,
    phase: f32,
    held: f32,
    bp: [Reso; 2],
    mix: [f32; 2],
}

/// A struck sound: its modes, a click of noise, where.
#[derive(Clone, Copy)]
struct Strike {
    wait: f32,
    modes: [Mode; 4],
    click: f32,
    click_bp: Reso,
    pan: f32,
    age: f32,
    /// how long it sounds (s)
    life: f32,
}

const MAX_GRAINS: usize = 12;
const MAX_STRIKES: usize = 24;
/// The longest echo path kept, at the highest rate the echo is sized for.
const ECHO_RATE: f32 = 96_000.0;
const ECHO_SECS: f32 = 0.42;
const COMBS: [f32; 4] = [0.0297, 0.0371, 0.0411, 0.0437];
const ALLPASS: [f32; 2] = [0.005, 0.0017];
/// The early echoes: delay (s), gain, side (−1 left, 1 right): the colonnade behind the steps, the Temple
/// of Castor and Pollux, the Basilica Aemilia across the square, the Curia beyond.
const EARLY: [(f32, f32, f32); 4] = [
    (0.071, 0.34, -0.6),
    (0.146, 0.26, 0.7),
    (0.236, 0.18, 0.2),
    (0.338, 0.12, -0.3),
];

struct Echo {
    line: Vec<f32>,
    write: usize,
    combs: [Vec<f32>; 4],
    comb_at: [usize; 4],
    comb_lp: [f32; 4],
    ap: [Vec<f32>; 2],
    ap_at: [usize; 2],
    lp: f32,
}

impl Echo {
    fn new() -> Echo {
        let n = |s: f32| (s * ECHO_RATE) as usize + 2;
        Echo {
            line: vec![0.0; n(ECHO_SECS)],
            write: 0,
            combs: COMBS.map(|s| vec![0.0; n(s)]),
            comb_at: [0; 4],
            comb_lp: [0.0; 4],
            ap: ALLPASS.map(|s| vec![0.0; n(s)]),
            ap_at: [0; 2],
            lp: 0.0,
        }
    }

    /// One sample in (mono), the echoes out (stereo).
    fn run(&mut self, x: f32, rate: f32) -> [f32; 2] {
        let len = self.line.len();
        self.lp = rest(self.lp + (x - self.lp) * 0.35);
        self.line[self.write] = self.lp;
        let mut out = [0.0f32; 2];
        let mut early = 0.0;
        for &(d, g, side) in &EARLY {
            let k = ((d * rate) as usize).min(len - 1);
            let v = self.line[(self.write + len - k) % len] * g;
            early += v;
            out[0] += v * (0.5 - 0.4 * side);
            out[1] += v * (0.5 + 0.4 * side);
        }
        self.write = (self.write + 1) % len;
        // the open-air tail: short, fed by the echoes
        let mut tail = 0.0;
        for i in 0..4 {
            let n = ((COMBS[i] * rate) as usize).clamp(1, self.combs[i].len());
            let at = self.comb_at[i] % n;
            let y = self.combs[i][at];
            self.comb_lp[i] = rest(self.comb_lp[i] + (y - self.comb_lp[i]) * 0.45);
            self.combs[i][at] = rest(early * 0.5 + self.comb_lp[i] * 0.62);
            self.comb_at[i] = (at + 1) % n;
            tail += y;
        }
        for i in 0..2 {
            let n = ((ALLPASS[i] * rate) as usize).clamp(1, self.ap[i].len());
            let at = self.ap_at[i] % n;
            let b = self.ap[i][at];
            let y = b - 0.6 * tail;
            self.ap[i][at] = rest(tail + 0.6 * y);
            self.ap_at[i] = (at + 1) % n;
            tail = y;
        }
        out[0] += tail * 0.16;
        out[1] += tail * 0.16;
        out
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    grains: Vec<Grain>,
    strikes: Vec<Strike>,
    echo: Echo,
    rate: f32,
    seed: u32,
    /// the projector's claw
    claw: f32,
    claw_ring: Reso,
    whir: Reso,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            grains: Vec::with_capacity(MAX_GRAINS),
            strikes: Vec::with_capacity(MAX_STRIKES),
            echo: Echo::new(),
            rate: 0.0,
            seed: 0x1935_0C1A,
            claw: 0.0,
            claw_ring: Reso::default(),
            whir: Reso::default(),
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn grain(&mut self, g: Grain) {
        if self.grains.len() >= MAX_GRAINS {
            self.grains.swap_remove(0);
        }
        self.grains.push(g);
    }

    fn strike(&mut self, s: Strike) {
        if self.strikes.len() >= MAX_STRIKES {
            let old = (0..self.strikes.len())
                .max_by(|&a, &b| self.strikes[a].age.total_cmp(&self.strikes[b].age))
                .unwrap_or(0);
            self.strikes.swap_remove(old);
        }
        self.strikes.push(s);
    }

    #[allow(clippy::too_many_arguments)] // a rub is all of these at once
    fn rub(
        &mut self,
        wait: f32,
        secs: f32,
        vel: f32,
        pan: f32,
        f: [f32; 2],
        q: f32,
        catch_hz: f32,
        catch: f32,
    ) {
        let rate = self.rate;
        self.grain(Grain {
            wait,
            left: secs,
            secs,
            vel,
            pan,
            catch_hz,
            catch,
            phase: 0.0,
            held: 0.0,
            bp: [Reso::new(f[0], q, rate), Reso::new(f[1], q * 0.8, rate)],
            mix: [1.0, 0.6],
        });
    }

    fn take(&mut self) {
        // never wait on the main thread here: a hit held up a buffer comes in the next one
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            let wob = self.noise() * 0.06;
            match self.pending[i] {
                Hit::Rub { secs, vel, pan } => {
                    // (a negative length: the cross's second stroke, after the first)
                    let (wait, s) = if secs < 0.0 {
                        (0.19, -secs)
                    } else {
                        (0.0, secs)
                    };
                    self.rub(
                        wait,
                        s,
                        vel,
                        pan,
                        [2600.0 * (1.0 + wob), 5200.0],
                        2.2,
                        70.0,
                        0.75,
                    );
                }
                Hit::Slide { secs, pan } => {
                    self.rub(
                        0.0,
                        secs,
                        0.7,
                        pan,
                        [1500.0 * (1.0 + wob), 3400.0],
                        3.0,
                        38.0,
                        0.6,
                    );
                }
                Hit::Cut { secs, pan } => {
                    self.rub(
                        0.0,
                        secs,
                        1.0,
                        pan,
                        [3800.0 * (1.0 + wob), 7100.0],
                        9.0,
                        190.0,
                        0.9,
                    );
                }
                Hit::Sweep { secs } => {
                    self.rub(0.0, secs, 0.5, 0.0, [900.0, 2400.0], 0.8, 0.0, 0.0);
                }
                h => self.struck(h, wob),
            }
        }
        self.pending.clear();
    }

    /// A struck sound: a pebble set down, the stone ringing, a knock.
    fn struck(&mut self, h: Hit, wob: f32) {
        let rate = self.rate;
        match h {
            Hit::Clack { vel, pan, pale } => {
                let base = if pale { 3300.0 } else { 2650.0 } * (1.0 + wob);
                for (k, (wait, v)) in [(0.0f32, vel), (0.028 + 0.01 * wob.abs(), vel * 0.35)]
                    .into_iter()
                    .enumerate()
                {
                    let f = base * (1.0 + 0.04 * k as f32);
                    self.strike(Strike {
                        wait,
                        modes: [
                            Mode::new(f, 0.12 * v, 0.03, rate),
                            Mode::new(f * 1.57, 0.08 * v, 0.02, rate),
                            Mode::new(f * 2.31, 0.05 * v, 0.012, rate),
                            Mode::new(620.0, 0.05 * v, 0.03, rate),
                        ],
                        click: 0.5 * v,
                        click_bp: Reso::new(5200.0, 1.0, rate),
                        pan,
                        age: 0.0,
                        life: 0.6,
                    });
                }
            }
            Hit::Ring { hz, vel, pan, wait } => {
                // a free stone bar's partials (1, 2.76, 5.40), the low one lasting
                let f = hz * (1.0 + 0.004 * wob);
                self.strike(Strike {
                    wait,
                    modes: [
                        Mode::new(f, 0.05 * vel, 0.55, rate),
                        Mode::new(f * 2.756, 0.022 * vel, 0.2, rate),
                        Mode::new(f * 5.404, 0.01 * vel, 0.07, rate),
                        Mode::new(f * 2.0, 0.008 * vel, 0.3, rate),
                    ],
                    click: 0.0,
                    click_bp: Reso::new(2400.0, 1.2, rate),
                    pan,
                    age: 0.0,
                    life: 1.8,
                });
            }
            Hit::Knock { vel, pitch, pan } => {
                // (a negative pitch: one of the winner's knocks, spaced after the others)
                let (wait, p) = if pitch < 0.0 {
                    (0.22 * (-pitch - 1.0) / 0.25, -pitch)
                } else {
                    (0.0, pitch)
                };
                let f = 430.0 * p;
                self.strike(Strike {
                    wait,
                    modes: [
                        Mode::new(f, 0.16 * vel, 0.05, rate),
                        Mode::new(f * 2.7, 0.07 * vel, 0.025, rate),
                        Mode::new(f * 5.1, 0.04 * vel, 0.012, rate),
                        Mode::new(f * 0.5, 0.05 * vel, 0.06, rate),
                    ],
                    click: 0.25 * vel,
                    click_bp: Reso::new(2400.0, 1.2, rate),
                    pan,
                    age: 0.0,
                    life: 0.6,
                });
            }
            _ => {}
        }
    }

    fn grains(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        for i in 0..self.grains.len() {
            let n = self.noise();
            let j = self.noise();
            let g = &mut self.grains[i];
            if g.wait > 0.0 {
                g.wait -= dt;
                continue;
            }
            g.left -= dt;
            if g.left <= 0.0 {
                continue;
            }
            let u = 1.0 - g.left / g.secs.max(1e-3);
            // swells in and dies away as a hand's stroke does
            let env = (u * 8.0).min(1.0) * (1.0 - u).powf(0.7) * g.vel;
            // the grit: it catches (quiet) and lets go (a burst), irregularly
            g.phase += g.catch_hz * dt * (1.0 + 0.6 * j);
            if g.phase >= 1.0 {
                g.phase -= 1.0;
                g.held = 1.0;
            }
            g.held = rest(g.held * (1.0 - 60.0 * dt).max(0.0));
            let grit = 1.0 - g.catch + g.catch * g.held * 2.0;
            let x = n * env * grit;
            let y = g.bp[0].run(x) * g.mix[0] + g.bp[1].run(x) * g.mix[1];
            out[0] += y * (0.5 - 0.4 * g.pan) * 0.9;
            out[1] += y * (0.5 + 0.4 * g.pan) * 0.9;
        }
        self.grains.retain(|g| g.left > -0.05);
        out
    }

    fn strikes(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        for i in 0..self.strikes.len() {
            let n = self.noise();
            let s = &mut self.strikes[i];
            if s.wait > 0.0 {
                s.wait -= dt;
                continue;
            }
            s.age += dt;
            let mut y: f32 = s.modes.iter_mut().map(|m| m.tick()).sum();
            if s.click > 1e-4 {
                y += s.click_bp.run(n * s.click);
                s.click = rest(s.click * 0.92);
            }
            out[0] += y * (0.5 - 0.4 * s.pan);
            out[1] += y * (0.5 + 0.4 * s.pan);
        }
        self.strikes.retain(|s| s.age < s.life);
        out
    }

    /// The projector: the claw pulling the film down sixteen times a second, the shutter's whir.
    fn projector(&mut self, dt: f32) -> f32 {
        let n = self.noise();
        self.claw += 16.0 * dt;
        let mut x = n * 0.004;
        if self.claw >= 1.0 {
            self.claw -= 1.0;
            x += 0.05;
        }
        self.claw_ring.run(x) * 0.12 + self.whir.run(n * 0.02) * 0.02
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.set_rate(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.set_rate(rate as f32);
        }
        self.take();
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate.max(1.0);
        for f in 0..frames {
            let a = self.grains(dt);
            let b = self.strikes(dt);
            let dry = [a[0] + b[0], a[1] + b[1]];
            let proj = self.projector(dt);
            let wet = self.echo.run(0.5 * (dry[0] + dry[1]), self.rate);
            let o = [dry[0] + wet[0] + proj, dry[1] + wet[1] + proj];
            // Brought up to about -16 LUFS, then held under full scale by a gentle soft clip.
            let o = [soft(o[0] * LOUD), soft(o[1] * LOUD)];
            if channels >= 2 {
                out[f * channels] = o[0];
                out[f * channels + 1] = o[1];
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (o[0] + o[1]);
            }
        }
    }
}

impl Voice {
    fn set_rate(&mut self, rate: f32) {
        self.rate = rate.max(8000.0);
        self.claw_ring = Reso::new(1800.0, 4.0, self.rate);
        self.whir = Reso::new(240.0, 2.0, self.rate);
    }
}

/// The whole mix's gain, to about -16 LUFS for a played minute.
const LOUD: f32 = 2.0;

/// A soft clip that leaves quiet sound alone and bends only the loudest toward ±1.
fn soft(x: f32) -> f32 {
    x / (1.0 + x * x).sqrt()
}
