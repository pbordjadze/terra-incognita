//! The sound, as a puppet film's of 1952 was made: played in a studio and printed as an optical track
//! beside the picture (its highs cut where the slit and grain blur them, its faint hiss). The tale Caprino's
//! film tells is a boy's fiddle that sets everyone dancing, so here the orcas' calls are fiddles: each
//! person's orca its own (a violin, a Hardanger fiddle with its sympathetic strings ringing, a viola, a
//! cello), the pod's own muted; a call glides as an orca's pulsed calls do. A slap is the bass drum and the
//! timpani's crack (Similä and Ugarte heard "a loud banging sound"); a tail on the surface a splash of
//! noise; bubbles glassy blips; the herring a celesta's twinkle, quicker the tighter the ball; a fish eaten
//! a pizzicato; a gull landing a fiddle's squealed harmonic; under it all, the sea's hush and a low drone.
//!
//! Everything is made live from the sea (`Hit`s and the `Ears`), answering a touch at once; the room the
//! audio thread needs (its voices and the studio's reverb) is made in `prepare`, never on its own thread.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, fall, optical::Track, rest, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a call: which fiddle (0..3 a person's, 4 the pod's), its pitch at four points (Hz), how long, how
    /// strong, where
    Call {
        who: u8,
        pitch: [f32; 4],
        dur: f32,
        vel: f32,
        pan: f32,
    },
    Slap {
        vel: f32,
        pan: f32,
        big: bool,
    },
    Splash {
        vel: f32,
        pan: f32,
    },
    Bubbles {
        vel: f32,
        pan: f32,
    },
    Eat {
        pan: f32,
    },
    Gull {
        pan: f32,
    },
}

const MOST_HITS: usize = 32;

struct Queue {
    hits: [Option<Hit>; MOST_HITS],
    n: usize,
}

/// What the sea tells the sound every frame: how tight the ball, the boil.
#[derive(Default)]
pub struct Ears {
    dense: AtomicU32,
    boil: AtomicU32,
}

fn set(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Clone)]
pub struct Sound {
    q: Arc<Mutex<Queue>>,
    ears: Arc<Ears>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            q: Arc::new(Mutex::new(Queue {
                hits: [None; MOST_HITS],
                n: 0,
            })),
            ears: Arc::new(Ears::default()),
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.q.lock() {
            if q.n < MOST_HITS {
                let n = q.n;
                q.hits[n] = Some(h);
                q.n += 1;
            }
        }
    }

    pub fn hear(&self, dense: f64, boil: f64) {
        set(&self.ears.dense, dense.clamp(0.0, 1.0) as f32);
        set(&self.ears.boil, boil.clamp(0.0, 1.0) as f32);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Studio::new(self.q.clone(), self.ears.clone()))
    }
}

/// One fiddle playing one call.
#[derive(Clone, Copy, Default)]
struct Fiddle {
    on: bool,
    who: u8,
    pitch: [f32; 4],
    dur: f32,
    t: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    freq: f32,
    env: f32,
    vib: f32,
    body: [Svf; 3],
    strings: [Svf; 2],
    hair: OnePole,
    mute: OnePole,
}

impl Fiddle {
    fn target(&self) -> f32 {
        let u = (self.t / self.dur.max(1e-3)).clamp(0.0, 1.0) * 3.0;
        let i = (u.floor() as usize).min(2);
        let f = u - i as f32;
        let f = f * f * (3.0 - 2.0 * f);
        self.pitch[i] + (self.pitch[i + 1] - self.pitch[i]) * f
    }

    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let target = self.target();
        if self.freq <= 0.0 {
            self.freq = target;
        }
        self.freq += (target - self.freq) * (1.0 - (-dt / 0.012).exp());
        self.vib = (self.vib + 5.4 * dt).fract();
        let depth = 0.007 * ((self.t - 0.12) / 0.15).clamp(0.0, 1.0);
        let f = self.freq * (1.0 + depth * voice::sine(self.vib));
        self.phase = (self.phase + f * dt).fract();
        let open = self.t < self.dur;
        let tau = if open { 0.035 } else { 0.09 };
        let goal = if open { 1.0 } else { 0.0 };
        self.env = rest(self.env + (goal - self.env) * (1.0 - (-dt / tau).exp()));
        self.t += dt;
        if !open && self.env < 1e-4 {
            self.on = false;
        }
        // the bowed string: a saw, its corner softened, the bow's hair a breath of noise
        let saw = 2.0 * self.phase - 1.0;
        let hair = self.hair.low(n.white(), 3000.0, sr) * 0.25;
        let x = (saw + hair) * self.env;
        // the body's resonances: each instrument's own
        let (b, scale) = match self.who {
            0 => ([290.0, 1200.0, 2900.0], 1.0),
            1 => ([280.0, 1050.0, 2600.0], 1.0),
            2 => ([220.0, 800.0, 2100.0], 0.9),
            3 => ([110.0, 420.0, 1300.0], 0.9),
            _ => ([260.0, 900.0, 2000.0], 0.7),
        };
        let mut y = 0.0;
        for (k, hz) in b.iter().enumerate() {
            y += self.body[k].tick(x, *hz, 0.5, sr).band * [0.9, 0.7, 0.45][k];
        }
        y += x * 0.12;
        // a Hardanger fiddle's sympathetic strings, ringing under the bowed one
        if self.who == 1 {
            let d = self.strings[0].tick(y, 587.3, 0.02, sr).band;
            let a = self.strings[1].tick(y, 880.0, 0.02, sr).band;
            y += (d + a) * 0.35;
        }
        // the pod's fiddles are muted
        if self.who >= 4 {
            y = self.mute.low(y, 1400.0, sr);
        }
        y * self.vel * scale
    }
}

/// A struck drum, a splash, a pluck: one shared shape, its colour by kind.
#[derive(Clone, Copy, Default)]
struct Strike {
    on: bool,
    kind: u8,
    t: f32,
    vel: f32,
    pan: f32,
    hz: f32,
    phase: f32,
    f: Svf,
    big: bool,
}

const SLAP: u8 = 0;
const SPLASH: u8 = 1;
const BUBBLE: u8 = 2;
const PLUCK: u8 = 3;
const CELESTA: u8 = 4;

impl Strike {
    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        let dt = 1.0 / sr;
        let t = self.t;
        self.t += dt;
        let y = match self.kind {
            SLAP => {
                // the drum's skin: a low note falling, and the crack of the stick on it
                let hz = 52.0 + 40.0 * fall(t, 0.05);
                self.phase = (self.phase + hz * dt).fract();
                let body = voice::sine(self.phase) * fall(t, if self.big { 0.6 } else { 0.32 });
                let crack = self.f.tick(n.white(), 1800.0, 0.8, sr).band * fall(t, 0.025) * 2.5;
                let ring = if self.big {
                    self.f.tick(n.white(), 5200.0, 0.3, sr).band * fall(t, 1.2) * 0.25
                } else {
                    0.0
                };
                if t > 2.4 {
                    self.on = false;
                }
                body * 1.3 + crack + ring
            }
            SPLASH => {
                if t > 0.8 {
                    self.on = false;
                }
                self.f.tick(n.white(), 1300.0 - 500.0 * t, 1.2, sr).band * fall(t, 0.18) * 1.8
            }
            BUBBLE => {
                // a run of blips, each a rising glassy note (a bubble's ring rises as it frees itself)
                let k = (t / 0.045).floor();
                let tt = t - k * 0.045;
                let hz = self.hz * (1.0 + 0.15 * k) * (1.0 + 2.5 * tt);
                self.phase = (self.phase + hz * dt).fract();
                if k > 7.0 {
                    self.on = false;
                }
                voice::sine(self.phase) * fall(tt, 0.012) * (1.0 - k / 8.0)
            }
            PLUCK => {
                self.phase = (self.phase + self.hz * dt).fract();
                if t > 0.5 {
                    self.on = false;
                }
                let s = 2.0 * self.phase - 1.0;
                self.f.tick(s, self.hz * 3.0, 0.6, sr).low * fall(t, 0.09)
            }
            _ => {
                // the celesta: a struck bar, its fundamental and its fourth partial
                self.phase = (self.phase + self.hz * dt).fract();
                if t > 1.6 {
                    self.on = false;
                }
                (voice::sine(self.phase) + 0.3 * voice::sine(self.phase * 4.0) * fall(t, 0.08))
                    * fall(t, 0.5)
            }
        };
        y * self.vel
    }
}

/// A comb or all-pass line for the studio's room, its length made in `prepare`.
struct Line {
    buf: Vec<f32>,
    len: usize,
    at: usize,
    store: f32,
}

impl Line {
    fn new() -> Line {
        Line {
            buf: Vec::new(),
            len: 1,
            at: 0,
            store: 0.0,
        }
    }
    fn size(&mut self, secs: f32, rate: f32) {
        let n = ((secs * rate) as usize).max(1);
        self.buf = vec![0.0; n];
        self.len = n;
        self.at = 0;
    }
    fn comb(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let y = self.buf[self.at % self.len];
        self.store = rest(y * (1.0 - damp) + self.store * damp);
        self.buf[self.at % self.len] = rest(x + self.store * fb);
        self.at = (self.at + 1) % self.len;
        y
    }
    fn allpass(&mut self, x: f32) -> f32 {
        let b = self.buf[self.at % self.len];
        let y = b - x;
        self.buf[self.at % self.len] = rest(x + b * 0.5);
        self.at = (self.at + 1) % self.len;
        y
    }
}

pub struct Studio {
    q: Arc<Mutex<Queue>>,
    ears: Arc<Ears>,
    fiddles: [Fiddle; 8],
    strikes: [Strike; 16],
    noise: Noise,
    pink: Pink,
    sea: Svf,
    drone: [f32; 2],
    track: [Track; 2],
    combs: [Line; 4],
    alls: [Line; 2],
    room: OnePole,
    twinkle: f32,
    sr: f32,
}

const COMBS: [f32; 4] = [0.0297, 0.0371, 0.0411, 0.0437];
const ALLS: [f32; 2] = [0.005, 0.0017];
/// The celesta's notes: a pentatonic scale on D.
const SCALE: [f32; 7] = [1174.7, 1318.5, 1480.0, 1760.0, 1975.5, 2349.3, 2637.0];

impl Studio {
    fn new(q: Arc<Mutex<Queue>>, ears: Arc<Ears>) -> Studio {
        let mut s = Studio {
            q,
            ears,
            fiddles: [Fiddle::default(); 8],
            strikes: [Strike::default(); 16],
            noise: Noise::new(0xCA70_5E11),
            pink: Pink::default(),
            sea: Svf::default(),
            drone: [0.0; 2],
            track: [Track::new(6500.0, 0.0025), Track::new(6500.0, 0.0025)],
            combs: [Line::new(), Line::new(), Line::new(), Line::new()],
            alls: [Line::new(), Line::new()],
            room: OnePole::default(),
            twinkle: 0.0,
            sr: 48_000.0,
        };
        s.prepare(48_000.0);
        s
    }

    fn strike(&mut self, kind: u8, vel: f32, pan: f32, hz: f32, big: bool) {
        let i = self.strikes.iter().position(|s| !s.on).unwrap_or_else(|| {
            (0..16)
                .max_by(|&a, &b| self.strikes[a].t.total_cmp(&self.strikes[b].t))
                .unwrap_or(0)
        });
        self.strikes[i] = Strike {
            on: true,
            kind,
            t: 0.0,
            vel,
            pan,
            hz,
            phase: 0.0,
            f: Svf::default(),
            big,
        };
    }

    fn take(&mut self) {
        let mut got = [None; MOST_HITS];
        if let Ok(mut q) = self.q.try_lock() {
            got[..q.n].copy_from_slice(&q.hits[..q.n]);
            q.n = 0;
        }
        for h in got.into_iter().flatten() {
            match h {
                Hit::Call {
                    who,
                    pitch,
                    dur,
                    vel,
                    pan,
                } => {
                    let i = self.fiddles.iter().position(|f| !f.on).unwrap_or_else(|| {
                        (0..8)
                            .max_by(|&a, &b| self.fiddles[a].t.total_cmp(&self.fiddles[b].t))
                            .unwrap_or(0)
                    });
                    self.fiddles[i] = Fiddle {
                        on: true,
                        who,
                        pitch,
                        dur,
                        vel,
                        pan,
                        ..Fiddle::default()
                    };
                }
                Hit::Slap { vel, pan, big } => self.strike(SLAP, vel, pan, 0.0, big),
                Hit::Splash { vel, pan } => self.strike(SPLASH, vel, pan, 0.0, false),
                Hit::Bubbles { vel, pan } => {
                    let hz = 700.0 + 500.0 * self.noise.uniform();
                    self.strike(BUBBLE, vel, pan, hz, false)
                }
                Hit::Eat { pan } => {
                    let hz =
                        392.0 * [1.0, 1.122, 1.335, 1.498][(self.noise.uniform() * 3.99) as usize];
                    self.strike(PLUCK, 0.35, pan, hz, false)
                }
                Hit::Gull { pan } => self.fiddles_squeal(pan),
            }
        }
    }

    fn fiddles_squeal(&mut self, pan: f32) {
        if let Some(f) = self.fiddles.iter_mut().find(|f| !f.on) {
            *f = Fiddle {
                on: true,
                who: 0,
                pitch: [2800.0, 3300.0, 3000.0, 2400.0],
                dur: 0.32,
                vel: 0.12,
                pan,
                ..Fiddle::default()
            };
        }
    }
}

impl Synth for Studio {
    fn prepare(&mut self, rate: f64) {
        let r = rate as f32;
        self.sr = r;
        for (l, s) in self.combs.iter_mut().zip(COMBS) {
            l.size(s, r);
        }
        for (l, s) in self.alls.iter_mut().zip(ALLS) {
            l.size(s, r);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, _rate: f64) {
        self.take();
        let sr = self.sr;
        let dense = get(&self.ears.dense);
        let boil = get(&self.ears.boil);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for f in self.fiddles.iter_mut().filter(|f| f.on) {
                let y = f.tick(&mut self.noise, sr);
                let (a, b) = voice::pan(f.pan);
                l += y * a;
                r += y * b;
            }
            // the herring's twinkle, quicker as the ball tightens
            self.twinkle += (0.4 + 9.0 * dense * dense + 12.0 * boil) / sr;
            if self.twinkle >= 1.0 {
                self.twinkle -= 1.0;
                let k = (self.noise.uniform() * 6.99) as usize;
                let pan = self.noise.white() * 0.7;
                self.strike(CELESTA, 0.05 + 0.05 * dense, pan, SCALE[k.min(6)], false);
            }
            for s in self.strikes.iter_mut().filter(|s| s.on) {
                let y = s.tick(&mut self.noise, sr);
                let (a, b) = voice::pan(s.pan);
                l += y * a;
                r += y * b;
            }
            // the sea's hush and the drone on D and A, a little louder as the ball tightens
            let hush = self
                .sea
                .tick(self.pink.tick(self.noise.white()), 380.0, 1.4, sr)
                .low
                * 0.14;
            self.drone[0] = (self.drone[0] + 73.4 / sr).fract();
            self.drone[1] = (self.drone[1] + 110.0 / sr).fract();
            let dr = (voice::sine(self.drone[0]) + 0.6 * voice::sine(self.drone[1]))
                * (0.025 + 0.03 * dense);
            l += hush + dr;
            r += hush * 0.9 + dr;
            // the studio's room
            let send = self.room.low((l + r) * 0.5, 4000.0, sr);
            let mut wet = 0.0;
            for c in &mut self.combs {
                wet += c.comb(send, 0.74, 0.3);
            }
            for a in &mut self.alls {
                wet = a.allpass(wet);
            }
            l += wet * 0.11;
            r += wet * 0.11;
            let l = voice::soft(self.track[0].tick(l * 0.9, sr) * 1.4);
            let r = voice::soft(self.track[1].tick(r * 0.9, sr) * 1.4);
            voice::put(frame, l, r);
        }
    }
}

/// A call's shape for each orca: its pitch at four points, gliding up and turning down (Hz).
pub fn call(who: u8, k: u32, rise: bool) -> [f32; 4] {
    let base = match who {
        0 => 660.0,
        1 => 587.3,
        2 => 440.0,
        3 => 220.0,
        _ => 520.0,
    };
    let shapes: [[f32; 4]; 4] = [
        [1.0, 1.26, 1.5, 1.12],
        [1.12, 1.5, 1.34, 1.0],
        [0.9, 1.0, 1.34, 1.5],
        [1.0, 1.5, 1.68, 1.26],
    ];
    let s = shapes[(k % 4) as usize];
    if rise {
        s.map(|x| base * x)
    } else {
        [s[3], s[2], s[1], s[0]].map(|x| base * x * 0.84)
    }
}

/// Where on the stereo stage an angle round the ball is heard.
pub fn pan_of(a: f64) -> f32 {
    (a.cos() * 0.8) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_makes_sound_and_never_a_nan() {
        let s = Sound::default();
        let mut syn = s.synth();
        syn.prepare(44_100.0);
        s.hit(Hit::Slap {
            vel: 1.0,
            pan: 0.0,
            big: true,
        });
        s.hit(Hit::Call {
            who: 1,
            pitch: call(1, 0, true),
            dur: 0.5,
            vel: 0.5,
            pan: 0.2,
        });
        s.hear(0.9, 1.0);
        let mut buf = vec![0.0; 2 * 44_100];
        syn.render(&mut buf, 2, 44_100.0);
        assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(buf.iter().map(|x| x.abs()).fold(0.0, f32::max) > 0.05);
    }
}
