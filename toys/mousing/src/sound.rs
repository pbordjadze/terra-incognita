//! The sound: the South Bohemian dudy, the bagpipe of Strakonice and the Chod country, playing to the
//! hunt, on a 1960s print's optical track. The dudy is a mouth-blown or bellows-blown bag with a chanter
//! and one long drone two octaves below its keynote; it cannot stop between notes (the bag keeps
//! sounding), so its tunes run on, ornamented, and a note is left by sliding to the next.
//!
//! Here (our reading, from the instrument's make, not from Liška's score for the film):
//!   the drone: sounds while the fox hunts, sags and dies as the light goes, and starts again with the
//!     morning's squawk as the bag fills
//!   the chanter: a held crouch climbs the scale as the leap grows, so the leap can be heard; a catch
//!     plays a little cadence home (longer, the more knots), the best round an octave leap; a miss the
//!     bag's falling groan
//!   the meadow: the vole's rustle under the snow (high, crackling, placed left or right as it is: the
//!     game is listening for it), the snow's crunch at a step, the dive's thump, a fox's sneeze
//! all through a sound print's narrow band, its hiss and its sprocket wow.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise, Svf};
use toy_kit::Synth;

/// The keynote: the dudy's E♭ (its usual pitch), the chanter's, and the drone two octaves down.
const KEY: f32 = 311.13;
/// A major scale with the dudy's flattened seventh above (semitones).
const SCALE: [f32; 9] = [0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0, 14.0];

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a run of scale degrees, each `dur` seconds
    Phrase {
        notes: [i8; 8],
        len: u8,
        dur: f32,
    },
    /// the bag's groan: the chanter falls and stops
    Groan,
    /// a thump of snow (vel) at a place (pan)
    Thump {
        vel: f32,
        pan: f32,
    },
    /// a step's crunch
    Crunch {
        pan: f32,
    },
    Sneeze {
        pan: f32,
    },
    /// the leap's push off: the snow crunching under the hind feet
    Whoosh {
        pan: f32,
    },
    /// the jaws closing on a catch, sharp and dry
    Snap {
        pan: f32,
    },
    /// the vole caught: three falling squeaks
    Squeal {
        pan: f32,
    },
    /// the dive into empty snow: a soft, low flump
    Poof {
        pan: f32,
    },
    /// the vole that got away, up out of the snow: two rising chirps
    Chirp {
        pan: f32,
    },
    /// the drone stops (the bag emptied) or starts
    Drone {
        on: bool,
    },
}

const MAX_HITS: usize = 32;
/// The whole mix's level into the print (brings the film to about -16 LUFS).
const LEVEL: f32 = 1.55;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// the vole's rustle (0..1) and where it is (−1 west .. 1 east)
    rustle: f32,
    pan: f32,
    /// the crouch's degree on the scale, or below zero for none
    crouch: f32,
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
    pub fn set(&self, rustle: f32, pan: f32, crouch: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.rustle = rustle.clamp(0.0, 1.0);
            s.pan = pan.clamp(-1.0, 1.0);
            s.crouch = crouch;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A single reed on a cylindrical bore (the dudy's chanter and drone): odd harmonics, a square rounded
/// at its edges, brightened by blowing harder.
#[derive(Default, Clone, Copy)]
struct Reed {
    phase: f32,
}

impl Reed {
    #[inline]
    fn tick(&mut self, hz: f32, rate: f32, press: f32) -> f32 {
        self.phase = (self.phase + hz / rate).fract();
        let s = (TAU * self.phase).sin();
        let k = 1.5 + 4.0 * press;
        (k * s).tanh() * 0.8
    }
}

/// A short burst of shaped noise: a thump, a crunch, a sneeze.
#[derive(Clone, Copy)]
struct Burst {
    left: f32,
    len: f32,
    vel: f32,
    pan: f32,
    hz: f32,
    q: f32,
    /// a crunch is made of grains
    grains: bool,
    svf: Svf,
    /// waits before it sounds (a sneeze's two parts)
    delay: f32,
    /// how its pitch moves (octaves a second): a whoosh rises, a squeak falls
    sweep: f32,
}

const MAX_BURSTS: usize = 16;

impl Burst {
    fn base() -> Burst {
        Burst {
            left: 0.0,
            len: 0.0,
            vel: 0.0,
            pan: 0.0,
            hz: 400.0,
            q: 0.7,
            grains: false,
            svf: Svf::default(),
            delay: 0.0,
            sweep: 0.0,
        }
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    rate: f32,
    noise: Noise,
    drone: Reed,
    drone_on: f32,
    drone_want: f32,
    chanter: Reed,
    /// the chanter's pitch now (semitones over the key) and how loud
    pitch: f32,
    target: f32,
    level: f32,
    phrase: [i8; 8],
    phrase_len: u8,
    phrase_at: f32,
    phrase_dur: f32,
    playing: bool,
    groan: f32,
    rustle: f32,
    pan: f32,
    crouch: f32,
    rustle_f: Svf,
    crackle: f32,
    /// where the vole's scratching is in its run of steps (0..1)
    scurry: f32,
    bursts: [Option<Burst>; MAX_BURSTS],
    body: [Svf; 2],
    track: Track,
}

/// The optical track: its band, its hiss, its wow.
struct Track {
    hp: [Svf; 2],
    lp: [Svf; 2],
    delay: [[f32; 2]; 512],
    write: usize,
    wow: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            rate: 48_000.0,
            noise: Noise::new(0x00D0_D1E5),
            drone: Reed::default(),
            drone_on: 0.0,
            drone_want: 1.0,
            chanter: Reed::default(),
            pitch: 0.0,
            target: 0.0,
            level: 0.0,
            phrase: [0; 8],
            phrase_len: 0,
            phrase_at: 0.0,
            phrase_dur: 0.12,
            playing: false,
            groan: 0.0,
            rustle: 0.0,
            pan: 0.0,
            crouch: -1.0,
            rustle_f: Svf::default(),
            crackle: 0.0,
            scurry: 0.0,
            bursts: [None; MAX_BURSTS],
            body: [Svf::default(); 2],
            track: Track {
                hp: [Svf::default(); 2],
                lp: [Svf::default(); 2],
                delay: [[0.0; 2]; 512],
                write: 0,
                wow: 0.0,
            },
        }
    }

    fn burst(&mut self, b: Burst) {
        if let Some(slot) = self.bursts.iter_mut().find(|s| s.is_none()) {
            *slot = Some(b);
        }
    }

    fn take(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => {
                self.pending.append(&mut s.hits);
                self.rustle = s.rustle;
                self.pan = s.pan;
                self.crouch = s.crouch;
            }
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            let h = self.pending[i];
            self.play(h);
        }
        self.pending.clear();
    }

    /// A hit on the chanter or the drone, or else a noise of the meadow.
    fn play(&mut self, h: Hit) {
        match h {
            Hit::Phrase { notes, len, dur } => {
                self.phrase = notes;
                self.phrase_len = len.min(8);
                self.phrase_at = 0.0;
                self.phrase_dur = dur.max(0.04);
                self.playing = true;
                self.groan = 0.0;
            }
            Hit::Groan => {
                self.playing = false;
                self.groan = 0.7;
            }
            Hit::Drone { on } => {
                self.drone_want = if on { 1.0 } else { 0.0 };
                if on {
                    // the bag filling: the chanter squawks as it catches
                    self.phrase = [7, 0, 2, 0, 0, 0, 0, 0];
                    self.phrase_len = 4;
                    self.phrase_at = 0.0;
                    self.phrase_dur = 0.07;
                    self.playing = true;
                }
            }
            _ => self.noise(h),
        }
    }

    /// A noise of the meadow: a burst of shaped noise, or a few.
    fn noise(&mut self, h: Hit) {
        let base = Burst::base();
        match h {
            Hit::Thump { vel, pan } => self.burst(Burst {
                left: 0.22,
                len: 0.22,
                vel,
                pan,
                hz: 180.0,
                q: 0.6,
                ..base
            }),
            Hit::Crunch { pan } => {
                for k in 0..2 {
                    self.burst(Burst {
                        left: 0.07,
                        len: 0.07,
                        vel: 0.35,
                        pan,
                        hz: 2400.0,
                        q: 0.9,
                        grains: true,
                        delay: 0.17 * k as f32,
                        ..base
                    });
                }
            }
            Hit::Sneeze { pan } => {
                self.burst(Burst {
                    left: 0.18,
                    len: 0.18,
                    vel: 0.18,
                    pan,
                    hz: 1300.0,
                    q: 2.0,
                    ..base
                });
                self.burst(Burst {
                    left: 0.1,
                    len: 0.1,
                    vel: 0.6,
                    pan,
                    hz: 3200.0,
                    q: 1.0,
                    delay: 0.2,
                    ..base
                });
            }
            _ => self.call(h),
        }
    }

    /// The hunt's own noises: the leap's rush, the jaws, the vole's squeal and chirp.
    fn call(&mut self, h: Hit) {
        let base = Burst::base();
        match h {
            Hit::Whoosh { pan } => {
                // a short, low push and a crunch of packed snow, done in a tenth of a second
                self.burst(Burst {
                    left: 0.08,
                    len: 0.08,
                    vel: 0.7,
                    pan,
                    hz: 260.0,
                    q: 0.8,
                    ..base
                });
                for k in 0..2 {
                    self.burst(Burst {
                        left: 0.06,
                        len: 0.06,
                        vel: 0.55,
                        pan,
                        hz: 1700.0 + 500.0 * k as f32,
                        q: 1.1,
                        grains: true,
                        delay: 0.035 * k as f32,
                        ..base
                    });
                }
            }
            Hit::Snap { pan } => self.burst(Burst {
                left: 0.05,
                len: 0.05,
                vel: 1.1,
                pan,
                hz: 1500.0,
                q: 1.2,
                ..base
            }),
            Hit::Squeal { pan } => {
                for k in 0..3 {
                    self.burst(Burst {
                        left: 0.07,
                        len: 0.07,
                        vel: 0.9,
                        pan,
                        hz: 4200.0 - 500.0 * k as f32,
                        q: 14.0,
                        delay: 0.06 + 0.09 * k as f32,
                        sweep: -2.5,
                        ..base
                    });
                }
            }
            Hit::Poof { pan } => self.burst(Burst {
                left: 0.4,
                len: 0.4,
                vel: 0.8,
                pan,
                hz: 110.0,
                q: 0.6,
                sweep: -1.0,
                ..base
            }),
            Hit::Chirp { pan } => {
                for k in 0..2 {
                    self.burst(Burst {
                        left: 0.06,
                        len: 0.06,
                        vel: 0.8,
                        pan,
                        hz: 2900.0,
                        q: 14.0,
                        delay: 0.45 + 0.12 * k as f32,
                        sweep: 4.0,
                        ..base
                    });
                }
            }
            _ => {}
        }
    }

    fn chanter_target(&mut self, dt: f32) -> f32 {
        if self.playing {
            self.phrase_at += dt;
            let i = (self.phrase_at / self.phrase_dur) as usize;
            if i >= self.phrase_len as usize {
                self.playing = false;
            } else {
                let d = self.phrase[i].clamp(-7, 8);
                return degree(d);
            }
        }
        if self.crouch >= 0.0 {
            return degree(self.crouch as i8);
        }
        -100.0
    }

    fn sample(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        // the drone, a rasp two octaves under the key
        self.drone_on +=
            (self.drone_want - self.drone_on) * dt * if self.drone_want > 0.5 { 3.0 } else { 0.9 };
        self.drone_on = rest(self.drone_on);
        let sag = 1.0 - 0.06 * (1.0 - self.drone_on);
        let mut out = 0.0;
        if self.drone_on > 1e-4 {
            let d = self.drone.tick(KEY * 0.25 * sag, rate, 0.4);
            out += self.body[0].tick(d, 900.0, 0.8, rate).low * 0.07 * self.drone_on;
        }
        // the chanter
        let t = self.chanter_target(dt);
        let mut want = 0.0;
        if t > -50.0 {
            // a dudy slides between notes, with a quick grace-note flick on arriving
            self.target = t;
            // a crouch's climbing note is played under the tunes, softer, so it doesn't sound a meter
            want = if self.playing { 1.0 } else { 0.55 };
        }
        if self.groan > 0.0 {
            self.groan -= dt;
            self.target -= dt * 9.0;
            want = (self.groan / 0.7).max(0.0);
        }
        self.pitch += (self.target - self.pitch) * (dt * 60.0).min(1.0);
        self.level += (want - self.level) * (dt * 30.0).min(1.0);
        self.level = rest(self.level);
        if self.level > 1e-4 {
            let hz = KEY * 2f32.powf(self.pitch / 12.0);
            let c = self.chanter.tick(hz, rate, 0.6 + 0.4 * self.level);
            out += self.body[1].tick(c, 2600.0, 0.7, rate).low * 0.2 * self.level;
        }
        let mut l = out;
        let mut r = out;
        // the vole: a crackle of tiny grains in the snow, high, placed where it is
        if self.rustle > 0.01 {
            // scratches in little runs, as a vole's feet go (not a steady hiss): a gate a few times a
            // second, and in it sparse grains, each a millisecond or two, through a narrow band
            self.scurry = (self.scurry + dt * 5.5).fract();
            let gate = (TAU * self.scurry).sin().max(0.0);
            let n = self.noise.white();
            if self.noise.uniform() < 0.006 * gate {
                self.crackle = 0.6 + 0.6 * self.noise.uniform();
            }
            self.crackle = rest(self.crackle * 0.985);
            let s =
                self.rustle_f.tick(n * self.crackle, 3300.0, 2.6, rate).band * 0.9 * self.rustle;
            let (gl, gr) = toy_kit::voice::pan(self.pan);
            l += s * gl;
            r += s * gr;
        }
        for k in 0..MAX_BURSTS {
            let Some(mut b) = self.bursts[k] else {
                continue;
            };
            if b.delay > 0.0 {
                b.delay -= dt;
                self.bursts[k] = Some(b);
                continue;
            }
            b.left -= dt;
            if b.sweep != 0.0 {
                b.hz = (b.hz * (b.sweep * dt * std::f32::consts::LN_2).exp()).clamp(40.0, 9000.0);
            }
            let env = (b.left / b.len).max(0.0);
            let mut x = self.noise.white();
            if b.grains && self.noise.uniform() > 0.2 {
                x = 0.0;
            }
            let y = b.svf.tick(x, b.hz, b.q, rate);
            let s = (y.low + 0.6 * y.band) * b.vel * env * env;
            let (gl, gr) = toy_kit::voice::pan(b.pan);
            l += s * gl;
            r += s * gr;
            self.bursts[k] = if b.left > 0.0 { Some(b) } else { None };
        }
        self.print([l * LEVEL, r * LEVEL])
    }

    fn print(&mut self, x: [f32; 2]) -> [f32; 2] {
        let rate = self.rate;
        let hiss = self.noise.white() * 0.002;
        let tr = &mut self.track;
        tr.wow += 0.55 / rate;
        if tr.wow > 1.0 {
            tr.wow -= 1.0;
        }
        let len = tr.delay.len();
        tr.delay[tr.write] = x;
        let lag = 120.0 + 25.0 * (TAU * tr.wow).sin();
        let pos = tr.write as f32 - lag;
        let i0 = pos.floor();
        let fr = pos - i0;
        let a = tr.delay[(i0 as isize).rem_euclid(len as isize) as usize];
        let b = tr.delay[((i0 as isize) + 1).rem_euclid(len as isize) as usize];
        tr.write = (tr.write + 1) % len;
        let mut out = [0.0; 2];
        for c in 0..2 {
            let s = a[c] + (b[c] - a[c]) * fr + hiss;
            let s = tr.hp[c].tick(s, 90.0, 0.7, rate).high;
            let s = tr.lp[c].tick(s, 6500.0, 0.7, rate).low;
            out[c] = rest(s / (1.0 + s.abs()));
        }
        out
    }
}

/// A scale degree (0 the key; below zero under it) as semitones.
fn degree(d: i8) -> f32 {
    if d >= 0 {
        SCALE[(d as usize).min(SCALE.len() - 1)]
    } else {
        SCALE[(7 + d.max(-7)) as usize] - 12.0
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate as f32;
        self.take();
        let ch = channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..out.len() / ch {
            let o = self.sample(dt);
            toy_kit::voice::put(&mut out[f * ch..f * ch + ch], o[0], o[1]);
        }
    }
}
