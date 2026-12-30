//! The sound: the board's own, and a palm-wine guitar.
//!
//! The board: nicker seeds (the grey seeds of *Caesalpinia bonduc*, the Oware Society's "nickers") falling
//! into houses carved in hardwood. A seed's fall is a click (the hard seed coat) through the house's own
//! wooden resonances (a few inharmonic modes, each house carved a little differently, so each has its own
//! note), and in a house that already holds seeds a rattle as it settles among them. A scoop is a handful
//! taken up; a capture, seeds poured out of a house; a knock, a fingertip on bare wood.
//!
//! The guitar: two-finger palm-wine picking in the major scale, as the Kumasi Trio recorded it for Zonophone
//! in London in 1928 (Kwame Asare, called Jacob Sam). The sowing plays it, in time: the seeds fall an eighth
//! note apart, and each is the next note of a tune in thirds (the two fingers together, as palm-wine is
//! picked), the thumb's alternating bass on every other seed; each move is the next bar of a I–IV–I–V round,
//! so a game is the song played through; captured seeds landing in a store are a stamp's thud and a strum;
//! a won game ends on the round's cadence. Plucked strings by Karplus and Strong's method (1983), heard as the shellac disc heard them: a
//! narrow band, and the surface's hiss while the record plays.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, Noise, OnePole};
use toy_kit::Synth;

/// What the table did, for the sound.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A seed fell in a house (`x` across the board −1..1, `house` which, `seeds` now in it), the `nth`
    /// of its sowing, in move number `mv`.
    Drop {
        x: f32,
        house: u8,
        seeds: u8,
        nth: u16,
        mv: u16,
    },
    /// A house's seeds scooped up.
    Scoop { x: f32, seeds: u8 },
    /// A capture's seeds lifted out of their `houses` together: the beat before they fly.
    Rise { houses: u8, seeds: u8, mv: u16 },
    /// A house's seeds taken up.
    Take { x: f32, seeds: u8 },
    /// Taken seeds landing in a store (the `nth` of the run).
    Land { x: f32, seeds: u8, nth: u8, mv: u16 },
    /// A fingertip on wood: a house lifted (`soft`) or one that can't be played.
    Knock { x: f32, soft: bool },
    /// The game is over: `won` true for a win.
    Over { won: bool },
    /// The side to move: a single bass note.
    Turn { mv: u16 },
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
            if s.hits.capacity() < MAX_HITS {
                s.hits.reserve(MAX_HITS);
            }
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A two-pole resonator: one wooden mode, rung by an impulse.
#[derive(Clone, Copy, Default)]
struct Mode {
    a1: f32,
    a2: f32,
    y1: f32,
    y2: f32,
    gain: f32,
}

impl Mode {
    fn new(freq: f32, tau: f32, rate: f32) -> Mode {
        let r = (-1.0 / (tau * rate)).exp();
        let w = TAU * freq.min(rate * 0.45) / rate;
        Mode {
            a1: 2.0 * r * w.cos(),
            a2: -r * r,
            gain: (1.0 - r * r).sqrt(),
            ..Mode::default()
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = rest(self.a1 * self.y1 + self.a2 * self.y2 + x * self.gain);
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// A house's wood: four modes.
#[derive(Clone, Copy, Default)]
struct Wood {
    modes: [Mode; 4],
    amp: [f32; 4],
    pan: f32,
}

/// A train of clicks into a house: one seed's fall, or many (a rattle, a scoop, a pour).
#[derive(Clone, Copy, Default)]
struct Clicks {
    _house: usize,
    /// clicks still to come, the gap to the next (samples), and how loud
    left: u16,
    next: f32,
    gap: f32,
    vel: f32,
    /// the seed's own click: a few samples of bright noise
    burst: f32,
    tone: OnePole,
    /// the house's wood, rung by these clicks, and the samples since the last
    wood: Wood,
    tail: u32,
}

/// A plucked string (Karplus and Strong): a delay line of noise, averaged as it goes round.
struct String_ {
    buf: Vec<f32>,
    len: usize,
    frac: f32,
    at: usize,
    last: f32,
    /// how much of the averaging each pass (brightness) and the loss a pass
    damp: f32,
    loss: f32,
    pan: f32,
    age: u32,
}

impl String_ {
    fn new(cap: usize) -> String_ {
        String_ {
            buf: vec![0.0; cap],
            len: 2,
            frac: 0.0,
            at: 0,
            last: 0.0,
            damp: 0.5,
            loss: 0.996,
            pan: 0.0,
            age: u32::MAX,
        }
    }

    fn pluck(&mut self, freq: f32, vel: f32, bright: f32, pan: f32, rate: f32, noise: &mut Noise) {
        let period = (rate / freq.max(40.0)).min((self.buf.len() - 2) as f32);
        self.len = period.floor().max(2.0) as usize;
        self.frac = period - self.len as f32;
        // the finger's pluck: noise, smoothed more for the thumb's flesh than the finger's nail
        let mut lp = 0.0;
        for i in 0..self.len {
            lp += (noise.white() - lp) * bright;
            self.buf[i] = lp * vel;
        }
        self.at = 0;
        self.last = 0.0;
        self.damp = 0.5;
        // a nylon-strung guitar's notes die in two or three seconds, the bass a little longer
        let t60 = if freq < 160.0 { 3.0 } else { 2.0 };
        self.loss = (-6.9 / (freq * t60)).exp();
        self.pan = pan;
        self.age = 0;
    }

    #[inline]
    fn tick(&mut self) -> f32 {
        if self.age == u32::MAX {
            return 0.0;
        }
        let n = self.len;
        let i = self.at;
        let j = (i + 1) % n;
        let cur = self.buf[i];
        let next = self.buf[j];
        let avg = (cur * (1.0 - self.damp) + next * self.damp) * self.loss;
        // a first-order all-pass for the fraction of a sample the period's length leaves
        let c = (1.0 - self.frac) / (1.0 + self.frac);
        let out = rest(c * avg + self.last - c * cur);
        self.last = avg;
        self.buf[i] = out;
        self.at = j;
        self.age = self.age.saturating_add(1);
        cur
    }
}

/// The houses' modes, from the house (each carved a little differently).
fn wood(house: usize, rate: f32) -> Wood {
    let h = house as f32;
    let f0 = 560.0 + 37.0 * ((h * 1.7).sin() * 3.0 + h * 0.6);
    let ratios = [1.0, 2.31, 3.87, 5.6];
    let taus = [0.045, 0.028, 0.017, 0.01];
    let mut w = Wood::default();
    for k in 0..4 {
        w.modes[k] = Mode::new(f0 * ratios[k], taus[k], rate);
    }
    w.amp = [1.0, 0.55, 0.34, 0.2];
    w.pan = ((house % 6) as f32 - 2.5) / 3.5 * if house < 6 { 1.0 } else { -1.0 };
    w
}

/// The palm-wine round: I, IV, I, V in C, each as the thumb's two basses and the fingers' chord tones.
const ROUND: [([f32; 2], [f32; 5]); 4] = [
    ([48.0, 55.0], [64.0, 67.0, 72.0, 76.0, 79.0]),
    ([53.0, 60.0], [65.0, 69.0, 72.0, 77.0, 81.0]),
    ([48.0, 55.0], [64.0, 67.0, 72.0, 76.0, 79.0]),
    ([43.0, 50.0], [62.0, 67.0, 71.0, 74.0, 79.0]),
];

/// The tune's top line, a bar a chord: eight eighths, the seeds of a sowing one each.
const TUNE: [[f32; 8]; 4] = [
    [76.0, 74.0, 72.0, 74.0, 76.0, 79.0, 76.0, 74.0],
    [77.0, 76.0, 74.0, 72.0, 74.0, 77.0, 81.0, 77.0],
    [79.0, 76.0, 74.0, 72.0, 76.0, 74.0, 72.0, 67.0],
    [74.0, 71.0, 67.0, 71.0, 74.0, 77.0, 74.0, 71.0],
];

/// The note a third below in C major (the second finger's).
fn third_below(midi: f32) -> f32 {
    match (midi as i32).rem_euclid(12) {
        4 | 9 | 11 => midi - 4.0,
        _ => midi - 3.0,
    }
}

/// The loudest the toy is: a soft knee into a ceiling at about −3 dBFS (the disc never quite clips).
fn ceiling(x: f32) -> f32 {
    const TOP: f32 = 0.708;
    TOP * (x / TOP).tanh()
}

fn hz(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    rate: f32,
    woods: [Wood; 12],
    knock: Wood,
    thud: Wood,
    clicks: [Clicks; 16],
    strings: Vec<String_>,
    next_string: usize,
    noise: Noise,
    /// the record: its band and its surface
    hp: [OnePole; 2],
    lp: [OnePole; 2],
    surface: f32,
    /// a cadence to play: notes left, samples to the next, and which
    cadence: (u8, f32, bool),
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        let mut v = Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS * 2),
            rate: 48_000.0,
            woods: [Wood::default(); 12],
            knock: Wood::default(),
            thud: Wood::default(),
            clicks: [Clicks::default(); 16],
            strings: Vec::new(),
            next_string: 0,
            noise: Noise::new(0x0A3E),
            hp: [OnePole::default(); 2],
            lp: [OnePole::default(); 2],
            surface: 0.0,
            cadence: (0, 0.0, false),
        };
        v.prepare(48_000.0);
        v
    }

    fn string(&mut self) -> &mut String_ {
        let i = self.next_string % self.strings.len();
        self.next_string += 1;
        &mut self.strings[i]
    }

    fn pluck(&mut self, midi: f32, vel: f32, thumb: bool, pan: f32) {
        let rate = self.rate;
        let bright = if thumb { 0.35 } else { 0.8 };
        let mut n = Noise::new((self.noise.uniform() * 4e9) as u32 ^ (midi as u32 * 7919));
        self.string()
            .pluck(hz(midi), vel, bright, pan, rate, &mut n);
        self.surface = 1.0;
    }

    fn click(&mut self, house: usize, count: u16, gap_s: f32, vel: f32) {
        let wood = match house {
            0..=11 => self.woods[house],
            12 => self.knock,
            _ => self.thud,
        };
        let quiet = (0.3 * self.rate) as u32;
        // a free voice, or else the one longest quiet
        let i = (0..self.clicks.len())
            .find(|&i| self.clicks[i].left == 0 && self.clicks[i].tail >= quiet)
            .unwrap_or_else(|| {
                (0..self.clicks.len())
                    .max_by_key(|&i| self.clicks[i].tail)
                    .unwrap_or(0)
            });
        self.clicks[i] = Clicks {
            _house: house,
            left: count.max(1),
            next: 0.0,
            gap: gap_s * self.rate,
            vel,
            burst: 0.0,
            tone: OnePole::default(),
            wood,
            tail: 0,
        };
    }

    fn take_hits(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            self.hit(self.pending[i]);
        }
        self.pending.clear();
    }

    fn hit(&mut self, h: Hit) {
        match h {
            Hit::Drop {
                x,
                house,
                seeds,
                nth,
                mv,
            } => {
                // the seed's fall, then its settling among the others already there
                self.click(house as usize, 1, 0.0, 0.9);
                if seeds > 1 {
                    let n = (seeds as u16).min(5);
                    self.click(house as usize, n, 0.009, 0.25);
                }
                let (bass, _) = ROUND[mv as usize % 4];
                let k = nth as usize;
                if k.is_multiple_of(2) {
                    self.pluck(bass[(k / 2) % 2], 0.6, true, x * 0.3);
                }
                // the tune, in thirds: the bar's next eighth
                let top = TUNE[mv as usize % 4][k % 8];
                self.pluck(top, 0.42, false, x * 0.5);
                self.pluck(third_below(top), 0.3, false, x * 0.5);
            }
            Hit::Scoop { x, seeds } => {
                let house = (((x + 1.0) * 2.5).round() as usize).min(5);
                self.click(house, (seeds as u16).clamp(2, 12), 0.012, 0.3);
            }
            Hit::Rise { houses, seeds, mv } => {
                // a quick handful off the wood, and the bar's chord struck down hard and held
                self.click(12, (seeds as u16).clamp(3, 10), 0.007, 0.5);
                let (bass, chord) = ROUND[mv as usize % 4];
                self.pluck(bass[0], 0.75, true, 0.0);
                let vel = 0.32 + 0.04 * f32::from(houses.min(4));
                for (i, &c) in chord.iter().enumerate() {
                    self.pluck(c, vel, false, (i as f32 - 2.0) * 0.2);
                }
            }
            Hit::Take { x, seeds } => {
                let house = (((x + 1.0) * 2.5).round() as usize).min(5) + 6;
                self.click(house, (seeds as u16 * 2).clamp(3, 8), 0.016, 0.45);
            }
            Hit::Land { x, seeds, nth, mv } => {
                // the stamp's thud on the padded cloth, the seeds' rattle, and a strum
                self.click(13, 1, 0.0, 1.0);
                self.click(13, (seeds as u16).clamp(2, 5), 0.01, 0.3);
                let (bass, chord) = ROUND[mv as usize % 4];
                self.pluck(bass[0] + 12.0 * f32::from(nth % 2), 0.6, true, 0.0);
                for &c in chord.iter().rev() {
                    self.pluck(c, 0.3, false, x * 0.4);
                }
            }
            Hit::Knock { x, soft } => {
                let _ = x;
                self.click(12, 1, 0.0, if soft { 0.35 } else { 0.8 });
            }
            Hit::Over { won } => self.cadence = (if won { 6 } else { 3 }, 0.0, won),
            Hit::Turn { mv } => {
                let (bass, _) = ROUND[mv as usize % 4];
                self.pluck(bass[0], 0.4, true, 0.0);
            }
        }
    }

    fn cadence_tick(&mut self) {
        let (left, ref mut wait, won) = self.cadence;
        if left == 0 {
            return;
        }
        *wait -= 1.0;
        if *wait > 0.0 {
            return;
        }
        self.cadence.1 = self.rate * 0.19;
        self.cadence.0 -= 1;
        // V to I: the fifth's notes coming down to the tonic, or (a draw, a loss) the round left on IV
        let line: [f32; 6] = if won {
            [79.0, 77.0, 74.0, 71.0, 67.0, 72.0]
        } else {
            [69.0, 65.0, 60.0, 0.0, 0.0, 0.0]
        };
        // (`left` is the count before this note: the first note is the line's first)
        let i = (if won { 6usize } else { 3 }).saturating_sub(left as usize);
        let n = line[i.min(5)];
        if n > 0.0 {
            self.pluck(n, 0.4, false, 0.0);
            if i.is_multiple_of(2) {
                self.pluck(n - 24.0, 0.45, true, 0.0);
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        for h in 0..12 {
            self.woods[h] = wood(h, self.rate);
        }
        // a bare fingertip on the board's edge: lower, duller
        let mut k = wood(3, self.rate);
        for (m, f) in k.modes.iter_mut().zip([190.0, 410.0, 760.0, 1300.0]) {
            *m = Mode::new(f, 0.03, self.rate);
        }
        self.knock = k;
        // a calabash stamp pressed on cloth over a padded table: low and soft
        let mut th = wood(3, self.rate);
        for (m, f) in th.modes.iter_mut().zip([95.0, 170.0, 310.0, 520.0]) {
            *m = Mode::new(f, 0.05, self.rate);
        }
        th.amp = [1.4, 0.7, 0.35, 0.15];
        th.pan = 0.0;
        self.thud = th;
        // strings long enough for the lowest bass (G2) at this rate
        let cap = (self.rate / 90.0) as usize + 4;
        self.strings = (0..14).map(|_| String_::new(cap)).collect();
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 0.5 {
            // (a rate the frame didn't tell us of: rebuilt once, as prepare would)
            return out.fill(0.0);
        }
        self.take_hits();
        let sr = self.rate;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.cadence_tick();
            let (mut l, mut r) = (0.0f32, 0.0f32);
            // the board
            let quiet = (0.3 * sr) as u32;
            for ci in 0..self.clicks.len() {
                let c = &mut self.clicks[ci];
                if c.left == 0 && c.tail >= quiet {
                    continue;
                }
                c.tail = c.tail.saturating_add(1);
                if c.left > 0 {
                    c.next -= 1.0;
                    if c.next <= 0.0 {
                        c.left -= 1;
                        c.burst = 1.0;
                        c.tail = 0;
                        // the settling seeds come a little irregularly, softer as they go
                        let j = self.noise.uniform();
                        c.next = c.gap * (0.6 + 0.8 * j);
                        c.vel *= 0.86;
                    }
                }
                let mut x = 0.0;
                if c.burst > 0.0 {
                    x = self.noise.white() * c.burst * c.vel;
                    c.burst = if c.burst < 1e-3 { 0.0 } else { c.burst * 0.82 };
                }
                let x = c.tone.low(x, 6_000.0, sr);
                let w = &mut c.wood;
                let mut y = x * 0.35;
                for k in 0..4 {
                    y += w.modes[k].tick(x) * w.amp[k];
                }
                let (pl, pr) = pan(w.pan * 0.6);
                l += y * pl;
                r += y * pr;
            }
            // the guitar, on the record
            let mut g = 0.0;
            let mut gl = 0.0;
            for s in self.strings.iter_mut() {
                let v = s.tick();
                g += v;
                gl += v * s.pan;
            }
            let gr = g - gl;
            let gl = g + gl;
            let mut rec = [gl * 0.5, gr * 0.5];
            for (i, v) in rec.iter_mut().enumerate() {
                let low = self.hp[i].low(*v, 110.0, sr);
                *v = self.lp[i].low(*v - low, 5_000.0, sr);
            }
            self.surface = rest(self.surface * (1.0 - 1.0 / (2.5 * sr)));
            let hiss = self.noise.white() * 0.004 * self.surface;
            l = l * 1.5 + (rec[0] * 3.0 + hiss);
            r = r * 1.5 + (rec[1] * 3.0 + hiss);
            put(frame, ceiling(l * 0.94), ceiling(r * 0.94));
        }
    }
}
