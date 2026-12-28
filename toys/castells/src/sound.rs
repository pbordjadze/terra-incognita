//! The sound, as Pathé would have put it on a record in Chomón's years: acoustic, no microphone, the
//! players crowded at a recording horn, cut on a master cylinder and copied by pantograph onto a
//! vertical-cut disc that turns at 90 rpm under a sapphire ball. So: a narrow band shaped by the horn's
//! resonances, the stylus's limit flattening the loud parts, the disc's wobble once a turn and the tick of
//! a scratch with it, the shellac's hiss and crackle. Mono, as the disc was.
//!
//! What is on it is the plaza: two gralles (Catalan shawms, double reeds, loud and shrill) and the
//! timbal playing the toc de castells as the tower climbs (`music.rs`); the crowd murmuring, hushing as
//! the tower goes up, gasping at a lurch, roaring at the aleta, clapping when it's down; and the pinya
//! itself, a hand slapped on a back each time a finger joins, the scuff of feet as one leaves, a thump of
//! bodies when it comes apart.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{rest, Noise};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// the gralles move to a note (Hz) and hold it, `0.0` for silence (a cut, not a fade)
    Gralla {
        hz: f32,
        vel: f32,
    },
    Timbal {
        vel: f32,
    },
    /// a hand on a back (where across: -1..1)
    Slap {
        vel: f32,
    },
    /// feet scuffing as someone steps away
    Scuff {
        vel: f32,
    },
    /// a climber's rope-soled foot on a shoulder
    Step {
        vel: f32,
    },
    /// bodies landing in the pinya
    Thud {
        vel: f32,
    },
    /// the crowd's voice: an "oh" at a lurch (0), a roar (1), a cry (2)
    Voice {
        kind: u8,
        vel: f32,
    },
    /// applause, for `secs`
    Clap {
        secs: f32,
    },
}

const MAX_HITS: usize = 64;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
    /// the plaza's murmur, 0 hushed .. 1 talking
    murmur: f32,
    /// the plaza's groan as a tower goes over, 0 none .. 1 about to fall
    tension: f32,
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
    pub fn murmur(&self, m: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.murmur = m.clamp(0.0, 1.0);
        }
    }
    /// How near a fall the tower is (0 none): the plaza's rising groan.
    pub fn tension(&self, x: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.tension = if x.is_finite() {
                x.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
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
    fn highpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(rate * 0.45) / rate;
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
        self.z[0] = rest(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = rest(self.b[2] * x - self.a[1] * y);
        y
    }
}

/// The filters, built for one rate (`prepare`), never on the audio thread's heap.
#[derive(Clone, Copy, Default)]
struct Filters {
    reed: [Biquad; 3],
    breath: Biquad,
    crowd: [Biquad; 2],
    oh: [Biquad; 2],
    ah: [Biquad; 2],
    cry: [Biquad; 2],
    moan: [Biquad; 2],
    clap: Biquad,
    slap: Biquad,
    scuff: Biquad,
    horn: [Biquad; 3],
    hp: Biquad,
    lp: [Biquad; 2],
    hiss: Biquad,
    low: Biquad,
}

impl Filters {
    fn new(rate: f32) -> Filters {
        Filters {
            reed: [
                Biquad::bandpass(1250.0, 1.6, rate),
                Biquad::bandpass(2700.0, 2.2, rate),
                Biquad::lowpass(4200.0, rate),
            ],
            breath: Biquad::bandpass(3200.0, 1.0, rate),
            crowd: [
                Biquad::bandpass(520.0, 0.8, rate),
                Biquad::bandpass(1500.0, 1.2, rate),
            ],
            oh: [
                Biquad::bandpass(430.0, 5.0, rate),
                Biquad::bandpass(820.0, 5.0, rate),
            ],
            ah: [
                Biquad::bandpass(720.0, 4.0, rate),
                Biquad::bandpass(1220.0, 4.0, rate),
            ],
            // a scream's formants: high, narrow, nothing like the roar's open "ah"
            cry: [
                Biquad::bandpass(1050.0, 7.0, rate),
                Biquad::bandpass(2900.0, 6.0, rate),
            ],
            moan: [
                Biquad::bandpass(400.0, 4.0, rate),
                Biquad::bandpass(780.0, 4.0, rate),
            ],
            clap: Biquad::bandpass(1600.0, 1.1, rate),
            slap: Biquad::bandpass(900.0, 1.4, rate),
            scuff: Biquad::bandpass(2200.0, 0.9, rate),
            horn: [
                Biquad::bandpass(560.0, 2.6, rate),
                Biquad::bandpass(1350.0, 2.8, rate),
                Biquad::bandpass(2500.0, 3.0, rate),
            ],
            hp: Biquad::highpass(210.0, rate),
            lp: [Biquad::lowpass(3600.0, rate), Biquad::lowpass(3600.0, rate)],
            hiss: Biquad::highpass(1800.0, rate),
            low: Biquad::lowpass(180.0, rate),
        }
    }
}

/// The disc's wobble is read through a short delay line.
const DELAY: usize = 2048;

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    f: Filters,
    rate: f32,
    noise: Noise,
    // the gralles
    hz: f32,
    target: f32,
    gate: f32,
    level: f32,
    vel: f32,
    ph: [f32; 2],
    vib: f32,
    held: f32,
    // the timbal and the bodies: a decaying membrane, a thump
    drum: [f32; 3],
    drum_ph: f32,
    thud: [f32; 2],
    thud_ph: f32,
    slap: f32,
    scuff: f32,
    step: f32,
    // the crowd
    murmur: f32,
    murmur_to: f32,
    babble: [f32; 3],
    voice: [f32; 3],
    /// the groan: its level now and wanted, and the voices' phases
    groan: f32,
    groan_to: f32,
    groan_ph: [f32; 4],
    /// the cry's age (s), gliding down
    cry_t: f32,
    clap_left: f32,
    claps: [f32; 4],
    // the disc
    delay: Box<[f32; DELAY]>,
    write: usize,
    turn: f32,
    crackle: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            f: Filters::new(48_000.0),
            rate: 48_000.0,
            noise: Noise::new(0x0CA5_7E11),
            hz: 392.0,
            target: 392.0,
            gate: 0.0,
            level: 0.0,
            vel: 0.0,
            ph: [0.0, 0.31],
            vib: 0.0,
            held: 0.0,
            drum: [0.0; 3],
            drum_ph: 0.0,
            thud: [0.0; 2],
            thud_ph: 0.0,
            slap: 0.0,
            scuff: 0.0,
            step: 0.0,
            murmur: 0.6,
            murmur_to: 0.6,
            babble: [0.0; 3],
            voice: [0.0; 3],
            groan: 0.0,
            groan_to: 0.0,
            groan_ph: [0.0, 0.27, 0.51, 0.78],
            cry_t: 10.0,
            clap_left: 0.0,
            claps: [0.0; 4],
            delay: Box::new([0.0; DELAY]),
            write: 0,
            turn: 0.0,
            crackle: 0.0,
        }
    }

    fn take(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => {
                self.pending.append(&mut s.hits);
                self.murmur_to = s.murmur;
                self.groan_to = s.tension;
            }
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Gralla { hz, vel } => {
                    if hz <= 0.0 {
                        self.gate = 0.0;
                    } else {
                        if self.gate <= 0.0 {
                            // a new breath: start a little under and scoop up, as gralla players do
                            self.hz = hz * 0.94;
                        }
                        self.target = hz;
                        self.gate = 1.0;
                        self.vel = vel.clamp(0.0, 1.0);
                        self.held = 0.0;
                    }
                }
                Hit::Timbal { vel } => {
                    self.drum = [vel.clamp(0.0, 1.0), vel.clamp(0.0, 1.0) * 0.6, 1.0];
                    self.drum_ph = 0.0;
                }
                Hit::Slap { vel } => self.slap = self.slap.max(vel.clamp(0.0, 1.0)),
                Hit::Scuff { vel } => self.scuff = self.scuff.max(vel.clamp(0.0, 1.0)),
                Hit::Step { vel } => self.step = self.step.max(vel.clamp(0.0, 1.0)),
                Hit::Thud { vel } => {
                    self.thud = [vel.clamp(0.0, 1.5), 1.0];
                    self.thud_ph = 0.0;
                }
                Hit::Voice { kind, vel } => {
                    let k = (kind as usize).min(2);
                    self.voice[k] = self.voice[k].max(vel.clamp(0.0, 1.0));
                    if k == 2 {
                        self.cry_t = 0.0;
                        // the groan breaks off into the cry
                        self.groan = 0.0;
                    }
                }
                Hit::Clap { secs } => self.clap_left = self.clap_left.max(secs.clamp(0.0, 8.0)),
            }
        }
        self.pending.clear();
    }

    /// The two gralles, a hair apart in tune: a reed's buzz through the conical bore's resonances.
    fn gralles(&mut self, dt: f32) -> f32 {
        let a = if self.gate > 0.0 {
            1.0 - (-dt / 0.018).exp()
        } else {
            1.0 - (-dt / 0.012).exp()
        };
        self.level = rest(self.level + (self.gate * self.vel - self.level) * a);
        if self.level <= 0.0 {
            return 0.0;
        }
        self.held += dt;
        self.hz += (self.target - self.hz) * (1.0 - (-dt / 0.03).exp());
        self.vib = (self.vib + 5.3 * dt).fract();
        let depth = 0.006 * (self.held / 0.35).min(1.0);
        let mut s = 0.0;
        for (k, det) in [1.0f32, 1.0045].iter().enumerate() {
            let f = self.hz * det * (1.0 + depth * (TAU * (self.vib + 0.2 * k as f32)).sin());
            let p = &mut self.ph[k];
            *p = (*p + f * dt).fract();
            // a buzz rich in every harmonic (the conical bore), rounded by the reed's give
            let saw = 2.0 * *p - 1.0;
            let pulse = if *p < 0.38 { 1.0 } else { -0.6 };
            s += 0.55 * saw + 0.45 * pulse;
        }
        let reed = (s * 0.9).tanh();
        let body = self.f.reed[0].run(reed) * 1.6 + self.f.reed[1].run(reed) * 1.1;
        let air = self.f.breath.run(self.noise.white()) * 0.08;
        self.f.reed[2].run(body + reed * 0.25 + air) * self.level
    }

    fn drums(&mut self, dt: f32) -> f32 {
        let mut out = 0.0;
        if self.drum[2] > 0.0 {
            self.drum_ph += dt;
            let t = self.drum_ph;
            let tone = (TAU * 118.0 * t).sin() * 0.8 + (TAU * 187.0 * t).sin() * 0.35;
            let skin = self.f.slap.run(self.noise.white()) * (-t / 0.012).exp() * 0.6;
            out += (tone * self.drum[0] * (-t / 0.16).exp() + skin * self.drum[1]) * 0.9;
            if t > 1.5 {
                self.drum[2] = 0.0;
            }
        }
        if self.thud[1] > 0.0 {
            self.thud_ph += dt;
            let t = self.thud_ph;
            // many bodies landing: low thumps a few ms apart
            let beat = ((t * 23.0).fract() < 0.25) as i32 as f32;
            let n = self.f.low.run(self.noise.white()) * 6.0;
            out += (n * beat + (TAU * 62.0 * t).sin() * 0.6) * self.thud[0] * (-t / 0.35).exp();
            if t > 2.5 {
                self.thud[1] = 0.0;
            }
        }
        out
    }

    fn pinya(&mut self, dt: f32) -> f32 {
        let mut out = 0.0;
        if self.slap > 0.0 {
            out += self.f.slap.run(self.noise.white()) * self.slap * 1.4;
            self.slap = rest(self.slap * (-dt / 0.022).exp());
        }
        if self.scuff > 0.0 {
            let grit = if self.noise.uniform() < 0.3 {
                self.noise.white()
            } else {
                0.0
            };
            out += self.f.scuff.run(grit) * self.scuff * 1.2;
            self.scuff = rest(self.scuff * (-dt / 0.12).exp());
        }
        if self.step > 0.0 {
            out += self.f.low.run(self.noise.white()) * self.step * 3.0;
            self.step = rest(self.step * (-dt / 0.04).exp());
        }
        out
    }

    fn crowd(&mut self, dt: f32) -> f32 {
        self.murmur += (self.murmur_to - self.murmur) * (1.0 - (-dt / 0.8).exp());
        // babble: the murmur's loudness wanders with the conversations in it
        for (k, b) in self.babble.iter_mut().enumerate() {
            let n = self.noise.white();
            *b = rest(*b + (n - *b) * (dt * (3.0 + 2.0 * k as f32)));
        }
        let wander = 0.6 + (self.babble[0] + self.babble[1] + self.babble[2]).abs() * 1.2;
        let n = self.noise.white();
        let talk = (self.f.crowd[0].run(n) + 0.5 * self.f.crowd[1].run(n)) * wander;
        let mut out = talk * self.murmur * 0.35;
        // the crowd's voice as one: oh, a roar, a cry
        let v = self.noise.white();
        if self.voice[0] > 0.0 {
            out += (self.f.oh[0].run(v) + self.f.oh[1].run(v) * 0.6) * self.voice[0] * 2.2;
            self.voice[0] = rest(self.voice[0] * (-dt / 0.7).exp());
        }
        if self.voice[1] > 0.0 {
            out += (self.f.ah[0].run(v) + self.f.ah[1].run(v) * 0.8) * self.voice[1] * 2.0;
            self.voice[1] = rest(self.voice[1] * (-dt / 1.4).exp());
        }
        out += self.groan(dt);
        if self.voice[2] > 0.0 {
            // the cry: a shriek that slides down and stops short, over before the bodies land
            self.cry_t += dt;
            let hz = 620.0 * (1.0 - 0.35 * (self.cry_t / 0.6).min(1.0));
            self.groan_ph[0] = (self.groan_ph[0] + hz * dt).fract();
            let buzz = 2.0 * self.groan_ph[0] - 1.0;
            let x = buzz * 0.6 + v * 0.5;
            out += (self.f.cry[0].run(x) + self.f.cry[1].run(x) * 0.7) * self.voice[2] * 2.4;
            self.voice[2] = rest(self.voice[2] * (-dt / 0.35).exp());
        }
        if self.clap_left > 0.0 {
            self.clap_left -= dt;
            let rate = 240.0 * (self.clap_left / 2.0).min(1.0);
            for c in self.claps.iter_mut() {
                if self.noise.uniform() < rate * dt * 0.25 {
                    *c = 0.6 + 0.4 * self.noise.uniform();
                }
            }
        }
        let mut cl = 0.0;
        for c in self.claps.iter_mut() {
            if *c > 0.0 {
                cl += *c;
                *c = rest(*c * (-dt / 0.004).exp());
            }
        }
        out + self.f.clap.run(self.noise.white() * cl) * 1.6
    }

    /// The plaza's groan as the tower goes over: a few thousand voices on one rising "oooh", louder and
    /// higher the nearer the fall, so the ear hears what the eye sees.
    fn groan(&mut self, dt: f32) -> f32 {
        self.groan = rest(self.groan + (self.groan_to - self.groan) * (1.0 - (-dt / 0.25).exp()));
        if self.groan <= 0.0005 {
            return 0.0;
        }
        let g = self.groan;
        let mut s = 0.0;
        for (k, p) in self.groan_ph.iter_mut().enumerate() {
            let hz = (170.0 + 33.0 * k as f32) * (1.0 + 0.45 * g);
            *p = (*p + hz * dt).fract();
            s += 2.0 * *p - 1.0;
        }
        let breath = self.noise.white() * 0.6;
        let x = s * 0.25 + breath;
        (self.f.moan[0].run(x) + self.f.moan[1].run(x) * 0.6) * g * g * 1.8
    }

    /// The record: horn, stylus, disc.
    fn disc(&mut self, x: f32, dt: f32) -> f32 {
        let horn =
            self.f.horn[0].run(x) * 0.9 + self.f.horn[1].run(x) * 1.0 + self.f.horn[2].run(x) * 0.7;
        let y = self.f.hp.run(horn + x * 0.35);
        let y = self.f.lp[0].run(y);
        // the cutting stylus can only go so deep: the loud parts flatten
        let y = (y * 1.4).tanh() / 1.4;
        // 90 rpm: the disc a little off centre, the pitch rising and falling once a turn
        self.turn = (self.turn + 1.5 * dt).fract();
        self.delay[self.write] = y;
        let lag = 300.0 + 70.0 * (TAU * self.turn).sin() * (self.rate / 48_000.0);
        let pos = self.write as f32 - lag;
        let i0 = pos.floor();
        let fr = pos - i0;
        let a = self.delay[(i0 as isize).rem_euclid(DELAY as isize) as usize];
        let b = self.delay[((i0 as isize) + 1).rem_euclid(DELAY as isize) as usize];
        self.write = (self.write + 1) % DELAY;
        let mut out = a + (b - a) * fr;
        // the shellac: hiss, crackle, and a scratch ticking once a turn
        let n = self.noise.white();
        let hiss = self.f.hiss.run(n) * 0.012;
        self.crackle = rest(self.crackle * 0.8);
        if self.noise.uniform() < 6.0 * dt {
            self.crackle = 0.05 + 0.08 * self.noise.uniform();
        }
        let tick = if self.turn < 1.5 * dt { 0.09 } else { 0.0 };
        out += hiss + self.crackle * n.signum() + tick;
        self.f.lp[1].run(out)
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let r = rate as f32;
        if r > 1000.0 && (r - self.rate).abs() > 1.0 {
            self.rate = r;
            self.f = Filters::new(r);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let r = (rate as f32).max(1000.0);
        if (r - self.rate).abs() > 1.0 {
            // (a rate told only here: filters are plain numbers, rebuilt with no allocation)
            self.rate = r;
            self.f = Filters::new(r);
        }
        self.take();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = 1.0 / self.rate;
        for fi in 0..frames {
            let x =
                self.gralles(dt) * 0.42 + self.drums(dt) * 0.5 + self.pinya(dt) + self.crowd(dt);
            let y = self.disc(x, dt) * 0.9;
            let y = if y.is_finite() {
                y.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            for c in 0..ch {
                out[fi * ch + c] = y;
            }
        }
    }
}
