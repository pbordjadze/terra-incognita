//! What the grove sounds like, as *The Man Who Planted Trees* (1987) was heard: Normand Roger's music,
//! sparse, melting into the wind, with concrete sounds (footsteps, insects, little bells) carrying the
//! story (SOURCES.md › The sound). So here the track is mostly the forest's own sound, and the music
//! comes and goes inside it:
//!
//! - The concrete sounds: the monarchs' wings, a papery patter quickening and filling as more of them
//!   are in the air (Calvert, Brower and Lawton heard the tempo of their collisions rise as a cloud set
//!   them flying), and the wind through the firs, rising with a gust.
//! - The music: a reed line on six-operator FM (`voice::fm`, its year's instrument; the score's own
//!   instruments are not named in what we found), a note now and then while the grove is still, more
//!   often as they take to the air, higher as the sun is stronger, and sinking under the wind when a
//!   gust comes. A finger laying the sun plays it at once: a note where the finger is, left low and right
//!   high, and another each step of the scale it crosses; a bell rung softly with it, the film's little
//!   bells.

use std::sync::Arc;
use toy_kit::voice::fm::{Env, Fm, Key, OpPatch, Patch, ALG1, ALG5};
use toy_kit::voice::{pan, put, semis, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// What the sound hears from the grove, set each step (and at a touch).
#[derive(Default)]
pub struct Ears {
    /// The share of them in the air (0..1; a few hundredths is a busy grove), the gust (0..1) and which way it blows (+1 right), and the
    /// sun's strength (the cloud's cut, about 0.2..1).
    pub flying: Ear,
    pub gust: Ear,
    pub gust_dir: Ear,
    pub sun: Ear,
    /// Fingers put down and not yet heard, and where the finger is across the frame (0 left .. 1 right).
    pub touches: Ear,
    pub finger: Ear,
}

/// The reed's scale: a major pentatonic over D (semitones), two octaves from D4.
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
const STEPS: i32 = 11;
const D4: f32 = 293.66;

fn degree(step: i32) -> f32 {
    let o = step.div_euclid(5);
    semis(D4, SCALE[step.rem_euclid(5) as usize] + 12.0 * o as f32)
}

fn op(ratio: f32, level: f32, env: Env) -> OpPatch {
    OpPatch {
        ratio,
        fixed: false,
        level,
        env,
    }
}

/// A soft reed: algorithm 1, 2 → 1 at unison for the body (its index rising after the tone's start, as
/// a player's breath fills it), and 4 → 3 an octave and a fifth up for a thin edge; 5 and 6 unused.
fn reed() -> Patch {
    let tone = Env::new([1.0, 0.8, 0.75, 0.0], [0.09, 0.4, 0.3, 0.45]);
    let breath = Env::new([0.6, 1.0, 0.8, 0.0], [0.05, 0.25, 0.3, 0.4]);
    let edge = Env::new([1.0, 0.3, 0.2, 0.0], [0.04, 0.2, 0.3, 0.2]);
    let quiet = Env::new([0.0; 4], [0.1; 4]);
    Patch {
        algorithm: ALG1,
        ops: [
            op(1.0, 0.9, tone),
            op(1.0, 1.3, breath),
            op(3.0, 0.12, edge),
            op(1.0, 0.8, edge),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
        ],
        feedback: 0.0,
    }
}

/// A small bell: algorithm 5's pairs at 1 : 3.5 and 1 : 1.41, ringing and gone in a second.
/// How long the bell rings before it is let go: its ring has fallen silent by then (0.5 s).
const BELL_RING: f32 = 0.6;

fn bell() -> Patch {
    let ring = Env::new([1.0, 0.0, 0.0, 0.0], [0.002, 0.5, 0.1, 0.2]);
    let bite = Env::new([1.0, 0.0, 0.0, 0.0], [0.001, 0.08, 0.1, 0.05]);
    let quiet = Env::new([0.0; 4], [0.1; 4]);
    Patch {
        algorithm: ALG5,
        ops: [
            op(1.0, 0.8, ring),
            op(3.5, 1.4, bite),
            op(2.0, 0.3, ring),
            op(1.41, 1.0, bite),
            op(1.0, 0.0, quiet),
            op(1.0, 0.0, quiet),
        ],
        feedback: 0.0,
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    flying: Glide,
    gust: Glide,
    sun: Glide,
    noise: Noise,
    /// The wings: a tick's level and its high-pass, and where it sits.
    tick: f32,
    tick_hp: OnePole,
    tick_pan: (f32, f32),
    /// The wind: pink noise through a swaying band, and the band's sway.
    pink: Pink,
    wind_bp: Svf,
    sway: f32,
    /// The reed and the bell, the line's step, the note held and its time left, time to the next.
    fm: Fm,
    step: i32,
    held: Option<(Key, f32)>,
    /// The bell's note and its time left to ring before it is let go (held, it would keep its voice).
    bell: Option<(Key, f32)>,
    next: f32,
    /// The finger's last step of the scale and the time since a note was played for it.
    finger_step: i32,
    since: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            flying: Glide::default(),
            gust: Glide::default(),
            sun: Glide { v: 1.0 },
            noise: Noise::new(0x0B5E_7A11),
            tick: 0.0,
            tick_hp: OnePole::default(),
            tick_pan: (0.7, 0.7),
            pink: Pink::default(),
            wind_bp: Svf::default(),
            sway: 0.0,
            fm: Fm::new(vec![reed(), bell()]),
            step: 4,
            held: None,
            bell: None,
            next: 2.5,
            finger_step: -1,
            since: 1.0,
        }
    }

    /// Plays the reed at a step of the scale, held `hold` seconds.
    fn play(&mut self, step: i32, amp: f32, hold: f32) {
        if let Some((k, _)) = self.held.take() {
            self.fm.release(k);
        }
        self.step = step.clamp(0, STEPS);
        let p = self.step as f32 / STEPS as f32 * 1.2 - 0.6;
        let k = self.fm.note(0, degree(self.step), amp, p);
        self.held = Some((k, hold));
    }

    /// The finger: a note at once where it went down, and one each step it crosses after.
    fn listen(&mut self) {
        let e = self.ears.clone();
        let at = (e.finger.get().clamp(0.0, 1.0) * STEPS as f32).round() as i32;
        if e.touches.take() >= 1.0 {
            self.play(at, 0.55, 0.5);
            let p = at as f32 / STEPS as f32 * 1.2 - 0.6;
            if let Some((k, _)) = self.bell.take() {
                self.fm.release(k);
            }
            self.bell = Some((self.fm.note(1, degree(at + 10), 0.12, p), BELL_RING));
            self.finger_step = at;
            self.since = 0.0;
            self.next = 1.6;
        } else if self.finger_step >= 0 && at != self.finger_step && self.since > 0.12 {
            self.play(at, 0.4, 0.3);
            self.finger_step = at;
            self.since = 0.0;
            self.next = 1.6;
        }
    }

    /// The line on its own: a step or two from the last note, now and then, more often the more fly.
    fn line(&mut self, dt: f32) {
        self.since += dt;
        if self.since > 1.5 {
            self.finger_step = -1;
        }
        if let Some((k, left)) = self.held.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                self.fm.release(*k);
                self.held = None;
            }
        }
        if let Some((k, left)) = self.bell.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                self.fm.release(*k);
                self.bell = None;
            }
        }
        self.next -= dt;
        if self.next > 0.0 {
            return;
        }
        // a grove with one in a hundred flying is still; one with seven in a hundred is busy
        let busy = ((self.flying.v - 0.01) / 0.06).clamp(0.0, 1.0);
        // it wanders a step or two, drawn toward a place on the scale that rises with the sun
        let home = 1.0 + 7.0 * ((self.sun.v - 0.2) / 0.8).clamp(0.0, 1.0);
        let pull = (home - self.step as f32) * 0.35;
        let mv = (self.noise.white() * 1.6 + pull).round() as i32;
        let mv = if mv == 0 {
            1 - 2 * (self.noise.uniform() < 0.5) as i32
        } else {
            mv
        };
        let step = (self.step + mv).clamp(0, STEPS - 1);
        self.play(step, 0.28 + 0.12 * busy, 0.5 + 0.9 * (1.0 - busy));
        self.next = (4.5 - 3.6 * busy) * (0.7 + 0.6 * self.noise.uniform());
    }

    /// The wings' patter (stereo).
    fn wings(&mut self, sr: f32, decay: f32) -> (f32, f32) {
        let fly = (self.flying.v * 6.0).min(1.0);
        let rate_hz = 6.0 + 900.0 * fly.sqrt();
        if self.noise.uniform() < rate_hz / sr {
            self.tick = 0.4 + 0.6 * self.noise.uniform();
            self.tick_pan = pan(self.noise.white() * 0.8);
        }
        self.tick *= decay;
        let n = self.noise.white();
        let hp = n - self.tick_hp.low(n, 3000.0, sr);
        let s = hp * self.tick * 0.16 * (0.25 + fly.sqrt());
        (s * self.tick_pan.0, s * self.tick_pan.1)
    }

    /// The wind in the firs: always a little, a gust's roar on top, from the side it blows.
    fn wind(&mut self, sr: f32, dir: f32) -> (f32, f32) {
        let g = self.gust.v;
        self.sway = (self.sway + 0.07 / sr).fract();
        let hz = 320.0 + 160.0 * toy_kit::voice::sine(self.sway) + 500.0 * g;
        let w = self.pink.tick(self.noise.white());
        let b = self.wind_bp.tick(w, hz, 0.9, sr).band;
        let s = b * (0.05 + 0.5 * g);
        let (l, r) = pan(-dir * 0.5 * g);
        (s * l, s * r)
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = self.ears.clone();
        let (fly, gust, sun, dir) = (e.flying.get(), e.gust.get(), e.sun.get(), e.gust_dir.get());
        self.listen();
        let k = Glide::rate(0.1, sr);
        let decay = (-1.0 / (0.004 * sr)).exp();
        let frames = out.len() / channels.max(1);
        self.line(frames as f32 / sr);
        for f in 0..frames {
            self.flying.to(fly, k);
            self.gust.to(gust, k);
            self.sun.to(sun, k);
            let (wl, wr) = self.wings(sr, decay);
            let (al, ar) = self.wind(sr, dir);
            // the music sinks into the wind as a gust comes
            let duck = 1.0 - 0.75 * self.gust.v;
            let (ml, mr) = self.fm.tick(sr);
            let l = wl + al + ml * 0.3 * duck;
            let r = wr + ar + mr * 0.3 * duck;
            put(&mut out[f * channels..(f + 1) * channels], soft(l), soft(r));
        }
    }
}
