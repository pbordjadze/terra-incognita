//! The sound: a small organ in the dark room, as the colour light plays were played to Hirschfeld-Mack's
//! own organ music (SOURCES.md), with its wind and its pipes' chiff, in a hall. The lamps hold their notes
//! as long as they burn: the sky's lamp a low fifth on the flute, the pink band a third above on the
//! principal, so the chord thins as the dusk comes on. Everything the birds do plays a key:
//!
//! - a shearwater landing in the dune: a short low stopped pipe and the key's knock;
//! - the colony calling from their burrows at night: two reed notes a third apart, in and out, with the
//!   tremulant (a shearwater's croon is a rhythmic breath in and out);
//! - penguins walking up the beach: little flute pips rising with them up the sand;
//! - one home in its burrow: a reed's quick braying run down; one startled: three pips falling;
//! - shearwaters wheeling at dusk, calling to each other: a reed note and a principal a step above it,
//!   with the tremulant;
//! - penguins calling from the water before they come in: a low reed's three short notes;
//! - a wave turning on the beach: the bellows' sigh; a penguin back into it, a puff and two high pips;
//! - the torch: a high principal over a flute a fourth below, keys held while the finger is down, the
//!   chord pressed anew when the finger moves up or down the screen.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{self, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// D major's pentatonic, as semitones over D.
const PENTA: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
const D2: f32 = 73.42;

fn note(step: i32) -> f32 {
    let o = step.div_euclid(5);
    let s = PENTA[step.rem_euclid(5) as usize] + 12.0 * o as f32;
    voice::semis(D2, s)
}

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Thump { pan: f32, vel: f32 },
    Croon { pan: f32, near: f32 },
    Step { pan: f32, up: f32 },
    Bray { pan: f32 },
    Alarm { pan: f32 },
    Off { pan: f32 },
    Cry { pan: f32 },
    Call { pan: f32 },
    Splash { pan: f32 },
    Wave,
}

const MAX_HITS: usize = 64;

#[derive(Default)]
pub struct Ears {
    pub sky: Ear,
    pub band: Ear,
    pub sea: Ear,
    /// the torch's height up the screen (0 foot .. 1 top), or below zero when off
    pub torch: Ear,
    hits: Mutex<Vec<Hit>>,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Ears>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.hits.lock() {
            if s.len() < MAX_HITS {
                s.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Organ::new(self.0.clone()))
    }
}

/// The organ's stops.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stop {
    /// an open flute, 8': nearly a sine
    Flute,
    /// the principal: the organ's own bright tone
    Principal,
    /// a reed: buzzy, odd harmonics strong
    Reed,
    /// a stopped pedal pipe, 16': hollow and low
    Pedal,
}

const PARTS: usize = 6;

fn partials(s: Stop) -> [f32; PARTS] {
    match s {
        Stop::Flute => [1.0, 0.14, 0.05, 0.02, 0.0, 0.0],
        Stop::Principal => [1.0, 0.55, 0.35, 0.22, 0.12, 0.08],
        Stop::Reed => [1.0, 0.25, 0.6, 0.2, 0.45, 0.3],
        Stop::Pedal => [1.0, 0.0, 0.35, 0.0, 0.12, 0.0],
    }
}

/// One pipe speaking: its stop, pitch, how long the key is held, and where it stands.
#[derive(Clone, Copy, Debug)]
struct Pipe {
    stop: Stop,
    hz: f32,
    amp: f32,
    pan: f32,
    hold: f32,
    age: f32,
    level: f32,
    phase: f32,
    trem: bool,
    chiff: Svf,
    /// one of the torch's keys, held until the finger lifts or moves
    torch: bool,
}

impl Pipe {
    fn tick(&mut self, sr: f32, noise: f32) -> f32 {
        let dt = 1.0 / sr;
        // the torch's keys are eased down, so the light comes on without a knock
        let attack = if self.torch {
            0.16
        } else if self.stop == Stop::Pedal {
            0.035
        } else {
            0.022
        };
        let target = if self.age < self.hold { 1.0 } else { 0.0 };
        let rate = if target > self.level {
            dt / attack
        } else {
            dt / 0.09
        };
        self.level += (target - self.level) * rate.min(1.0);
        self.level = voice::rest(self.level);
        self.age += dt;
        self.phase = (self.phase + self.hz * dt).fract();
        let pr = partials(self.stop);
        let mut y = 0.0;
        for (n, a) in pr.iter().enumerate() {
            if *a > 0.0 {
                y += a * voice::sine(self.phase * (n + 1) as f32);
            }
        }
        // the pipe's chiff as it speaks: a breath at its upper partials
        let ch = (1.0 - self.age / 0.05).max(0.0);
        let ch = self.chiff.tick(noise, self.hz * 3.0, 0.8, sr).band
            * ch
            * if self.torch { 0.0 } else { 0.25 };
        let tr = if self.trem {
            0.72 + 0.28 * voice::sine(self.age * 6.2)
        } else {
            1.0
        };
        (y * 0.45 + ch) * self.level * self.amp * tr
    }
    fn done(&self) -> bool {
        self.age > self.hold && self.level < 1e-4
    }
}

const VOICES: usize = 28;

/// A key pressed later: a run's next note.
#[derive(Clone, Copy, Debug)]
struct Later {
    at: f32,
    pipe: Pipe,
}

/// A plain hall: four combs and two all-passes (Schroeder's, 1962).
struct Hall {
    combs: [(Vec<f32>, usize, f32); 4],
    alls: [(Vec<f32>, usize); 2],
}

impl Hall {
    fn new(sr: f32) -> Hall {
        let n = |ms: f32| ((ms * sr / 1000.0) as usize).max(1);
        let comb = |ms: f32| (vec![0.0; n(ms)], 0, 0.0);
        Hall {
            combs: [comb(29.7), comb(37.1), comb(41.1), comb(43.7)],
            alls: [(vec![0.0; n(5.0)], 0), (vec![0.0; n(1.7)], 0)],
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, i, lp) in self.combs.iter_mut() {
            let out = buf[*i];
            *lp = voice::rest(*lp + (out - *lp) * 0.45);
            buf[*i] = voice::settled(x + *lp * 0.80);
            *i = (*i + 1) % buf.len();
            y += out;
        }
        y *= 0.25;
        for (buf, i) in self.alls.iter_mut() {
            let b = buf[*i];
            let out = -y + b;
            buf[*i] = voice::settled(y + b * 0.5);
            *i = (*i + 1) % buf.len();
            y = out;
        }
        y
    }
}

pub struct Organ {
    ears: Arc<Ears>,
    pipes: Vec<Pipe>,
    later: Vec<Later>,
    noise: Noise,
    pink: Pink,
    wind: Svf,
    wave: f32,
    drones: [(f32, Glide, f32); 4],
    /// the torch's key held now (none below zero), and when it may change
    torch_step: i32,
    torch_wait: f32,
    hall: Option<(Hall, Hall, f32)>,
    lp: [OnePole; 2],
    now: f32,
    seed: u32,
    /// the hits taken from the toy, a buffer kept so the audio thread neither allocates nor frees one
    inbox: Vec<Hit>,
}

impl Organ {
    fn new(ears: Arc<Ears>) -> Organ {
        voice::sine(0.0);
        Organ {
            ears,
            pipes: Vec::with_capacity(VOICES),
            later: Vec::with_capacity(32),
            noise: Noise::new(0xB0A7),
            pink: Pink::default(),
            wind: Svf::default(),
            wave: 0.0,
            // the lamps' held notes: D2 and A2 (the sky), F#4 and A4 (the band); phases kept here
            drones: [
                (note(0), Glide::default(), 0.0),
                (note(3), Glide::default(), 0.0),
                (note(12), Glide::default(), 0.0),
                (note(13), Glide::default(), 0.0),
            ],
            torch_step: -1,
            torch_wait: 0.0,
            hall: Some((Hall::new(48_000.0), Hall::new(49_440.0), 0.35)),
            lp: [OnePole::default(); 2],
            now: 0.0,
            seed: 7,
            inbox: Vec::with_capacity(64),
        }
    }

    fn press(&mut self, stop: Stop, hz: f32, amp: f32, pan: f32, hold: f32, trem: bool) -> Pipe {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        Pipe {
            stop,
            hz: hz * (1.0 + ((self.seed >> 16) as f32 / 65536.0 - 0.5) * 0.002),
            amp,
            pan,
            hold,
            age: 0.0,
            level: 0.0,
            phase: 0.0,
            trem,
            chiff: Svf::default(),
            torch: false,
        }
    }

    fn play(&mut self, p: Pipe) {
        if self.pipes.len() >= VOICES {
            // the quietest key gives way (so no sounding pipe is cut off with a click), never the torch's
            if let Some((i, _)) = self
                .pipes
                .iter()
                .enumerate()
                .filter(|(_, p)| !p.torch)
                .min_by(|a, b| (a.1.level * a.1.amp).total_cmp(&(b.1.level * b.1.amp)))
            {
                self.pipes.swap_remove(i);
            }
        }
        self.pipes.push(p);
    }

    fn run(&mut self, notes: &[(Stop, i32, f32)], gap: f32, amp: f32, pan: f32, trem: bool) {
        for (i, &(stop, step, hold)) in notes.iter().enumerate() {
            let p = self.press(stop, note(step), amp, pan, hold, trem);
            if self.later.len() < self.later.capacity() {
                self.later.push(Later {
                    at: self.now + gap * i as f32,
                    pipe: p,
                });
            }
        }
    }

    fn take(&mut self) {
        let mut hits = std::mem::take(&mut self.inbox);
        match self.ears.hits.try_lock() {
            // (swapped, not taken: the toy's list keeps a buffer to push into, and this one comes back)
            Ok(mut h) => std::mem::swap(&mut *h, &mut hits),
            Err(_) => {
                self.inbox = hits;
                return;
            }
        }
        for h in hits.drain(..) {
            match h {
                Hit::Thump { pan, vel } => {
                    let step = if pan < 0.0 { -5 } else { -2 };
                    let p = self.press(Stop::Pedal, note(step + 5), 0.55 * vel, pan, 0.11, false);
                    self.play(p);
                }
                Hit::Croon { pan, near } => {
                    // in and out, three to five breaths, a third apart
                    let n = 3 + (self.seed % 3) as usize;
                    let mut notes = [(Stop::Reed, 12, 0.2); 10];
                    for (i, k) in notes.iter_mut().enumerate() {
                        k.1 = if i % 2 == 0 { 12 } else { 13 };
                    }
                    self.run(&notes[..n * 2], 0.26, 0.11 * near, pan * 0.8, true);
                }
                Hit::Step { pan, up } => {
                    let step = 15 + (up * 6.0).round() as i32;
                    let p = self.press(Stop::Flute, note(step), 0.12, pan, 0.06, false);
                    self.play(p);
                }
                Hit::Bray { pan } => {
                    let notes = [
                        (Stop::Reed, 17, 0.07),
                        (Stop::Reed, 16, 0.07),
                        (Stop::Reed, 15, 0.07),
                        (Stop::Reed, 13, 0.16),
                    ];
                    self.run(&notes, 0.09, 0.16, pan, false);
                }
                Hit::Alarm { pan } => {
                    let notes = [
                        (Stop::Flute, 22, 0.05),
                        (Stop::Flute, 20, 0.05),
                        (Stop::Flute, 18, 0.07),
                    ];
                    self.run(&notes, 0.07, 0.12, pan, false);
                }
                Hit::Off { pan } => {
                    let notes = [(Stop::Flute, 13, 0.06), (Stop::Flute, 15, 0.1)];
                    self.run(&notes, 0.08, 0.13, pan, false);
                }
                Hit::Cry { pan } => {
                    // a high wailing pair, now rising, now falling
                    let (a, b) = if (self.seed >> 16) & 1 == 0 {
                        (14, 15)
                    } else {
                        (16, 14)
                    };
                    let notes = [(Stop::Reed, a, 0.12), (Stop::Principal, b, 0.26)];
                    self.run(&notes, 0.13, 0.06, pan * 0.9, true);
                }
                Hit::Call { pan } => {
                    let notes = [
                        (Stop::Reed, 8, 0.08),
                        (Stop::Reed, 9, 0.08),
                        (Stop::Reed, 8, 0.2),
                    ];
                    self.run(&notes, 0.1, 0.08, pan * 0.9, false);
                }
                Hit::Splash { pan } => {
                    // a puff of the bellows and two high pips falling
                    self.wave = self.wave.max(0.8);
                    let notes = [(Stop::Flute, 21, 0.04), (Stop::Flute, 19, 0.06)];
                    self.run(&notes, 0.05, 0.14, pan, false);
                }
                Hit::Wave => self.wave = 1.0,
            }
        }
        self.inbox = hits;
    }

    /// The torch's keys: pressed when the finger goes down, let go when it lifts, and the chord pressed
    /// anew (no faster than a hand would) when the finger moves to another note's height.
    fn torch_keys(&mut self) {
        let th = self.ears.torch.get();
        let step = if th >= 0.0 {
            17 + (th.clamp(0.0, 1.0) * 8.0).round() as i32
        } else {
            -1
        };
        if step == self.torch_step || (step >= 0 && self.now < self.torch_wait) {
            return;
        }
        for p in self.pipes.iter_mut().filter(|p| p.torch) {
            p.hold = p.age;
            p.torch = false;
        }
        self.torch_step = step;
        self.torch_wait = self.now + 0.18;
        if step >= 0 {
            for (stop, s, amp) in [
                (Stop::Principal, step, 0.085),
                (Stop::Flute, step - 3, 0.07),
            ] {
                let mut p = self.press(stop, note(s), amp, 0.0, f32::INFINITY, false);
                p.torch = true;
                self.play(p);
            }
        }
    }

    fn sample(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        self.now += dt;
        let mut i = 0;
        while i < self.later.len() {
            if self.later[i].at <= self.now {
                let p = self.later.swap_remove(i).pipe;
                self.play(p);
            } else {
                i += 1;
            }
        }
        let n = self.noise.white();
        let (mut l, mut r) = (0.0, 0.0);
        for p in self.pipes.iter_mut() {
            let y = p.tick(sr, n);
            let (gl, gr) = voice::pan(p.pan);
            l += y * gl;
            r += y * gr;
        }
        self.pipes.retain(|p| !p.done());
        // the lamps' held notes
        let rate = Glide::rate(0.6, sr);
        let sky = self.ears.sky.get().clamp(0.0, 1.0);
        let band = self.ears.band.get().clamp(0.0, 1.0);
        let targets = [0.11 * sky, 0.07 * sky, 0.05 * band, 0.045 * band];
        let mut drone = 0.0;
        for (k, (hz, g, ph)) in self.drones.iter_mut().enumerate() {
            let a = g.to(targets[k], rate);
            *ph = (*ph + *hz * dt).fract();
            let stop = if k < 2 { Stop::Flute } else { Stop::Principal };
            let pr = partials(stop);
            let y = pr[0] * voice::sine(*ph) + pr[1] * voice::sine(*ph * 2.0);
            drone += y * a;
        }
        // the bellows' sigh as a wave turns, and their steady breath under it
        self.wave = voice::rest(self.wave * (1.0 - dt / 2.4));
        let pink = self.pink.tick(n);
        let sea = self.ears.sea.get().clamp(0.0, 1.0);
        let swell = (1.0 - (self.wave - 0.75).abs() * 4.0)
            .max(0.0)
            .max(self.wave * 0.5);
        let wind = self.wind.tick(pink, 420.0 + 500.0 * swell, 0.7, sr).band
            * (0.012 + 0.07 * swell * (0.4 + 0.6 * sea));
        self.torch_keys();
        let dry_l = l + drone + wind;
        let dry_r = r + drone + wind * 0.9;
        let (hl, hr, wet) = match self.hall.as_mut() {
            Some((a, b, w)) => (a.tick(dry_l), b.tick(dry_r), *w),
            None => (0.0, 0.0, 0.0),
        };
        let l = self.lp[0].low(dry_l + hl * wet, 7000.0, sr);
        let r = self.lp[1].low(dry_r + hr * wet, 7000.0, sr);
        (voice::soft(l * 1.6), voice::soft(r * 1.6))
    }
}

impl Synth for Organ {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.take();
        for frame in out.chunks_mut(channels.max(1)) {
            let (l, r) = self.sample(sr);
            voice::put(frame, l, r);
        }
        let _ = TAU;
    }
}
