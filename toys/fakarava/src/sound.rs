//! The sound, as the noise-intoners (intonarumori) that Luigi Russolo built with Ugo Piatti and that
//! played three concerts at the Théâtre des Champs-Élysées in Paris in June 1921, two years before Man Ray's
//! film, with Stravinsky and Varèse in the hall. Each is a wooden box: a crank (or a motor) turns a wooden
//! or metal wheel that rubs or rattles a catgut or metal string; a lever on the box sets the string's
//! tension, so its pitch slides; a drumhead takes the string's shaking to a horn on the front. Each kind
//! is named for its noise: the roarer, the howler, the crackler, the gurgler, the rustler, the exploder.
//!
//! The pass plays them:
//! - the groupers' boom is the roarer: a wheel striking the string a few times for each boom's 44 ms, at
//!   the boom's own pitch (about 103 Hz), each boom of a series a little higher, as the hydrophones heard;
//! - a band going up is the howler: the lever pulled, the string's pitch sliding up as they rise;
//! - the eggs and milt let go are the crackler, its density the cloud's freshness;
//! - the sharks are the rustler, cranked faster as they rush, the lever up with the hunt;
//! - the tide in the pass is the gurgler, a slow burble as strong as the current;
//! - a catch is the exploder.
//!
//! Everything goes out through the boxes' horns: a narrow, nasal band, no deep bass, a little of the hall.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, settled, Ear, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

use crate::pass::Event;

const MAX_EVENTS: usize = 48;

#[derive(Default)]
pub struct Ears {
    events: Mutex<Vec<Event>>,
    /// the sharks' rushing, 0..1
    pub hunt: Ear,
    /// how fresh the spawn is, 0..~2
    pub spawn: Ear,
    /// the current's speed (m/s)
    pub tide: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn send(&self, events: &[Event]) {
        if events.is_empty() {
            return;
        }
        if let Ok(mut q) = self.0.events.lock() {
            for e in events {
                if q.len() < MAX_EVENTS {
                    q.push(*e);
                }
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.0.clone()))
    }
}

/// A roarer's stroke: the wheel's teeth catching the string `left` more times.
#[derive(Clone, Copy, Default)]
struct Roar {
    hz: f32,
    vel: f32,
    pan: f32,
    phase: f32,
    age: f32,
    /// the drumhead's ring
    drum: Svf,
    on: bool,
}

/// A howler's slide.
#[derive(Clone, Copy, Default)]
struct Howl {
    from: f32,
    secs: f32,
    age: f32,
    pan: f32,
    phase: f32,
    body: Svf,
    on: bool,
}

/// An exploder's burst.
#[derive(Clone, Copy, Default)]
struct Bang {
    age: f32,
    pan: f32,
    body: Svf,
    on: bool,
}

const ROARS: usize = 8;
const HOWLS: usize = 4;

pub struct Hall {
    ears: Arc<Ears>,
    inbox: Vec<Event>,
    roars: [Roar; ROARS],
    howls: [Howl; HOWLS],
    bang: Bang,
    noise: Noise,
    /// the rustler: its wheel's turn, a glide on the crank and the lever, its horn
    rustle: f32,
    crank: Glide,
    lever: Glide,
    rustle_body: Svf,
    /// the crackler and the gurgler
    crackle: Glide,
    crackle_body: Svf,
    burst: f32,
    gurgle: Glide,
    gurgle_body: Svf,
    gurgle_pitch: f32,
    wobble: OnePole,
    /// the horns and the hall
    horn: [Svf; 2],
    low_cut: [OnePole; 2],
    /// the hall's air: nothing much above 5 kHz reaches the back
    air: [OnePole; 2],
    room: Vec<f32>,
    at: usize,
    lunge: f32,
    /// the soft limiter's gain
    lim: f32,
}

impl Hall {
    fn new(ears: Arc<Ears>) -> Hall {
        Hall {
            ears,
            inbox: Vec::with_capacity(MAX_EVENTS),
            roars: [Roar::default(); ROARS],
            howls: [Howl::default(); HOWLS],
            bang: Bang::default(),
            noise: Noise::new(0x1921),
            rustle: 0.0,
            crank: Glide::default(),
            lever: Glide::default(),
            rustle_body: Svf::default(),
            crackle: Glide::default(),
            crackle_body: Svf::default(),
            burst: 0.0,
            gurgle: Glide::default(),
            gurgle_body: Svf::default(),
            gurgle_pitch: 0.0,
            wobble: OnePole::default(),
            horn: [Svf::default(); 2],
            low_cut: [OnePole::default(); 2],
            air: [OnePole::default(); 2],
            room: vec![0.0; 9600],
            at: 0,
            lunge: 0.0,
            lim: 1.0,
        }
    }

    fn take(&mut self) {
        if let Ok(mut q) = self.ears.events.try_lock() {
            std::mem::swap(&mut self.inbox, &mut q);
        }
        for i in 0..self.inbox.len() {
            let e = self.inbox[i];
            self.start(e);
        }
        self.inbox.clear();
    }

    fn start(&mut self, e: Event) {
        match e {
            Event::Boom { k, vel, pan } => {
                // each boom of a series a little higher than the last (Jublier et al., their figure 3)
                let hz = 103.0 * (1.0 + 0.09 * k as f32) * (0.92 + 0.16 * self.noise.uniform());
                if let Some(r) = free(&mut self.roars, |r| r.on, |r| r.age) {
                    *r = Roar {
                        hz,
                        vel,
                        pan,
                        on: true,
                        ..Roar::default()
                    };
                }
            }
            Event::Rise { pan, secs } => {
                let from = 190.0 + 40.0 * self.noise.uniform();
                if let Some(h) = free(&mut self.howls, |h| h.on, |h| h.age) {
                    *h = Howl {
                        from,
                        secs,
                        pan,
                        on: true,
                        ..Howl::default()
                    };
                }
            }
            Event::Burst { mass, .. } => self.burst = (self.burst + mass * 1.4).min(3.0),
            Event::Lunge { .. } => self.lunge = 1.0,
            Event::Catch { pan } => {
                self.bang = Bang {
                    pan,
                    on: true,
                    ..Bang::default()
                }
            }
        }
    }
}

/// A free voice, or the oldest.
fn free<T>(v: &mut [T], busy: impl Fn(&T) -> bool, age: impl Fn(&T) -> f32) -> Option<&mut T> {
    let i = v.iter().position(|x| !busy(x)).or_else(|| {
        v.iter()
            .enumerate()
            .max_by(|a, b| age(a.1).total_cmp(&age(b.1)))
            .map(|(i, _)| i)
    })?;
    v.get_mut(i)
}

impl Roar {
    /// One sample: the wheel's teeth snapping the string, about 44 ms of it, then the drumhead ringing out.
    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        self.age += 1.0 / sr;
        let a = self.age;
        // the pulse: quick on, gone by about 70 ms
        let env = (a / 0.004).min(1.0) * (-(a - 0.004).max(0.0) / 0.03).exp();
        self.phase = (self.phase + self.hz / sr).fract();
        // a string caught by a tooth and let go: a bright, buzzing wave
        let saw = 1.0 - 2.0 * self.phase;
        let buzz = if self.phase < 0.08 {
            n.white() * 0.6
        } else {
            0.0
        };
        let x = (saw * 0.7 + buzz) * env * self.vel;
        let d = self.drum.tick(x, self.hz * 2.0, 0.35, sr).band;
        if a > 0.35 {
            self.on = false;
        }
        x * 0.9 + d * 1.3
    }
}

impl Howl {
    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        self.age += 1.0 / sr;
        let u = (self.age / self.secs.max(0.2)).min(1.3);
        // the lever pulled: the string tightens, an octave and more as they rise
        let hz = self.from * (1.0 + 1.3 * u * u);
        self.phase = (self.phase + hz / sr).fract();
        let tri = 1.0 - 4.0 * (self.phase - 0.5).abs();
        // the wheel's rubbing, rough on the string
        let rough = 1.0 + 0.5 * n.white();
        let env = (self.age / 0.12).min(1.0) * (1.0 - ((u - 0.9) / 0.4).clamp(0.0, 1.0));
        if u >= 1.3 {
            self.on = false;
        }
        let x = tri * rough * env * 0.16;
        self.body.tick(x, hz * 3.0, 0.6, sr).band * 0.9 + x * 0.4
    }
}

impl Bang {
    fn tick(&mut self, n: &mut Noise, sr: f32) -> f32 {
        self.age += 1.0 / sr;
        if self.age > 0.6 {
            self.on = false;
        }
        let env = (-self.age / 0.09).exp();
        let x = n.white() * env;
        self.body.tick(x, 260.0, 0.5, sr).band * 1.6 + x * 0.3
    }
}

impl Hall {
    /// The rustler: noise scraped by a toothed wheel, its teeth coming faster as the crank turns.
    fn rustler(&mut self, sr: f32) -> f32 {
        let hunt = settled(self.ears.hunt.get());
        let crank = self
            .crank
            .to(0.9 * hunt * hunt.sqrt() + 0.6 * self.lunge, 0.0004);
        let lever = self
            .lever
            .to(380.0 + 900.0 * hunt + 400.0 * self.lunge, 0.0003);
        self.lunge = rest(self.lunge * (1.0 - 1.5 / sr));
        self.rustle = (self.rustle + (14.0 + 40.0 * crank) / sr).fract();
        let tooth = (1.0 - self.rustle * 4.0).max(0.0);
        let x = self.noise.white() * (0.06 + tooth) * crank;
        self.rustle_body.tick(x, lever, 0.8, sr).band * 0.18
    }

    /// The crackler: single crackles, as many as the fresh spawn.
    fn crackler(&mut self, sr: f32) -> f32 {
        let spawn = settled(self.ears.spawn.get()) + self.burst;
        self.burst = rest(self.burst * (1.0 - 1.2 / sr));
        let level = self.crackle.to(spawn.min(3.0), 0.002);
        let rate = 6.0 + 140.0 * level;
        let click = if self.noise.uniform() < rate / sr {
            0.4 + 0.6 * self.noise.uniform()
        } else {
            0.0
        };
        self.crackle_body.tick(click, 2600.0, 0.5, sr).band * (0.25 + 0.3 * level.min(1.0))
    }

    /// The gurgler: a string slack on its wheel, burbling as the tide runs.
    fn gurgler(&mut self, sr: f32) -> f32 {
        let tide = settled(self.ears.tide.get()).abs();
        let level = self.gurgle.to((tide / 0.5).min(2.0), 0.0002);
        let w = self.wobble.low(self.noise.white(), 3.0, sr) * 30.0;
        self.gurgle_pitch = (self.gurgle_pitch + (70.0 + 25.0 * w.clamp(-2.0, 2.0)) / sr).fract();
        let x = (TAU * self.gurgle_pitch).sin() * (0.6 + 0.4 * self.noise.white());
        self.gurgle_body
            .tick(x, 320.0 + 80.0 * w.clamp(-1.0, 1.0), 0.7, sr)
            .band
            * 0.07
            * level
    }
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = rate as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for v in self.roars.iter_mut().filter(|v| v.on) {
                let x = v.tick(&mut self.noise, sr);
                let (a, b) = pan(v.pan * 0.7);
                l += x * a;
                r += x * b;
            }
            for v in self.howls.iter_mut().filter(|v| v.on) {
                let x = v.tick(&mut self.noise, sr);
                let (a, b) = pan(v.pan * 0.7);
                l += x * a;
                r += x * b;
            }
            if self.bang.on {
                let x = self.bang.tick(&mut self.noise, sr);
                let (a, b) = pan(self.bang.pan * 0.6);
                l += x * a;
                r += x * b;
            }
            let m = self.rustler(sr) + self.crackler(sr) + self.gurgler(sr);
            l += m * 0.8;
            r += m * 0.8;
            // the horns: a nasal band, nothing deep
            let mut s = [l, r];
            for k in 0..2 {
                let low = self.low_cut[k].low(s[k], 120.0, sr);
                let x = s[k] - low;
                let h = self.horn[k].tick(x, 900.0, 1.2, sr);
                s[k] = self.air[k].low(x * 0.6 + h.band * 0.7, 5000.0, sr);
            }
            // the hall: one late reflection off the back
            let n = self.room.len();
            let back = self.room[self.at];
            self.room[self.at] = settled(rest((s[0] + s[1]) * 0.5 + back * 0.3));
            self.at = (self.at + 1) % n;
            let lo = (s[0] + back * 0.18) * 3.2;
            let ro = (s[1] + back * 0.18) * 3.2;
            // a soft limiter: the gain drops at once under a loud click and comes back over 80 ms
            let pk = lo.abs().max(ro.abs());
            if pk * self.lim > 0.7 {
                self.lim = 0.7 / pk;
            } else {
                self.lim += (1.0 - self.lim) * (1.0 - (-1.0 / (0.08 * sr)).exp());
            }
            let lo = (lo * self.lim).tanh();
            let ro = (ro * self.lim).tanh();
            toy_kit::voice::put(frame, lo, ro);
        }
    }
}
