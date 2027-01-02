//! The sound, as it was in the room at the Chat Noir: live, never recorded. The shadow plays were given
//! with a piano (the cabaret's pianist from 1887 to 1890 was the young Erik Satie), a narrator and voices
//! from behind the screen. Here an upright piano, its three strings a note never quite in tune with each
//! other, the hammers' thump, played by the goats: each leap lands on a note (higher up the tree, higher),
//! each bite is a soft staccato, a spat stone a grace note; a finger's fruit is a rolled chord; a shaken
//! tree a few notes in the bass and the leaves' patter, thinning as the tree comes to rest, and each fruit
//! that falls a soft thud on the earth. Under it the pianist vamps slow chords that change
//! with the glass of the sky. A goat's bleat is a voice from behind the screen, as the plays' voices were.
//! Everything goes through a small, low, smoky room.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a piano note: its pitch (Hz), how hard (0–1.2), where (-1 left to 1 right), how long it rings (s)
    Key {
        freq: f32,
        vel: f32,
        pan: f32,
        ring: f32,
    },
    /// a goat's bleat from behind the screen
    Bleat { kid: bool, pan: f32 },
    /// leaves pattering against each other, as hard as `vel`
    Rustle { vel: f32 },
    /// a fruit landing on dry earth
    Thud { vel: f32, pan: f32 },
}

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
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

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
        let re = (self.re * self.cos - self.im * self.sin) * self.decay;
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = rest(re);
        self.im
    }
}

const MAX_PARTS: usize = 27;
const MAX_NOTES: usize = 20;

struct Note {
    parts: [Partial; MAX_PARTS],
    len: usize,
    pan: f32,
    thump: f32,
    age: f32,
}

/// A bleat: a buzzing voice through the mouth's resonances, its pitch wavering, its loudness pulsing.
struct Bleat {
    age: f32,
    len: f32,
    hz: f32,
    phase: f32,
    pan: f32,
    f: [Biquad; 3],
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
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// The room: a few short combs and allpasses, low ceiling, wood and people (made once per sample rate).
struct Room {
    combs: Vec<(Vec<f32>, usize, f32)>,
    alls: Vec<(Vec<f32>, usize)>,
    damp: [f32; 4],
}

impl Room {
    fn new(rate: f32) -> Room {
        let k = rate / 44_100.0;
        let combs = [1116, 1277, 1356, 1491]
            .iter()
            .map(|&n| (vec![0.0; ((n as f32) * k * 0.72) as usize + 1], 0, 0.72))
            .collect();
        let alls = [556, 341]
            .iter()
            .map(|&n| (vec![0.0; ((n as f32) * k) as usize + 1], 0))
            .collect();
        Room {
            combs,
            alls,
            damp: [0.0; 4],
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for (i, (buf, pos, fb)) in self.combs.iter_mut().enumerate() {
            let out = buf[*pos];
            self.damp[i] = rest(out * 0.6 + self.damp[i] * 0.4);
            buf[*pos] = rest(x + self.damp[i] * *fb);
            *pos = (*pos + 1) % buf.len();
            y += out;
        }
        for (buf, pos) in &mut self.alls {
            let b = buf[*pos];
            let o = -y + b;
            buf[*pos] = rest(y + b * 0.5);
            *pos = (*pos + 1) % buf.len();
            y = o;
        }
        y * 0.25
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    bleats: Vec<Bleat>,
    rustle: f32,
    rustle_f: [Biquad; 2],
    /// the leaf now pattering, and the thud now sounding, each a fading burst; the thud's pan
    tick: f32,
    /// the leaves' patter softened: two one-pole low-passes in a row, so no leaf hisses
    soft: [f32; 2],
    thud: f32,
    thud_pan: f32,
    room: Option<Room>,
    rate: f32,
    seed: u32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            bleats: Vec::with_capacity(4),
            rustle: 0.0,
            rustle_f: [Biquad::default(); 2],
            tick: 0.0,
            soft: [0.0; 2],
            thud: 0.0,
            thud_pan: 0.0,
            room: None,
            rate: 0.0,
            seed: 0x0A26_A115,
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn key(&mut self, freq: f32, vel: f32, pan: f32, ring: f32) {
        let rate = self.rate;
        let vel = vel.clamp(0.0, 1.2);
        let mut parts = [Partial::default(); MAX_PARTS];
        let mut len = 0;
        // an upright's three strings, a few cents apart (it has not been tuned this season)
        for (s, cents) in [-3.2f32, 0.4, 4.1].iter().enumerate() {
            let f = freq * 2f32.powf(cents / 1200.0);
            for k in 1..=9 {
                let kf = k as f32;
                let fk = f * kf * (1.0 + 0.0004 * kf * kf).sqrt();
                if fk > 0.45 * rate {
                    break;
                }
                // a felt hammer an eighth of the way along: harder blows are brighter
                let place = (std::f32::consts::PI * kf / 7.5).sin().abs();
                let bright = (-(kf - 1.0) * (0.75 - 0.35 * vel.min(1.0))).exp();
                let amp = vel * place * bright / kf.powf(0.5) * 0.1;
                let tau = ring * (1.0 - 0.12 * s as f32) / (1.0 + 0.5 * (kf - 1.0))
                    * (220.0 / freq).powf(0.3);
                let phase = self.noise() * 3.1;
                parts[len] = Partial::new(fk, amp, tau.max(0.05), rate, phase);
                len += 1;
            }
        }
        if self.notes.len() >= MAX_NOTES {
            let old = (0..self.notes.len())
                .max_by(|&a, &b| self.notes[a].age.total_cmp(&self.notes[b].age))
                .unwrap_or(0);
            self.notes.swap_remove(old);
        }
        self.notes.push(Note {
            parts,
            len,
            pan,
            thump: 0.04 * vel,
            age: 0.0,
        });
    }

    fn take_hits(&mut self) {
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Key {
                    freq,
                    vel,
                    pan,
                    ring,
                } => self.key(freq, vel, pan, ring),
                Hit::Bleat { kid, pan } => {
                    if self.bleats.len() < 3 {
                        let rate = self.rate;
                        let hz = if kid { 520.0 } else { 330.0 } * (1.0 + 0.08 * self.noise());
                        let fm = if kid { 1.2 } else { 1.0 };
                        let len = 0.75 + 0.25 * self.noise().abs();
                        self.bleats.push(Bleat {
                            age: 0.0,
                            len,
                            hz,
                            phase: 0.0,
                            pan,
                            f: [
                                Biquad::bandpass(780.0 * fm, 4.0, rate),
                                Biquad::bandpass(1350.0 * fm, 5.0, rate),
                                Biquad::bandpass(2600.0 * fm, 6.0, rate),
                            ],
                        });
                    }
                }
                Hit::Rustle { vel } => self.rustle = (self.rustle + vel).min(0.7),
                Hit::Thud { vel, pan } => {
                    self.thud = self.thud.max(vel);
                    self.thud_pan = pan;
                }
            }
        }
        self.pending.clear();
    }

    fn bleat(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut i = 0;
        while i < self.bleats.len() {
            let n = self.noise();
            let b = &mut self.bleats[i];
            b.age += dt;
            let k = b.age / b.len;
            // a goat's bleat trembles: its loudness pulses about seven times a second, its pitch sags
            let trem = 0.55 + 0.45 * (TAU * 7.2 * b.age).sin();
            let env = (k * 12.0).min(1.0) * (1.0 - k).max(0.0).powf(0.7) * trem;
            let hz = b.hz * (1.0 - 0.12 * k) * (1.0 + 0.015 * (TAU * 7.2 * b.age).sin());
            b.phase = (b.phase + hz * dt).fract();
            let buzz = 2.0 * b.phase - 1.0 + 0.15 * n;
            let y =
                (b.f[0].run(buzz) + 0.7 * b.f[1].run(buzz) + 0.3 * b.f[2].run(buzz)) * env * 0.5;
            out[0] += y * (0.5 - 0.35 * b.pan);
            out[1] += y * (0.5 + 0.35 * b.pan);
            if k >= 1.0 {
                self.bleats.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }
}

impl Voice {
    /// The leaves: not a wash of noise but single leaves ticking against each other, many at first and
    /// fewer as the tree comes to rest; and a fallen fruit's thud, low and short.
    fn patter(&mut self, dt: f32) -> (f32, f32) {
        self.rustle = rest(self.rustle * (1.0 - 2.2 * dt));
        let chance = self.rustle * 40.0 * dt;
        let roll = 0.5 + 0.5 * self.noise();
        if roll < chance {
            let size = 0.5 + 0.5 * self.noise().abs();
            self.tick = self.tick.max(size * self.rustle.sqrt());
        }
        let n = self.noise();
        let hit = self.rustle_f[0].run(n * self.tick);
        // a dry leaf on a leaf is a soft tick, not a hiss: falling away fast above a kHz or two
        let k = (TAU * 1400.0 * dt).min(1.0);
        self.soft[0] = rest(self.soft[0] + (hit - self.soft[0]) * k);
        self.soft[1] = rest(self.soft[1] + (self.soft[0] - self.soft[1]) * k);
        let leaves = self.soft[1] * 0.4;
        self.tick = rest(self.tick * (1.0 - dt / 0.008));
        let m = self.noise();
        let thud = self.rustle_f[1].run(m * self.thud) * 1.6;
        self.thud = rest(self.thud * (1.0 - dt / 0.03));
        (leaves, thud)
    }
}

impl Voice {
    /// What the sample rate decides: the room's delays and the rustle's filters.
    fn at_rate(&mut self, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            self.room = Some(Room::new(self.rate));
            self.rustle_f = [
                Biquad::bandpass(900.0, 1.6, self.rate),
                Biquad::bandpass(170.0, 1.4, self.rate),
            ];
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.at_rate(rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // (told first by `prepare`, off the audio thread; here only if the rate moves mid-stream)
        self.at_rate(rate);
        self.take_hits();
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let (mut l, mut r) = (0.0, 0.0);
            for k in 0..self.notes.len() {
                let thump = self.notes[k].thump;
                let n = if thump > 1e-4 { self.noise() } else { 0.0 };
                let note = &mut self.notes[k];
                let mut s: f32 = note.parts[..note.len].iter_mut().map(|p| p.tick()).sum();
                s += n * thump;
                note.thump = rest(note.thump * 0.985);
                note.age += dt;
                l += s * (0.5 - 0.3 * note.pan);
                r += s * (0.5 + 0.3 * note.pan);
            }
            let b = self.bleat(dt);
            let (leaves, thud) = self.patter(dt);
            let dry = [
                l + b[0] + leaves * 0.8 + thud * (0.5 - 0.3 * self.thud_pan),
                r + b[1] + leaves * 1.2 + thud * (0.5 + 0.3 * self.thud_pan),
            ];
            let wet = self
                .room
                .as_mut()
                .map_or(0.0, |rm| rm.tick(0.5 * (dry[0] + dry[1])));
            // the house's level: loud enough to fill the room
            let o = [(dry[0] + wet * 0.55) * 3.4, (dry[1] + wet * 0.55) * 3.4];
            let o = [o[0] / (1.0 + o[0].abs()), o[1] / (1.0 + o[1].abs())];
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
        self.notes.retain(|n| n.age < 6.0);
    }
}
