//! The sound, as a Ministry film of the late 1950s might have carried it: a santur, Persian classical
//! music as Radio Tehran's Golha programmes played it from 1956, on a 16 mm print's optical track (a narrow
//! band, its hiss and crackle, the slight wow of a sprocket drive). The towers play it. Each is one of the
//! santur player's two mezrabs: every time a tower turns at the end of its swing it strikes a course, so a
//! shaken tower plays a slow riz (the santur's tremolo) on a note of Avaz-e Esfahan, and the tower that
//! answers strikes the same note an octave down, as softly as it sways: you hear the sway cross the roof.
//! A santur's course is four strings in unison, never quite in tune with each other, so every note beats
//! as the towers do. The timber belts creak when the sway is big; the little bell in the right lantern
//! rings when its tower jolts it.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// A struck thing: a santur note (freq, how hard, where), the bell, a creak of the timbers.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Santur {
        freq: f32,
        vel: f32,
        pan: f32,
    },
    Bell {
        vel: f32,
    },
    Creak {
        vel: f32,
        pan: f32,
    },
    /// pigeons taking off: a clatter of wings
    Flutter {
        birds: f32,
    },
}

/// The most hits queued for the audio thread.
const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            // a storm of fingers can't queue forever: the audio thread takes them every few ms
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// One sounding partial: a phasor turned each sample (cheap enough for hundreds), and its decay.
#[derive(Clone, Copy, Default)]
struct Partial {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32,
    decay: f32,
}

impl Partial {
    fn new(freq: f32, amp: f32, tau: f32, rate: f32, phase: f32) -> Partial {
        let w = TAU * freq / rate;
        Partial {
            re: amp * phase.cos(),
            im: amp * phase.sin(),
            cos: w.cos(),
            sin: w.sin(),
            decay: (-1.0 / (tau * rate)).exp(),
        }
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        // (a partial rung down comes to rest at zero, never in slow subnormal numbers)
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

/// The most partials a note has: a course's four strings, seven each.
const MAX_PARTS: usize = 28;

/// A note: its partials (the first `len` of `parts`, a fixed array so that striking one allocates nothing
/// on the audio thread), where it sits left and right, and the mezrab's click.
struct Note {
    parts: [Partial; MAX_PARTS],
    len: usize,
    pan: f32,
    click: f32,
    age: f32,
}

/// A creak: a stick-slip train of little pulses through two wooden resonances.
struct Creak {
    left: f32,
    vel: f32,
    pan: f32,
    next: f32,
    bp: [Biquad; 2],
    /// wings, not timber: a clap is a burst of noise every wingbeat, not a single pulse
    clap: bool,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn lowpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 - c) / 2.0 / a0, (1.0 - c) / a0, (1.0 - c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn highpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 + c) / 2.0 / a0, -(1.0 + c) / a0, (1.0 + c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The 16 mm optical track: the band a sound print carries, its wow, its ground noise.
struct Track {
    hp: [Biquad; 2],
    lp: [Biquad; 2],
    /// (an array, not a Vec: the track is made on the audio thread, which never allocates)
    delay: [[f32; 2]; 1024],
    write: usize,
    wow: f32,
    crackle: f32,
}

const MAX_NOTES: usize = 14;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    /// hits taken from `shared`, waiting to sound
    pending: Vec<Hit>,
    /// never more than `MAX_NOTES`, its room made once
    notes: Vec<Note>,
    creaks: Vec<Creak>,
    track: Option<Track>,
    rate: f32,
    seed: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            creaks: Vec::with_capacity(8),
            track: None,
            rate: 0.0,
            seed: 0x5A47_0E5F,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn santur(&mut self, freq: f32, vel: f32, pan: f32) {
        let rate = self.rate;
        let vel = vel.clamp(0.0, 1.4);
        let mut parts = [Partial::default(); MAX_PARTS];
        let mut len = 0;
        // the four strings of a course, a few cents apart, and each a little different in how long it rings
        for (s, cents) in [-1.7f32, -0.4, 0.8, 2.1].iter().enumerate() {
            let f = freq * 2f32.powf(cents / 1200.0);
            for k in 1..=7 {
                let kf = k as f32;
                // brass and steel strings are a touch stiff: the upper partials run sharp
                let fk = f * kf * (1.0 + 0.00025 * kf * kf).sqrt();
                if fk > 0.45 * rate {
                    break;
                }
                // struck an eighth of the way along by a bare wooden mezrab: bright, more so when hard
                let place = (std::f32::consts::PI * kf * 0.125).sin().abs();
                let bright = (-(kf - 1.0) * (0.55 - 0.25 * vel.min(1.0))).exp();
                let amp = vel * place * bright / kf.powf(0.6) * 0.13;
                let tau = (3.2 - 0.35 * s as f32) / (1.0 + 0.4 * (kf - 1.0));
                let phase = self.noise() * 3.1;
                parts[len] = Partial::new(fk, amp, tau, rate, phase);
                len += 1;
            }
        }
        self.push_note(Note {
            parts,
            len,
            pan,
            click: 0.05 * vel,
            age: 0.0,
        });
    }

    fn bell(&mut self, vel: f32) {
        let rate = self.rate;
        let vel = vel.clamp(0.0, 1.0);
        // a small cast bell's inharmonic partials
        let f = 1560.0;
        let ring = [
            (1.0, 1.0, 1.8),
            (2.31, 0.55, 1.1),
            (3.98, 0.3, 0.7),
            (5.9, 0.18, 0.45),
            (8.3, 0.1, 0.3),
        ];
        let mut parts = [Partial::default(); MAX_PARTS];
        for (p, &(r, a, tau)) in parts.iter_mut().zip(&ring) {
            *p = Partial::new(f * r, a * vel * 0.05, tau, rate, 0.0);
        }
        self.push_note(Note {
            parts,
            len: ring.len(),
            pan: 0.55,
            click: 0.03 * vel,
            age: 0.0,
        });
    }

    fn push_note(&mut self, n: Note) {
        if self.notes.len() >= MAX_NOTES {
            // the oldest gives way
            let old = (0..self.notes.len())
                .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(n);
    }

    fn take_hits(&mut self) {
        // drained into a Vec of our own, made once: the shared one keeps its room for the main thread,
        // and nothing is freed or allocated here on the audio thread
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Santur { freq, vel, pan } => self.santur(freq, vel, pan),
                Hit::Bell { vel } => self.bell(vel),
                Hit::Flutter { birds } => {
                    // each bird's wings: a quick train of soft claps, through the creak's resonators tuned high
                    let n = (birds as usize).min(4);
                    for k in 0..n {
                        if self.creaks.len() < 8 {
                            let rate = self.rate;
                            let f = 1700.0 + 500.0 * self.noise();
                            let pan = self.noise() * 0.6;
                            self.creaks.push(Creak {
                                left: 0.45 + 0.1 * k as f32,
                                vel: 0.5,
                                pan,
                                next: 0.02 * k as f32,
                                bp: [
                                    Biquad::bandpass(f, 1.5, rate),
                                    Biquad::bandpass(f * 0.45, 1.2, rate),
                                ],
                                clap: true,
                            });
                        }
                    }
                }
                Hit::Creak { vel, pan } => {
                    if self.creaks.len() < 8 {
                        let rate = self.rate;
                        let f = 480.0 + 160.0 * self.noise();
                        self.creaks.push(Creak {
                            left: 0.12 + 0.12 * vel.min(1.0),
                            vel: vel.min(1.0),
                            pan,
                            next: 0.0,
                            bp: [
                                Biquad::bandpass(f, 9.0, rate),
                                Biquad::bandpass(f * 2.3, 7.0, rate),
                            ],
                            clap: false,
                        });
                    }
                }
            }
        }
        self.pending.clear();
    }

    fn creak(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut i = 0;
        while i < self.creaks.len() {
            let pulse = {
                let c = &mut self.creaks[i];
                c.left -= dt;
                c.next -= dt;
                c.next <= 0.0 && c.left > 0.0
            };
            let n = self.noise();
            let c = &mut self.creaks[i];
            let mut x = 0.0;
            if c.clap {
                // a wingbeat every ~110 ms, each a short burst of air
                let ph = (c.next.rem_euclid(0.11)) / 0.11;
                if c.left > 0.0 && c.next < 0.0 && ph > 0.8 {
                    x = n * c.vel * (c.left / 0.5).min(1.0);
                }
            } else if pulse {
                x = c.vel;
                // the timber sticks and slips: pulses closer together as it lets go
                c.next = 0.003 + 0.006 * (0.5 + 0.5 * n) * (c.left / 0.24).clamp(0.2, 1.0);
            }
            let y = c.bp[0].run(x) * 0.9 + c.bp[1].run(x) * 0.5;
            out[0] += y * (0.5 - 0.4 * c.pan) * 0.5;
            out[1] += y * (0.5 + 0.4 * c.pan) * 0.5;
            if c.left < -0.3 {
                self.creaks.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }

    fn track(&mut self, x: [f32; 2]) -> [f32; 2] {
        let rate = self.rate;
        let n = self.noise();
        let tr = self.track.get_or_insert_with(|| Track {
            hp: [Biquad::highpass(95.0, rate); 2],
            lp: [Biquad::lowpass(5200.0, rate); 2],
            delay: [[0.0; 2]; 1024],
            write: 0,
            wow: 0.0,
            crackle: 0.0,
        });
        // the sprocket drive's slow wow: a few tenths of a percent of pitch, read through a short delay
        tr.wow += 0.6 / rate;
        let len = tr.delay.len();
        tr.delay[tr.write] = x;
        let lag = 200.0 + 60.0 * (TAU * tr.wow).sin();
        let pos = tr.write as f32 - lag;
        let i0 = pos.floor();
        let fr = pos - i0;
        let a = tr.delay[(i0 as isize).rem_euclid(len as isize) as usize];
        let b = tr.delay[((i0 as isize) + 1).rem_euclid(len as isize) as usize];
        tr.write = (tr.write + 1) % len;
        // the track's ground noise: a soft hiss, and now and then a crackle of dirt in the slit
        tr.crackle = rest(tr.crackle * 0.9);
        if n > 0.99985 {
            tr.crackle = 0.04;
        }
        let hiss = n * 0.0035 + tr.crackle * n.signum();
        let mut out = [0.0; 2];
        for c in 0..2 {
            let s = a[c] + (b[c] - a[c]) * fr + hiss;
            let s = tr.lp[c].run(tr.hp[c].run(s));
            // the variable-area track clips softly when it's driven
            out[c] = s / (1.0 + s.abs());
        }
        out
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            self.track = None;
        }
        self.take_hits();
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let mut l = 0.0;
            let mut r = 0.0;
            for k in 0..self.notes.len() {
                let click = self.notes[k].click;
                let n = if click > 1e-4 { self.noise() } else { 0.0 };
                let note = &mut self.notes[k];
                let mut s: f32 = note.parts[..note.len].iter_mut().map(|p| p.tick()).sum();
                s += n * note.click;
                note.click = rest(note.click * 0.995);
                note.age += dt;
                l += s * (0.5 - 0.35 * note.pan);
                r += s * (0.5 + 0.35 * note.pan);
            }
            let c = self.creak(dt);
            let o = self.track([l + c[0], r + c[1]]);
            if channels >= 2 {
                out[f * channels] = o[0];
                out[f * channels + 1] = o[1];
                for ch in 2..channels {
                    out[f * channels + ch] = 0.0;
                }
            } else if channels == 1 {
                out[f] = 0.5 * (o[0] + o[1]);
            }
        }
        self.notes.retain(|n| n.age < 5.0);
    }
}
