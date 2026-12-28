//! The sound, as Luis Bras made his: sound on the film itself and a pencil on the table. His *Toc, toc,
//! toc...* (1965) was scratched and painted in time with nothing but the knock of a pencil on a table, and
//! McLaren gave him the technical means of working straight on the film's sound track, drawing the sound
//! beside the picture. So here:
//!
//! - the ice creaks as a pencil knocking on a wooden table, its point and its end in turn: a slow knock while
//!   the dam holds, quicker and quicker as the roof over the tunnel thins, a knock at once for a finger;
//! - the dammed arm is a tone drawn on the track by hand, one scratched cycle read as the strip runs: its
//!   pitch is the water's height, a semitone a metre, so you hear the lake rise, and fall as it drains;
//! - the water through the dam is the roar of the track's own noise, opened by the flow, and because every
//!   frame of a hand-made track is made apart, it flutters at the 24 frames a second;
//! - while the dam is shut the arm presses on it: a low groan drawn on the track, swelling as it rises;
//! - a block coming off is a scratch across the track (a crack), its splash a burst of noise; the roof
//!   coming down is all of them at once over a low drawn boom.
//!
//! All of it is read through a 16 mm optical track: its highs gone above a few kilohertz, its hiss, a pop
//! of dust now and then.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::optical::{Drawn, Track};
use toy_kit::voice::{pan, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Strike, Svf};
use toy_kit::Synth;

/// What happens once.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a knock of the pencil (point: true, the end: false), how hard
    Knock { point: bool, vel: f32 },
    /// a block cracking off, its size (m) and where (-1 left .. 1 right)
    Crack { size: f32, pan: f32 },
    /// a block landing in the water
    Splash { size: f32, pan: f32 },
    /// the roof coming down
    Fall,
}

const MAX_HITS: usize = 48;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

/// The toy's side: hits queued, and the water's levels read without a lock.
#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
}

#[derive(Default)]
struct Ears {
    /// the dammed arm's height (m)
    head: Ear,
    /// how loud the water through the dam (0..1)
    roar: Ear,
    /// how loud the drawn tone (0..1): the dam standing
    tone: Ear,
    /// the water pressing on the shut dam (0..1)
    press: Ear,
    mute: AtomicBool,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn levels(&self, head: f64, roar: f64, tone: f64, press: f64) {
        self.ears.press.set(press.clamp(0.0, 1.0) as f32);
        self.ears.head.set(head.clamp(0.0, 40.0) as f32);
        self.ears.roar.set(roar.clamp(0.0, 1.0) as f32);
        self.ears.tone.set(tone.clamp(0.0, 1.0) as f32);
    }
    pub fn mute(&self, m: bool) {
        self.ears.mute.store(m, Ordering::Relaxed);
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// A knock: a click of wood through the pencil's ring and the table's.
#[derive(Default, Clone, Copy)]
struct Knock {
    env: Strike,
    f: [Svf; 2],
    hz: [f32; 2],
    vel: f32,
}

/// A noise burst through a band: a crack, a splash, the fall.
#[derive(Default, Clone, Copy)]
struct Burst {
    env: Strike,
    f: Svf,
    hz: f32,
    q: f32,
    vel: f32,
    pan: f32,
}

const KNOCKS: usize = 6;
const BURSTS: usize = 12;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    rate: f32,
    noise: Noise,
    knocks: [Knock; KNOCKS],
    bursts: [Burst; BURSTS],
    next: usize,
    tone: Drawn,
    pitch: Glide,
    tone_gain: Glide,
    roar_gain: Glide,
    roar: [Svf; 2],
    press_gain: Glide,
    press: [Svf; 2],
    low: OnePole,
    boom: Strike,
    boom_phase: f32,
    track: [Track; 2],
    /// samples into the current film frame, and that frame's flutter
    frame: f32,
    flutter: f32,
    dust: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        // one cycle scratched by hand: a ramp with a notch where the needle slipped
        let tone = Drawn::shape(48, |x| {
            let ramp = 1.0 - 2.0 * x;
            let notch = if (0.3..0.36).contains(&x) { -0.6 } else { 0.0 };
            ramp + notch + 0.25 * (x * 37.0).sin()
        });
        Voice {
            shared,
            ears,
            rate: 48_000.0,
            noise: Noise::new(0x5ca7_c4ed),
            knocks: [Knock::default(); KNOCKS],
            bursts: [Burst::default(); BURSTS],
            next: 0,
            tone,
            pitch: Glide { v: 110.0 },
            tone_gain: Glide::default(),
            roar_gain: Glide::default(),
            roar: [Svf::default(); 2],
            press_gain: Glide::default(),
            press: [Svf::default(); 2],
            low: OnePole::default(),
            boom: Strike::default(),
            boom_phase: 0.0,
            track: [Track::new(4200.0, 0.004), Track::new(4400.0, 0.004)],
            frame: 0.0,
            flutter: 1.0,
            dust: 0.0,
        }
    }

    fn take(&mut self) {
        let hits = match self.shared.try_lock() {
            Ok(mut s) => std::mem::take(&mut s.hits),
            Err(_) => return,
        };
        for h in &hits {
            self.start(*h);
        }
        // hand the list back so the queue keeps its room (no allocation on either side)
        if let Ok(mut s) = self.shared.try_lock() {
            if s.hits.is_empty() {
                let mut v = hits;
                v.clear();
                s.hits = v;
            }
        }
    }

    fn burst(&mut self, hz: f32, q: f32, decay: f32, vel: f32, pan: f32) {
        let b = &mut self.bursts[self.next % BURSTS];
        self.next = self.next.wrapping_add(1);
        b.env.start(0.0008, decay);
        b.hz = hz;
        b.q = q;
        b.vel = vel;
        b.pan = pan;
    }

    fn start(&mut self, h: Hit) {
        match h {
            Hit::Knock { point, vel } => {
                if let Some(k) = self.knocks.iter_mut().min_by(|a, b| {
                    let (x, y) = (a.env.age(), b.env.age());
                    y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal)
                }) {
                    k.env.start(0.0005, 0.09);
                    k.hz = if point {
                        [2350.0, 610.0]
                    } else {
                        [1500.0, 380.0]
                    };
                    k.vel = vel;
                }
            }
            Hit::Crack { size, pan } => {
                let v = (0.25 + size / 14.0).min(1.0);
                self.burst(3200.0, 0.5, 0.05, v, pan);
                self.burst(900.0, 0.3, 0.18, v * 0.6, pan);
            }
            Hit::Splash { size, pan } => {
                let v = (0.2 + size / 16.0).min(0.9);
                self.burst(700.0, 1.2, 0.5 + size / 30.0, v, pan);
                self.burst(1900.0, 1.4, 0.25, v * 0.5, pan);
            }
            Hit::Fall => {
                for k in 0..4 {
                    self.burst(
                        2600.0 - 500.0 * k as f32,
                        0.6,
                        0.12 + 0.1 * k as f32,
                        0.9,
                        -0.3 + 0.2 * k as f32,
                    );
                }
                self.burst(500.0, 1.5, 1.6, 1.0, -0.2);
                self.boom.start(0.01, 2.6);
            }
        }
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = (rate as f32).max(8000.0);
        self.take();
        let sr = self.rate;
        let ch = channels.max(1);
        let muted = self.ears.mute.load(Ordering::Relaxed);
        let head = self.ears.head.get();
        let roar_to = if muted { 0.0 } else { self.ears.roar.get() };
        let tone_to = if muted { 0.0 } else { self.ears.tone.get() };
        let press_to = if muted { 0.0 } else { self.ears.press.get() };
        // a semitone a metre, from a low A
        let pitch_to = 55.0 * 2f32.powf(head.clamp(0.0, 40.0) / 12.0);
        let slow = Glide::rate(0.25, sr);
        let per_frame = sr / 24.0;
        for frame in out.chunks_mut(ch) {
            self.frame += 1.0;
            if self.frame >= per_frame {
                self.frame -= per_frame;
                // each frame's track scratched apart: its loudness a little off the last
                self.flutter = 0.75 + 0.5 * self.noise.uniform();
            }
            let n = self.noise.white();
            // the water through the dam
            let g = self.roar_gain.to(roar_to, slow);
            let r1 = self.roar[0].tick(n, 260.0 + 500.0 * g, 1.2, sr).band;
            let r2 = self.roar[1].tick(n, 90.0, 1.0, sr).low;
            let roar = (r1 * 0.9 + r2 * 1.6) * g * self.flutter;
            // the lake's drawn tone
            let p = self.pitch.to(pitch_to, Glide::rate(0.6, sr));
            let tg = self.tone_gain.to(tone_to, slow);
            let tone = self.tone.tick(p, sr) * tg * 0.16;
            // the arm pressing on the shut dam: a low groan in the ice that swells as the head builds,
            // throbbing at a frame's rate where the track was drawn heavier
            let pg = self.press_gain.to(press_to, slow);
            let g1 = self.press[0].tick(n, 110.0 + 60.0 * pg, 3.0, sr).band;
            let g2 = self.press[1].tick(n, 320.0 + 200.0 * pg, 2.5, sr).band;
            let press = (g1 * 2.2 + g2 * 1.4) * pg * (0.6 + 0.4 * self.flutter);
            // knocks
            let mut knock = 0.0;
            for k in &mut self.knocks {
                if k.env.sounding() {
                    let e = k.env.tick(sr);
                    let click = if k.env.age() < 0.002 { n } else { 0.0 };
                    let a = k.f[0].tick(click, k.hz[0], 0.08, sr).band;
                    let b = k.f[1].tick(click, k.hz[1], 0.12, sr).band;
                    knock += (a * 0.6 + b) * e * k.vel * 0.9;
                }
            }
            // bursts
            let (mut l, mut r) = (0.0, 0.0);
            for b in &mut self.bursts {
                if b.env.sounding() {
                    let e = b.env.tick(sr);
                    let s = b.f.tick(n, b.hz, b.q, sr).band * e * b.vel;
                    let (pl, pr) = pan(b.pan);
                    l += s * pl;
                    r += s * pr;
                }
            }
            // the boom of the roof
            let be = self.boom.tick(sr);
            self.boom_phase = settled((self.boom_phase + (38.0 + 10.0 * be) / sr).fract());
            let boom = (self.boom_phase * std::f32::consts::TAU).sin() * be * 0.7
                + self.low.low(n, 120.0, sr) * be * 2.0;
            // dust on the track: a pop now and then
            self.dust = settled(rest(self.dust * 0.97));
            if self.noise.uniform() < 0.6 / sr {
                self.dust = 0.25;
            }
            let mid = roar + tone + press + knock + boom + self.dust;
            let sl = self.track[0].tick(mid + l, sr);
            let sr_ = self.track[1].tick(mid + r, sr);
            put(frame, soft(sl * 2.6) * 0.75, soft(sr_ * 2.6) * 0.75);
        }
    }
}
