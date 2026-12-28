//! The sound, as a Mongol Kino print of the early 1960s might have carried it on its optical track: a
//! morin khuur, the horse-head fiddle, whose two strings of horsehair are the stallion's (the lower, the
//! "male" string) and the mares' (a fifth above), and the herd itself. While the harem grazes the khuur
//! plays a slow long-drawn line over its drone; when the wolves come the bow takes up the stallion's own
//! gallop (a tatlaga, the khuur's way of drawing a horse's gait), each stroke on his stride. Hooves on the
//! steppe's turf, the mares' snort as the ring closes, his squeal as he reaches a wolf, a foal's call, the
//! wolves' howl from the woods before a raid, and the steppe's wind. All of it through the track's narrow
//! band and its grain's hiss.

use crate::herd::Event;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, settled, soft, Glide, Noise, Pink, Svf};
use toy_kit::Synth;

const MAX_EVENTS: usize = 64;

/// What the simulation tells the sound: its events, and three levels (no lock for those).
#[derive(Default)]
struct Shared {
    events: Vec<Event>,
}

#[derive(Default)]
struct Levels {
    alarm: AtomicU32,
    /// the stallion's stride (cycles) and speed (m/s)
    phase: AtomicU32,
    speed: AtomicU32,
}

fn st(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed)
}
fn ld(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    levels: Arc<Levels>,
}

impl Sound {
    pub fn hear(&self, events: &[Event], alarm: f64, phase: f64, speed: f64) {
        st(&self.levels.alarm, alarm as f32);
        st(&self.levels.phase, phase.rem_euclid(1024.0) as f32);
        st(&self.levels.speed, speed as f32);
        if events.is_empty() {
            return;
        }
        if let Ok(mut s) = self.shared.lock() {
            for e in events {
                if s.events.len() < MAX_EVENTS {
                    s.events.push(*e);
                }
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.levels.clone()))
    }
}

/// One bowed horsehair string: a sawtooth (the bow catching and slipping) with the hair's rasp,
/// through the skin-topped box's two resonances.
#[derive(Default, Clone, Copy)]
struct Bowed {
    ph: f32,
    hz: Glide,
    amp: Glide,
    body: [Svf; 3],
    vib: f32,
}

impl Bowed {
    fn tick(&mut self, hz: f32, amp: f32, rasp: f32, sr: f32, n: &mut Noise) -> f32 {
        let f = self.hz.to(hz, Glide::rate(0.06, sr));
        let a = self.amp.to(amp, Glide::rate(0.04, sr));
        self.vib += 5.3 / sr;
        if self.vib > 1.0 {
            self.vib -= 1.0;
        }
        let f = f * (1.0 + 0.007 * (self.vib * TAU).sin() * a.min(1.0));
        self.ph += f / sr;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
        }
        // the bow's saw, its corner only a little rounded (the overtones are what a phone's speaker
        // carries of so low a string), the hair's grit riding on it
        let saw = 2.0 * self.ph - 1.0;
        let x = saw * 0.75 + (saw - saw * saw * saw / 3.0) * 0.25 + n.white() * rasp;
        let b1 = self.body[0].tick(x, 300.0, 0.6, sr).band;
        let b2 = self.body[1].tick(x, 700.0, 0.8, sr).band;
        let b3 = self.body[2].tick(x, 1500.0, 1.2, sr).band;
        settled((b1 * 0.6 + b2 * 0.8 + b3 * 0.55 + x * 0.15) * a)
    }
}

/// A hoof (or paw) on turf: a hollow thud in the middle of the range, where a small speaker carries it,
/// and the clod's click.
#[derive(Default, Clone, Copy)]
struct Thud {
    left: f32,
    vel: f32,
    pan: f32,
    lp: Svf,
    clod: Svf,
    hi: bool,
}

/// A call: snort, squeal, whinny, howl or growl, each a shaped tone or breath.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Snort,
    Squeal,
    Whinny(bool),
    Howl(f32),
    Growl,
    Strike,
    Yip,
    Nicker,
}

#[derive(Clone, Copy)]
struct Call {
    kind: Kind,
    age: f32,
    len: f32,
    pan: f32,
    ph: f32,
    f: Svf,
    g: Svf,
}

impl Call {
    fn new(kind: Kind, pan: f32) -> Call {
        let len = match kind {
            Kind::Snort => 0.55,
            Kind::Squeal => 0.45,
            Kind::Whinny(_) => 1.2,
            Kind::Howl(_) => 3.4,
            Kind::Growl => 0.9,
            Kind::Strike => 0.3,
            Kind::Yip => 0.28,
            Kind::Nicker => 0.8,
        };
        Call {
            kind,
            age: 0.0,
            len,
            pan,
            ph: 0.0,
            f: Svf::default(),
            g: Svf::default(),
        }
    }
    fn done(&self) -> bool {
        self.age >= self.len
    }
    fn tick(&mut self, sr: f32, n: &mut Noise) -> f32 {
        let u = self.age / self.len;
        self.age += 1.0 / sr;
        let env = (u * 30.0).min(1.0) * (1.0 - u).max(0.0).powf(1.4);
        match self.kind {
            Kind::Snort => {
                // a blown breath through the nostrils, fluttering
                let flut = 0.6 + 0.4 * (self.age * 31.0 * TAU).sin();
                let b = self.f.tick(n.white(), 900.0, 0.8, sr).band;
                b * flut * env * 0.9
            }
            Kind::Squeal => {
                let hz = 820.0 + 520.0 * (u * 3.0).min(1.0);
                self.tone(hz, 0.5, sr) * env * 0.4
            }
            Kind::Whinny(high) => {
                // up, a fast shaking fall, the horse's laugh at the end
                let base = if high { 1.45 } else { 1.0 };
                let cont = if u < 0.15 {
                    700.0 + 2400.0 * u
                } else {
                    1060.0 - 520.0 * (u - 0.15)
                };
                let hz = cont * base * (1.0 + 0.06 * (self.age * 11.0 * TAU).sin());
                self.tone(hz, 0.35, sr) * env * 0.3
            }
            Kind::Howl(k) => {
                let hz = (380.0 + 140.0 * (u * 2.4).min(1.0) - 90.0 * u * u) * k;
                let x = self.tone(hz, 0.1, sr);
                // far off in the trees: muffled
                self.g.tick(x, 900.0, 1.2, sr).low * env * 0.22
            }
            Kind::Growl => {
                let am = 0.5 + 0.5 * (self.age * 27.0 * TAU).sin();
                let b = self.f.tick(n.white(), 170.0, 0.5, sr).band;
                b * am * env * 1.6
            }
            Kind::Strike => {
                // hooves and teeth: a hard knock and the scuffle of turf
                let knock = (self.age * 110.0 * TAU).sin() * (-self.age * 22.0).exp();
                let b = self.f.tick(n.white(), 700.0, 0.7, sr).band * (-self.age * 14.0).exp();
                (knock * 0.9 + b * 1.4) * (u * 200.0).min(1.0)
            }
            Kind::Yip => {
                // a wolf's sharp yip, up and broken off
                let hz = 900.0 + 900.0 * (u * 4.0).min(1.0) - 500.0 * u;
                self.tone(hz, 0.6, sr) * env * 0.3
            }
            Kind::Nicker => {
                // low in the throat, fluttering, to her foal
                let flut = 0.45 + 0.55 * (self.age * 12.0 * TAU).sin().abs();
                let hz = 230.0 - 50.0 * u;
                let x = self.tone(hz, 0.9, sr) + n.white() * 0.25;
                self.g.tick(x, 1100.0, 0.8, sr).low * flut * env * 0.32
            }
        }
    }
    fn tone(&mut self, hz: f32, bright: f32, sr: f32) -> f32 {
        self.ph += hz / sr;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
        }
        let s = (self.ph * TAU).sin();
        s + bright * (2.0 * self.ph * TAU).sin() * 0.5 + bright * 0.3 * (3.0 * self.ph * TAU).sin()
    }
}

/// The khuur's strings: Bb and the F a fifth above (the old tuning a fifth apart).
const MALE: f32 = 116.54;
const FEMALE: f32 = 174.61;
/// The line's notes over the drone: a pentatonic scale from the female string (semitones).
const SCALE: [f32; 8] = [0.0, 2.0, 5.0, 7.0, 9.0, 12.0, 14.0, 17.0];

struct Voice {
    shared: Arc<Mutex<Shared>>,
    levels: Arc<Levels>,
    taken: Vec<Event>,
    strings: [Bowed; 2],
    thuds: [Thud; 24],
    calls: [Option<Call>; 12],
    noise: Noise,
    wind: Pink,
    wind_f: Svf,
    track: [Track; 2],
    /// the track's low end rolled off, as a small print's sound was, and a phone's speaker would anyway
    low_cut: [Svf; 2],
    /// the long line: its note, how long it is held, and where it is in it
    note: usize,
    held: f32,
    left: f32,
    alarm: Glide,
    last_phase: f32,
    stroke: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, levels: Arc<Levels>) -> Voice {
        Voice {
            shared,
            levels,
            taken: Vec::with_capacity(MAX_EVENTS),
            strings: [Bowed::default(); 2],
            thuds: [Thud::default(); 24],
            calls: [None; 12],
            noise: Noise::new(0x0040_57A1),
            wind: Pink::default(),
            wind_f: Svf::default(),
            track: [Track::new(6500.0, 0.004), Track::new(6500.0, 0.004)],
            low_cut: [Svf::default(), Svf::default()],
            note: 2,
            held: 3.0,
            left: 0.0,
            alarm: Glide::default(),
            last_phase: 0.0,
            stroke: 0.0,
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.shared.try_lock() {
            std::mem::swap(&mut s.events, &mut self.taken);
        }
        for k in 0..self.taken.len() {
            let e = self.taken[k];
            self.start(e);
        }
        self.taken.clear();
    }

    fn start(&mut self, e: Event) {
        match e {
            Event::Hoof {
                vel,
                pan,
                near,
                wolf,
            } => {
                if let Some(t) = self.thuds.iter_mut().find(|t| t.left <= 0.0) {
                    let v = if wolf { vel * 0.25 } else { vel };
                    *t = Thud {
                        left: 0.14,
                        vel: (v * near).min(1.0),
                        pan,
                        lp: Svf::default(),
                        clod: Svf::default(),
                        hi: wolf,
                    };
                }
            }
            Event::Snort { pan } => self.call(Kind::Snort, pan),
            Event::Squeal { pan } => self.call(Kind::Squeal, pan),
            Event::Whinny { pan, high } => self.call(Kind::Whinny(high), pan),
            Event::Howl { voices } => {
                for k in 0..voices.min(3) {
                    self.call(Kind::Howl(1.0 + 0.13 * k as f32), -0.4 + 0.4 * k as f32);
                }
            }
            Event::Growl { pan } => self.call(Kind::Growl, pan),
            Event::Strike { pan } => {
                self.call(Kind::Strike, pan);
                self.call(Kind::Yip, pan);
            }
            Event::Yip { pan } => self.call(Kind::Yip, pan),
            Event::Nicker { pan } => self.call(Kind::Nicker, pan),
        }
    }

    fn call(&mut self, kind: Kind, pan: f32) {
        if let Some(c) = self.calls.iter_mut().find(|c| c.is_none()) {
            *c = Some(Call::new(kind, pan));
        }
    }

    /// The khuur: the slow line while they graze, the gallop's strokes while the wolves are near.
    fn khuur(&mut self, sr: f32) -> (f32, f32) {
        let alarm = self
            .alarm
            .to(ld(&self.levels.alarm).clamp(0.0, 1.0), Glide::rate(0.5, sr));
        let phase = ld(&self.levels.phase);
        let speed = ld(&self.levels.speed);
        // the long line: a note held, then the next a step or two away
        self.left -= 1.0 / sr;
        if self.left <= 0.0 {
            let r = self.noise.uniform();
            let step = if r < 0.4 {
                1
            } else if r < 0.75 {
                -1
            } else if r < 0.9 {
                2
            } else {
                -2
            };
            self.note = (self.note as i32 + step).clamp(0, SCALE.len() as i32 - 1) as usize;
            self.held = 1.6 + 2.6 * self.noise.uniform();
            self.left = self.held;
        }
        let swell = ((self.held - self.left) / 0.4).min(1.0) * (self.left / 0.5).min(1.0);
        // the gallop: three strokes a stride (long, short, short), on his phase
        let last = self.last_phase;
        self.last_phase = phase;
        let forward = (0.0..0.5).contains(&(phase - last));
        let crossed = [0.0f32, 0.42, 0.62]
            .iter()
            .any(|s| (last - s).floor() != (phase - s).floor());
        if forward && crossed && speed > 0.8 {
            self.stroke = 1.0;
        }
        self.stroke *= 1.0 - 9.0 / sr;
        let gallop = alarm * (0.35 + 0.65 * self.stroke);
        let calm = 1.0 - alarm;
        let melody = toy_kit::voice::semis(FEMALE, SCALE[self.note]);
        let lead_hz = if alarm > 0.5 { FEMALE * 2.0 } else { melody };
        let n = &mut self.noise;
        let lo = self.strings[0].tick(MALE, 0.22 * calm + 0.5 * gallop, 0.05 + 0.1 * alarm, sr, n);
        let hi = self.strings[1].tick(
            lead_hz,
            0.3 * calm * swell + 0.35 * gallop,
            0.06 + 0.12 * alarm,
            sr,
            n,
        );
        let (ll, lr) = pan(-0.15);
        let (hl, hr) = pan(0.15);
        (lo * ll + hi * hl, lo * lr + hi * hr)
    }

    fn herd(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for t in self.thuds.iter_mut().filter(|t| t.left > 0.0) {
            let age = 0.14 - t.left;
            t.left -= 1.0 / sr;
            let env = (-age * 34.0).exp();
            let cut = if t.hi { 1400.0 } else { 520.0 };
            let w = self.noise.white();
            let x = t.lp.tick(w, cut, 0.7, sr).band;
            let hz = if t.hi { 520.0 } else { 380.0 } - 500.0 * age;
            let thump = (age * hz * TAU).sin() * (-age * 40.0).exp();
            let clod = t.clod.tick(w, 2300.0, 1.4, sr).band * (-age * 160.0).exp();
            let s = (x * 2.6 + thump * 1.1 + clod * 0.6) * env * t.vel;
            let (gl, gr) = pan(t.pan);
            l += s * gl;
            r += s * gr;
        }
        for slot in self.calls.iter_mut() {
            if let Some(c) = slot {
                let s = c.tick(sr, &mut self.noise);
                let (gl, gr) = pan(c.pan);
                l += s * gl;
                r += s * gr;
                if c.done() {
                    *slot = None;
                }
            }
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let sr = rate as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (kl, kr) = self.khuur(sr);
            let (hl, hr) = self.herd(sr);
            // the steppe's wind, low and always
            let w = self.wind.tick(self.noise.white());
            let wind = self.wind_f.tick(w, 420.0, 1.2, sr).band * 0.05;
            let l = self.low_cut[0]
                .tick(kl * 1.2 + hl + wind, 190.0, 1.2, sr)
                .high;
            let r = self.low_cut[1]
                .tick(kr * 1.2 + hr + wind, 190.0, 1.2, sr)
                .high;
            let l = self.track[0].tick(l, sr);
            let r = self.track[1].tick(r, sr);
            put(frame, soft(l * 0.95), soft(r * 0.95));
        }
    }
}
