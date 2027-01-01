//! The sound of the board, made live from its physics: each strike the board hears (`board::Hit`) is struck
//! again here at its strength. The striker's crack on a carromman (a hard disc on a wooden one: a few high
//! modes ringing for a few milliseconds), the lighter click of carromman on carromman, the thud of a disc on
//! the rubber cushion with the plywood board's low thrum under it, the flick of a fingernail on the striker,
//! a carromman dropping into the pocket's net (a soft knock, the net's rustle, and a click on the carrommen
//! already in it), and the hiss of the powder under everything that slides. Over it, the club's radio
//! (`music.rs`). Nothing is a recording.

use crate::music::Band;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the audio thread is told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A disc on a disc (`striker` if one was the striker), closing at `speed` m/s, `x` across (-1..1).
    Knock {
        speed: f32,
        striker: bool,
        x: f32,
    },
    Cushion {
        speed: f32,
        x: f32,
    },
    Flick {
        power: f32,
        x: f32,
    },
    /// Into a pocket's net, which already holds `inside` carrommen.
    Drop {
        speed: f32,
        x: f32,
        inside: u32,
    },
    /// Music: one of yours pocketed (the run so far), the queen in, covered, a due, a board or game won,
    /// a turn come round to a finger.
    Pocketed(u32),
    Queen,
    Covered,
    Due,
    Board,
    Game,
    Turn,
    /// A board's break flicked: the radio strikes up.
    Opening,
    /// A won board's points counted in, the `n`th: a coin set down on the tally and a note climbing.
    Count(u32),
}

const MOST_CUES: usize = 96;

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    /// How much is sliding (the sum of speeds, m/s), for the powder's hiss.
    slide: f32,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Shared {
            cues: Vec::with_capacity(MOST_CUES),
            slide: 0.0,
        })))
    }
}

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < MOST_CUES {
                s.cues.push(c);
            }
        }
    }

    pub fn slide(&self, v: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.slide = if v.is_finite() {
                v.clamp(0.0, 20.0)
            } else {
                0.0
            };
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One ringing mode: a phasor turned each sample, and its decay.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    k: f32,
}

impl Mode {
    fn new(f: f32, amp: f32, tau: f32, rate: f32) -> Mode {
        let w = TAU * f.min(rate * 0.45) / rate;
        Mode {
            re: 0.0,
            im: amp,
            c: w.cos(),
            s: w.sin(),
            k: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.k);
        self.im = rest((self.re * self.s + self.im * self.c) * self.k);
        self.re = re;
        self.im
    }
}

/// A struck thing: its modes, a burst of noise through a band, where it sits, and a wait before it starts.
#[derive(Clone, Copy, Default)]
struct Knock {
    modes: [Mode; 5],
    burst: f32,
    burst_k: f32,
    band: f32,
    q: f32,
    pan: f32,
    wait: u32,
    on: bool,
    svf: Svf,
}

const KNOCKS: usize = 40;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    cues: Vec<Cue>,
    knocks: [Knock; KNOCKS],
    band: Band,
    noise: Noise,
    hiss: Svf,
    rumble: OnePole,
    slide: f32,
    slide_now: f32,
    rate: f32,
    seed: u32,
    run: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            cues: Vec::with_capacity(MOST_CUES),
            knocks: [Knock::default(); KNOCKS],
            band: Band::new(),
            noise: Noise::new(0xCA_7703),
            hiss: Svf::default(),
            rumble: OnePole::default(),
            slide: 0.0,
            slide_now: 0.0,
            rate: 0.0,
            seed: 0x1234_5677,
            run: 0,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn slot(&mut self) -> usize {
        self.knocks.iter().position(|k| !k.on).unwrap_or_else(|| {
            // the quietest gives way
            let mut best = 0;
            let mut least = f32::MAX;
            for (i, k) in self.knocks.iter().enumerate() {
                let e = k.modes[0].im.abs() + k.modes[0].re.abs() + k.burst;
                if e < least {
                    least = e;
                    best = i;
                }
            }
            best
        })
    }

    /// Strikes modes (freq, amp, decay) with a noise burst (amp, decay, its band and q), at `x`.
    fn strike(
        &mut self,
        modes: &[(f32, f32, f32)],
        burst: (f32, f32, f32, f32),
        x: f32,
        wait: f32,
    ) {
        let rate = self.rate;
        let i = self.slot();
        let mut k = Knock {
            burst: burst.0,
            burst_k: (-1.0 / (burst.1 * rate)).exp(),
            band: burst.2,
            q: burst.3,
            pan: x.clamp(-1.0, 1.0) * 0.6,
            wait: (wait * rate) as u32,
            on: true,
            ..Knock::default()
        };
        for (j, &(f, a, tau)) in modes.iter().take(5).enumerate() {
            // each carromman a little different
            let detune = 1.0 + (self.rnd() - 0.5) * 0.06;
            k.modes[j] = Mode::new(f * detune, a, tau, rate);
        }
        self.knocks[i] = k;
    }

    fn take(&mut self) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        self.cues.clear();
        self.cues.append(&mut s.cues);
        self.slide = s.slide;
        drop(s);
        for i in 0..self.cues.len() {
            let c = self.cues[i];
            self.play(c);
        }
    }

    fn play(&mut self, c: Cue) {
        match c {
            Cue::Knock { speed, striker, x } => {
                let a = (speed / 3.0).clamp(0.0, 1.2).powf(0.8);
                if a < 0.01 {
                    return;
                }
                if striker {
                    self.strike(
                        &[
                            (2350.0, a, 0.022),
                            (3620.0, a * 0.7, 0.016),
                            (5480.0, a * 0.45, 0.01),
                            (7900.0, a * 0.25, 0.006),
                        ],
                        (a * 0.9, 0.0018, 4200.0, 1.2),
                        x,
                        0.0,
                    );
                } else {
                    self.strike(
                        &[
                            (3300.0, a * 0.8, 0.014),
                            (4870.0, a * 0.55, 0.01),
                            (6650.0, a * 0.3, 0.007),
                        ],
                        (a * 0.5, 0.0012, 5200.0, 1.4),
                        x,
                        0.0,
                    );
                }
            }
            Cue::Cushion { speed, x } => {
                let a = (speed / 3.0).clamp(0.0, 1.2);
                if a < 0.01 {
                    return;
                }
                // the rubber's thock and the board's plywood thrumming under it
                self.strike(
                    &[
                        (92.0, a * 0.9, 0.16),
                        (148.0, a * 0.6, 0.12),
                        (231.0, a * 0.4, 0.08),
                        (610.0, a * 0.5, 0.012),
                    ],
                    (a * 0.5, 0.004, 900.0, 0.8),
                    x,
                    0.0,
                );
            }
            Cue::Flick { power, x } => {
                let a = 0.3 + 0.7 * power.clamp(0.0, 1.0);
                self.strike(
                    &[
                        (1850.0, a * 0.5, 0.008),
                        (2900.0, a * 0.4, 0.005),
                        (120.0, a * 0.5, 0.06),
                    ],
                    (a, 0.003, 2600.0, 1.0),
                    x,
                    0.0,
                );
            }
            Cue::Drop { speed, x, inside } => {
                let a = 0.4 + (speed / 2.0).clamp(0.0, 0.6);
                // the knock on the pocket's lip, the net's rustle
                self.strike(
                    &[(185.0, a * 0.6, 0.05), (420.0, a * 0.3, 0.03)],
                    (a * 0.6, 0.05, 1800.0, 0.6),
                    x,
                    0.0,
                );
                // and on what is already in it
                for k in 0..inside.min(3) {
                    let w = 0.06 + 0.05 * k as f32 + self.rnd() * 0.03;
                    let b = a * (0.5 - 0.12 * k as f32);
                    self.strike(
                        &[(3600.0, b, 0.01), (5200.0, b * 0.5, 0.007)],
                        (b * 0.3, 0.001, 5000.0, 1.4),
                        x,
                        w,
                    );
                }
            }
            Cue::Pocketed(run) => {
                self.run = run;
                self.band.pocket(run)
            }
            Cue::Queen => self.band.queen(),
            Cue::Covered => self.band.covered(),
            Cue::Due => self.band.due(),
            Cue::Board => self.band.board(false),
            Cue::Game => self.band.board(true),
            Cue::Turn => self.band.turn(),
            Cue::Count(n) => self.band.count(n),
            Cue::Opening => self.band.opening(),
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        self.band.set_rate(self.rate);
        for k in self.knocks.iter_mut() {
            k.on = false;
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            self.prepare(rate);
        }
        self.take();
        let ch = channels.max(1);
        let sr = self.rate;
        for frame in out.chunks_mut(ch) {
            let mut l = 0.0;
            let mut r = 0.0;
            for k in self.knocks.iter_mut() {
                if !k.on {
                    continue;
                }
                if k.wait > 0 {
                    k.wait -= 1;
                    continue;
                }
                let mut s = 0.0;
                for m in k.modes.iter_mut() {
                    s += m.tick();
                }
                let n = self.noise.white() * k.burst;
                k.burst = rest(k.burst * k.burst_k);
                s += k.svf.tick(n, k.band, k.q, sr).band;
                let (pl, pr) = pan(k.pan);
                l += s * pl;
                r += s * pr;
                if k.burst == 0.0 && k.modes.iter().all(|m| m.re == 0.0 && m.im == 0.0) {
                    k.on = false;
                }
            }
            // the powder's hiss, as loud as what slides, and the board's low rumble with it
            let g = 1.0 - (-1.0 / (0.03 * sr)).exp();
            self.slide_now = rest(self.slide_now + (self.slide - self.slide_now) * g);
            let lvl = (self.slide_now / 4.0).min(1.0).sqrt();
            let w = self.noise.white();
            let hiss = self.hiss.tick(w, 2600.0, 0.7, sr).band * lvl * 0.12;
            let rumble = self.rumble.low(w, 140.0, sr) * lvl * 0.5;
            let m = self.band.tick();
            let mono = hiss + rumble;
            let (ll, rr) = ((l + mono + m * 1.5) * 0.42, (r + mono + m * 1.5) * 0.42);
            toy_kit::voice::put(frame, ll.tanh() * 0.93, rr.tanh() * 0.93);
        }
    }
}
