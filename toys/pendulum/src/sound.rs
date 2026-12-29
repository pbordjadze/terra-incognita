//! The sound, as Paris's Studio d'Essai made its first noise studies in 1948: on discs. What the hall
//! gives (the bob's rush of air as it passes, wooden pegs knocked and landing on stone, the stone floor
//! grinding when it is turned) goes onto a shellac disc whose groove is closed on itself, so each knock
//! comes round again with every turn of the disc (78 a minute) a little duller, and the knocks of a round
//! pile up into the rhythm of the ring going down. A peg's knock is played at one of a few fixed speeds,
//! as the studio's turntables changed speed by fixed ratios, so the ring is a scale. The whole is heard as
//! the disc plays it back: its band, its hiss and crackle, the swish of each turn, and the dome's long
//! stone ring around everything. The needle lifts when the ring is down and drops when it stands again.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Ear, Noise, Svf};
use toy_kit::Synth;

/// What the sim tells the sound.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A peg knocked: its speed ratio on the turntable, how hard, where (-1 left, 1 right).
    Knock {
        ratio: f32,
        vel: f32,
        pan: f32,
    },
    /// A peg landing on the stone.
    Land {
        vel: f32,
        pan: f32,
    },
    /// The needle lifted (the ring down) or dropped (it stands again).
    Lift,
    Drop,
    /// The bob went between pegs: its stylus scraping through the sand.
    Scrape {
        pan: f32,
    },
    /// A finger came down on the glass: a fingernail's tick on the marble.
    Tick {
        pan: f32,
    },
}

const MAX_HITS: usize = 48;

/// One turn of a 78 rpm disc, in samples.
fn groove_len(rate: f32) -> usize {
    ((rate.min(MOST_RATE) * 60.0 / 78.0) as usize).max(16)
}

/// The turntable's fixed speeds a knock is played at: the ring's scale.
pub const RATIOS: [f32; 6] = [1.0, 1.125, 1.25, 1.5, 1.6875, 2.0];

#[derive(Default)]
pub struct Ears {
    hits: Mutex<Vec<Hit>>,
    /// the bob's speed along its swing, -1..1, and where it is across the screen, -1..1
    pub speed: Ear,
    pub pan: Ear,
    /// how fast the floor is being turned by hand or phone (radians a second)
    pub turn: Ear,
}

impl Ears {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32) -> Partial {
        let w = TAU * freq.min(rate * 0.45) / rate;
        Partial {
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

/// A knocked or landing peg: a few modes of a small block of wood, and the strike's click.
#[derive(Clone, Copy, Default)]
struct Wood {
    parts: [Partial; 4],
    pan: f32,
    click: f32,
    age: f32,
}

const MAX_WOOD: usize = 12;

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn new(f: f32, rate: f32, high: bool) -> Biquad {
        let w = TAU * f / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        let b = if high {
            [(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0]
        } else {
            [(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0]
        };
        Biquad {
            b: [b[0] / a0, b[1] / a0, b[2] / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// The dome: four combs in parallel and two all-passes after (Schroeder's way), long and stony.
struct Dome {
    combs: Vec<(Vec<f32>, usize, f32)>,
    passes: Vec<(Vec<f32>, usize)>,
}

const COMBS: [f32; 4] = [1687.0, 1931.0, 2251.0, 2617.0];
const PASSES: [f32; 2] = [347.0, 113.0];

/// The fastest rate the sound makes room for in `new` (a faster one is played with the room it has).
const MOST_RATE: f32 = 192_000.0;

fn delay(n: f32, rate: f32) -> usize {
    ((n * rate.min(MOST_RATE) / 44100.0) as usize).max(8)
}

impl Dome {
    /// Room for the fastest rate, so a rate moved later never asks the heap.
    fn new() -> Dome {
        Dome {
            combs: COMBS
                .iter()
                .map(|&n| (Vec::with_capacity(delay(n, MOST_RATE)), 0, 0.0))
                .collect(),
            passes: PASSES
                .iter()
                .map(|&n| (Vec::with_capacity(delay(n, MOST_RATE)), 0))
                .collect(),
        }
    }
    /// Silenced and sized for `rate`, in the room made in `new`.
    fn tune(&mut self, rate: f32) {
        for ((buf, i, lp), n) in self.combs.iter_mut().zip(COMBS) {
            buf.clear();
            buf.resize(delay(n, rate), 0.0);
            (*i, *lp) = (0, 0.0);
        }
        for ((buf, i), n) in self.passes.iter_mut().zip(PASSES) {
            buf.clear();
            buf.resize(delay(n, rate), 0.0);
            *i = 0;
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> [f32; 2] {
        let mut l = 0.0;
        let mut r = 0.0;
        for (k, (buf, i, lp)) in self.combs.iter_mut().enumerate() {
            let y = buf[*i];
            // stone keeps the lows longest
            *lp = rest(*lp + (y - *lp) * 0.35);
            buf[*i] = rest(x + *lp * 0.86);
            *i = (*i + 1) % buf.len();
            if k % 2 == 0 {
                l += y;
            } else {
                r += y;
            }
        }
        let mut m = [l * 0.5, r * 0.5];
        for (buf, i) in self.passes.iter_mut() {
            for c in m.iter_mut() {
                let y = buf[*i];
                let v = rest(*c + y * 0.5);
                buf[*i] = v;
                *c = y - v * 0.5;
            }
            *i = (*i + 1) % buf.len();
        }
        m
    }
}

/// Everything the rate decides: its room made once in `new`, for the fastest rate, and sized in `tune`.
struct Built {
    rate: f32,
    /// the closed groove: one turn of a 78 rpm disc
    groove: Vec<[f32; 2]>,
    at: usize,
    dull: [f32; 2],
    dome: Dome,
    band: [[Biquad; 2]; 2],
}

pub struct Sound {
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    wood: Vec<Wood>,
    built: Built,
    noise: Noise,
    air: Svf,
    grind: Svf,
    crackle: f32,
    turn_phase: f32,
    /// the needle lifted off the disc: the groove's hold falls away
    lifted: bool,
    drop_click: f32,
    level: [f32; 3],
    /// The sand under a scrape: its band and its loudness, falling away, and where.
    sand: Svf,
    scrape: f32,
    scrape_pan: f32,
    /// The rest of the hall held down under a knock, so the knock stands out of it.
    duck: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            wood: Vec::with_capacity(MAX_WOOD),
            built: Built {
                rate: 0.0,
                groove: Vec::with_capacity(groove_len(MOST_RATE)),
                at: 0,
                dull: [0.0; 2],
                dome: Dome::new(),
                band: [[Biquad::default(); 2]; 2],
            },
            noise: Noise::new(0x0F0C_A017),
            air: Svf::default(),
            grind: Svf::default(),
            crackle: 0.0,
            turn_phase: 0.0,
            lifted: false,
            drop_click: 0.0,
            level: [0.0; 3],
            sand: Svf::default(),
            scrape: 0.0,
            scrape_pan: 0.0,
            duck: 0.0,
        }
    }

    /// Everything the rate decides, sized for `rate` in the room made in `new`.
    fn tune(&mut self, rate: f32) {
        let b = &mut self.built;
        if b.rate == rate {
            return;
        }
        b.rate = rate;
        b.groove.clear();
        b.groove.resize(groove_len(rate), [0.0; 2]);
        (b.at, b.dull) = (0, [0.0; 2]);
        b.dome.tune(rate);
        b.band = [[
            Biquad::new(110.0, rate, true),
            Biquad::new(4200.0, rate, false),
        ]; 2];
        self.wood.clear();
    }

    fn wood(&mut self, f: f32, vel: f32, pan: f32, land: bool) {
        let rate = self.built.rate;
        if rate <= 0.0 {
            return;
        }
        let vel = vel.clamp(0.05, 1.0);
        // a small block of beech: its modes, short and dry; on the stone, lower and with more thud
        let modes: [(f32, f32, f32); 4] = if land {
            [
                (1.0, 1.0, 0.09),
                (1.7, 0.5, 0.05),
                (2.9, 0.3, 0.03),
                (4.6, 0.15, 0.02),
            ]
        } else {
            [
                (1.0, 1.0, 0.16),
                (2.57, 0.55, 0.08),
                (4.1, 0.3, 0.05),
                (6.3, 0.15, 0.03),
            ]
        };
        let mut parts = [Partial::default(); 4];
        for (p, (m, a, tau)) in parts.iter_mut().zip(modes) {
            *p = Partial::new(f * m, a * vel * if land { 0.45 } else { 0.8 }, tau, rate);
        }
        if self.wood.len() >= MAX_WOOD {
            let old = (0..self.wood.len())
                .max_by(|&a, &b| self.wood[a].age.total_cmp(&self.wood[b].age))
                .unwrap_or(0);
            self.wood.swap_remove(old);
        }
        self.wood.push(Wood {
            parts,
            pan,
            click: if land { 0.3 } else { 0.9 } * vel,
            age: 0.0,
        });
    }

    fn take(&mut self) {
        if let Ok(mut v) = self.ears.hits.try_lock() {
            self.pending.append(&mut v);
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Knock { ratio, vel, pan } => {
                    // the knock, and under it the peg's body, an octave down
                    self.wood(392.0 * ratio, vel.max(0.6), pan, false);
                    self.wood(196.0 * ratio, vel.max(0.6) * 0.6, pan, true);
                    self.duck = 1.0;
                }
                Hit::Scrape { pan } => {
                    self.scrape = 1.0;
                    self.scrape_pan = pan;
                }
                Hit::Tick { pan } => self.wood(1320.0, 0.15, pan, false),
                Hit::Land { vel, pan } => self.wood(165.0, vel * 0.8, pan, true),
                Hit::Lift => {
                    self.lifted = true;
                    self.drop_click = 0.05;
                }
                Hit::Drop => {
                    self.lifted = false;
                    self.drop_click = 0.09;
                }
            }
        }
        self.pending.clear();
    }

    fn frame(&mut self) -> [f32; 2] {
        let speed = self.ears.speed.get().clamp(-1.0, 1.0);
        let pan = self.ears.pan.get().clamp(-1.0, 1.0);
        let turn = self.ears.turn.get().abs().min(4.0);
        let rate = self.built.rate;
        // levels glide, so nothing steps
        let g = 1.0 - (-1.0 / (0.03 * rate)).exp();
        let want = [
            speed * speed,
            turn.min(2.0) * 0.5,
            if self.lifted { 0.0 } else { 1.0 },
        ];
        for (l, w) in self.level.iter_mut().zip(want) {
            *l = rest(*l + (w - *l) * g);
        }
        let n = self.noise.white();
        // the bob's rush of air, higher as it goes faster
        let air = self
            .air
            .tick(n, 180.0 + 520.0 * speed.abs(), 0.9, rate)
            .band;
        // under a knock the air and the stone are held down for a moment
        self.duck = rest(self.duck * (1.0 - 1.0 / (0.12 * rate)));
        let under = 1.0 - 0.75 * self.duck;
        let air = air * self.level[0] * 0.22 * under;
        // the floor turned: stone grinding on its bearing
        let grind = self
            .grind
            .tick(self.noise.white(), 90.0 + 60.0 * turn, 0.5, rate)
            .band;
        let grind = grind * self.level[1] * 0.30 * under;
        // the stylus through the sand: a bright hiss, quick in, falling away
        self.scrape = rest(self.scrape * (1.0 - 1.0 / (0.07 * rate)));
        let sand = self.sand.tick(n, 2600.0, 0.7, rate).band * self.scrape * 0.5;
        // the wood
        let sp = self.scrape_pan;
        let mut l = air * (0.5 - 0.4 * pan) + grind * 0.5 + sand * (0.5 - 0.4 * sp);
        let mut r = air * (0.5 + 0.4 * pan) + grind * 0.5 + sand * (0.5 + 0.4 * sp);
        let mut dry = 0.0;
        let dt = 1.0 / rate;
        for w in self.wood.iter_mut() {
            let mut s: f32 = w.parts.iter_mut().map(|p| p.tick()).sum();
            s += n * w.click;
            w.click = rest(w.click * 0.93);
            w.age += dt;
            l += s * (0.55 - 0.4 * w.pan);
            r += s * (0.55 + 0.4 * w.pan);
            dry += s;
        }
        self.wood.retain(|w| w.age < 1.2);
        let needle = self.level[2];
        let b = &mut self.built;
        // the closed groove: what was cut a turn ago comes round again, duller, while the needle is down
        let hold = 0.80 * needle;
        let len = b.groove.len();
        let back = b.groove[b.at];
        for c in 0..2 {
            b.dull[c] = rest(b.dull[c] + (back[c] - b.dull[c]) * 0.45);
        }
        b.groove[b.at] = [
            rest(b.dull[0] * hold + dry * 0.35),
            rest(b.dull[1] * hold + dry * 0.35),
        ];
        b.at = (b.at + 1) % len;
        let lp = [l + back[0] * 0.45 * under, r + back[1] * 0.45 * under];
        let wet = b.dome.run((lp[0] + lp[1]) * 0.5);
        // the disc's own surface: hiss, a crackle now and then, and the swish of each turn
        self.turn_phase = (self.turn_phase + 1.3 / rate).fract();
        let swish = 0.5 + 0.5 * (TAU * self.turn_phase).sin();
        self.crackle = rest(self.crackle * 0.86);
        if self.noise.uniform() > 0.99992 {
            self.crackle = 0.18 * self.noise.uniform();
        }
        let surface = n * (0.004 + 0.003 * swish) + self.crackle * n.signum();
        self.drop_click = rest(self.drop_click * 0.997);
        let click = self.drop_click * self.noise.white();
        let mut out = [0.0; 2];
        for c in 0..2 {
            let x = (lp[c] + wet[c] * 0.22) * 3.4 + surface + click;
            let hp = b.band[c][0].run(x);
            let y = b.band[c][1].run(hp);
            out[c] = y / (1.0 + y.abs());
        }
        out
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        self.tune(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if !rate.is_finite() || rate < 1000.0 {
            out.fill(0.0);
            return;
        }
        if self.built.rate != rate as f32 {
            // a toy played alone may be told its rate only here: retuned in the room made in `new`
            self.tune(rate as f32);
        }
        self.take();
        let ch = channels.max(1);
        for f in out.chunks_mut(ch) {
            let o = self.frame();
            if ch >= 2 {
                f[0] = o[0];
                f[1] = o[1];
                for x in f.iter_mut().skip(2) {
                    *x = 0.0;
                }
            } else {
                f[0] = 0.5 * (o[0] + o[1]);
            }
        }
    }
}
