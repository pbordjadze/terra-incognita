//! The sound: the physics lecture hall's own apparatus of Wood's day, as a sound-wave film's audience knew
//! it. Each fin whale's call is a 20 Hz pulse falling from about 23 to 18 Hz in about a second (Watkins et
//! al., 1987), too low for a phone's speaker, so it is played four octaves up (368 falling to 288 Hz), its
//! length kept, on a siren: a disc of holes turning over a jet of air (Cagniard de la Tour, 1819), its
//! pitch the disc's speed times its holes, so a call is the disc let run down, puff by puff. Your own call
//! sounds near and dry. A far call arrives as the SOFAR channel delivers it: several arrivals by several
//! paths, each louder than the one before, ending sharply on the last; the further it came, the more of it
//! goes into a set of brass resonators (Helmholtz's, 1863) tuned to the overtones of one low note, which
//! ring with what reaches them. A tuning fork struck and held to them marks a wait measured, a friend come
//! or gone. Ships are a toothed wheel ticking against a card at a propeller's rate, over the air's rumble.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, settled, sine, Noise, OnePole, Pink};
use toy_kit::Synth;

/// Whose voice a sound is in: this whale's (a siren with wide holes, round and full), a friend's (a
/// siren with narrow holes and an unevenly turning disc: reedier and rougher, so a friend's answer is told
/// from the sea's at once), the sea's own whales' (wide holes, as this whale's), or the tuning fork, struck
/// and held to the resonators (a wait measured, a friend come or gone).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Mine,
    Friend,
    Sea,
    Fork,
}

/// What a call sounds as.
#[derive(Clone, Copy, Debug, Default)]
pub struct Note {
    /// Whose voice.
    pub kind: Kind,
    /// 0..1 loud.
    pub gain: f32,
    /// The whale's own pitch (a ratio: each whale a little apart).
    pub pitch: f32,
    /// -1 left .. 1 right.
    pub pan: f32,
    /// How much into the resonators (0 near .. 1 far).
    pub far: f32,
    /// Seconds over which its arrivals come (0: one).
    pub spread: f32,
}

#[derive(Clone, Copy, Default)]
struct Shared {
    notes: [Note; 8],
    sent: u32,
    /// The ships' drone (0..1) and whether this whale is swimming (0..1).
    ships: f32,
    swim: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

/// The arrivals a far call comes as.
const ARRIVALS: usize = 5;
const VOICES: usize = 16;
/// The resonators: the 4th to the 15th overtones of D2.
const RESONATORS: usize = 12;
const D2: f32 = 73.42;
/// The fork's note.
const D4: f32 = 293.66;
/// A call's length (s).
const CALL_S: f32 = 1.0;

impl Sound {
    pub fn play(&self, n: Note) {
        if let Ok(mut s) = self.0.lock() {
            let i = (s.sent as usize) % s.notes.len();
            s.notes[i] = n;
            s.sent = s.sent.wrapping_add(1);
        }
    }

    pub fn set(&self, ships: f32, swim: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.ships = ships.clamp(0.0, 1.0);
            s.swim = swim.clamp(0.0, 1.0);
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Bench {
            shared: self.0.clone(),
            got: 0,
            voices: [Voice::default(); VOICES],
            res: [[0.0; 2]; RESONATORS],
            coef: [[0.0; 2]; RESONATORS],
            drive: 0.0,
            rate: 0.0,
            noise: Noise::new(0x50FA_2001),
            pink: Pink::default(),
            lp: [OnePole::default(); 7],
            ships: 0.0,
            swim: 0.0,
            t: 0.0,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    /// Seconds to wait, then seconds sounding (below zero: idle).
    wait: f32,
    age: f32,
    on: bool,
    gain: f32,
    pitch: f32,
    pan: f32,
    far: f32,
    /// The last arrival, cut off sharp.
    last: bool,
    phase: f32,
    kind: Kind,
    /// The jet's hiss.
    seed: u32,
}

struct Bench {
    shared: Arc<Mutex<Shared>>,
    got: u32,
    voices: [Voice; VOICES],
    res: [[f32; 2]; RESONATORS],
    coef: [[f32; 2]; RESONATORS],
    /// What goes into a string, so its ring stays the size of what drives it.
    drive: f32,
    rate: f32,
    noise: Noise,
    pink: Pink,
    lp: [OnePole; 7],
    ships: f32,
    swim: f32,
    t: f32,
}

impl Bench {
    fn start(&mut self, n: Note) {
        let k = if n.spread > 0.01 && n.kind != Kind::Fork {
            ARRIVALS
        } else {
            1
        };
        for a in 0..k {
            let Some(v) = self.voices.iter_mut().find(|v| !v.on) else {
                return;
            };
            let x = if k > 1 {
                a as f32 / (k - 1) as f32
            } else {
                1.0
            };
            *v = Voice {
                wait: n.spread * x,
                age: 0.0,
                on: true,
                // each arrival louder than the one before; the last the loudest
                gain: n.gain.clamp(0.0, 1.0) * (0.3 + 0.7 * x * x) / if k > 1 { 2.2 } else { 1.0 },
                pitch: if n.pitch.is_finite() {
                    n.pitch.clamp(0.5, 2.0)
                } else {
                    1.0
                },
                pan: n.pan,
                far: n.far.clamp(0.0, 1.0),
                last: a + 1 == k,
                phase: 0.0,
                kind: n.kind,
                seed: 0x5EED_0001 ^ (a as u32 * 977),
            };
        }
    }

    fn tune(&mut self, sr: f32) {
        self.rate = sr;
        for i in 0..RESONATORS {
            let hz = D2 * (i + 4) as f32;
            // a brass sphere rings for about a second
            let r = (-1.0 / (0.3 * sr)).exp();
            self.drive = (1.0 - r) * 1.5;
            let w = std::f32::consts::TAU * hz / sr;
            self.coef[i] = [2.0 * r * w.cos(), -r * r];
        }
    }

    /// One voice's sample: a siren's disc running down, or the fork.
    fn voice(v: &mut Voice, dt: f32, t: f32) -> f32 {
        if v.wait > 0.0 {
            v.wait -= dt;
            return 0.0;
        }
        let a = v.age;
        v.age += dt;
        if v.kind == Kind::Fork {
            // a tuning fork struck by its mallet: a clean tone, dying away
            if a > 0.9 {
                v.on = false;
                return 0.0;
            }
            v.phase = settled((v.phase + D4 * v.pitch * dt).fract());
            let env = (a / 0.004).min(1.0) * (-a / 0.22).exp();
            return sine(v.phase) * env * v.gain;
        }
        if a > CALL_S + 0.2 {
            v.on = false;
            return 0.0;
        }
        let x = (a / CALL_S).min(1.0);
        // the disc let run down: 23 to 18 Hz, four octaves up; a friend's disc turns unevenly, a flutter
        // at its own turning rate (its pitch over its eight holes)
        let base = 16.0 * 23.0 * (-0.245 * x).exp() * v.pitch;
        let (holes, open, wobble) = if v.kind == Kind::Friend {
            (8.0, 0.22, 0.018)
        } else {
            (12.0, 0.5, 0.003)
        };
        let hz = base * (1.0 + wobble * sine(t * base / holes) + 0.002 * sine(t * 5.1));
        v.phase = settled((v.phase + hz * dt).fract());
        // a puff of air each time a hole passes the jet: the open area's rise and fall
        let p = v.phase / open;
        let puff = if p < 1.0 {
            0.5 - 0.5 * sine(p + 0.25)
        } else {
            0.0
        };
        // (and the jet's hiss, louder while a hole is open)
        v.seed = v.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let hiss = (v.seed >> 9) as f32 / 8_388_608.0 - 1.0;
        let s = ((puff - 0.5 * open) / (1.0 - 0.5 * open) + 0.02 * hiss * puff) * 0.7;
        let attack = (a / 0.08).min(1.0);
        let release = if v.last {
            // the channel's finale: sharp
            1.0 - ((a - CALL_S + 0.02) / 0.02).clamp(0.0, 1.0)
        } else {
            1.0 - ((a - CALL_S + 0.15) / 0.35).clamp(0.0, 1.0)
        };
        s * attack * release * v.gain
    }
}

/// A soft ceiling (a rational tanh): small signals pass as they are, many calls at once are rounded off
/// below full scale instead of clipped.
fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

impl Synth for Bench {
    fn prepare(&mut self, rate: f64) {
        self.tune(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if (sr - self.rate).abs() > 0.5 {
            self.tune(sr);
        }
        let taken = match self.shared.try_lock() {
            Ok(s) => Some(*s),
            Err(_) => None,
        };
        if let Some(s) = taken {
            let fresh = s.sent.wrapping_sub(self.got).min(s.notes.len() as u32);
            let first = s.sent.wrapping_sub(fresh);
            self.got = s.sent;
            (self.ships, self.swim) = (s.ships, s.swim);
            for k in 0..fresh {
                let n = s.notes[(first.wrapping_add(k) as usize) % s.notes.len()];
                self.start(n);
            }
        }
        let dt = 1.0 / sr.max(1.0);
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            self.t += dt;
            if self.t > 1000.0 {
                self.t -= 1000.0;
            }
            let (mut l, mut r, mut into) = (0.0f32, 0.0f32, 0.0f32);
            for v in self.voices.iter_mut() {
                if !v.on {
                    continue;
                }
                let s = Bench::voice(v, dt, self.t);
                if v.kind == Kind::Fork {
                    // (the fork heard itself, and held to the resonators' mouths)
                    // (a fork on its resonator's note sets it ringing hard: held at a distance)
                    l += s * 0.4;
                    r += s * 0.4;
                    into += s * 0.06;
                    continue;
                }
                let (pl, pr) = pan(v.pan);
                let dry = s * (1.0 - 0.75 * v.far);
                l += dry * pl;
                r += dry * pr;
                into += s * (0.15 + 0.85 * v.far);
            }
            // the resonators, ringing with what reaches them
            let mut ring = 0.0;
            for i in 0..RESONATORS {
                let [y1, y2] = self.res[i];
                let y = rest(settled(
                    self.coef[i][0] * y1 + self.coef[i][1] * y2 + into * self.drive,
                ));
                self.res[i] = [y, y1];
                ring += y * if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            // the ships: a toothed wheel ticking against a card at a propeller's rate, over the air's
            // rumble; the water past a swimming whale
            let w = self.noise.white();
            let p = self.pink.tick(w);
            let tooth = (self.t * 7.5).fract();
            let tick = if tooth < 0.03 {
                w * (1.0 - tooth / 0.03)
            } else {
                0.0
            };
            let beat = 0.6 + 0.4 * sine(self.t * 1.7);
            // (each noise through two poles, so nothing of it hisses up where the calls' overtones are)
            let card = self.lp[3].low(tick, 700.0, sr);
            let card = self.lp[4].low(card, 700.0, sr);
            let drone = (self.lp[0].low(p, 90.0, sr) * beat * 0.4 + card * 0.35) * self.ships;
            let wash = self.lp[1].low(w, 260.0, sr);
            let wash = self.lp[5].low(wash, 260.0, sr) * self.swim * 0.16;
            let bed = self.lp[2].low(p, 180.0, sr);
            let bed = self.lp[6].low(bed, 180.0, sr) * 0.05;
            let common = drone + wash + bed;
            l += ring * 0.4 + common;
            r += ring * 0.4 + common;
            put(frame, 0.95 * soft(l * 1.32), 0.95 * soft(r * 1.32));
        }
    }
}
