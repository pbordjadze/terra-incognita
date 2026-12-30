//! The sound: an ondes Martenot, the instrument Honegger gave *L'Idée*'s score in 1934. Each fin whale's
//! call is a 20 Hz pulse falling from about 23 to 18 Hz in about a second (Watkins et al., 1987), too low
//! for a phone's speaker, so it is played four octaves up (368 falling to 288 Hz), its length kept, as the
//! player's ring slides along its wire, with the intensity key pressed and let go and the slight vibrato
//! of a finger rocking a key. Your own call sounds through the principal speaker, near and dry. A far call
//! arrives as the SOFAR channel delivers it: several arrivals by several paths, each louder than the one
//! before, ending sharply on the last; the further it came, the more of it goes through the palme, the
//! speaker whose strings, one for each semitone of an octave, ring in sympathy. Ships are the sea's own
//! drone, pink noise (the instrument has it) beating at a propeller's rate.

use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, put, rest, settled, sine, Noise, OnePole, Pink};
use toy_kit::Synth;

/// Whose voice a sound is in: this whale's (the sine with a little triangle, through the principal
/// speaker), a friend's (the instrument's full-wave rectified sine and its narrow pulse: reedier, so a
/// friend's answer is told from the sea's at once), the sea's own whales' (the sine, as this whale's), or
/// the palme's strings alone, struck (a wait measured, a friend come or gone).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Mine,
    Friend,
    Sea,
    Strings,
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
    /// How much through the palme (0 near .. 1 far).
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
/// The palme's strings: an octave of semitones from D4.
const STRINGS: usize = 12;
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
        Box::new(Ondes {
            shared: self.0.clone(),
            got: 0,
            voices: [Voice::default(); VOICES],
            strings: [[0.0; 2]; STRINGS],
            coef: [[0.0; 2]; STRINGS],
            drive: 0.0,
            rate: 0.0,
            noise: Noise::new(0x50FA_2001),
            pink: Pink::default(),
            lp: [OnePole::default(); 3],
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
}

struct Ondes {
    shared: Arc<Mutex<Shared>>,
    got: u32,
    voices: [Voice; VOICES],
    strings: [[f32; 2]; STRINGS],
    coef: [[f32; 2]; STRINGS],
    /// What goes into a string, so its ring stays the size of what drives it.
    drive: f32,
    rate: f32,
    noise: Noise,
    pink: Pink,
    lp: [OnePole; 3],
    ships: f32,
    swim: f32,
    t: f32,
}

impl Ondes {
    fn start(&mut self, n: Note) {
        let k = if n.spread > 0.01 && n.kind != Kind::Strings {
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
            };
        }
    }

    fn tune(&mut self, sr: f32) {
        self.rate = sr;
        for i in 0..STRINGS {
            let hz = D4 * 2f32.powf(i as f32 / 12.0);
            // a string rings for about two seconds
            let r = (-1.0 / (0.45 * sr)).exp();
            self.drive = (1.0 - r) * 1.5;
            let w = std::f32::consts::TAU * hz / sr;
            self.coef[i] = [2.0 * r * w.cos(), -r * r];
        }
    }

    /// One voice's sample: the ring sliding down the wire, the key pressed and let go.
    fn voice(v: &mut Voice, dt: f32, t: f32) -> f32 {
        if v.wait > 0.0 {
            v.wait -= dt;
            return 0.0;
        }
        let a = v.age;
        v.age += dt;
        if v.kind == Kind::Strings {
            // a soft stroke across the palme's strings: a short swell of the ring's tone at each
            // string's own pitch, so that all twelve answer
            if a > 0.09 {
                v.on = false;
                return 0.0;
            }
            let hz = D4 * v.pitch * (1.0 + 0.5 * (a / 0.09));
            v.phase = settled((v.phase + hz * dt).fract());
            let env = (a / 0.01).min(1.0) * (1.0 - a / 0.09);
            return sine(v.phase) * env * v.gain;
        }
        if a > CALL_S + 0.2 {
            v.on = false;
            return 0.0;
        }
        let x = (a / CALL_S).min(1.0);
        // (a friend's key rocked wider and quicker: their vibrato is their own)
        let (depth, rate) = if v.kind == Kind::Friend {
            (0.022, 6.4)
        } else {
            (0.004, 5.5)
        };
        let hz = 16.0 * (23.0 - 5.0 * x) * v.pitch * (1.0 + depth * sine(t * rate));
        v.phase = settled((v.phase + hz * dt).fract());
        let s = if v.kind == Kind::Friend {
            // the full-wave rectified sine (an octave's brightness over the fundamental) with a narrow
            // pulse, softened: the friend's voice
            let rect = 2.0 * sine(v.phase * 0.5).abs() - 0.64;
            let pulse = if v.phase < 0.12 { 0.6 } else { -0.08 };
            0.45 * sine(v.phase) + 0.4 * rect + 0.15 * pulse
        } else {
            // the sine with a little of the peak-limited triangle
            let tri = (4.0 * (v.phase - 0.5).abs() - 1.0).clamp(-0.8, 0.8) / 0.8;
            0.8 * sine(v.phase) + 0.2 * tri
        };
        let attack = (a / 0.06).min(1.0);
        let release = if v.last {
            // the channel's finale: sharp
            1.0 - ((a - CALL_S + 0.02) / 0.02).clamp(0.0, 1.0)
        } else {
            1.0 - ((a - CALL_S + 0.15) / 0.35).clamp(0.0, 1.0)
        };
        s * attack * release * v.gain
    }
}

impl Synth for Ondes {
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
            let (mut l, mut r, mut palme) = (0.0f32, 0.0f32, 0.0f32);
            for v in self.voices.iter_mut() {
                if !v.on {
                    continue;
                }
                let s = Ondes::voice(v, dt, self.t);
                if v.kind == Kind::Strings {
                    palme += s * 0.5;
                    continue;
                }
                let (pl, pr) = pan(v.pan);
                let dry = s * (1.0 - 0.75 * v.far);
                l += dry * pl;
                r += dry * pr;
                palme += s * (0.15 + 0.85 * v.far);
            }
            // the palme's strings, excited by what goes through it
            let mut ring = 0.0;
            for i in 0..STRINGS {
                let [y1, y2] = self.strings[i];
                let y = rest(settled(
                    self.coef[i][0] * y1 + self.coef[i][1] * y2 + palme * self.drive,
                ));
                self.strings[i] = [y, y1];
                ring += y * if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            // the sea's drone: ships' pink noise, beating; the water past a swimming whale
            let w = self.noise.white();
            let p = self.pink.tick(w);
            let beat = 0.6 + 0.4 * sine(self.t * 1.7);
            let drone = self.lp[0].low(p, 90.0, sr) * self.ships * beat * 0.5;
            let wash = self.lp[1].low(w, 600.0, sr) * self.swim * 0.18;
            let bed = self.lp[2].low(p, 180.0, sr) * 0.05;
            let common = drone + wash + bed;
            l += ring * 0.55 + common;
            r += ring * 0.55 + common;
            put(
                frame,
                (l * 0.53).clamp(-1.0, 1.0),
                (r * 0.53).clamp(-1.0, 1.0),
            );
        }
    }
}
