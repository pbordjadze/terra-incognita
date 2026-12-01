//! What the grotto sounds like, played the way Vortex played it (`tape.rs` has the tapes and the machinery):
//!
//! - the stream, two tape loops of different lengths, and the colony's light as a slow chord of oscillators
//!   in beating pairs, all on the one program the motorman lever turns round the ring of speakers (slowly, until
//!   a knock or a rocking boat sends it whirling);
//! - each stalactite's drip, the same drip tape at that stalactite's speed, in its own loop, from its side;
//! - a tap: the oar's knock, or a voice, from where it was, its tape slowing as it plays, and as the larvae it
//!   reaches go dark, a falling oscillator tone from each part of the ring where they do;
//! - the midges' whine from where they fly; a catch, a plucked thread played backwards; a meal, a drip at
//!   half speed.

use crate::tape::{read, ring, Reel, Spring, Tapes, TAPE_HZ};
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::Synth;

/// The ring's sectors (one a speaker).
pub const SECTORS: usize = 12;

/// Something to play once, from azimuth `az` (radians, 0 ahead, positive right).
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// a stalactite's drip: its tape speed and loudness
    Drip {
        az: f32,
        speed: f32,
        amp: f32,
    },
    Oar {
        az: f32,
    },
    Voice {
        az: f32,
        speed: f32,
    },
    /// larvae going dark in this part of the ring, so many
    Dim {
        az: f32,
        n: u32,
    },
    Caught {
        az: f32,
    },
    Eaten {
        az: f32,
    },
    /// the boat rocking: the lever spun
    Rock,
}

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    /// the colony's light (0..1) and how far a disturbance has it dimmed (0..1)
    glow: f32,
    sag: f32,
    /// midges flying in each part of the ring
    midges: [f32; SECTORS],
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn send(&self, cues: &[Cue]) {
        if cues.is_empty() {
            return;
        }
        if let Ok(mut s) = self.0.lock() {
            let room = 64usize.saturating_sub(s.cues.len());
            s.cues.extend(cues.iter().take(room));
        }
    }

    pub fn mood(&self, glow: f32, sag: f32, midges: [f32; SECTORS]) {
        if let Ok(mut s) = self.0.lock() {
            s.glow = glow;
            s.sag = sag;
            s.midges = midges;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// A tape on a deck: where it is, how fast it runs (and where that is gliding to), from where.
#[derive(Clone, Copy)]
struct Deck {
    reel: Reel,
    pos: f64,
    speed: f32,
    to: f32,
    glide: f32,
    amp: f32,
    az: f32,
    back: bool,
}

/// An oscillator gliding down as a larva goes dark.
#[derive(Clone, Copy)]
struct Pip {
    t: f32,
    amp: f32,
    az: f32,
    ph: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    tapes: Tapes,
    decks: Vec<Deck>,
    pips: Vec<Pip>,
    loops: [f64; 2],
    clock: f64,
    /// the motorman lever: where the program is in the ring, and how fast it turns
    lever: f32,
    spin: f32,
    glow: f32,
    sag: f32,
    midges: [f32; SECTORS],
    whine: [f32; SECTORS],
    whine_ph: [f32; SECTORS],
    choir: [f32; 6],
    springs: [Spring; 2],
    back_lp: [f32; 2],
    hiss: (u32, f32),
}

/// The colony's chord: three pairs a little apart, so each beats slowly (Hz).
const CHOIR: [f32; 6] = [146.8, 147.4, 220.0, 220.9, 329.6, 330.9];

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            tapes: Tapes::record(),
            decks: Vec::with_capacity(32),
            pips: Vec::with_capacity(48),
            loops: [0.0, 0.0],
            clock: 0.0,
            lever: 0.0,
            spin: TAU / 40.0,
            glow: 0.5,
            sag: 0.0,
            midges: [0.0; SECTORS],
            whine: [0.0; SECTORS],
            whine_ph: [0.0; SECTORS],
            choir: [0.0; 6],
            springs: [Spring::new(0.037), Spring::new(0.041)],
            back_lp: [0.0; 2],
            hiss: (0x2468_ace1, 0.0),
        }
    }

    fn deck(&mut self, d: Deck) {
        if self.decks.len() < self.decks.capacity() {
            self.decks.push(d);
        }
    }

    fn cue(&mut self, c: Cue) {
        let deck = |reel, az, speed, to, glide, amp, back| Deck {
            reel,
            pos: 0.0,
            speed,
            to,
            glide,
            amp,
            az,
            back,
        };
        match c {
            Cue::Drip { az, speed, amp } => {
                self.deck(deck(Reel::Drip, az, speed, speed, 0.0, amp, false))
            }
            Cue::Oar { az } => {
                self.deck(deck(Reel::Oar, az, 1.0, 0.55, 0.8, 0.9, false));
                self.spin += 2.6;
            }
            Cue::Voice { az, speed } => {
                self.deck(deck(Reel::Voice, az, speed, speed * 0.45, 1.1, 0.75, false));
                self.spin -= 1.8;
            }
            Cue::Dim { az, n } => {
                if self.pips.len() < self.pips.capacity() {
                    self.pips.push(Pip {
                        t: 0.0,
                        amp: 0.035 * (n as f32).sqrt().min(4.0),
                        az,
                        ph: 0.0,
                    });
                }
            }
            Cue::Caught { az } => {
                let n = self.tapes.pluck.len() as f64;
                let mut d = deck(Reel::Pluck, az, 1.0, 1.0, 0.0, 0.4, true);
                d.pos = n - 2.0;
                self.deck(d);
            }
            Cue::Eaten { az } => self.deck(deck(Reel::Drip, az, 0.5, 0.38, 0.4, 0.8, false)),
            Cue::Rock => self.spin += 5.0,
        }
    }

    fn take(&mut self) {
        // never wait on the main thread: a busy lock leaves the cues for the next buffer
        let mut cues = [None; 64];
        let mut n = 0;
        if let Ok(mut s) = self.shared.try_lock() {
            for c in s.cues.drain(..) {
                if n < cues.len() {
                    cues[n] = Some(c);
                    n += 1;
                }
            }
            self.glow = s.glow.clamp(0.0, 1.0);
            self.sag = s.sag.clamp(0.0, 1.0);
            self.midges = s.midges;
        }
        for c in cues.iter().take(n).flatten() {
            self.cue(*c);
        }
    }

    fn noise(&mut self) -> f32 {
        let s = &mut self.hiss.0;
        *s ^= *s << 13;
        *s ^= *s >> 17;
        *s ^= *s << 5;
        (*s as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// One sample of every deck, into the four buses (front l, r, back l, r).
    fn decks(&mut self, step: f64, dt: f32, wow: f32, bus: &mut [f32; 4]) {
        let mut i = 0;
        while i < self.decks.len() {
            let d = &mut self.decks[i];
            let tape = self.tapes.get(d.reel);
            let x = read(tape, d.pos) * d.amp;
            let g = ring(d.az);
            for k in 0..4 {
                bus[k] += x * g[k];
            }
            if d.glide > 0.0 {
                d.speed += (d.to - d.speed) * (dt / d.glide).min(1.0);
            }
            let adv = step * (d.speed * wow) as f64;
            d.pos += if d.back { -adv } else { adv };
            if d.pos < 0.0 || d.pos >= tape.len() as f64 - 1.0 {
                self.decks.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// The program on the lever: the stream's two loops and the colony's chord.
    fn program(&mut self, step: f64, dt: f32, wow: f32) -> f32 {
        let a = &self.tapes.river_a;
        let b = &self.tapes.river_b;
        let x = read(a, self.loops[0]) * 0.55 + read(b, self.loops[1]) * 0.45;
        self.loops[0] = (self.loops[0] + step * wow as f64) % (a.len() as f64 - 2.0);
        self.loops[1] = (self.loops[1] + step * 0.97 * wow as f64) % (b.len() as f64 - 2.0);
        // the chord slows like a tape dragged as the colony dims
        let pitch = wow * (1.0 - 0.18 * self.sag);
        let mut c = 0.0;
        for (k, ph) in self.choir.iter_mut().enumerate() {
            *ph = (*ph + CHOIR[k] * pitch * dt).fract();
            c += (*ph * TAU).sin() / (1.0 + k as f32 * 0.4);
        }
        x * 0.12 + c * 0.04 * (0.25 + self.glow)
    }

    fn pips(&mut self, dt: f32, bus: &mut [f32; 4]) {
        let mut i = 0;
        while i < self.pips.len() {
            let p = &mut self.pips[i];
            let hz = 350.0 + 1100.0 * (-p.t / 0.12).exp();
            p.ph = (p.ph + hz * dt).fract();
            let x = (p.ph * TAU).sin() * p.amp * (p.t / 0.004).min(1.0) * (-p.t / 0.16).exp();
            let g = ring(p.az);
            for k in 0..4 {
                bus[k] += x * g[k];
            }
            p.t += dt;
            if p.t > 0.9 {
                self.pips.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn whine(&mut self, dt: f32, bus: &mut [f32; 4]) {
        let t = self.clock as f32;
        for k in 0..SECTORS {
            let want = (self.midges[k] / 5.0).min(1.0);
            self.whine[k] += (want - self.whine[k]) * (dt * 3.0).min(1.0);
            if self.whine[k] < 1e-4 {
                continue;
            }
            let hz = (430.0 + k as f32 * 19.0) * (1.0 + 0.04 * (TAU * (9.0 + k as f32) * t).sin());
            self.whine_ph[k] = (self.whine_ph[k] + hz * dt).fract();
            let saw = self.whine_ph[k] * 2.0 - 1.0;
            let x = saw * self.whine[k] * 0.014;
            let g = ring(k as f32 / SECTORS as f32 * TAU);
            for j in 0..4 {
                bus[j] += x * g[j];
            }
        }
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take();
        let rate = if rate.is_finite() && rate > 1000.0 {
            rate
        } else {
            48_000.0
        };
        let dt = (1.0 / rate) as f32;
        let step = TAPE_HZ as f64 / rate;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let t = self.clock as f32;
            // the decks' wow and flutter
            let wow = 1.0 + 0.003 * (TAU * 0.55 * t).sin() + 0.0012 * (TAU * 7.3 * t).sin();
            let mut bus = [0.0f32; 4];
            let prog = self.program(step, dt, wow);
            let g = ring(self.lever);
            for k in 0..4 {
                bus[k] += prog * g[k];
            }
            self.decks(step, dt, wow, &mut bus);
            self.pips(dt, &mut bus);
            self.whine(dt, &mut bus);
            // the lever: a slow turn, a knock spins it, and it settles back
            self.spin += (TAU / 40.0 - self.spin) * (dt * 0.5).min(1.0);
            self.spin = self.spin.clamp(-30.0, 30.0);
            self.lever = (self.lever + self.spin * dt).rem_euclid(TAU);
            // the speakers behind, duller
            for k in 0..2 {
                self.back_lp[k] += 0.3 * (bus[2 + k] - self.back_lp[k]);
            }
            let dry = [bus[0] + self.back_lp[0], bus[1] + self.back_lp[1]];
            let wet = [
                self.springs[0].run(dry[0] * 0.5 + dry[1] * 0.1),
                self.springs[1].run(dry[1] * 0.5 + dry[0] * 0.1),
            ];
            let n = self.noise();
            self.hiss.1 += 0.5 * (n - self.hiss.1);
            let hiss = (n - self.hiss.1) * 0.0025;
            let l = soft((dry[0] + wet[0] * 0.45) * 0.9 + hiss);
            let r = soft((dry[1] + wet[1] * 0.45) * 0.9 + hiss);
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + r) * 0.5;
            }
            self.clock += dt as f64;
        }
    }
}

/// The tape's saturation: soft at the top.
fn soft(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_plays_and_stays_finite() {
        let s = Sound::default();
        let mut v = s.synth();
        s.send(&[
            Cue::Oar { az: 0.3 },
            Cue::Voice {
                az: -2.0,
                speed: 0.8,
            },
            Cue::Drip {
                az: 1.0,
                speed: 1.3,
                amp: 0.5,
            },
            Cue::Dim { az: 3.0, n: 40 },
            Cue::Caught { az: 0.0 },
            Cue::Eaten { az: 0.0 },
            Cue::Rock,
        ]);
        s.mood(0.7, 0.4, [3.0; SECTORS]);
        let mut out = vec![0.0f32; 4096 * 2];
        let mut peak = 0.0f32;
        for _ in 0..30 {
            v.render(&mut out, 2, 48_000.0);
            for x in &out {
                assert!(x.is_finite());
                peak = peak.max(x.abs());
            }
        }
        assert!(peak > 0.05 && peak <= 1.0);
    }
}
