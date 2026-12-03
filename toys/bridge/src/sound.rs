//! The sound of the room the harmonograph stands in, as its makers explained it: in tuning forks. Their book
//! compares its figures to musical chords: pendulums in unison draw the unison figure, as two forks
//! sounding one note do. So each walker's sideways step strikes a fork pitched at his own rate, eight
//! octaves up (a step once a second sounds 256 vibrations, the C an octave above Koenig's fork marked
//! "UT1 128 vs."); out of step the strikes are a pattering cloud of near notes, beating; in step they fall
//! together on the bridge's own note, which hums from a fork of its own as loud as the deck sways. Under
//! them the footfalls on the aluminium deck, the glass pen's scratch on the card as fast as it travels,
//! and the wind and river of the opening day.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Ear, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// Hz a step's rate of once a second sounds at.
pub const OCTAVES_UP: f32 = 256.0;
const MAX_HITS: usize = 96;
const FORKS: usize = 40;
const THUDS: usize = 24;

/// A footfall: its fork's pitch, how hard (0..1), where (−1..1).
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub hz: f32,
    pub vel: f32,
    pub pan: f32,
}

#[derive(Default)]
struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// the deck's sway (0..1 of the figure), the pen's speed over the card (0..1), the crowd (0..1)
    sway: Ear,
    pen: Ear,
    crowd: Ear,
    /// the bridge's own note (Hz)
    note: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut q) = self.0.hits.lock() {
            if q.len() < MAX_HITS {
                q.push(h);
            }
        }
    }
    pub fn set(&self, sway: f32, pen: f32, crowd: f32, note: f32) {
        self.0.sway.set(sway);
        self.0.pen.set(pen);
        self.0.crowd.set(crowd);
        self.0.note.set(note);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A struck fork: its tone and the clang of its first overtone, which dies at once.
#[derive(Clone, Copy, Default)]
struct Fork {
    phase: f32,
    clang: f32,
    hz: f32,
    amp: f32,
    pan: f32,
    age: f32,
}

/// A footfall on the deck: a thump and the aluminium's short ring.
#[derive(Clone, Copy, Default)]
struct Thud {
    left: f32,
    vel: f32,
    pan: f32,
    lp: OnePole,
    ring: Svf,
}

struct Voice {
    shared: Arc<Shared>,
    forks: [Fork; FORKS],
    next_fork: usize,
    thuds: [Thud; THUDS],
    next_thud: usize,
    queue: Vec<Hit>,
    hum: f32,
    hum_amp: f32,
    noise: Noise,
    pink: Pink,
    scratch: Svf,
    scratch_amp: f32,
    wind: OnePole,
    wind_lfo: f32,
    river: Svf,
    murmur: Svf,
    murmur_lfo: f32,
}

impl Voice {
    fn new(shared: Arc<Shared>) -> Voice {
        Voice {
            shared,
            forks: [Fork::default(); FORKS],
            next_fork: 0,
            thuds: [Thud::default(); THUDS],
            next_thud: 0,
            queue: Vec::with_capacity(MAX_HITS),
            hum: 0.0,
            hum_amp: 0.0,
            noise: Noise::new(7),
            pink: Pink::default(),
            scratch: Svf::default(),
            scratch_amp: 0.0,
            wind: OnePole::default(),
            wind_lfo: 0.0,
            river: Svf::default(),
            murmur: Svf::default(),
            murmur_lfo: 0.0,
        }
    }

    fn take_hits(&mut self) {
        // (never wait on the simulation: if it holds the queue, the hits come next block)
        if let Ok(mut q) = self.shared.hits.try_lock() {
            std::mem::swap(&mut *q, &mut self.queue);
        }
        for i in 0..self.queue.len() {
            let h = self.queue[i];
            let f = &mut self.forks[self.next_fork];
            *f = Fork {
                phase: 0.0,
                clang: 0.0,
                hz: h.hz.clamp(80.0, 1200.0),
                amp: h.vel.clamp(0.0, 1.0),
                pan: h.pan.clamp(-1.0, 1.0),
                age: 0.0,
            };
            self.next_fork = (self.next_fork + 1) % FORKS;
            let t = &mut self.thuds[self.next_thud];
            t.left = 0.07;
            t.vel = h.vel.clamp(0.0, 1.0);
            t.pan = h.pan.clamp(-1.0, 1.0);
            self.next_thud = (self.next_thud + 1) % THUDS;
        }
        self.queue.clear();
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take_hits();
        let sr = rate as f32;
        let dt = 1.0 / sr;
        let sway = self.shared.sway.get().clamp(0.0, 1.5);
        let pen = self.shared.pen.get().clamp(0.0, 1.0);
        let crowd = self.shared.crowd.get().clamp(0.0, 1.0);
        let note = self.shared.note.get().clamp(100.0, 600.0);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (mut l, mut r) = (0.0f32, 0.0f32);
            // the bridge's fork, as loud as the deck sways
            self.hum_amp += (sway.min(1.0) * 0.07 - self.hum_amp) * 4.0 * dt;
            self.hum = (self.hum + note * dt).fract();
            let hum = voice::sine(self.hum) * self.hum_amp;
            l += hum;
            r += hum;
            // the walkers' forks
            for f in self.forks.iter_mut() {
                if f.amp < 1e-4 {
                    continue;
                }
                f.age += dt;
                f.phase = (f.phase + f.hz * dt).fract();
                f.clang = (f.clang + f.hz * 6.27 * dt).fract();
                let env = (-f.age / 0.7).exp();
                let cl = (-f.age / 0.025).exp();
                let s = voice::rest(
                    f.amp * (env * voice::sine(f.phase) * 0.07 + cl * voice::sine(f.clang) * 0.02),
                );
                if env < 1e-3 {
                    f.amp = 0.0;
                }
                let (pl, pr) = voice::pan(f.pan);
                l += s * pl;
                r += s * pr;
            }
            // the footfalls
            for t in self.thuds.iter_mut() {
                if t.left <= 0.0 {
                    continue;
                }
                t.left -= dt;
                let n = self.noise.white();
                let env = (t.left / 0.07).clamp(0.0, 1.0);
                let thump = t.lp.low(n, 160.0, sr) * env * env * 1.8;
                let ring = t.ring.tick(n, 820.0, 0.12, sr).band * env * env * env * 0.05;
                let s = (thump + ring) * t.vel;
                let (pl, pr) = voice::pan(t.pan);
                l += s * pl;
                r += s * pr;
            }
            // the glass pen on the card: a fine scratch, with the card's grit catching it
            self.scratch_amp += (pen * 0.05 - self.scratch_amp) * 20.0 * dt;
            let n = self.noise.white();
            let grit = if self.noise.uniform() < pen * 0.004 {
                1.5
            } else {
                0.0
            };
            let sc = self.scratch.tick(n + grit, 3400.0, 0.7, sr).band * self.scratch_amp;
            l += sc * 0.8;
            r += sc;
            // the wind (force 3 to 4 that day) and the river, and the crowd's murmur
            self.wind_lfo = (self.wind_lfo + 0.07 * dt).fract();
            let pk = self.pink.tick(self.noise.white());
            let gust = 0.5 + 0.5 * voice::sine(self.wind_lfo);
            let wind = self.wind.low(pk, 300.0 + 500.0 * gust, sr) * (0.012 + 0.02 * gust);
            let river = self.river.tick(pk, 1300.0, 0.6, sr).band * 0.008;
            self.murmur_lfo = (self.murmur_lfo + 3.1 * dt).fract();
            let mm = self
                .murmur
                .tick(pk, 480.0 + 90.0 * voice::sine(self.murmur_lfo), 0.5, sr)
                .band
                * crowd
                * 0.035;
            l += wind + river * 0.8 + mm;
            r += wind * 0.9 + river + mm * 0.9;
            voice::put(frame, voice::soft(l * 0.8), voice::soft(r * 0.8));
        }
    }
}
