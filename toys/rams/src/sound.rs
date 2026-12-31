//! The sound, made as an animated film's effects are made on a Foley stage, then played into the valley.
//! A Foley artist walks the rams: their hooves are coconut halves knocked on a tray of gravel, the clash
//! two blocks of seasoned hardwood struck together hard (a hollow crack with a thud of body behind it),
//! the scree a handful of pebbles let fall down a board, a snort a breath through cupped hands. Then the
//! valley: what's loud enough comes back off its walls, the near one about a second later and the far
//! slope of Ram Mountain three, each time duller and quieter, as a crack does across a mile of air. Under
//! it all the wind over the ledge and the river far below. Everything a finger does is heard at once:
//! the hooves backing, the snort as the ram goes up, the charge's hooves quickening, the crack.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// The horns: how hard (0..1), where, and whether the valley sends it back.
    Clash {
        hard: f32,
        pan: f32,
        echo: bool,
    },
    Hoof {
        hard: f32,
        pan: f32,
    },
    Scree {
        amount: f32,
        pan: f32,
    },
    Fall {
        pan: f32,
    },
    Snort {
        pan: f32,
    },
    /// A beat of the count-in: both stamp; `go` the last, harder.
    Stamp {
        go: bool,
    },
    Won,
}

const MAX_HITS: usize = 64;

struct Shared {
    hits: [Option<Hit>; MAX_HITS],
    n: usize,
    held: [bool; 2],
    speed: [f32; 2],
    playing: bool,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            hits: [None; MAX_HITS],
            n: 0,
            held: [false; 2],
            speed: [0.0; 2],
            playing: false,
        }
    }
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.n < MAX_HITS {
                let n = s.n;
                s.hits[n] = Some(h);
                s.n += 1;
            }
        }
    }

    pub fn set(&self, held: [bool; 2], speed: [f32; 2], playing: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.held = held;
            s.speed = speed;
            s.playing = playing;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone(), 48_000.0))
    }
}

/// A ringing mode: a phasor turned each sample, decaying.
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Mode {
    fn strike(&mut self, freq: f32, amp: f32, tau: f32, rate: f32) {
        let w = TAU * freq.min(rate * 0.45) / rate;
        self.re = 0.0;
        self.im = amp;
        self.cos = w.cos();
        self.sin = w.sin();
        self.decay = (-1.0 / (tau.max(1e-4) * rate)).exp();
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// A struck thing: a few modes, a burst of noise through a filter, where it sits, how much goes to the
/// valley.
#[derive(Clone, Copy, Default)]
struct Knock {
    modes: [Mode; 5],
    /// noise burst: level, its decay per sample, the filter's centre and q
    noise: f32,
    noise_decay: f32,
    centre: f32,
    q: f32,
    bp: Svf,
    /// a thud's pitch falling: its phase, freq, the freq's fall per sample, level and decay
    thud_ph: f32,
    thud_hz: f32,
    thud_fall: f32,
    thud: f32,
    thud_decay: f32,
    /// grains: a crunch of gravel or pebbles, a click now and then for `grain_left` samples
    grain_left: f32,
    grain_rate: f32,
    grain_amp: f32,
    pan: f32,
    send: f32,
}

impl Knock {
    fn sounding(&self) -> bool {
        self.noise > 1e-4
            || self.thud > 1e-4
            || self.grain_left > 0.0
            || self.modes.iter().any(|m| m.im.abs() + m.re.abs() > 1e-5)
    }

    fn tick(&mut self, noise: &mut Noise, rate: f32) -> f32 {
        let mut x = 0.0;
        for m in &mut self.modes {
            x += m.tick();
        }
        if self.noise > 1e-5 {
            let n = noise.white() * self.noise;
            self.noise = rest(self.noise * self.noise_decay);
            x += self.bp.tick(n, self.centre, self.q, rate).band;
        } else {
            self.noise = 0.0;
        }
        if self.grain_left > 0.0 {
            self.grain_left -= 1.0;
            if noise.uniform() < self.grain_rate / rate {
                // a pebble or a grain of gravel: a tiny struck click through the same filter
                self.noise = self.noise.max(self.grain_amp * (0.3 + noise.uniform()));
                self.noise_decay = (-1.0 / (0.002 * rate)).exp();
            }
        }
        if self.thud > 1e-5 {
            self.thud_ph = (self.thud_ph + self.thud_hz / rate).fract();
            self.thud_hz = (self.thud_hz * self.thud_fall).max(30.0);
            x += (self.thud_ph * TAU).sin() * self.thud;
            self.thud = rest(self.thud * self.thud_decay);
        } else {
            self.thud = 0.0;
        }
        x
    }
}

/// The valley's walls: one delay line, read at the near wall and the far slope, each return duller.
struct Valley {
    line: Vec<f32>,
    at: usize,
    lp: [OnePole; 3],
    rate: f32,
}

/// The returns: seconds later, how loud, how dull (the low-pass's corner, Hz).
const WALLS: [(f32, f32, f32); 3] = [(0.95, 0.42, 2600.0), (2.9, 0.26, 1200.0), (4.4, 0.1, 700.0)];

impl Valley {
    fn new(rate: f32) -> Valley {
        let n = ((WALLS[2].0 + 0.2) * rate) as usize + 1;
        Valley {
            line: vec![0.0; n],
            at: 0,
            lp: [OnePole::default(); 3],
            rate,
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let n = self.line.len();
        self.line[self.at] = x;
        let mut out = 0.0;
        for (k, &(sec, amp, hz)) in WALLS.iter().enumerate() {
            let back = (sec * self.rate) as usize % n;
            // a wall isn't a mirror: the return is smeared over a few metres of rock
            let a = self.line[(self.at + n - back) % n];
            let b = self.line[(self.at + n - back - (0.011 * self.rate) as usize % n) % n];
            let c = self.line[(self.at + n - back - (0.027 * self.rate) as usize % n) % n];
            let y = (a * 0.5 + b * 0.3 + c * 0.2) * amp;
            out += rest(self.lp[k].low(y, hz, self.rate));
        }
        self.at = (self.at + 1) % n;
        out
    }
}

/// How many knocks sound at once.
const VOICES: usize = 16;
/// The whole mix, into the limiter, to about -16 LUFS.
const GAIN: f32 = 9.8;
/// The limiter's ceiling (about -1.5 dBFS, so a peak between the samples stays under -1) and how fast it
/// lets go (s).
const CEILING: f32 = 0.74;
const RELEASE: f32 = 0.12;
/// How far ahead the limiter hears (samples, at most): about 2 ms, so it turns down before a crack.
const AHEAD: usize = 128;

/// A peak limiter that hears a little ahead, as a mastering limiter does: the mix is delayed by about two
/// milliseconds while the gain is eased down to meet a coming peak, so the crack's front isn't squared off
/// (a squared front overshoots between the samples), and comes back slowly after it.
#[derive(Clone, Copy)]
struct Limiter {
    gain: f32,
    /// the delay line (left, right), where it writes, and how long it is at this rate
    line: [[f32; 2]; AHEAD],
    at: usize,
    len: usize,
    /// the loudest peak within the line, and how many samples it has left in it
    hold: f32,
    left: usize,
}

impl Limiter {
    fn new(rate: f32) -> Limiter {
        Limiter {
            gain: 1.0,
            line: [[0.0; 2]; AHEAD],
            at: 0,
            len: ((rate * 0.002) as usize).clamp(8, AHEAD),
            hold: 0.0,
            left: 0,
        }
    }

    #[inline]
    fn tick(&mut self, l: f32, r: f32, rate: f32) -> (f32, f32) {
        let (l, r) = (toy_kit::voice::settled(l), toy_kit::voice::settled(r));
        let peak = l.abs().max(r.abs());
        if peak >= self.hold || self.left == 0 {
            self.hold = peak;
            self.left = self.len;
        } else {
            self.left -= 1;
        }
        let want = if self.hold * self.gain > CEILING || self.hold > CEILING {
            (CEILING / self.hold.max(1e-6)).min(1.0)
        } else {
            1.0
        };
        if want < self.gain {
            // down within the line's length, so the gain has met the peak by the time it comes out
            let k = 1.0 - (-4.0 / self.len as f32).exp();
            self.gain += (want - self.gain) * k;
        } else {
            let back = 1.0 - (-1.0 / (RELEASE * rate.max(1000.0))).exp();
            self.gain = rest(self.gain + (want - self.gain) * back).min(1.0);
        }
        let out = self.line[self.at];
        self.line[self.at] = [l, r];
        self.at = (self.at + 1) % self.len;
        let g = self.gain;
        (
            (out[0] * g).clamp(-CEILING, CEILING),
            (out[1] * g).clamp(-CEILING, CEILING),
        )
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    rate: f32,
    knocks: [Knock; VOICES],
    next: usize,
    valley: Valley,
    noise: Noise,
    pink: Pink,
    wind: Svf,
    river: OnePole,
    gust: f32,
    limit: Limiter,
    t: f32,
    pending: [Option<Hit>; MAX_HITS],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, rate: f32) -> Voice {
        Voice {
            shared,
            rate,
            knocks: [Knock::default(); VOICES],
            next: 0,
            valley: Valley::new(rate),
            noise: Noise::new(11),
            pink: Pink::default(),
            wind: Svf::default(),
            river: OnePole::default(),
            gust: 0.0,
            limit: Limiter::new(rate),
            t: 0.0,
            pending: [None; MAX_HITS],
        }
    }

    fn knock(&mut self) -> &mut Knock {
        // the next free voice, or the oldest
        let i = (0..VOICES)
            .map(|k| (self.next + k) % VOICES)
            .find(|&k| !self.knocks[k].sounding())
            .unwrap_or(self.next);
        self.next = (i + 1) % VOICES;
        self.knocks[i] = Knock::default();
        &mut self.knocks[i]
    }

    /// Two hardwood blocks struck: the horns.
    fn clash(&mut self, hard: f32, pan: f32, echo: bool, jit: f32) {
        let rate = self.rate;
        let k = self.knock();
        let a = 0.25 + 0.75 * hard;
        // two hardwood blocks: a hollow crack, its modes a little off each time
        let f = 1.0 + (jit - 0.5) * 0.06;
        for (m, (hz, amp, tau)) in k.modes.iter_mut().zip([
            (540.0, 0.55, 0.05),
            (1310.0, 0.4, 0.03),
            (2230.0, 0.3, 0.018),
            (3650.0, 0.2, 0.01),
            (190.0, 0.35, 0.07),
        ]) {
            m.strike(hz * f, amp * a, tau, rate);
        }
        k.noise = 0.9 * a;
        k.noise_decay = (-1.0 / (0.006 * rate)).exp();
        k.centre = 3000.0;
        k.q = 0.7;
        k.thud = 0.5 * a;
        k.thud_hz = 120.0;
        k.thud_fall = (-1.0 / (0.08 * rate)).exp().powf(0.5);
        k.thud_decay = (-1.0 / (0.09 * rate)).exp();
        k.pan = pan * 0.6;
        k.send = if echo { 0.5 + 0.5 * hard } else { 0.0 };
    }

    /// Both stamp on the count-in's beat.
    fn stamp(&mut self, go: bool) {
        let rate = self.rate;
        for side in [-0.5f32, 0.5] {
            let k = self.knock();
            let a = if go { 0.5 } else { 0.32 };
            k.modes[0].strike(330.0, 0.3 * a, 0.03, rate);
            k.modes[1].strike(800.0, 0.15 * a, 0.015, rate);
            k.thud = 0.3 * a;
            k.thud_hz = 90.0;
            k.thud_fall = 0.9999;
            k.thud_decay = (-1.0 / (0.05 * rate)).exp();
            k.noise = 0.2 * a;
            k.noise_decay = (-1.0 / (0.005 * rate)).exp();
            k.centre = 2500.0;
            k.q = 1.0;
            k.grain_left = 0.05 * rate;
            k.grain_rate = 700.0;
            k.grain_amp = 0.1 * a;
            k.pan = side;
            k.send = 0.15;
        }
        if go {
            self.start(Hit::Snort { pan: 0.0 });
        }
    }

    fn start(&mut self, h: Hit) {
        let rate = self.rate;
        let jit = self.noise.uniform();
        match h {
            Hit::Clash { hard, pan, echo } => self.clash(hard, pan, echo, jit),
            Hit::Hoof { hard, pan } => {
                let k = self.knock();
                // a coconut half on the gravel tray: a hollow knock and a crunch
                let f = 0.9 + 0.25 * jit;
                k.modes[0].strike(430.0 * f, 0.3 * hard, 0.022, rate);
                k.modes[1].strike(1020.0 * f, 0.15 * hard, 0.012, rate);
                k.noise = 0.12 * hard;
                k.noise_decay = (-1.0 / (0.004 * rate)).exp();
                k.centre = 3800.0;
                k.q = 1.2;
                k.grain_left = 0.035 * rate;
                k.grain_rate = 900.0;
                k.grain_amp = 0.07 * hard;
                k.pan = pan;
                k.send = 0.05 * hard;
            }
            Hit::Stamp { go } => self.stamp(go),
            Hit::Scree { amount, pan } => {
                let k = self.knock();
                k.centre = 2200.0 + 1500.0 * jit;
                k.q = 1.5;
                k.grain_left = 0.25 * rate;
                k.grain_rate = 40.0 + 120.0 * amount;
                k.grain_amp = 0.12;
                k.pan = pan;
                k.send = 0.2;
            }
            Hit::Fall { pan } => {
                // stones let go down the board: a long cascade, falling away
                let k = self.knock();
                k.centre = 1800.0;
                k.q = 1.2;
                k.grain_left = 2.6 * rate;
                k.grain_rate = 70.0;
                k.grain_amp = 0.16;
                k.pan = pan;
                k.send = 0.6;
                let k = self.knock();
                k.thud = 0.25;
                k.thud_hz = 70.0;
                k.thud_fall = 0.99999;
                k.thud_decay = (-1.0 / (0.12 * rate)).exp();
                k.pan = pan;
                k.send = 0.4;
            }
            Hit::Snort { pan } => {
                // a breath through cupped hands: noise through the nose's hollow, fluttering
                let k = self.knock();
                k.noise = 0.22;
                k.noise_decay = (-1.0 / (0.12 * rate)).exp();
                k.centre = 850.0 + 300.0 * jit;
                k.q = 2.2;
                k.grain_left = 0.18 * rate;
                k.grain_rate = 260.0;
                k.grain_amp = 0.12;
                k.pan = pan;
                k.send = 0.1;
            }
            Hit::Won => {
                self.start(Hit::Snort { pan: -0.3 });
                self.gust = 1.0;
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let rate = rate as f32;
        if (rate - self.rate).abs() > 1.0 && rate > 1000.0 {
            self.rate = rate;
            self.valley = Valley::new(rate);
            self.knocks = [Knock::default(); VOICES];
            self.limit = Limiter::new(rate);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if rate > 1000.0 && (rate - self.rate).abs() > 1.0 {
            // told no rate first (a toy alone): play on at this one, the valley's walls where they were
            self.rate = rate;
        }
        let mut n = 0;
        let mut speed = 0.0;
        if let Ok(mut s) = self.shared.try_lock() {
            n = s.n;
            for k in 0..n {
                self.pending[k] = s.hits[k].take();
            }
            s.n = 0;
            speed = s.speed[0].abs().max(s.speed[1].abs());
        }
        for k in 0..n {
            if let Some(h) = self.pending[k].take() {
                self.start(h);
            }
        }
        let ch = channels.max(1);
        let dt = 1.0 / self.rate;
        for frame in out.chunks_mut(ch) {
            self.t += dt;
            if self.t > 1000.0 {
                self.t -= 1000.0;
            }
            let (mut l, mut r, mut send) = (0.0f32, 0.0f32, 0.0f32);
            for k in &mut self.knocks {
                if !k.sounding() {
                    continue;
                }
                let x = k.tick(&mut self.noise, self.rate);
                let (pl, pr) = pan(k.pan);
                l += x * pl;
                r += x * pr;
                send += x * k.send;
            }
            let back = self.valley.tick(send);
            l += back * 0.9;
            r += back;
            // the wind over the ledge, gusting, a little more as the rams run; the river far below
            let w = self.pink.tick(self.noise.white());
            let g = 0.5 + 0.3 * (self.t * 0.21 * TAU).sin() + 0.2 * (self.t * 0.07 * TAU).sin();
            self.gust = rest(self.gust * 0.99997);
            let wind = self
                .wind
                .tick(w, 420.0 + 200.0 * g + 40.0 * speed, 0.9, self.rate)
                .band
                * (0.025 + 0.02 * g + 0.06 * self.gust);
            let river = self.river.low(self.noise.white(), 900.0, self.rate) * 0.018;
            l += wind + river;
            r += wind * 0.8 + river * 1.1;
            let (l, r) = self.limit.tick(l * GAIN, r * GAIN, self.rate);
            if ch >= 2 {
                frame[0] = l;
                frame[1] = r;
                for x in frame.iter_mut().skip(2) {
                    *x = 0.0;
                }
            } else {
                frame[0] = (l + r) * 0.5;
            }
        }
    }
}
