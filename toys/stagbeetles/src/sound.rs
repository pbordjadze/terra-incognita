//! The sound: the picture house in Kaunas in 1910, where a film was shown to a pianist's playing. The
//! pianist (`pianist.rs`) watches the screen and plays the upright (`piano.rs`); the hall gives it a short
//! room; and the projector, cranked by hand at the back, clatters sixteen times a second as the claw pulls
//! each frame down. The simulation tells the pianist what is on the screen through atomics (`Ear`) and a
//! short queue of cues.

use crate::pianist::{Cue, Pianist, Seen};
use crate::piano::Piano;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Ear, Noise, OnePole};
use toy_kit::Synth;

/// The most cues queued for the audio thread.
const MAX_CUES: usize = 24;

#[derive(Default)]
struct Shared {
    flying: Ear,
    squaring: Ear,
    wrestling: Ear,
    lifting: Ear,
    cues: Mutex<Vec<Cue>>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut q) = self.0.cues.lock() {
            if q.len() < MAX_CUES {
                q.push(c);
            }
        }
    }

    pub fn see(&self, s: Seen) {
        self.0.flying.set(s.flying);
        self.0.squaring.set(s.squaring);
        self.0.wrestling.set(s.wrestling);
        self.0.lifting.set(s.lifting);
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Hall::new(self.0.clone()))
    }
}

/// A small hall's reflections: four combs and two all-passes (Schroeder's), the walls dulling the highs.
struct Room {
    combs: [(Vec<f32>, usize, f32); 4],
    alls: [(Vec<f32>, usize); 2],
}

impl Room {
    fn new(rate: f32) -> Room {
        let comb = |ms: f32| (vec![0.0; (ms * 0.001 * rate) as usize + 1], 0usize, 0.0f32);
        let all = |ms: f32| (vec![0.0; (ms * 0.001 * rate) as usize + 1], 0usize);
        Room {
            combs: [comb(29.7), comb(37.1), comb(41.1), comb(43.7)],
            alls: [all(5.0), all(1.7)],
        }
    }

    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (buf, i, lp) in self.combs.iter_mut() {
            let out = buf[*i];
            *lp = rest(*lp + (out - *lp) * 0.45);
            buf[*i] = x + *lp * 0.74;
            *i = (*i + 1) % buf.len();
            y += out;
        }
        y *= 0.25;
        for (buf, i) in self.alls.iter_mut() {
            let d = buf[*i];
            let v = y + d * 0.5;
            buf[*i] = v;
            *i = (*i + 1) % buf.len();
            y = d - v * 0.5;
        }
        y
    }
}

/// The hand-cranked projector at the back of the hall.
#[derive(Default)]
struct Projector {
    /// seconds to the claw's next pull
    next: f32,
    click: f32,
    crank: f32,
    band: OnePole,
    low: OnePole,
}

struct Hall {
    shared: Arc<Shared>,
    cues: Vec<Cue>,
    piano: Piano,
    pianist: Pianist,
    room: Option<Room>,
    projector: Projector,
    noise: Noise,
    rate: f32,
}

impl Hall {
    fn new(shared: Arc<Shared>) -> Hall {
        Hall {
            shared,
            cues: Vec::with_capacity(MAX_CUES),
            piano: Piano::new(),
            pianist: Pianist::default(),
            room: None,
            projector: Projector::default(),
            noise: Noise::new(0x16F0),
            rate: 0.0,
        }
    }

    fn projector(&mut self, dt: f32) -> f32 {
        let n = self.noise.white();
        let p = &mut self.projector;
        p.crank += dt * 0.31;
        p.next -= dt;
        if p.next <= 0.0 {
            // sixteen a second, as steady as the operator's arm
            p.next += 1.0 / (16.0 + 0.6 * (p.crank * std::f32::consts::TAU).sin());
            p.click = 1.0;
        }
        p.click *= 0.9;
        let x = n * p.click;
        let hi = x - p.band.low(x, 1400.0, self.rate);
        let knock = p.low.low(p.click * 0.6, 260.0, self.rate);
        (hi * 0.5 + knock) * 0.006
    }
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let rate = rate as f32;
        if (self.rate - rate).abs() > 1.0 {
            self.rate = rate;
            self.piano.set_rate(rate);
            self.room = Some(Room::new(rate));
        }
        if let Ok(mut q) = self.shared.cues.try_lock() {
            self.cues.append(&mut q);
        }
        for i in 0..self.cues.len() {
            let c = self.cues[i];
            self.pianist.cue(&mut self.piano, c);
        }
        self.cues.clear();
        let seen = Seen {
            flying: self.shared.flying.get(),
            squaring: self.shared.squaring.get(),
            wrestling: self.shared.wrestling.get(),
            lifting: self.shared.lifting.get(),
        };
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            self.pianist.run(&mut self.piano, seen, dt);
            let [l, r] = self.piano.tick();
            let wet = self
                .room
                .as_mut()
                .map_or(0.0, |room| room.tick((l + r) * 0.5));
            let clatter = self.projector(dt);
            let gain = 3.4;
            let ol = ((l + wet * 0.35 + clatter) * gain).tanh();
            let or = ((r + wet * 0.35 + clatter * 0.8) * gain).tanh();
            if channels >= 2 {
                out[f * channels] = ol;
                out[f * channels + 1] = or;
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (ol + or);
            }
        }
        self.piano.sweep();
    }
}
