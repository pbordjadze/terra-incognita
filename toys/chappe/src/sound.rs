//! The sound: a serinette, the small barrel organ of eighteenth-century France, pipes of a bird's pitch
//! (SOURCES.md, "The sound"), and the machine's own wood and iron, over the wind on the hills. Made live:
//!
//! - every signal finished is heard as two pipe notes, its left wing's then its right's, a pipe for each of
//!   the seven positions, three pipes lower for a beam upright: the same signal sounds the same at every
//!   station, so a reader hears whether they copied it right. Their own loud and near, the stations beside
//!   quieter and to their side, a friend's on the lower, breathier stop of their own;
//! - the arms' notches clack as they turn, the beam's iron bosses thud as it comes to rest;
//! - a dispatch arrived whole: the serinette plays it through, every signal, and a cadence; one that came
//!   wrong plays with its wrong notes sour and falls away;
//! - a friend coming up is three notes rising on their stop; leaving, three falling;
//! - the wind, duller in mist, quieter at night;
//! - at night, when the line rests, the serinette turned slowly in a lit window: a quiet air of ours, on its
//!   lower stop, over and over until dawn.
//!
//! Drawn, not recorded: a pipe is a sine with a little of its octave and a chiff of breath at its start.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, sine, soft, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// The serinette's one rank of ten pipes (SOURCES.md: "ten metal pipes at 2' pitch"), here C major from the
/// C an octave above middle C: a beam upright plays a wing's position on the lower seven, level on the upper.
pub const PIPES_HZ: [f32; 10] = [
    523.25, 587.33, 659.25, 698.46, 783.99, 880.0, 987.77, 1046.5, 1174.66, 1318.51,
];
const MAX_CUES: usize = 64;
const PIPES: usize = 20;
const CLICKS: usize = 12;

/// One thing to sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A pipe note: when (seconds from now), its pitch, how long, how loud, where (-1 left to 1 right),
    /// and its stop (0 the serinette's bright one, 1 the friend's lower and breathier).
    Pipe {
        wait: f32,
        f: f32,
        len: f32,
        amp: f32,
        pan: f32,
        stop: u8,
    },
    /// A wooden notch clacking; `dull` 0 near, 1 far off.
    Click { amp: f32, pan: f32, dull: f32 },
    /// The beam's bosses coming to rest.
    Thunk { amp: f32, pan: f32, dull: f32 },
}

pub struct Ears {
    cues: [Option<Cue>; MAX_CUES],
    n: usize,
    /// The wind (0 to 1), the mist's muffle (0 to 1), and whether the reader's arms are on the ropes.
    pub wind: f32,
    pub mist: f32,
    pub rope: f32,
    /// How far into the night it is (0 day, 1 full night).
    pub night: f32,
}

#[derive(Clone)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Default for Sound {
    fn default() -> Self {
        Sound(Arc::new(Mutex::new(Ears {
            cues: [None; MAX_CUES],
            n: 0,
            wind: 0.5,
            mist: 0.0,
            rope: 0.0,
            night: 0.0,
        })))
    }
}

impl Sound {
    pub fn tell(&self, cues: &[Cue], wind: f32, mist: f32, rope: f32) {
        if let Ok(mut e) = self.0.lock() {
            for c in cues {
                if e.n < MAX_CUES {
                    let n = e.n;
                    e.cues[n] = Some(*c);
                    e.n += 1;
                }
            }
            e.wind = wind;
            e.mist = mist;
            e.rope = rope;
        }
    }

    /// How far into the night it is (0 day, 1 full night), for the night's air.
    pub fn night(&self, n: f32) {
        if let Ok(mut e) = self.0.lock() {
            e.night = if n.is_finite() {
                n.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        let _ = sine(0.25);
        Box::new(Organ::new(self.0.clone()))
    }
}

/// A signal's two notes: the left wing's degree, then the right's; a beam upright a fifth lower.
pub fn notes(sig: crate::sig::Sig) -> [f32; 2] {
    let from = if sig.reg == crate::sig::V { 0 } else { 3 };
    let d = |p: u8| PIPES_HZ[from + (p.clamp(1, 7) - 1) as usize];
    [d(sig.l), d(sig.r)]
}

/// The night's air: (pipe, beats); a pipe past the rank is a rest.
const AIR: [(usize, f32); 25] = [
    (2, 1.0),
    (4, 1.0),
    (5, 1.0),
    (4, 1.0),
    (2, 1.0),
    (1, 0.5),
    (0, 0.5),
    (1, 2.0),
    (2, 1.0),
    (4, 1.0),
    (7, 1.0),
    (6, 0.5),
    (5, 0.5),
    (4, 1.0),
    (5, 1.0),
    (4, 2.0),
    (2, 1.0),
    (1, 1.0),
    (0, 1.0),
    (1, 1.0),
    (2, 1.0),
    (1, 1.0),
    (0, 3.0),
    (99, 2.0),
    (99, 1.0),
];
/// The night air's beat (s): the crank turned slowly.
const AIR_BEAT: f32 = 0.62;
/// How loud the night's air is at full night (the day's signals play near 1).
const AIR_AMP: f32 = 0.06;

/// The serinette in the window at night, one pipe at a time, legato.
#[derive(Clone, Copy, Default)]
struct Air {
    i: usize,
    t: f32,
    phase: f32,
    level: f32,
    chiff: Svf,
}

impl Air {
    fn tick(&mut self, night: f32, breath: f32, dt: f32, sr: f32) -> f32 {
        // the air fades in as the night comes and out at dawn, always from where it was
        self.level += (night - self.level) * (dt * 0.5).min(1.0);
        if self.level < 0.002 {
            return 0.0;
        }
        let (pipe, beats) = AIR[self.i % AIR.len()];
        let len = beats * AIR_BEAT;
        self.t += dt;
        if self.t >= len {
            self.t -= len;
            self.i = (self.i + 1) % AIR.len();
        }
        let Some(f) = PIPES_HZ.get(pipe).map(|f| f * 0.5) else {
            return 0.0;
        };
        let env =
            (self.t / 0.05).min(1.0) * (1.0 - ((self.t - (len - 0.12)) / 0.12).clamp(0.0, 1.0));
        self.phase = (self.phase + f * dt).fract();
        let tone = sine(self.phase) + 0.1 * sine(self.phase * 2.0);
        let chiff = self.chiff.tick(breath, f * 2.0, 0.3, sr).band * (-self.t / 0.04).exp() * 0.6;
        (tone * 0.8 + chiff + breath * 0.03) * env * self.level * AIR_AMP
    }
}

#[derive(Clone, Copy, Default)]
struct Pipe {
    wait: f32,
    f: f32,
    len: f32,
    amp: f32,
    pan: f32,
    stop: u8,
    t: f32,
    phase: f32,
    live: bool,
    chiff: Svf,
}

#[derive(Clone, Copy, Default)]
struct Knock {
    t: f32,
    amp: f32,
    pan: f32,
    dull: f32,
    thunk: bool,
    live: bool,
    body: Svf,
    phase: f32,
}

struct Organ {
    ears: Arc<Mutex<Ears>>,
    pipes: [Pipe; PIPES],
    knocks: [Knock; CLICKS],
    noise: Noise,
    pink: Pink,
    wind_f: Svf,
    wind_l: OnePole,
    gust: f32,
    gust_to: f32,
    gust_t: f32,
    wind: f32,
    mist: f32,
    rope: f32,
    rope_f: Svf,
    rope_ph: f32,
    night: f32,
    air: Air,
}

impl Organ {
    fn new(ears: Arc<Mutex<Ears>>) -> Organ {
        Organ {
            ears,
            pipes: [Pipe::default(); PIPES],
            knocks: [Knock::default(); CLICKS],
            noise: Noise::new(0x1794_0815),
            pink: Pink::default(),
            wind_f: Svf::default(),
            wind_l: OnePole::default(),
            gust: 0.5,
            gust_to: 0.5,
            gust_t: 0.0,
            wind: 0.5,
            mist: 0.0,
            rope: 0.0,
            rope_f: Svf::default(),
            rope_ph: 0.0,
            night: 0.0,
            air: Air::default(),
        }
    }

    fn take(&mut self) {
        let ears = self.ears.clone();
        let Ok(mut e) = ears.try_lock() else {
            return;
        };
        let n = e.n;
        for i in 0..n {
            if let Some(c) = e.cues[i].take() {
                self.start(c);
            }
        }
        e.n = 0;
        self.wind = e.wind.clamp(0.0, 1.0);
        self.mist = e.mist.clamp(0.0, 1.0);
        self.rope = e.rope.clamp(0.0, 1.0);
        self.night = e.night;
    }

    fn start(&mut self, c: Cue) {
        match c {
            Cue::Pipe {
                wait,
                f,
                len,
                amp,
                pan,
                stop,
            } => {
                let slot = self
                    .pipes
                    .iter()
                    .position(|p| !p.live)
                    .unwrap_or_else(|| oldest(&self.pipes));
                self.pipes[slot] = Pipe {
                    wait: wait.max(0.0),
                    f: f.clamp(100.0, 4000.0),
                    len: len.clamp(0.03, 4.0),
                    amp: amp.clamp(0.0, 1.0),
                    pan: pan.clamp(-1.0, 1.0),
                    stop,
                    live: true,
                    ..Default::default()
                };
            }
            Cue::Click { amp, pan, dull } | Cue::Thunk { amp, pan, dull } => {
                let thunk = matches!(c, Cue::Thunk { .. });
                let slot = self.knocks.iter().position(|k| !k.live).unwrap_or(0);
                self.knocks[slot] = Knock {
                    amp: amp.clamp(0.0, 1.0),
                    pan: pan.clamp(-1.0, 1.0),
                    dull: dull.clamp(0.0, 1.0),
                    thunk,
                    live: true,
                    ..Default::default()
                };
            }
        }
    }

    fn pipe(&mut self, i: usize, dt: f32, sr: f32) -> (f32, f32) {
        let breath = self.noise.white();
        let p = &mut self.pipes[i];
        if !p.live {
            return (0.0, 0.0);
        }
        if p.wait > 0.0 {
            p.wait -= dt;
            return (0.0, 0.0);
        }
        p.t += dt;
        let attack = if p.stop == 0 { 0.012 } else { 0.03 };
        let env = (p.t / attack).min(1.0) * (1.0 - ((p.t - p.len) / 0.07).clamp(0.0, 1.0));
        if p.t > p.len + 0.08 {
            p.live = false;
            return (0.0, 0.0);
        }
        // the pipe speaks a little sharp at first, as a small flue pipe overblown does
        let f = p.f * (1.0 + 0.012 * (-p.t / 0.02).exp());
        p.phase = (p.phase + f * dt).fract();
        let tone = if p.stop == 0 {
            sine(p.phase) + 0.22 * sine(p.phase * 2.0) + 0.06 * sine(p.phase * 3.0)
        } else {
            sine(p.phase) + 0.08 * sine(p.phase * 2.0)
        };
        let chiff_amt = (-p.t / 0.025).exp() * if p.stop == 0 { 0.5 } else { 0.8 };
        let chiff = p.chiff.tick(breath, p.f * 2.0, 0.3, sr).band * chiff_amt;
        let air = breath * if p.stop == 0 { 0.015 } else { 0.06 };
        let s = (tone * 0.8 + chiff + air) * env * p.amp;
        let (l, r) = pan(p.pan);
        (s * l, s * r)
    }

    fn knock(&mut self, i: usize, dt: f32, sr: f32) -> (f32, f32) {
        let n = self.noise.white();
        let k = &mut self.knocks[i];
        if !k.live {
            return (0.0, 0.0);
        }
        k.t += dt;
        let s = if k.thunk {
            if k.t > 0.3 {
                k.live = false;
                return (0.0, 0.0);
            }
            k.phase = (k.phase + (90.0 + 40.0 * (-k.t / 0.03).exp()) * dt).fract();
            let body = sine(k.phase) * (-k.t / 0.09).exp();
            let iron =
                k.body.tick(n, 2600.0 * (1.0 - 0.6 * k.dull), 0.15, sr).band * (-k.t / 0.04).exp();
            body * 0.9 + iron * 0.5 * (1.0 - k.dull)
        } else {
            if k.t > 0.06 {
                k.live = false;
                return (0.0, 0.0);
            }
            let wood = k
                .body
                .tick(n, 1700.0 * (1.0 - 0.55 * k.dull), 0.25, sr)
                .band;
            wood * (-k.t / 0.012).exp() * 2.2
        };
        let s = s * k.amp;
        let (l, r) = pan(k.pan);
        (s * l, s * r)
    }

    fn wind(&mut self, dt: f32, sr: f32) -> f32 {
        self.gust_t -= dt;
        if self.gust_t <= 0.0 {
            self.gust_to = 0.3 + 0.7 * self.noise.uniform();
            self.gust_t = 1.5 + 3.0 * self.noise.uniform();
        }
        self.gust += (self.gust_to - self.gust) * dt * 0.6;
        let w = self.pink.tick(self.noise.white());
        let corner = 380.0 + 700.0 * self.gust * (1.0 - 0.7 * self.mist);
        let s = self.wind_f.tick(w, corner, 0.9, sr).low;
        let lvl = self
            .wind_l
            .low(self.wind * (0.4 + 0.6 * self.gust), 2.0, sr);
        // kept low under the pipes (about 10 dB under the first cut, the whole raised after): a bed, not the voice
        s * lvl * 0.187
    }

    fn rope(&mut self, dt: f32, sr: f32) -> f32 {
        if self.rope < 0.001 {
            return 0.0;
        }
        self.rope_ph = (self.rope_ph + 19.0 * dt).fract();
        let grain = 0.5 + 0.5 * sine(self.rope_ph);
        let n = self.noise.white();
        self.rope_f.tick(n, 620.0, 0.12, sr).band * grain * self.rope * 0.35
    }
}

fn oldest(p: &[Pipe]) -> usize {
    let mut best = 0;
    for (i, x) in p.iter().enumerate() {
        if x.t > p[best].t {
            best = i;
        }
    }
    best
}

impl Synth for Organ {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = rate.max(8000.0) as f32;
        let dt = 1.0 / sr;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let mut l = 0.0;
            let mut r = 0.0;
            for i in 0..PIPES {
                let (a, b) = self.pipe(i, dt, sr);
                l += a;
                r += b;
            }
            for i in 0..CLICKS {
                let (a, b) = self.knock(i, dt, sr);
                l += a;
                r += b;
            }
            let w = self.wind(dt, sr);
            let rope = self.rope(dt, sr);
            let breath = self.noise.white();
            let air = self.air.tick(self.night, breath, dt, sr);
            l += w * 0.9 + rope + air * 0.9;
            r += w * 1.05 + rope + air * 1.1;
            put(frame, soft(l * 1.3), soft(r * 1.3));
        }
    }
}
