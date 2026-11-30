//! The sound of the room in 1973 New York (SOURCES.md says why each):
//!
//! - the 16 mm projector McCall's film runs through, audible in the room as it is in his loft screenings: its
//!   motor's whine, its fan's air chopped by the three-bladed shutter (72 times a second at 24 frames), and the
//!   claw pulling each frame down through the gate, 24 clicks a second. Here every beam being drawn is a
//!   projector running: the clatter is as loud as the lines being drawn, from where they are, and a light
//!   switched on starts a projector (a clack and its motor spinning up);
//! - the town's hum as La Monte Young heard the "60 cycle per second drone" of step-down transformers and made
//!   it the base of his sine-wave drones (the Dream House, from 1966): just-intoned sine partials over 60 Hz,
//!   each a part of the town, as loud as the glow that part throws up; white lamps add the high, sour partials
//!   of their drivers;
//! - each star that comes back to the eye a pure high sine on the same harmonic series, a brighter star a lower
//!   partial, where it is in the sky;
//! - a car passing near enough to hear as a hiss of tyres.

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The drone's partials, harmonics of 60 Hz (a just-intoned set: 2, 3, 4, 7, 9, 12, 14, 21).
pub const PARTIALS: [f32; 8] = [2.0, 3.0, 4.0, 7.0, 9.0, 12.0, 14.0, 21.0];
const MAINS: f32 = 60.0;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// a projector started (its lamp switched on) at `pan`
    Start { pan: f32 },
    /// a projector stopped
    Stop { pan: f32 },
    /// a mask slid over a lamp, or off it
    Mask { pan: f32, on: bool },
    /// a star came back: its harmonic of 60 Hz, at `pan`, this loud
    Star { n: f32, pan: f32, amp: f32 },
    /// a finger touched the glass
    Touch { pan: f32 },
}

#[derive(Default)]
struct Shared {
    events: Vec<Event>,
    /// how many lines are being drawn (0..), and where
    clatter: f32,
    clatter_pan: f32,
    /// the drone's partials' levels, and how much of the light is white
    drone: [f32; PARTIALS.len()],
    pans: [f32; PARTIALS.len()],
    white: f32,
    /// a car near enough to hear (0..1), where; snow falling (0..1)
    tyres: f32,
    tyres_pan: f32,
    snow: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

/// What the toy tells the sound each frame.
pub struct Mix {
    pub clatter: f32,
    pub clatter_pan: f32,
    pub drone: [f32; PARTIALS.len()],
    pub pans: [f32; PARTIALS.len()],
    pub white: f32,
    pub tyres: f32,
    pub tyres_pan: f32,
    pub snow: f32,
}

impl Sound {
    pub fn send(&self, e: Event) {
        if let Ok(mut s) = self.0.lock() {
            if s.events.len() < 96 {
                s.events.push(e);
            }
        }
    }
    /// Forgets every event not yet played (the warm-up's: its stars "regained" as the eye adapts).
    pub fn clear(&self) {
        if let Ok(mut s) = self.0.lock() {
            s.events.clear();
        }
    }

    #[cfg(test)]
    pub fn queued(&self) -> usize {
        self.0.lock().map(|s| s.events.len()).unwrap_or(0)
    }

    pub fn mix(&self, m: &Mix) {
        if let Ok(mut s) = self.0.lock() {
            s.clatter = m.clatter;
            s.clatter_pan = m.clatter_pan;
            s.drone = m.drone;
            s.pans = m.pans;
            s.white = m.white;
            s.tyres = m.tyres;
            s.tyres_pan = m.tyres_pan;
            s.snow = m.snow;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            seed: 0x2468_ACE1,
            projector: Projector::default(),
            drone: [0.0; PARTIALS.len()],
            dpan: [0.0; PARTIALS.len()],
            phase: [0.0; PARTIALS.len() + 2],
            white: 0.0,
            stars: Vec::with_capacity(32),
            hits: Vec::with_capacity(32),
            tyres: [0.0; 3],
            noise_lp: [0.0; 4],
            target: Shared::default(),
        })
    }
}

/// The projector's mechanism: its motor's speed (0..1), the frame clock, the clatter's level and place.
#[derive(Default)]
struct Projector {
    speed: f32,
    frame: f32,
    shutter: f32,
    motor: f32,
    level: f32,
    pan: f32,
    click: f32,
    tone: f32,
}

/// A short struck sound: a clack, a mask's slide, a touch.
struct Hit {
    t: f32,
    pan: f32,
    amp: f32,
    /// its noise's colour (0 dull .. 1 bright), its decay (s)
    bright: f32,
    tau: f32,
    lp: f32,
    /// a falling tone under it (Hz; 0 for none) and its phase
    hz: f32,
    phase: f32,
}

struct Star {
    t: f32,
    hz: f32,
    pan: f32,
    amp: f32,
    phase: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    seed: u32,
    projector: Projector,
    drone: [f32; PARTIALS.len()],
    dpan: [f32; PARTIALS.len()],
    phase: [f32; PARTIALS.len() + 2],
    white: f32,
    stars: Vec<Star>,
    hits: Vec<Hit>,
    tyres: [f32; 3],
    noise_lp: [f32; 4],
    target: Shared,
}

fn pan2(s: f32, pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0);
    (s * (1.0 - p) * 0.5, s * (1.0 + p) * 0.5)
}

impl Voice {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn take(&mut self) {
        let mut events: [Option<Event>; 24] = [None; 24];
        if let Ok(mut s) = self.shared.try_lock() {
            let n = s.events.len().min(24);
            for (slot, e) in events.iter_mut().zip(s.events.drain(..n)) {
                *slot = Some(e);
            }
            self.target.clatter = s.clatter;
            self.target.clatter_pan = s.clatter_pan;
            self.target.drone = s.drone;
            self.target.pans = s.pans;
            self.target.white = s.white;
            self.target.tyres = s.tyres;
            self.target.tyres_pan = s.tyres_pan;
            self.target.snow = s.snow;
        }
        for e in events.into_iter().flatten() {
            self.start(e);
        }
    }

    fn hit(&mut self, pan: f32, amp: f32, bright: f32, tau: f32, hz: f32) {
        if self.hits.len() < self.hits.capacity() {
            self.hits.push(Hit {
                t: 0.0,
                pan,
                amp,
                bright,
                tau,
                lp: 0.0,
                hz,
                phase: 0.0,
            });
        }
    }

    fn start(&mut self, e: Event) {
        match e {
            Event::Start { pan } => {
                // the lamp switch's clack, and the motor jolted up from where it is
                self.hit(pan, 0.5, 0.75, 0.035, 0.0);
                self.projector.speed = (self.projector.speed - 0.25).max(0.0);
            }
            Event::Stop { pan } => self.hit(pan, 0.35, 0.45, 0.05, 0.0),
            Event::Mask { pan, on } => {
                let hz = if on { 520.0 } else { 260.0 };
                self.hit(pan, 0.28, 0.3, 0.16, hz);
            }
            Event::Touch { pan } => self.hit(pan, 0.12, 0.9, 0.012, 0.0),
            Event::Star { n, pan, amp } => {
                if self.stars.len() < self.stars.capacity() {
                    self.stars.push(Star {
                        t: 0.0,
                        hz: MAINS * n,
                        pan,
                        amp,
                        phase: 0.0,
                    });
                }
            }
        }
    }

    /// The projector, one sample: motor whine, the shutter-chopped fan, the claw's click 24 times a second.
    fn projector(&mut self, dt: f32) -> (f32, f32) {
        let n = self.noise();
        let tgt = self.target.clatter.min(4.0);
        let p = &mut self.projector;
        p.level += (tgt - p.level) * (dt / 0.25).min(1.0);
        p.pan += (self.target.clatter_pan - p.pan) * (dt / 0.2).min(1.0);
        let want = if p.level > 0.02 { 1.0 } else { 0.0 };
        p.speed += (want - p.speed) * (dt / 0.7).min(1.0);
        let fps = 24.0 * p.speed;
        p.frame += fps * dt;
        if p.frame >= 1.0 {
            p.frame -= 1.0;
            p.click = 1.0;
        }
        p.shutter = (p.shutter + 3.0 * fps * dt).fract();
        p.motor = (p.motor + 210.0 * p.speed * dt).fract();
        p.click *= (-dt / 0.006).exp();
        // the claw: a bright tick, then the film's flutter in the gate
        p.tone += 0.35 * (n - p.tone);
        let claw = (n - p.tone) * p.click * 0.9;
        let fan = n * 0.12 * (0.55 + 0.45 * (p.shutter * std::f32::consts::TAU).sin());
        let whine = (p.motor * std::f32::consts::TAU).sin() * 0.05
            + (p.motor * 2.0 * std::f32::consts::TAU).sin() * 0.025;
        let s = (claw + fan + whine) * (p.level.sqrt() * 0.5) * p.speed;
        pan2(s, p.pan * 0.8)
    }

    fn drone(&mut self, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let k = (dt / 0.6).min(1.0);
        self.white += (self.target.white - self.white) * k;
        for i in 0..PARTIALS.len() {
            self.drone[i] += (self.target.drone[i] - self.drone[i]) * k;
            self.dpan[i] += (self.target.pans[i] - self.dpan[i]) * k;
            // each partial a hair sharp of its harmonic, so neighbours beat slowly
            let hz = MAINS * PARTIALS[i] * (1.0 + 0.0006 * i as f32);
            self.phase[i] = (self.phase[i] + hz * dt).fract();
            let s =
                (self.phase[i] * std::f32::consts::TAU).sin() * self.drone[i] / PARTIALS[i].sqrt();
            let (a, b) = pan2(s, self.dpan[i] * 0.7);
            l += a;
            r += b;
        }
        // white lamps' drivers: 31st and 37th harmonics, faint and sour
        let total: f32 = self.drone.iter().sum();
        let j = PARTIALS.len();
        for (m, n) in [(0usize, 31.0f32), (1, 37.0)] {
            self.phase[j + m] = (self.phase[j + m] + MAINS * n * dt).fract();
            let s = (self.phase[j + m] * std::f32::consts::TAU).sin() * self.white * total * 0.035;
            l += s;
            r += s;
        }
        (l * 0.42, r * 0.42)
    }

    fn stars(&mut self, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for s in &mut self.stars {
            let env = (s.t / 0.12).min(1.0) * (-s.t / 1.6).exp();
            s.phase = (s.phase + s.hz * dt).fract();
            let v = (s.phase * std::f32::consts::TAU).sin() * env * s.amp;
            let (a, b) = pan2(v, s.pan);
            l += a;
            r += b;
            s.t += dt;
        }
        self.stars.retain(|s| s.t < 8.0);
        (l, r)
    }

    fn hits(&mut self, dt: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        let mut i = 0;
        while i < self.hits.len() {
            let n = self.noise();
            let h = &mut self.hits[i];
            let env = (h.t / 0.001).min(1.0) * (-h.t / h.tau).exp();
            h.lp += (0.05 + 0.9 * h.bright) * (n - h.lp);
            h.phase = (h.phase + h.hz * (1.0 - 0.5 * (h.t / h.tau).min(2.0)) * dt).fract();
            let tone = if h.hz > 0.0 {
                (h.phase * std::f32::consts::TAU).sin() * 0.6
            } else {
                0.0
            };
            let s = (h.lp + tone) * env * h.amp;
            let (a, b) = pan2(s, h.pan);
            l += a;
            r += b;
            h.t += dt;
            if h.t > h.tau * 8.0 {
                self.hits.swap_remove(i);
            } else {
                i += 1;
            }
        }
        (l, r)
    }

    /// Tyres on the road and snow falling: two coloured noises.
    fn air(&mut self, dt: f32) -> (f32, f32) {
        let n = self.noise();
        let k = (dt / 0.3).min(1.0);
        self.tyres[0] += (self.target.tyres - self.tyres[0]) * k;
        self.tyres[1] += (self.target.tyres_pan - self.tyres[1]) * k;
        self.tyres[2] += (self.target.snow - self.tyres[2]) * k;
        let lp = &mut self.noise_lp;
        lp[0] += 0.12 * (n - lp[0]);
        lp[1] += 0.12 * (lp[0] - lp[1]);
        lp[2] += 0.01 * (lp[1] - lp[2]);
        lp[3] += 0.5 * (n - lp[3]);
        let tyre = (lp[1] - lp[2]) * self.tyres[0] * 0.8;
        let snow = (n - lp[3]) * self.tyres[2] * 0.025;
        let (a, b) = pan2(tyre, self.tyres[1]);
        (a + snow, b + snow)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let dt = (1.0 / rate) as f32;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let (pl, pr) = self.projector(dt);
            let (dl, dr) = self.drone(dt);
            let (sl, sr) = self.stars(dt);
            let (hl, hr) = self.hits(dt);
            let (al, ar) = self.air(dt);
            let l = soft(pl + dl + sl + hl + al) * LEVEL;
            let r = soft(pr + dr + sr + hr + ar) * LEVEL;
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + r) * 0.5;
            }
        }
    }
}

/// The whole room's level, after the soft clip: as quiet as the kit's other night toys (Biobay's, near -38 LUFS),
/// a projector heard across a dark room rather than beside it.
const LEVEL: f32 = 0.2;

fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}
