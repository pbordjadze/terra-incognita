//! The sound, as a Norwegian studio of 1950 would have put it on a puppet film's track: the music on a
//! Hardanger fiddle, whose understrings ring in sympathy with whatever it plays, and the effects made by
//! hand. Your ox and the herd are the fiddle: a touch draws a note, a charge a run up the strings, a wolf
//! balked a double stop, the ring's held tension a low drone that rises as wolves come near; a wolf's stare is
//! a low pluck, its getting in a scrape sliding down; the pack giving up, a springar's phrase over the
//! drone, the bulls bellowing. A friend is the accordion (the keyboard Caprino moved his puppets with was
//! played like one): their charge a chord swelling, their coming a chord rising, their going one falling.
//! The wolves come back over the ridge to a musical saw.
//!
//! The toy sends `Hit`s as things happen (a few a second at most); the audio thread takes them from a list
//! made once (no allocation there) and plays them on voices made once.

use crate::fiddle::{Body, Bow, Burst, Line, Pluck, Reed, Room, Saw, UNDER};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, settled, soft, Noise, OnePole};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// A bowed note on the fiddle: Hz, seconds, strength, place (-1 .. 1), a slide to (Hz, or 0).
    Bow(f32, f32, f32, f32, f32),
    /// A plucked note.
    Pluck(f32, f32, f32),
    /// An accordion note: Hz, seconds, strength, place.
    Reed(f32, f32, f32, f32),
    /// The saw's howl through four pitches.
    Howl([f32; 4], f32, f32, f32),
    /// A burst: colour (Hz), voice (Hz, 0 for none), seconds, strength, place.
    Burst(f32, f32, f32, f32, f32),
}

const MOST_HITS: usize = 64;
const BOWS: usize = 12;
const REEDS: usize = 8;
const BURSTS: usize = 10;
const PLUCKS: usize = 4;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

/// The toy's side: hits to play, and the drone's level (the ring's tension, 0 .. 1).
#[derive(Clone)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    drone: Arc<AtomicU32>,
    /// Notes to come (the toy's clock), sent when due: a tune's later notes.
    later: Vec<(f64, Hit)>,
    clock: f64,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            shared: Arc::new(Mutex::new(Shared {
                hits: Vec::with_capacity(MOST_HITS),
            })),
            drone: Arc::new(AtomicU32::new(0)),
            later: Vec::with_capacity(MOST_HITS),
            clock: 0.0,
        }
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MOST_HITS {
                s.hits.push(h);
            }
        }
    }

    /// A hit `delay` seconds from now.
    pub fn hit_in(&mut self, delay: f64, h: Hit) {
        if delay <= 0.0 {
            self.hit(h);
        } else if self.later.len() < MOST_HITS {
            self.later.push((self.clock + delay, h));
        }
    }

    /// The toy's clock: sends what is due.
    pub fn tick(&mut self, now: f64) {
        self.clock = now;
        let mut i = 0;
        while i < self.later.len() {
            if self.later[i].0 <= now {
                let (_, h) = self.later.swap_remove(i);
                self.hit(h);
            } else {
                i += 1;
            }
        }
    }

    pub fn drone(&self, level: f32) {
        let v = if level.is_finite() {
            level.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.drone.store(v.to_bits(), Ordering::Relaxed);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Studio::new(self.shared.clone(), self.drone.clone()))
    }
}

struct Studio {
    shared: Arc<Mutex<Shared>>,
    drone: Arc<AtomicU32>,
    taken: Vec<Hit>,
    bows: [Bow; BOWS],
    reeds: [Reed; REEDS],
    bursts: [Burst; BURSTS],
    plucks: [Pluck; PLUCKS],
    saw: Saw,
    body: Body,
    under: [Line; 5],
    room: Room,
    noise: Noise,
    /// The drone's two open strings, their level eased.
    drone_bows: [Bow; 2],
    level: f32,
    hiss: OnePole,
    flutter: f32,
    rate: f32,
}

impl Studio {
    fn new(shared: Arc<Mutex<Shared>>, drone: Arc<AtomicU32>) -> Studio {
        let mut s = Studio {
            shared,
            drone,
            taken: Vec::with_capacity(MOST_HITS),
            bows: [Bow::default(); BOWS],
            reeds: [Reed::default(); REEDS],
            bursts: [Burst::default(); BURSTS],
            plucks: [Pluck::default(); PLUCKS],
            saw: Saw::default(),
            body: Body::default(),
            under: Default::default(),
            room: Room::default(),
            noise: Noise::new(0x6d75_736b),
            drone_bows: [Bow::default(); 2],
            level: 0.0,
            hiss: OnePole::default(),
            flutter: 0.0,
            rate: 0.0,
        };
        s.prepare(48_000.0);
        s
    }

    fn take(&mut self) {
        self.taken.clear();
        if let Ok(mut s) = self.shared.try_lock() {
            let n = s.hits.len().min(MOST_HITS);
            self.taken.extend(s.hits.drain(..n));
        }
        for i in 0..self.taken.len() {
            let h = self.taken[i];
            self.start(h);
        }
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Bow(hz, dur, vel, p, slide) => {
                let v = quietest(self.bows.iter().map(|b| (b.on, b.vel)));
                self.bows[v].start(hz, dur, vel, p, slide);
            }
            Hit::Pluck(hz, vel, p) => {
                let v = quietest(self.plucks.iter().map(|b| (b.on, 0.0)));
                self.plucks[v].start(hz, vel, p);
            }
            Hit::Reed(hz, dur, vel, p) => {
                let v = quietest(self.reeds.iter().map(|b| (b.on, 0.0)));
                self.reeds[v].start(hz, dur, vel, p);
            }
            Hit::Howl(pts, dur, vel, p) => self.saw.start(pts, dur, vel, p),
            Hit::Burst(hz, buzz, dur, vel, p) => {
                let v = quietest(self.bursts.iter().map(|b| (b.on, 0.0)));
                self.bursts[v].start(hz, buzz, dur, vel, p);
            }
        }
    }

    /// One sample: (left, right).
    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0f32, 0.0f32);
        let mut strings = 0.0;
        let want = f32::from_bits(self.drone.load(Ordering::Relaxed));
        self.level += (want - self.level) * (1.0 - (-1.0 / (0.6 * sr)).exp());
        for b in self.drone_bows.iter_mut() {
            b.vel = 0.05 + 0.14 * self.level;
            strings += b.tick(sr, &mut self.noise) * (0.25 + 0.75 * self.level);
        }
        for b in self.bows.iter_mut().filter(|b| b.on) {
            let s = b.tick(sr, &mut self.noise);
            strings += s * 0.6;
            let (pl, pr) = pan(b.pan);
            l += s * pl * 0.4;
            r += s * pr * 0.4;
        }
        for p in self.plucks.iter_mut().filter(|p| p.on) {
            strings += p.tick(sr) * 0.9;
        }
        let body = self.body.tick(strings, sr);
        let mut halo = 0.0;
        for (i, u) in self.under.iter_mut().enumerate() {
            halo += u.string(body * 0.012, UNDER[i], 0.993, sr);
        }
        let fid = body * 0.55 + halo * 0.5;
        l += fid;
        r += fid;
        for x in self.reeds.iter_mut().filter(|x| x.on) {
            let s = x.tick(sr) * 0.32;
            let (pl, pr) = pan(x.pan);
            l += s * pl;
            r += s * pr;
        }
        if self.saw.on {
            let s = self.saw.tick(sr) * 0.3;
            let (pl, pr) = pan(self.saw.pan);
            l += s * pl;
            r += s * pr;
        }
        for b in self.bursts.iter_mut().filter(|b| b.on) {
            let s = b.tick(sr, &mut self.noise) * 0.8;
            let (pl, pr) = pan(b.pan);
            l += s * pl;
            r += s * pr;
        }
        // the projector: a faint hiss, fluttering at its 24 frames a second
        self.flutter = (self.flutter + 24.0 / sr).fract();
        let hiss = self.hiss.low(self.noise.white(), 3000.0, sr)
            * 0.004
            * (0.8 + 0.2 * (self.flutter * std::f32::consts::TAU).sin());
        let (rl, rr) = self.room.tick(0.5 * (l + r));
        (
            soft(0.58 * (l + 0.35 * rl + hiss)) * 0.9,
            soft(0.58 * (r + 0.35 * rr + hiss)) * 0.9,
        )
    }
}

/// The voice to take for a new note: a free one, or the quietest.
fn quietest(v: impl Iterator<Item = (bool, f32)>) -> usize {
    let mut best = (0, f32::INFINITY);
    for (i, (on, vel)) in v.enumerate() {
        if !on {
            return i;
        }
        if vel < best.1 {
            best = (i, vel);
        }
    }
    best.0
}

impl Synth for Studio {
    fn prepare(&mut self, rate: f64) {
        let sr = rate.clamp(8000.0, 384_000.0) as f32;
        self.rate = sr;
        for (i, u) in self.under.iter_mut().enumerate() {
            u.make((sr / UNDER[i]) as usize + 4);
        }
        self.room.make(sr);
        // the drone: the open D and A, bowed softly, held as long as the ring is
        self.drone_bows[0].start(146.83, f32::INFINITY, 0.05, -0.2, 0.0);
        self.drone_bows[1].start(220.0, f32::INFINITY, 0.05, 0.2, 0.0);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let sr = if rate.is_finite() && rate > 1000.0 {
            rate as f32
        } else {
            self.rate
        };
        self.take();
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.sample(sr);
            put(frame, settled(l), settled(r));
        }
    }
}
