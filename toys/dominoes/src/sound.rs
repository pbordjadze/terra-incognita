//! The sound: a Havana street on a 1980s 35 mm optical track, as the film's sound was carried. The table
//! is the instrument: each tile laid is a clack of bone on wood (a double, laid across, a fuller one), the
//! last tile slammed down so the whole table jumps and the line's tiles rattle, a pass knocked twice with the
//! knuckles, a draw slid off the sleeping tiles, the mixing ("darle agua") a long clatter, the score's chalk
//! a scratch for every ten points. Across the street a radio in a window plays a son: clave, a tres's
//! guajeo, the bass's tumbao and a bongó, which grows as a hand nears its end; when a game is won a trumpet
//! takes the tune up. Under it all the street: traffic far off and the sparrows.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, optical::Track, pan, put, rest, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something heard once.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Clack {
        vel: f32,
        pan: f32,
        double: bool,
    },
    Slam {
        pan: f32,
    },
    Knock {
        pan: f32,
    },
    Draw {
        pan: f32,
    },
    Mix,
    Chalk {
        strokes: u32,
        pan: f32,
    },
    /// a game won: the trumpet
    Won,
}

const MAX_HITS: usize = 32;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// how near the hand is to its end (0 to 1): the radio's band grows
    heat: f32,
    /// a person is choosing (the radio leans back a little)
    choosing: bool,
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
    pub fn set(&self, heat: f32, choosing: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.heat = if heat.is_finite() {
                heat.clamp(0.0, 1.0)
            } else {
                0.0
            };
            s.choosing = choosing;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A decaying sine (a mode of the wood, the tile, a drum), rising over a few cycles as bone meets wood,
/// never stepping on at full strength (a step is a digital tick).
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    d: f32,
    pan: f32,
    /// what is still to rise (1 at the onset, falling to 0) and how fast
    rise: f32,
    rd: f32,
}

impl Mode {
    fn new(hz: f32, amp: f32, tau: f32, rate: f32, pan: f32) -> Mode {
        let w = TAU * hz.min(rate * 0.45) / rate;
        Mode {
            re: 0.0,
            im: amp,
            c: w.cos(),
            s: w.sin(),
            d: fall(1.0, tau * rate),
            pan,
            rise: 1.0,
            rd: fall(1.0, (2.5 / hz).clamp(0.0012, 0.004) * rate),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.d);
        self.im = rest((self.re * self.s + self.im * self.c) * self.d);
        self.re = re;
        let out = self.im * (1.0 - self.rise);
        self.rise = rest(self.rise * self.rd);
        out
    }
}

const MODES: usize = 96;

/// A burst of filtered noise (a click, a scrape, chalk), `left` samples to go.
#[derive(Clone, Copy, Default)]
struct Burst {
    left: f32,
    len: f32,
    amp: f32,
    hz: f32,
    q: f32,
    pan: f32,
    rough: f32,
    f: Svf,
}

const BURSTS: usize = 24;

/// Something to happen later (the second knock, the rattle's clicks, the chalk's strokes).
#[derive(Clone, Copy)]
struct Later {
    at: f32,
    what: Small,
}

#[derive(Clone, Copy)]
enum Small {
    Knuckle { pan: f32, vel: f32 },
    Tick { pan: f32, vel: f32, hz: f32 },
    Scratch { pan: f32 },
    Clack { pan: f32, vel: f32 },
}

const LATERS: usize = 64;

/// A plucked string (the tres; the bass), Karplus-Strong in a fixed line.
struct Pluck {
    line: [f32; 2048],
    len: usize,
    at: usize,
    last: f32,
    damp: f32,
}

impl Pluck {
    fn new() -> Pluck {
        Pluck {
            line: [0.0; 2048],
            len: 100,
            at: 0,
            last: 0.0,
            damp: 0.996,
        }
    }
    fn pluck(&mut self, hz: f32, rate: f32, amp: f32, n: &mut Noise, bright: f32) {
        self.len = ((rate / hz.max(30.0)) as usize).clamp(2, 2047);
        let mut lp = 0.0;
        for i in 0..self.len {
            lp += (n.white() - lp) * bright;
            self.line[i] = lp * amp;
        }
        self.at = 0;
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let i = self.at;
        let j = (i + 1) % self.len;
        let y = self.line[i];
        let v = rest((y + self.line[j]) * 0.5 * self.damp);
        self.line[i] = v;
        self.last = y;
        self.at = j;
        y
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    rate: f32,
    modes: [Mode; MODES],
    mi: usize,
    bursts: [Burst; BURSTS],
    bi: usize,
    later: [Option<Later>; LATERS],
    noise: Noise,
    t: f32,
    heat: f32,
    choosing: f32,
    /// the radio
    beat: f32,
    step: i64,
    tres: [Pluck; 4],
    ti: usize,
    bass: Pluck,
    radio: [Svf; 2],
    radio_lp: OnePole,
    traffic: OnePole,
    traffic2: OnePole,
    /// the trumpet: how long it has played (s), its phase
    horn: f32,
    horn_ph: f32,
    sparrow: f32,
    sparrow_ph: f32,
    next_sparrow: f32,
    track: [Track; 2],
    /// a DC blocker on each channel: the last input and output
    dc: [[f32; 2]; 2],
    mix_left: f32,
}

/// The son's tempo (beats a second) and its four chords (C, F, G, F: I-IV-V-IV), as roots in Hz.
const BEATS: f32 = 104.0 / 60.0;
const ROOTS: [f32; 4] = [130.81, 174.61, 196.0, 174.61];
/// The son clave, 3-2, in eighths of a two-bar phrase.
const CLAVE: [i64; 5] = [0, 3, 6, 10, 12];
/// The tres's guajeo: offsets (semitones from the chord's root) on the eighths of a bar.
const GUAJEO: [(i64, f32); 6] = [
    (0, 12.0),
    (1, 16.0),
    (3, 19.0),
    (4, 16.0),
    (6, 12.0),
    (7, 19.0),
];
/// The trumpet's tune when a game is won: (start in beats, semitones over C5, length in beats).
const TUNE: [(f32, f32, f32); 8] = [
    (0.0, 7.0, 0.5),
    (0.5, 9.0, 0.5),
    (1.0, 12.0, 1.0),
    (2.0, 9.0, 0.5),
    (2.5, 7.0, 0.5),
    (3.0, 4.0, 0.5),
    (3.5, 7.0, 0.5),
    (4.0, 12.0, 2.0),
];

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            rate: 48_000.0,
            modes: [Mode::default(); MODES],
            mi: 0,
            bursts: [Burst::default(); BURSTS],
            bi: 0,
            later: [None; LATERS],
            noise: Noise::new(0xD0_31_70),
            t: 0.0,
            heat: 0.0,
            choosing: 0.0,
            beat: 0.0,
            step: -1,
            tres: [Pluck::new(), Pluck::new(), Pluck::new(), Pluck::new()],
            ti: 0,
            bass: Pluck::new(),
            radio: [Svf::default(), Svf::default()],
            radio_lp: OnePole::default(),
            traffic: OnePole::default(),
            traffic2: OnePole::default(),
            horn: f32::INFINITY,
            horn_ph: 0.0,
            sparrow: f32::INFINITY,
            sparrow_ph: 0.0,
            next_sparrow: 3.0,
            track: [Track::new(7_500.0, 0.0015), Track::new(7_500.0, 0.0015)],
            dc: [[0.0; 2]; 2],
            mix_left: 0.0,
        }
    }

    fn mode(&mut self, hz: f32, amp: f32, tau: f32, pan: f32) {
        self.modes[self.mi] = Mode::new(hz, amp, tau, self.rate, pan);
        self.mi = (self.mi + 1) % MODES;
    }

    fn burst(&mut self, secs: f32, amp: f32, hz: f32, q: f32, pan: f32, rough: f32) {
        let len = (secs * self.rate).max(1.0);
        self.bursts[self.bi] = Burst {
            left: len,
            len,
            amp,
            hz,
            q,
            pan,
            rough,
            f: Svf::default(),
        };
        self.bi = (self.bi + 1) % BURSTS;
    }

    fn after(&mut self, secs: f32, what: Small) {
        if let Some(slot) = self.later.iter_mut().find(|l| l.is_none()) {
            *slot = Some(Later {
                at: self.t + secs,
                what,
            });
        }
    }

    /// Bone on wood: the tile's own ring, the table's knock under it, the click of the contact.
    fn clack(&mut self, vel: f32, p: f32, double: bool) {
        let v = vel.clamp(0.1, 1.5);
        let j = 1.0 + (self.noise.white() * 0.04);
        // (the contact's click kept low, soft and short: bone on wood, not a tick of metal)
        self.burst(0.009, 0.2 * v, 1_600.0 * j, 0.7, p, 0.0);
        for (hz, a, tau) in [
            (2_150.0, 0.15, 0.018),
            (3_480.0, 0.05, 0.010),
            (5_300.0, 0.015, 0.005),
        ] {
            self.mode(hz * j, a * v, tau, p);
        }
        let body = if double { 1.4 } else { 1.0 };
        self.mode(190.0 * j, 0.28 * v * body, 0.06, p);
        self.mode(430.0 * j, 0.16 * v * body, 0.04, p);
        if double {
            self.mode(2_600.0 * j, 0.08 * v, 0.02, p);
        }
    }

    fn take(&mut self, h: Hit) {
        match h {
            Hit::Clack { vel, pan, double } => self.clack(vel, pan, double),
            Hit::Slam { pan } => {
                self.clack(1.5, pan, false);
                self.mode(82.0, 0.55, 0.22, pan);
                self.mode(150.0, 0.35, 0.16, pan);
                self.burst(0.03, 0.35, 900.0, 0.7, pan, 0.0);
                // the line's tiles jump and fall back
                for k in 0..14 {
                    let at = 0.03 + k as f32 * 0.011 + self.noise.uniform() * 0.02;
                    let hz = 2_000.0 + self.noise.uniform() * 2_500.0;
                    let vel = 0.25 * (1.0 - k as f32 / 16.0);
                    self.after(
                        at,
                        Small::Tick {
                            pan: pan * 0.5,
                            vel,
                            hz,
                        },
                    );
                }
            }
            Hit::Knock { pan } => {
                self.after(0.0, Small::Knuckle { pan, vel: 0.9 });
                self.after(0.17, Small::Knuckle { pan, vel: 0.75 });
            }
            Hit::Draw { pan } => {
                self.burst(0.22, 0.12, 1_300.0, 0.8, pan, 0.6);
                self.after(0.22, Small::Clack { pan, vel: 0.5 });
            }
            Hit::Mix => self.mix_left = 1.4,
            Hit::Chalk { strokes, pan } => {
                for k in 0..strokes.min(10) {
                    self.after(k as f32 * 0.21, Small::Scratch { pan });
                }
            }
            Hit::Won => self.horn = 0.0,
        }
    }

    fn small(&mut self, s: Small) {
        match s {
            Small::Knuckle { pan, vel } => {
                self.mode(210.0, 0.4 * vel, 0.05, pan);
                self.mode(370.0, 0.22 * vel, 0.035, pan);
                self.burst(0.006, 0.18 * vel, 1_400.0, 0.9, pan, 0.0);
            }
            Small::Tick { pan, vel, hz } => {
                let hz = hz * 0.7;
                self.mode(hz, vel * 0.22, 0.01, pan);
                self.burst(0.003, vel * 0.2, hz, 1.0, pan, 0.0);
            }
            Small::Scratch { pan } => self.burst(0.16, 0.07, 3_200.0, 1.2, pan, 1.0),
            Small::Clack { pan, vel } => self.clack(vel, pan, false),
        }
    }

    /// The radio across the street: one sample of its band.
    fn radio(&mut self) -> f32 {
        let beat_dt = BEATS / self.rate;
        self.beat += beat_dt;
        let eighth = (self.beat * 2.0).floor() as i64;
        if eighth != self.step {
            self.step = eighth;
            self.eighth(eighth);
        }
        let mut s = 0.0;
        for p in self.tres.iter_mut() {
            s += p.tick() * 0.5;
        }
        s += self.bass.tick() * 0.9;
        s
    }

    fn eighth(&mut self, e: i64) {
        let bar = e.div_euclid(8);
        let in_bar = e.rem_euclid(8);
        let in_phrase = e.rem_euclid(16);
        let root = ROOTS[bar.rem_euclid(4) as usize];
        let heat = self.heat;
        if CLAVE.contains(&in_phrase) {
            self.mode(2_450.0, 0.07, 0.03, 0.3);
        }
        // the tres: its guajeo, fuller as the hand heats up
        for &(at, semis) in &GUAJEO {
            if at == in_bar && (heat > 0.25 || at % 3 == 0) {
                let hz = root * 2f32.powf(semis / 12.0);
                let n = &mut self.noise;
                let i = self.ti;
                self.tres[i].pluck(hz, self.rate, 0.32, n, 0.55);
                self.tres[(i + 1) % 4].pluck(hz * 2.003, self.rate, 0.18, n, 0.6);
                self.ti = (i + 2) % 4;
            }
        }
        // the bass's tumbao: the "and" of two, and four
        if in_bar == 3 || in_bar == 6 {
            let hz = if in_bar == 3 { root * 0.5 } else { root * 0.75 };
            let rate = self.rate;
            self.bass.pluck(hz, rate, 0.5, &mut self.noise, 0.2);
        }
        // the bongó's martillo, once the hand is under way
        if heat > 0.45 {
            let hz = if in_bar % 2 == 0 { 420.0 } else { 300.0 };
            let a = 0.05 + 0.06 * heat;
            self.mode(hz, a, 0.05, -0.2);
            self.mode(hz * 1.6, a * 0.4, 0.02, -0.2);
        }
    }

    /// The trumpet's tune, a sample.
    fn horn(&mut self) -> f32 {
        if !self.horn.is_finite() {
            return 0.0;
        }
        let b = self.horn * BEATS * 1.5;
        self.horn += 1.0 / self.rate;
        let Some(&(at, semis, len)) = TUNE.iter().find(|n| b >= n.0 && b < n.0 + n.2) else {
            if b > 7.0 {
                self.horn = f32::INFINITY;
            }
            return 0.0;
        };
        let u = b - at;
        let env = (u * 30.0).min(1.0) * fall(u, len * 0.9).max(0.0) * (1.0 - (u / len).powi(8));
        let vib = 1.0 + 0.006 * (TAU * 5.5 * self.horn).sin() * (u * 2.0).min(1.0);
        let hz = 523.25 * 2f32.powf(semis / 12.0) * vib;
        self.horn_ph = (self.horn_ph + hz / self.rate).fract();
        // brass: a sine bent by its own harmonics, brighter as it swells
        let x = TAU * self.horn_ph;
        let bright = 1.2 + 1.4 * env;
        (x + bright * (x.sin() * 0.6 + (2.0 * x).sin() * 0.3)).sin() * env * 0.16
    }

    fn street(&mut self) -> (f32, f32) {
        let n = self.noise.white();
        let far = self.traffic.low(n, 260.0, self.rate);
        let far = self.traffic2.low(far, 260.0, self.rate) * 0.9;
        // a sparrow now and then: two quick falling chirps
        let mut chirp = 0.0;
        if self.t >= self.next_sparrow {
            self.sparrow = 0.0;
            self.next_sparrow = self.t + 2.5 + self.noise.uniform() * 6.0;
        }
        if self.sparrow.is_finite() {
            let u = self.sparrow;
            self.sparrow += 1.0 / self.rate;
            let k = (u / 0.07).fract();
            let hz = 6_200.0 - 2_600.0 * k;
            self.sparrow_ph = (self.sparrow_ph + hz / self.rate).fract();
            chirp = (TAU * self.sparrow_ph).sin() * (k * (1.0 - k) * 4.0) * 0.025;
            if u > 0.14 {
                self.sparrow = f32::INFINITY;
            }
        }
        (far + chirp * 0.6, far + chirp)
    }

    fn sample(&mut self) -> (f32, f32) {
        self.t += 1.0 / self.rate;
        let mut i = 0;
        while i < LATERS {
            if let Some(l) = self.later[i] {
                if self.t >= l.at {
                    self.later[i] = None;
                    self.small(l.what);
                }
            }
            i += 1;
        }
        if self.mix_left > 0.0 {
            self.mix_left -= 1.0 / self.rate;
            if self.noise.uniform() < 45.0 / self.rate {
                let hz = 1_800.0 + self.noise.uniform() * 3_000.0;
                let p = self.noise.white() * 0.6;
                let v = 0.12 + 0.15 * self.noise.uniform();
                self.small(Small::Tick { pan: p, vel: v, hz });
                if self.noise.uniform() < 0.25 {
                    let hz = 200.0 + self.noise.uniform() * 120.0;
                    self.mode(hz, 0.05, 0.04, p);
                }
            }
        }
        let (mut l, mut r) = (0.0, 0.0);
        for m in self.modes.iter_mut() {
            if m.im != 0.0 || m.re != 0.0 {
                let x = m.tick();
                let (a, b) = pan(m.pan);
                l += x * a;
                r += x * b;
            }
        }
        for b in self.bursts.iter_mut() {
            if b.left > 0.0 {
                b.left -= 1.0;
                let k = b.left / b.len;
                let mut n = self.noise.white();
                if b.rough > 0.0 && self.noise.uniform() < b.rough * 0.3 {
                    n *= 3.0;
                }
                let env = (k * (1.0 - k) * 4.0).sqrt();
                let y = b.f.tick(n, b.hz, b.q, self.rate).band * b.amp * env;
                let (a, c) = pan(b.pan);
                l += y * a;
                r += y * c;
            }
        }
        // the radio, through its little speaker and the open window
        let lean = 1.0 - 0.35 * self.choosing;
        let band = self.radio();
        let band = self.radio[0].tick(band, 1_400.0, 0.45, self.rate).band;
        let band = self.radio_lp.low(band, 3_200.0, self.rate) * (0.32 + 0.25 * self.heat) * lean;
        let horn = self.horn();
        let (sl, sr) = self.street();
        l += band * 0.8 + horn * 0.7 + sl;
        r += band * 1.0 + horn + sr;
        // up to the toys' loudness (about -16 LUFS), the limiter keeping the slam's peak
        let l = self.track[0].tick(l * LOUD, self.rate);
        let r = self.track[1].tick(r * LOUD, self.rate);
        (
            soft_limit(self.unbiased(0, l)),
            soft_limit(self.unbiased(1, r)),
        )
    }

    /// A channel with its offset taken off (a one-pole high pass at about 8 Hz).
    fn unbiased(&mut self, c: usize, x: f32) -> f32 {
        let [x1, y1] = self.dc[c];
        let y = x - x1 + 0.999 * y1;
        let y = if y.abs() < 1e-20 { 0.0 } else { y };
        self.dc[c] = [x, y];
        y
    }
}

/// The whole mix's gain.
const LOUD: f32 = 2.1;

/// The limiter's ceiling (linear).
const CEILING: f32 = 0.6;

fn soft_limit(x: f32) -> f32 {
    let x = if x.is_finite() { x } else { 0.0 };
    // near straight while quiet, never past about -4.4 dBFS: a clack's edge is so steep that a phone's
    // or a film's AAC rebuilds it up to 1.5 dB higher, and it should still land about -3 dBFS
    let x = x / CEILING;
    CEILING * x / (1.0 + x.abs().powi(3)).cbrt()
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let rate = rate as f32;
        if rate.is_finite() && rate > 1000.0 && (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            // what rings at the old rate stops; the strings are plucked anew
            self.modes = [Mode::default(); MODES];
            for b in self.bursts.iter_mut() {
                b.left = 0.0;
            }
            for p in self.tres.iter_mut().chain(std::iter::once(&mut self.bass)) {
                p.line = [0.0; 2048];
            }
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (rate as f32 - self.rate).abs() > 1.0 {
            self.prepare(rate);
        }
        let mut hits = [None; MAX_HITS];
        let mut got = None;
        if let Ok(mut s) = self.shared.try_lock() {
            for (i, h) in s.hits.drain(..).enumerate().take(MAX_HITS) {
                hits[i] = Some(h);
            }
            got = Some((s.heat, s.choosing));
        }
        if let Some((heat, choosing)) = got {
            for h in hits.into_iter().flatten() {
                self.take(h);
            }
            self.heat += (heat - self.heat) * 0.05;
            self.choosing += ((choosing as u8 as f32) - self.choosing) * 0.05;
        }
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.sample();
            put(frame, l, r);
        }
    }
}
