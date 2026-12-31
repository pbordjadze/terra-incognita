//! The sound. The 8 mm film was silent; a home film like it was shown with the projector clattering in
//! the room and whatever music was to hand, and for a tinikling that is a rondalla, the Philippines'
//! band of plucked strings. So here: a bandurria (steel strings in pairs, struck with a plectrum, bright
//! and quick to die), a guitar keeping the waltz's bass and chords, the bamboo itself (knocked on its
//! wood blocks, clapped together), bare feet on the plaza, the crowd's hands, and under it all the
//! projector's motor and its claw pulling sixteen frames a second through the gate.
//!
//! The dancer's steps play the tune: every step is the bandurria's note for that beat, so a missed
//! step leaves a hole in the melody and a rough one sounds a little sour.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a bandurria note: its pitch, how hard, where; `wait` seconds from now; `sour` a little flat
    Pluck {
        freq: f32,
        vel: f32,
        pan: f32,
        wait: f32,
        sour: bool,
    },
    /// a guitar string (bass or chord), `wait` seconds from now
    Guitar { freq: f32, vel: f32, wait: f32 },
    /// the bamboo: on its blocks, or clapped together; `muffled` when it closes on an ankle
    Bamboo { clap: bool, vel: f32, muffled: bool },
    /// a bare foot landing
    Foot { vel: f32, pan: f32 },
    /// the crowd's hands: how many people, over how long
    Claps { people: u32, secs: f32 },
    /// the crowd's gasp, "oh!": breath through an open mouth, a voice at a time, `wait` seconds from now
    Gasp { people: u32, wait: f32 },
    /// a whistled call, the tikling's own (the bird the dance is named for): a quick glide from one
    /// pitch to another over `secs`, `wait` seconds from now. A step's own sound, apart from the band's.
    Call {
        from: f32,
        to: f32,
        secs: f32,
        vel: f32,
        pan: f32,
        wait: f32,
    },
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

/// One sounding partial: a phasor turned each sample, and its decay.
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
        let re = rest((self.re * self.cos - self.im * self.sin) * self.decay);
        self.im = rest((self.re * self.sin + self.im * self.cos) * self.decay);
        self.re = re;
        self.im
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn lowpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
        let al = w.sin() / (2.0 * 0.707);
        let c = w.cos();
        let a0 = 1.0 + al;
        Biquad {
            b: [(1.0 - c) / 2.0 / a0, (1.0 - c) / a0, (1.0 - c) / 2.0 / a0],
            a: [-2.0 * c / a0, (1.0 - al) / a0],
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

/// The whole band's level into the room (about −16 LUFS as the plans measure it).
const GAIN: f32 = 3.2;
const MAX_PARTS: usize = 16;
const MAX_NOTES: usize = 24;
const MAX_KNOCKS: usize = 24;

/// A plucked string: its partials, where it sits, the plectrum's click, and a wait before it sounds.
struct Note {
    parts: [Partial; MAX_PARTS],
    len: usize,
    pan: f32,
    click: f32,
    wait: f32,
    age: f32,
    /// the guitar's (the band, which steps back under a call), not the bandurria's
    guitar: bool,
}

/// A whistled call gliding between two pitches.
#[derive(Clone, Copy)]
struct Call {
    from: f32,
    to: f32,
    secs: f32,
    vel: f32,
    pan: f32,
    wait: f32,
    age: f32,
    phase: f32,
}

const MAX_CALLS: usize = 8;

/// A knock: noise through resonances (bamboo, a foot, a pair of hands), after a wait.
struct Knock {
    left: f32,
    tau: f32,
    vel: f32,
    pan: f32,
    wait: f32,
    bp: [Biquad; 2],
    mix: [f32; 2],
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    knocks: Vec<Knock>,
    calls: Vec<Call>,
    /// the band steps back a moment under a step's call (1 just called, to 0)
    duck: f32,
    duck_fall: f32,
    rate: f32,
    seed: u32,
    /// the projector: its motor's phase, its claw's
    motor: f32,
    claw: f32,
    room: [Biquad; 3],
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            knocks: Vec::with_capacity(MAX_KNOCKS),
            calls: Vec::with_capacity(MAX_CALLS),
            duck: 0.0,
            duck_fall: 0.0,
            rate: 0.0,
            seed: 0x7171_C1E5,
            motor: 0.0,
            claw: 0.0,
            room: [Biquad::default(); 3],
        }
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// A steel string pair (the bandurria's course) or a single gut string (the guitar's).
    fn string(&mut self, freq: f32, vel: f32, pan: f32, wait: f32, steel: bool) {
        let rate = self.rate;
        let mut parts = [Partial::default(); MAX_PARTS];
        let mut len = 0;
        let detune: &[f32] = if steel { &[-2.5, 2.5] } else { &[0.0] };
        let n = if steel { 7 } else { 6 };
        for (s, cents) in detune.iter().enumerate() {
            let f = freq * 2f32.powf(cents / 1200.0);
            for k in 1..=n {
                let kf = k as f32;
                let fk = f * kf * (1.0 + 0.0003 * kf * kf).sqrt();
                if fk > 0.45 * rate || len >= MAX_PARTS {
                    break;
                }
                // plucked near the bridge with a plectrum: bright; the guitar's thumb, softer
                let pos = if steel { 0.11 } else { 0.22 };
                let place = (std::f32::consts::PI * kf * pos).sin().abs();
                let bright = (-(kf - 1.0) * if steel { 0.22 } else { 0.6 }).exp();
                let amp = vel * place * bright / kf.powf(0.5) * if steel { 0.1 } else { 0.12 };
                let tau =
                    if steel { 0.9 } else { 1.4 } / (1.0 + 0.5 * (kf - 1.0)) - 0.03 * s as f32;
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
            click: if steel { 0.05 * vel } else { 0.01 * vel },
            wait,
            age: 0.0,
            guitar: !steel,
        });
    }

    #[allow(clippy::too_many_arguments)] // a knock is all of these: its two resonances and its envelope
    fn knock(
        &mut self,
        f: [f32; 2],
        q: [f32; 2],
        mix: [f32; 2],
        tau: f32,
        vel: f32,
        pan: f32,
        wait: f32,
    ) {
        if self.knocks.len() >= MAX_KNOCKS {
            return;
        }
        let rate = self.rate;
        self.knocks.push(Knock {
            left: tau * 6.0,
            tau,
            vel,
            pan,
            wait,
            bp: [
                Biquad::bandpass(f[0], q[0], rate),
                Biquad::bandpass(f[1], q[1], rate),
            ],
            mix,
        });
    }

    fn take_hits(&mut self) {
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Pluck {
                    freq,
                    vel,
                    pan,
                    wait,
                    sour,
                } => {
                    let f = if sour { freq * 0.972 } else { freq };
                    self.string(f, vel, pan, wait, true);
                }
                Hit::Guitar { freq, vel, wait } => self.string(freq, vel, 0.0, wait, false),
                Hit::Bamboo { clap, vel, muffled } => {
                    let j = 1.0 + 0.04 * self.noise();
                    if muffled {
                        self.knock([260.0, 700.0], [3.0, 3.0], [1.0, 0.4], 0.02, vel, 0.0, 0.0);
                    } else if clap {
                        // two poles meeting: two cracks a few ms apart, high and hollow
                        for (k, s) in [(0.0, -0.3), (0.004, 0.3)] {
                            self.knock(
                                [980.0 * j, 2300.0 * j],
                                [9.0, 6.0],
                                [1.0, 0.6],
                                0.035,
                                vel,
                                s,
                                k,
                            );
                        }
                    } else {
                        // the poles struck down on their blocks: a hollow tube's knock
                        self.knock(
                            [420.0 * j, 1250.0 * j],
                            [10.0, 7.0],
                            [1.0, 0.45],
                            0.05,
                            vel,
                            0.0,
                            0.0,
                        );
                    }
                }
                Hit::Foot { vel, pan } => {
                    self.knock([110.0, 380.0], [1.4, 2.0], [1.0, 0.3], 0.03, vel, pan, 0.0);
                }
                Hit::Call {
                    from,
                    to,
                    secs,
                    vel,
                    pan,
                    wait,
                } => {
                    if self.calls.len() < MAX_CALLS {
                        self.calls.push(Call {
                            from,
                            to,
                            secs: secs.max(0.01),
                            vel,
                            pan,
                            wait,
                            age: 0.0,
                            phase: 0.0,
                        });
                    }
                    self.duck = 1.0;
                }
                Hit::Gasp { people, wait } => {
                    for _ in 0..people.min(10) {
                        // an "oh": the vowel's two formants, each voice a little apart
                        let j = 1.0 + 0.12 * self.noise();
                        let pan = self.noise() * 0.8;
                        let w = wait + 0.05 * self.noise().abs();
                        self.knock(
                            [520.0 * j, 900.0 * j],
                            [5.0, 6.0],
                            [1.0, 0.7],
                            0.11,
                            0.45,
                            pan,
                            w,
                        );
                    }
                }
                Hit::Claps { people, secs } => {
                    for _ in 0..people.min(14) {
                        let w = (0.5 + 0.5 * self.noise()) * secs;
                        let pan = self.noise() * 0.8;
                        let f = 1300.0 + 500.0 * self.noise();
                        self.knock([f, f * 2.2], [1.6, 1.4], [1.0, 0.5], 0.012, 0.55, pan, w);
                    }
                }
            }
        }
        self.pending.clear();
    }

    fn knocks(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut i = 0;
        while i < self.knocks.len() {
            let n = self.noise();
            let k = &mut self.knocks[i];
            let x = if k.wait > 0.0 {
                k.wait -= dt;
                0.0
            } else {
                k.left -= dt;
                let age = k.tau * 6.0 - k.left;
                n * k.vel * (-age / k.tau).exp()
            };
            let y = k.bp[0].run(x) * k.mix[0] + k.bp[1].run(x) * k.mix[1];
            out[0] += y * (0.5 - 0.4 * k.pan);
            out[1] += y * (0.5 + 0.4 * k.pan);
            if k.left < -0.05 {
                self.knocks.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }

    /// The calls sounding now: a sine gliding in pitch, swelling and dying over its length.
    fn calls(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut i = 0;
        while i < self.calls.len() {
            let c = &mut self.calls[i];
            if c.wait > 0.0 {
                c.wait -= dt;
                i += 1;
                continue;
            }
            let u = (c.age / c.secs).min(1.0);
            let f = c.from * (c.to / c.from).powf(u);
            c.phase = (c.phase + f * dt).fract();
            let env = (std::f32::consts::PI * u).sin().powi(2);
            // a whistle: the tone and a little of its octave, breathy
            let y =
                ((TAU * c.phase).sin() + 0.18 * (TAU * 2.0 * c.phase).sin()) * env * c.vel * 0.11;
            out[0] += y * (0.5 - 0.4 * c.pan);
            out[1] += y * (0.5 + 0.4 * c.pan);
            c.age += dt;
            if c.age >= c.secs {
                self.calls.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }

    /// The projector in the room: a motor's hum and the claw's tick, sixteen a second.
    fn projector(&mut self, dt: f32) -> f32 {
        self.motor = (self.motor + 120.0 * dt).fract();
        self.claw += 16.0 * dt;
        let n = self.noise();
        let tick = if self.claw >= 1.0 {
            self.claw -= 1.0;
            1.0
        } else {
            0.0
        };
        let hum = (TAU * self.motor).sin() * 0.004 + (TAU * self.motor * 3.0).sin() * 0.0015;
        let c = self.room[0].run(tick * 0.5 + n * 0.004);
        hum + c * 0.5
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 1.0 {
            self.rate = rate as f32;
            // the band comes back over about a tenth of a second
            self.duck_fall = (-1.0 / (0.1 * self.rate)).exp();
            self.room = [
                Biquad::bandpass(2600.0, 2.5, self.rate),
                Biquad::lowpass(6000.0, self.rate),
                Biquad::lowpass(6000.0, self.rate),
            ];
        }
        self.take_hits();
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let mut l = 0.0;
            let mut r = 0.0;
            let band = 1.0 - 0.45 * self.duck;
            self.duck = rest(self.duck * self.duck_fall);
            for k in 0..self.notes.len() {
                let n = self.noise();
                let note = &mut self.notes[k];
                if note.wait > 0.0 {
                    note.wait -= dt;
                    continue;
                }
                let mut s: f32 = note.parts[..note.len].iter_mut().map(|p| p.tick()).sum();
                if note.guitar {
                    s *= band;
                }
                s += n * note.click;
                note.click = rest(note.click * 0.99);
                note.age += dt;
                l += s * (0.5 - 0.35 * note.pan);
                r += s * (0.5 + 0.35 * note.pan);
            }
            let c = self.calls(dt);
            l += c[0];
            r += c[1];
            let k = self.knocks(dt);
            let p = self.projector(dt);
            let ol = (self.room[1].run(l + k[0]) + p * 0.6) * GAIN;
            let or = (self.room[2].run(r + k[1]) + p * 0.4) * GAIN;
            let ol = ol / (1.0 + ol.abs());
            let or = or / (1.0 + or.abs());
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
        self.notes.retain(|n| n.age < 3.0);
    }
}
