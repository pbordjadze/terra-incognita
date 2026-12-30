//! The sound, as a record of Atlanta in the late 1920s carried it: Victor came to Atlanta to record in 1927,
//! and Blind Willie McTell, who played for tips on Decatur Street, cut his first sides for it on a twelve-string
//! guitar. Here everything is heard through such a 78: a narrow band (about 120 Hz to 4.5 kHz, as electrical
//! recording then reached), the shellac's hiss and crackle and its tick once a turn, the turntable's slight wow.
//!
//! The heart of it is the game's own sounds, synthesised from their parts (nothing recorded): a crown cap set
//! down on a painted plywood board (the board's low thump, the tin's ring, a little rattle as the crimp
//! settles), slapped down hard for a sure move as the players at the Vine City club slapped them; a jump's
//! every landing; the taken caps tossed clinking onto the taker's pile; a crowning, cap on cap; a cap that
//! can't go there sliding back; glass for the soda bottles. And the guitar the game plays: each move picks a
//! twelve-string course (plucked strings by Karplus and Strong's 1983 method, each course two strings, the
//! low four in octaves, a little apart in tune), White's moves on the treble, Black's on the bass, the note the
//! square's column on a blues scale in E; a jump a hammered blue third; a win McTell's kind of turnaround.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// A sound the table asks for.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A cap down on the board: how hard, left-right (-1 to 1).
    Cap {
        hard: f32,
        pan: f32,
    },
    Lift {
        pan: f32,
    },
    /// A taken cap onto the pile.
    Pile {
        pan: f32,
    },
    /// Cap on cap.
    Crown {
        pan: f32,
    },
    Back {
        pan: f32,
    },
    /// Glass: the soda bottles, `n` of them.
    Glass {
        n: u32,
        pan: f32,
    },
    /// A guitar note: course 0 (low E) to 5 (high E), fret, how hard.
    Pluck {
        course: u8,
        fret: u8,
        vel: f32,
    },
    /// The turnaround: a win (true) or the quiet chord of a draw.
    Turnaround {
        win: bool,
    },
}

const MAX_HITS: usize = 64;

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Vec<Hit>>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.len() < MAX_HITS {
                s.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The open strings of a twelve-string in standard tuning, low to high (Hz).
const OPEN: [f32; 6] = [82.41, 110.0, 146.83, 196.0, 246.94, 329.63];

/// One plucked string: a delay line its period long with a damped, averaging loop (Karplus–Strong).
struct String1 {
    buf: Vec<f32>,
    len: f32,
    pos: usize,
    gain: f32,
    /// samples left to sound (it has fallen past hearing by then)
    left: u32,
}

impl String1 {
    fn new(cap: usize) -> String1 {
        String1 {
            buf: vec![0.0; cap.max(4)],
            len: 100.0,
            pos: 0,
            gain: 0.0,
            left: 0,
        }
    }
    fn pluck(&mut self, hz: f32, vel: f32, rate: f32, noise: &mut Noise) {
        let len = (rate / hz.max(20.0)).clamp(2.0, self.buf.len() as f32 - 2.0);
        self.len = len;
        let n = len as usize;
        // a pick's attack: noise, a little dulled, more so when soft
        let mut lp = 0.0;
        let k = 0.35 + 0.5 * vel;
        for i in 0..n {
            lp += (noise.white() - lp) * k;
            self.buf[i] = lp * vel;
        }
        self.pos = 0;
        // about 60 dB down in 2.5 s, whatever the pitch: each trip round the loop loses its share
        self.gain = 10f32.powf(-3.0 / (2.5 * hz.max(20.0)));
        self.left = (rate * 5.0) as u32;
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        self.left -= 1;
        let n = self.len as usize;
        let i = self.pos;
        let j = if i + 1 >= n { 0 } else { i + 1 };
        let y = self.buf[i];
        // the averaging loop: the higher partials die first, as a string's do
        let next = rest(self.gain * 0.5 * (y + self.buf[j]));
        self.buf[i] = next;
        self.pos = j;
        if self.left == 0 {
            self.buf.iter_mut().for_each(|x| *x = 0.0);
        }
        y
    }
}

/// A short struck resonance: a decaying sine (its phasor turned each sample).
#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    d: f32,
    pan: f32,
}

impl Mode {
    fn new(hz: f32, amp: f32, tau: f32, rate: f32, pan: f32) -> Mode {
        let w = std::f32::consts::TAU * hz.min(rate * 0.45) / rate;
        Mode {
            re: amp,
            im: 0.0,
            c: w.cos(),
            s: w.sin(),
            d: (-1.0 / (tau * rate)).exp(),
            pan,
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let re = rest((self.re * self.c - self.im * self.s) * self.d);
        self.im = rest((self.re * self.s + self.im * self.c) * self.d);
        self.re = re;
        self.im
    }
}

const MODES: usize = 96;
const STRINGS: usize = 12;

/// Something to strike later (a cap's second bounce, a pile's clinks, the turnaround's notes).
#[derive(Clone, Copy)]
struct Later {
    at: f32,
    hit: Hit,
}

struct Voice {
    shared: Arc<Mutex<Vec<Hit>>>,
    rate: f32,
    modes: [Mode; MODES],
    next_mode: usize,
    strings: Vec<String1>,
    next_string: usize,
    later: [Option<Later>; 32],
    now: f32,
    noise: Noise,
    pink: Pink,
    /// noise bursts: (level, decay a sample, band centre, pan)
    bursts: [(f32, f32, f32, f32); 8],
    burst_f: [Svf; 8],
    hi: OnePole,
    lo: [OnePole; 2],
    hiss: OnePole,
    crackle: f32,
    turn: f32,
    wow: f32,
    taken: Vec<Hit>,
}

impl Voice {
    fn new(shared: Arc<Mutex<Vec<Hit>>>) -> Voice {
        let mut v = Voice {
            shared,
            rate: 48_000.0,
            modes: [Mode::default(); MODES],
            next_mode: 0,
            strings: Vec::new(),
            next_string: 0,
            later: [None; 32],
            now: 0.0,
            noise: Noise::new(0x78),
            pink: Pink::default(),
            bursts: [(0.0, 0.0, 1000.0, 0.0); 8],
            burst_f: [Svf::default(); 8],
            hi: OnePole::default(),
            lo: [OnePole::default(); 2],
            hiss: OnePole::default(),
            crackle: 0.0,
            turn: 0.0,
            wow: 0.0,
            taken: Vec::with_capacity(MAX_HITS),
        };
        v.build(48_000.0);
        v
    }

    fn build(&mut self, rate: f32) {
        self.rate = rate;
        let cap = (rate / 60.0) as usize + 4;
        self.strings = (0..STRINGS).map(|_| String1::new(cap)).collect();
        self.modes = [Mode::default(); MODES];
    }

    fn mode(&mut self, hz: f32, amp: f32, tau: f32, pan: f32) {
        self.modes[self.next_mode] = Mode::new(hz, amp, tau, self.rate, pan);
        self.next_mode = (self.next_mode + 1) % MODES;
    }

    fn burst(&mut self, level: f32, tau: f32, hz: f32, pan: f32) {
        let i = (0..8)
            .min_by(|&a, &b| self.bursts[a].0.total_cmp(&self.bursts[b].0))
            .unwrap_or(0);
        self.bursts[i] = (level, (-1.0 / (tau * self.rate)).exp(), hz, pan);
    }

    fn after(&mut self, secs: f32, hit: Hit) {
        if let Some(slot) = self.later.iter_mut().find(|l| l.is_none()) {
            *slot = Some(Later {
                at: self.now + secs,
                hit,
            });
        }
    }

    fn pluck(&mut self, course: u8, fret: u8, vel: f32) {
        let c = course.min(5) as usize;
        let hz = OPEN[c] * 2f32.powf(fret.min(15) as f32 / 12.0);
        // the course's two strings: the low four an octave apart, the top two in unison, never quite in tune
        let second = if c < 4 { hz * 2.0 * 1.003 } else { hz * 1.004 };
        for (f, v) in [(hz, vel), (second, vel * 0.6)] {
            let i = self.next_string;
            self.next_string = (self.next_string + 1) % STRINGS;
            let rate = self.rate;
            let (s, n) = (&mut self.strings[i], &mut self.noise);
            s.pluck(f, v, rate, n);
        }
    }

    fn strike(&mut self, h: Hit) {
        let j = |n: &mut Noise, x: f32| 1.0 + x * n.white();
        match h {
            Hit::Cap { hard, pan } => {
                let k = &mut self.noise;
                let (a, b, c) = (j(k, 0.04), j(k, 0.03), j(k, 0.05));
                // the plywood's thump
                self.mode(150.0 * a, 0.5 * hard, 0.045, pan);
                self.mode(232.0 * b, 0.32 * hard, 0.035, pan);
                self.mode(390.0 * c, 0.2 * hard, 0.025, pan);
                // the tin's ring
                for (f, g, t) in [
                    (2950.0, 0.16, 0.03),
                    (4340.0, 0.11, 0.022),
                    (6120.0, 0.07, 0.016),
                ] {
                    let x = j(&mut self.noise, 0.03);
                    self.mode(f * x, g * hard, t, pan);
                }
                self.burst(0.5 * hard, 0.0016, 3200.0, pan);
                // the crimp settles: a quieter second touch
                let later = 0.022 + 0.01 * self.noise.uniform();
                self.after(later, Hit::Pile { pan });
            }
            Hit::Lift { pan } => self.burst(0.1, 0.03, 2600.0, pan),
            Hit::Pile { pan } => {
                for (f, g, t) in [(3800.0, 0.06, 0.02), (5600.0, 0.05, 0.015)] {
                    let x = j(&mut self.noise, 0.06);
                    self.mode(f * x, g, t, pan);
                }
                self.burst(0.12, 0.001, 4500.0, pan);
            }
            Hit::Crown { pan } => {
                for (f, g, t) in [
                    (3400.0, 0.14, 0.09),
                    (5210.0, 0.09, 0.07),
                    (7300.0, 0.05, 0.05),
                ] {
                    self.mode(f, g, t, pan);
                }
                self.mode(180.0, 0.25, 0.04, pan);
                self.burst(0.3, 0.0015, 5000.0, pan);
            }
            Hit::Back { pan } => self.burst(0.14, 0.12, 900.0, pan),
            Hit::Glass { n, pan } => {
                for k in 0..n.min(3) {
                    let x = 1.0 + 0.05 * k as f32;
                    self.mode(1750.0 * x, 0.12, 0.25, pan);
                    self.mode(2720.0 * x, 0.07, 0.18, pan);
                    self.mode(4100.0 * x, 0.04, 0.1, pan);
                }
            }
            Hit::Pluck { course, fret, vel } => self.pluck(course, fret, vel),
            Hit::Turnaround { win } => self.turnaround(win),
        }
    }

    /// The end of a blues verse in E: the high E held over a line falling by half steps on the third string,
    /// then the B7. A draw gets only the E chord, soft.
    fn turnaround(&mut self, win: bool) {
        if !win {
            for (k, (c, f)) in [(0u8, 0u8), (1, 2), (2, 2), (3, 1), (4, 0), (5, 0)]
                .iter()
                .enumerate()
            {
                self.after(
                    0.03 * k as f32,
                    Hit::Pluck {
                        course: *c,
                        fret: *f,
                        vel: 0.35,
                    },
                );
            }
            return;
        }
        let beat = 0.32;
        for (k, fret) in [5u8, 4, 3, 2].iter().enumerate() {
            let at = k as f32 * beat;
            self.after(
                at,
                Hit::Pluck {
                    course: 5,
                    fret: 0,
                    vel: 0.5,
                },
            );
            self.after(
                at + 0.01,
                Hit::Pluck {
                    course: 2,
                    fret: *fret,
                    vel: 0.55,
                },
            );
            self.after(
                at,
                Hit::Pluck {
                    course: 0,
                    fret: 0,
                    vel: 0.5,
                },
            );
        }
        // B7: x21202
        for (k, (c, f)) in [(1u8, 2u8), (2, 1), (3, 2), (4, 0), (5, 2)]
            .iter()
            .enumerate()
        {
            self.after(
                4.0 * beat + 0.025 * k as f32,
                Hit::Pluck {
                    course: *c,
                    fret: *f,
                    vel: 0.6,
                },
            );
        }
    }

    fn take_hits(&mut self) {
        if let Ok(mut s) = self.shared.try_lock() {
            self.taken.clear();
            self.taken.extend(s.drain(..));
        } else {
            return;
        }
        for i in 0..self.taken.len() {
            let h = self.taken[i];
            self.strike(h);
        }
    }

    fn due(&mut self) {
        for i in 0..self.later.len() {
            if let Some(l) = self.later[i] {
                if l.at <= self.now {
                    self.later[i] = None;
                    self.strike(l.hit);
                }
            }
        }
    }

    /// The record: the band, the shellac's surface, the turntable's wow.
    fn record(&mut self, x: [f32; 2], dt: f32) -> [f32; 2] {
        let sr = self.rate;
        // the surface: hiss, a crackle now and then, and a tick once a turn (78 turns a minute)
        let p = self.pink.tick(self.noise.white());
        let hiss = self.hiss.low(p, 3000.0, sr) * 0.012;
        self.crackle = rest(self.crackle * 0.9);
        if self.noise.uniform() < 7.0 * dt {
            self.crackle = 0.05 * self.noise.white();
        }
        self.turn += dt * 78.0 / 60.0;
        if self.turn >= 1.0 {
            self.turn -= 1.0;
            self.crackle += 0.03;
        }
        self.wow += dt * 78.0 / 60.0;
        if self.wow >= 1.0 {
            self.wow -= 1.0;
        }
        let surface = hiss + self.crackle * self.noise.white().abs();
        let mono = 0.5 * (x[0] + x[1]);
        let side = 0.5 * (x[0] - x[1]) * 0.35;
        // electrical recording's band: below about 120 Hz and above about 4.5 kHz falls away
        let low = mono - self.hi.low(mono, 120.0, sr);
        let a = self.lo[0].low(low, 4500.0, sr);
        let banded = self.lo[1].low(a, 4500.0, sr) + side * 0.5;
        // a cutting stylus's soft limit
        let y = (banded * 2.4).tanh() * 0.58 + surface;
        [y + side * 0.2, y - side * 0.2]
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            // a rate never prepared for: play on at it, the strings as they are (no allocation here)
            self.rate = rate as f32;
        }
        self.take_hits();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            self.now += dt;
            if f % 64 == 0 {
                self.due();
            }
            let mut l = 0.0;
            let mut r = 0.0;
            for m in self.modes.iter_mut() {
                if m.re != 0.0 || m.im != 0.0 {
                    let s = m.tick();
                    l += s * (0.5 - 0.4 * m.pan);
                    r += s * (0.5 + 0.4 * m.pan);
                }
            }
            for i in 0..8 {
                let (lev, d, hz, pan) = self.bursts[i];
                if lev > 0.0 {
                    let n = self.noise.white() * lev;
                    let b = self.burst_f[i].tick(n, hz, 1.2, self.rate).band;
                    self.bursts[i].0 = rest(lev * d);
                    l += b * (0.5 - 0.4 * pan);
                    r += b * (0.5 + 0.4 * pan);
                }
            }
            let mut g = 0.0;
            for s in self.strings.iter_mut() {
                g += s.tick();
            }
            g *= 1.0 * (1.0 + 0.004 * (self.wow * std::f32::consts::TAU).sin());
            let o = self.record([l + g, r + g], dt);
            out[f * ch] = o[0];
            if ch >= 2 {
                out[f * ch + 1] = o[1];
                for c in 2..ch {
                    out[f * ch + c] = 0.0;
                }
            }
        }
    }
}

/// A guitar note for a move: the destination's column on E's blues scale, White's an octave up.
pub fn note_for(white: bool, col: usize, jump: bool) -> Hit {
    // E blues: E G A Bb B D, on the courses as frets
    const LOW: [(u8, u8); 8] = [
        (0, 0),
        (0, 3),
        (1, 0),
        (1, 1),
        (1, 2),
        (2, 0),
        (2, 2),
        (3, 0),
    ];
    const HIGH: [(u8, u8); 8] = [
        (3, 4),
        (4, 0),
        (4, 3),
        (5, 0),
        (5, 3),
        (5, 5),
        (5, 6),
        (5, 7),
    ];
    let (course, fret) = if white {
        HIGH[col.min(7)]
    } else {
        LOW[col.min(7)]
    };
    Hit::Pluck {
        course,
        fret: if jump { fret + 1 } else { fret },
        vel: if jump { 0.8 } else { 0.62 },
    }
}

/// The thumb's bass under a move, as a ragtime-blues picker alternates it: the low E, then its octave.
pub fn thumb(n: usize) -> Hit {
    let (course, fret) = if n.is_multiple_of(2) { (0, 0) } else { (2, 2) };
    Hit::Pluck {
        course,
        fret,
        vel: 0.42,
    }
}
