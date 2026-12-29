//! The sound, as the Hubleys made Moonbird's: documentary sound, a real thing recorded close on a tape
//! machine and cut into the film (theirs was their sons at play; ours is the swarm itself, as Seeley's team
//! put small microphones by their swarms). The bees make it: the cluster's low hum of wings, each waggle run
//! a buzz pulsing at the waggle's own rate, a head-butt's short high beep, the piping's rising rev before
//! liftoff, the roar as the swarm goes up; under them the surf on Appledore's ledges. Then the tape of
//! 1959: quarter-inch at 7½ inches a second, its hiss, its wow and flutter, its soft saturation, its top
//! end rolled off.
//!
//! Every voice is made from oscillators and noise on the audio thread, in buffers made before it starts:
//! nothing is recorded, nothing allocated while it plays.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a waggle run for a box: `player` when a finger danced it
    Waggle { site: usize, player: bool },
    /// a head-butt on a dancer of `site`
    Stop { site: usize },
    /// a scout piping on the cluster
    Pipe,
    /// the swarm lifting off (`go`: it flies away; else it can't, and settles)
    Liftoff { go: bool },
    /// a herring gull calling over the island
    Gull { pan: f32 },
    /// the match won by `site`: its scouts' piping as a chord, note by note, then held
    Won { site: usize },
}

const MAX_HITS: usize = 48;
const VOICES: usize = 24;

struct Shared {
    hits: Vec<Hit>,
}

/// What the scene says continuously: how busy the swarm is, how warm, how loud in the air.
#[derive(Default)]
pub struct Ears {
    pub busy: Ear,
    pub warm: Ear,
}

#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MAX_HITS),
            })),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Tape::new(self.shared.clone(), self.ears.clone()))
    }
}

/// Where each box's sound sits, left to right (bottom, right, top, left of the table).
const PAN: [f32; 4] = [0.0, 0.6, 0.0, -0.6];
/// Each box's buzz a little apart in pitch, so a table hears whose dance it was.
const BUZZ: [f32; 4] = [236.0, 262.0, 212.0, 290.0];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Off,
    Buzz,
    Beep,
    Pipe,
    Roar,
    Gull,
    Chord,
}

#[derive(Clone, Copy)]
struct Voice {
    kind: Kind,
    t: f32,
    dur: f32,
    f: f32,
    amp: f32,
    pan: f32,
    ph: [f32; 3],
    go: bool,
}

const OFF: Voice = Voice {
    kind: Kind::Off,
    t: 0.0,
    dur: 0.0,
    f: 0.0,
    amp: 0.0,
    pan: 0.0,
    ph: [0.0; 3],
    go: false,
};

/// The tape machine's delay line, for wow and flutter: long enough for its deepest wobble at any rate.
const LINE: usize = 4096;

struct Tape {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    taken: [Option<Hit>; MAX_HITS],
    voices: [Voice; VOICES],
    hum: [f32; 6],
    hum_f: [f32; 6],
    busy: Glide,
    warm: Glide,
    surf: Pink,
    surf_lp: OnePole,
    hiss: Pink,
    noise: Noise,
    roar_bp: Svf,
    line: [[f32; 2]; LINE],
    w: usize,
    wow: f32,
    flutter: f32,
    top: [OnePole; 2],
    low: [OnePole; 2],
    swell: f32,
}

impl Tape {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Tape {
        Tape {
            shared,
            ears,
            taken: [None; MAX_HITS],
            voices: [OFF; VOICES],
            hum: [0.0, 0.17, 0.39, 0.55, 0.71, 0.9],
            hum_f: [226.0, 231.5, 238.0, 244.0, 219.0, 252.0],
            busy: Glide::default(),
            warm: Glide::default(),
            surf: Pink::default(),
            surf_lp: OnePole::default(),
            hiss: Pink::default(),
            noise: Noise::new(7),
            roar_bp: Svf::default(),
            line: [[0.0; 2]; LINE],
            w: 0,
            wow: 0.0,
            flutter: 0.0,
            top: [OnePole::default(); 2],
            low: [OnePole::default(); 2],
            swell: 0.0,
        }
    }

    fn start(&mut self, h: Hit) {
        let v = match h {
            Hit::Waggle { site, player } => Voice {
                kind: Kind::Buzz,
                dur: if player { 0.5 } else { 0.32 },
                f: BUZZ[site % 4],
                amp: if player { 0.26 } else { 0.07 },
                pan: PAN[site % 4],
                ..OFF
            },
            Hit::Stop { site } => Voice {
                kind: Kind::Beep,
                dur: 0.16,
                f: 380.0,
                amp: 0.2,
                pan: PAN[site % 4],
                ..OFF
            },
            Hit::Pipe => Voice {
                kind: Kind::Pipe,
                dur: 0.8,
                f: 180.0,
                amp: 0.17,
                pan: 0.0,
                ..OFF
            },
            Hit::Liftoff { go } => Voice {
                kind: Kind::Roar,
                dur: if go { 7.0 } else { 5.0 },
                f: 225.0,
                amp: 0.4,
                pan: 0.0,
                go,
                ..OFF
            },
            Hit::Gull { pan } => Voice {
                kind: Kind::Gull,
                dur: 0.55,
                f: 1500.0,
                amp: 0.05,
                pan,
                ..OFF
            },
            Hit::Won { site } => Voice {
                kind: Kind::Chord,
                dur: 3.4,
                f: 200.0 * (1.0 + 0.06 * site as f32),
                amp: 0.15,
                pan: PAN[site % 4] * 0.6,
                ..OFF
            },
        };
        // a free voice, or the oldest quiet one
        let slot = self
            .voices
            .iter()
            .position(|x| x.kind == Kind::Off)
            .unwrap_or_else(|| {
                let mut best = 0;
                for (i, x) in self.voices.iter().enumerate() {
                    if x.kind != Kind::Roar && x.t > self.voices[best].t {
                        best = i;
                    }
                }
                best
            });
        self.voices[slot] = v;
    }

    /// One voice's sample now (mono), moving it on by `dt`.
    fn voice(v: &mut Voice, dt: f32, white: f32) -> f32 {
        let t = v.t;
        v.t += dt;
        if v.t > v.dur {
            v.kind = Kind::Off;
            return 0.0;
        }
        let k = t / v.dur;
        match v.kind {
            Kind::Buzz => {
                // wings at ~240 Hz, pulsed at the waggle's ~15 a second
                v.ph[0] = (v.ph[0] + v.f * dt).fract();
                v.ph[1] = (v.ph[1] + 15.0 * dt).fract();
                let saw = 2.0 * v.ph[0] - 1.0;
                let tone = saw - saw * saw * saw * 0.6;
                let pulse = 0.5 - 0.5 * (TAU * v.ph[1]).cos();
                let env = (t / 0.02).min(1.0) * (1.0 - k).powi(2);
                tone * pulse * env * v.amp
            }
            Kind::Beep => {
                // the butt's jolt, then a short beep, falling a little
                let f = v.f * (1.0 - 0.12 * k);
                v.ph[0] = (v.ph[0] + f * dt).fract();
                let s = (TAU * v.ph[0]).sin() + 0.3 * (TAU * 2.0 * v.ph[0]).sin();
                let env = (t / 0.008).min(1.0) * (1.0 - k);
                let jolt = white * fall(t, 0.006) * 0.8;
                (s * env + jolt) * v.amp
            }
            Kind::Pipe => {
                // low to high, with harmonics, like a racing engine revving
                let f = v.f * (1.0 + 0.35 * k * k);
                v.ph[0] = (v.ph[0] + f * dt).fract();
                let p = v.ph[0];
                let s = (TAU * p).sin() + 0.5 * (TAU * 2.0 * p).sin() + 0.3 * (TAU * 3.0 * p).sin();
                v.ph[1] = (v.ph[1] + 9.0 * dt).fract();
                let throb = 0.75 + 0.25 * (TAU * v.ph[1]).sin();
                let env = (t / 0.05).min(1.0) * (1.0 - k).sqrt();
                s * throb * env * v.amp
            }
            Kind::Roar => {
                // the whole swarm's wings at once: a broad band of buzzing, rising as it climbs
                let rise = if v.go {
                    1.0 + 0.12 * k
                } else {
                    1.0 + 0.06 * (k * 6.0).sin()
                };
                let mut s = 0.0;
                for j in 0..3 {
                    let f = v.f * rise * (1.0 + 0.031 * j as f32);
                    v.ph[j] = (v.ph[j] + f * dt).fract();
                    let saw = 2.0 * v.ph[j] - 1.0;
                    s += saw;
                }
                let env = (t / 1.0).min(1.0) * (1.0 - k).powf(0.7);
                (s * 0.33 + white * 0.5) * env * v.amp
            }
            Kind::Gull => {
                // a herring gull's "kyow": a falling cry with a rough edge
                let f = v.f * (1.0 - 0.45 * k) * (1.0 + 0.02 * white);
                v.ph[0] = (v.ph[0] + f * dt).fract();
                v.ph[1] = (v.ph[1] + f * 2.01 * dt).fract();
                let s = (TAU * v.ph[0]).sin() * 0.7 + (TAU * v.ph[1]).sin() * 0.3;
                let env = (t / 0.04).min(1.0) * (1.0 - k) * (1.0 - k);
                s * env * v.amp
            }
            Kind::Chord => {
                // the piping's ~200 Hz, its fifth and its major third come in one by one, each revving up
                // into its note as a pipe does, then sound together and die away
                let mut s = 0.0;
                for (j, ratio) in [1.0f32, 1.5, 1.25].into_iter().enumerate() {
                    let on = t - 0.3 * j as f32;
                    if on < 0.0 {
                        continue;
                    }
                    let f = v.f * ratio * (0.9 + 0.1 * (on / 0.18).min(1.0));
                    v.ph[j] = (v.ph[j] + f * dt).fract();
                    let p = v.ph[j];
                    let tone =
                        (TAU * p).sin() + 0.4 * (TAU * 2.0 * p).sin() + 0.2 * (TAU * 3.0 * p).sin();
                    s += tone * (on / 0.04).min(1.0);
                }
                let env = (1.0 - k).powf(1.4);
                s * 0.4 * env * v.amp
            }
            Kind::Off => 0.0,
        }
    }
}

impl Synth for Tape {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.max(8000.0) as f32;
        let dt = 1.0 / sr;
        let n_taken = if let Ok(mut s) = self.shared.try_lock() {
            let n = s.hits.len().min(MAX_HITS);
            for (k, h) in s.hits.drain(..n).enumerate() {
                self.taken[k] = Some(h);
            }
            n
        } else {
            0
        };
        for k in 0..n_taken {
            if let Some(h) = self.taken[k].take() {
                self.start(h);
            }
        }
        let busy_to = self.ears.busy.get().clamp(0.0, 1.0);
        let warm_to = self.ears.warm.get().clamp(0.0, 1.0);
        let ch = channels.max(1);
        let roar_rate = Glide::rate(0.4, sr);
        for frame in out.chunks_mut(ch) {
            let busy = self.busy.to(busy_to, roar_rate);
            let warm = self.warm.to(warm_to, roar_rate);
            let white = self.noise.white();
            // the cluster's hum
            let mut hum = 0.0;
            for j in 0..6 {
                let f = self.hum_f[j] * (1.0 + 0.04 * warm);
                self.hum[j] = (self.hum[j] + f * dt).fract();
                let p = self.hum[j];
                hum += (TAU * p).sin() + 0.35 * (TAU * 2.0 * p).sin();
            }
            let hum = hum * (0.012 + 0.02 * busy + 0.03 * warm);
            // the surf on the ledges: slow swells of filtered noise
            self.swell = (self.swell + dt / 9.0).fract();
            let sw = 0.5 - 0.5 * (TAU * self.swell).cos();
            let surf = self
                .surf_lp
                .low(self.surf.tick(white), 500.0 + 700.0 * sw, sr)
                * (0.03 + 0.05 * sw * sw);
            let mut l = (hum + surf) * 0.8;
            let mut r = (hum + surf) * 0.8;
            let n2 = self.noise.white();
            for v in self.voices.iter_mut() {
                if v.kind == Kind::Off {
                    continue;
                }
                let mut s = Tape::voice(v, dt, n2);
                if v.kind == Kind::Roar {
                    s = self.roar_bp.tick(s, 420.0, 1.2, sr).band * 1.6 + s * 0.4;
                }
                let (gl, gr) = pan(v.pan);
                l += s * gl;
                r += s * gr;
            }
            // the tape: wow and flutter as a moving read head on a short delay
            self.wow = (self.wow + 0.55 * dt).fract();
            self.flutter = (self.flutter + 6.8 * dt).fract();
            let delay = 0.0035 * sr
                + 0.0009 * sr * (TAU * self.wow).sin()
                + 0.00012 * sr * (TAU * self.flutter).sin();
            self.line[self.w] = [settled(l), settled(r)];
            let read =
                (self.w as f32 - delay.clamp(1.0, (LINE - 2) as f32)).rem_euclid(LINE as f32);
            let i0 = read.floor() as usize % LINE;
            let i1 = (i0 + 1) % LINE;
            let fr = read - read.floor();
            self.w = (self.w + 1) % LINE;
            let mut o = [0.0f32; 2];
            for c in 0..2 {
                let x = self.line[i0][c] * (1.0 - fr) + self.line[i1][c] * fr;
                // saturation, the top end rolled off, the rumble cut
                let x = (x * 1.9).tanh() * 0.78;
                let x = self.top[c].low(x, 8500.0, sr);
                let lo = self.low[c].low(x, 70.0, sr);
                o[c] = rest(x - lo);
            }
            let hiss = self.hiss.tick(self.noise.white()) * 0.004;
            put(
                frame,
                (o[0] + hiss).clamp(-1.0, 1.0),
                (o[1] + hiss).clamp(-1.0, 1.0),
            );
        }
    }
}
