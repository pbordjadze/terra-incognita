//! The sound, made as Zdeněk Liška made the sound of *Vynález zkázy* (1958) in a studio of its decade: a
//! spinet's plucked parts, an electrophonic organ, early oscillators' bleeps and the "industrial rhythms of
//! motorised valves" (SOURCES.md), with the effects built in the studio rather than recorded at the fjord,
//! all of it then going onto magnetic tape and out through a mono optical track. So:
//!
//! - a finger's touch and a serac's crack are plucks of the spinet (a quill on a string: Karplus–Strong);
//!   a serac coming away is a run down the spinet;
//! - a crack running down a crevasse is an oscillator's falling bleep, longer the further it runs; a slab
//!   going is one long glide down to the bottom of the oscillator's range;
//! - the roll is white thunder: low rumble with crackle, a thunder sheet's ring slowed down on the tape
//!   (an octave down and twice as long, as halving the tape's speed does), following the roll's power;
//! - a berg grinding on the sill is the valves: a chuff and a thump, faster the faster it grinds;
//! - the fjord's swell is an organ's low fifth, its drawbars opening as the water moves;
//! - and everything through the tape: saturation, wow and flutter, the top rolled off, hiss.
//!
//! The toy sends what happens (`Ears`); the audio thread plays it (`Studio`).

use std::sync::{Arc, Mutex};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    /// a quill on a string: pitch (Hz), loudness
    Pluck(f32, f32),
    /// an oscillator gliding from one pitch to another over seconds, loudness
    Glide(f32, f32, f32, f32),
    /// a splash (loudness)
    Splash(f32),
    /// a knock of ice on ice or rock (loudness)
    Knock(f32),
    /// a slab gone: the thunder's first blow (loudness)
    Blow(f32),
}

#[derive(Default)]
struct Shared {
    cues: Vec<(f32, Cue)>,
    roll: f32,
    grind: f32,
    swell: f32,
}

/// The toy's end: cue sounds (each after a delay, s), set the levels.
#[derive(Clone, Default)]
pub struct Ears(Arc<Mutex<Shared>>);

impl Ears {
    pub fn cue(&self, after: f32, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < 64 {
                s.cues.push((after, c));
            }
        }
    }
    pub fn levels(&self, roll: f32, grind: f32, swell: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.roll = roll;
            s.grind = grind;
            s.swell = swell;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Studio::new(self.0.clone()))
    }
}

/// D dorian, from the spinet's tenor up: the notes the plucks and runs use.
pub fn spinet_note(degree: i32) -> f32 {
    const STEPS: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
    let o = degree.div_euclid(7);
    let st = STEPS[degree.rem_euclid(7) as usize] + 12 * o;
    146.83 * 2f32.powf(st as f32 / 12.0)
}

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 8_388_608.0 - 1.0
    }
}

/// A plucked string: a delay line fed back through a gentle low-pass. The voices are a fixed pool made
/// with the studio, each line long enough for the lowest note, so playing never allocates on the audio
/// thread.
struct Pluck {
    line: Vec<f32>,
    n: usize,
    on: bool,
    i: usize,
    amp: f32,
    last: f32,
    age: f32,
}

struct Glide {
    f0: f32,
    f1: f32,
    dur: f32,
    amp: f32,
    t: f32,
    ph: f32,
}

struct Burst {
    amp: f32,
    t: f32,
    kind: u8,
    lp: f32,
    bp: [f32; 2],
}

/// A two-pole resonant low-pass (state-variable).
#[derive(Default, Clone, Copy)]
struct Svf {
    lo: f32,
    band: f32,
}
impl Svf {
    fn run(&mut self, x: f32, f: f32, q: f32) -> (f32, f32) {
        let f = f.clamp(0.0, 1.2);
        self.lo += f * self.band;
        let hi = x - self.lo - q * self.band;
        self.band += f * hi;
        if !self.lo.is_finite() || !self.band.is_finite() {
            self.lo = 0.0;
            self.band = 0.0;
        }
        (self.lo, self.band)
    }
}

pub struct Studio {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<(f32, Cue)>,
    plucks: Vec<Pluck>,
    glides: Vec<Glide>,
    bursts: Vec<Burst>,
    rng: Rng,
    roll: f32,
    grind: f32,
    swell: f32,
    target: [f32; 3],
    rumble: [Svf; 2],
    brown: f32,
    combs: [(Vec<f32>, usize); 3],
    valve_ph: f32,
    valve_env: f32,
    organ_ph: [f32; 6],
    t: f64,
    tape: Vec<f32>,
    tape_i: usize,
    hp: f32,
    lp: f32,
    blow: f32,
}

/// The pluck voices, the longest a delay line gets (samples), and how many cues can wait.
const PLUCKS: usize = 16;
const LINE_MAX: usize = 4000;
const PENDING: usize = 256;

impl Studio {
    fn new(shared: Arc<Mutex<Shared>>) -> Studio {
        Studio {
            shared,
            pending: Vec::with_capacity(PENDING),
            plucks: (0..PLUCKS)
                .map(|_| Pluck {
                    line: vec![0.0; LINE_MAX],
                    n: 8,
                    on: false,
                    i: 0,
                    amp: 0.0,
                    last: 0.0,
                    age: 0.0,
                })
                .collect(),
            glides: Vec::with_capacity(8),
            bursts: Vec::with_capacity(12),
            rng: Rng(0x9e37_79b9),
            roll: 0.0,
            grind: 0.0,
            swell: 0.0,
            target: [0.0; 3],
            rumble: [Svf::default(); 2],
            brown: 0.0,
            combs: [
                (vec![0.0; 1021], 0),
                (vec![0.0; 787], 0),
                (vec![0.0; 1327], 0),
            ],
            valve_ph: 0.0,
            valve_env: 0.0,
            organ_ph: [0.0; 6],
            t: 0.0,
            tape: vec![0.0; 4096],
            tape_i: 0,
            hp: 0.0,
            lp: 0.0,
            blow: 0.0,
        }
    }

    fn start(&mut self, c: Cue, rate: f32) {
        match c {
            Cue::Pluck(f, a) => {
                // a free voice, or else the oldest
                let mut v = 0;
                for (j, p) in self.plucks.iter().enumerate() {
                    if !p.on {
                        v = j;
                        break;
                    }
                    if p.age > self.plucks[v].age {
                        v = j;
                    }
                }
                let n = ((rate / f.max(30.0)) as usize).clamp(8, LINE_MAX);
                let rng = &mut self.rng;
                let p = &mut self.plucks[v];
                // the quill: a bright, short burst
                for (k, x) in p.line[..n].iter_mut().enumerate() {
                    *x = rng.f() * (1.0 - k as f32 / n as f32 * 0.5);
                }
                p.n = n;
                p.on = true;
                p.i = 0;
                p.amp = a;
                p.last = 0.0;
                p.age = 0.0;
            }
            Cue::Glide(f0, f1, dur, amp) => {
                if self.glides.len() >= 8 {
                    self.glides.remove(0);
                }
                self.glides.push(Glide {
                    f0,
                    f1,
                    dur: dur.max(0.05),
                    amp,
                    t: 0.0,
                    ph: 0.0,
                });
            }
            Cue::Splash(a) | Cue::Knock(a) => {
                if self.bursts.len() >= 12 {
                    self.bursts.remove(0);
                }
                self.bursts.push(Burst {
                    amp: a.min(1.5),
                    t: 0.0,
                    kind: if matches!(c, Cue::Splash(_)) { 0 } else { 1 },
                    lp: 0.0,
                    bp: [0.0; 2],
                });
            }
            Cue::Blow(a) => self.blow = (self.blow + a).min(1.6),
        }
    }

    /// The spinet's strings sounding now: one sample.
    fn strings(&mut self, dt: f32) -> f32 {
        let mut s = 0.0;
        for p in self.plucks.iter_mut().filter(|p| p.on) {
            let n = p.n;
            let cur = p.line[p.i];
            let next = p.line[(p.i + 1) % n];
            // the string's loss: a little each pass, more on the high partials
            let v = 0.4985 * (cur + next) * 0.999 + 0.0 * p.last;
            p.last = v;
            p.line[p.i] = v;
            p.i = (p.i + 1) % n;
            s += cur * p.amp * 0.5;
            p.age += dt;
        }
        for p in &mut self.plucks {
            if p.age >= 2.5 {
                p.on = false;
            }
        }
        s
    }

    /// One sample of everything before the tape.
    fn voice(&mut self, dt: f32, rate: f32) -> f32 {
        let tau = std::f32::consts::TAU;
        let mut s = 0.0;
        s += self.strings(dt);
        for g in &mut self.glides {
            let u = (g.t / g.dur).min(1.0);
            let f = g.f0 * (g.f1 / g.f0).powf(u);
            g.ph = (g.ph + f * dt).fract();
            let env = (g.t / 0.01).min(1.0) * (1.0 - u).powf(0.7);
            // the oscillator, ring-modulated a little: the "walkie-talkie" colour
            let ring = 0.75 + 0.25 * (g.t * 33.0 * tau).sin();
            s += (g.ph * tau).sin() * env * g.amp * ring * 0.3;
            g.t += dt;
        }
        self.glides.retain(|g| g.t < g.dur);
        for b in &mut self.bursts {
            let n = self.rng.f();
            let (len, f0) = if b.kind == 0 {
                (0.9, 0.35)
            } else {
                (0.25, 0.08)
            };
            let u = b.t / len;
            let env = (b.t / 0.004).min(1.0) * (-u * 5.0).exp();
            // a splash: noise swept down from bright to dull; a knock: a thud
            let f = f0 * (1.0 - 0.8 * u.min(1.0));
            let mut sv = Svf {
                lo: b.bp[0],
                band: b.bp[1],
            };
            let (lo, band) = sv.run(n, f, 0.9);
            b.bp = [sv.lo, sv.band];
            b.lp = lo;
            s += if b.kind == 0 { band } else { lo } * env * b.amp * 0.55;
            b.t += dt;
        }
        self.bursts.retain(|b| b.t < 1.0);
        // the thunder: low rumble and crackle following the roll, a sheet's ring slowed on the tape
        let roll = self.roll.min(1.5) + self.blow;
        self.blow *= 1.0 - dt * 0.9;
        if roll > 0.003 {
            let n = self.rng.f();
            self.brown = (self.brown + n * 0.02) * 0.995;
            let (lo, _) = self.rumble[0].run(self.brown * 6.0, 2.0 * (110.0 / rate), 0.5);
            let (lo2, _) = self.rumble[1].run(lo, 2.0 * (70.0 / rate), 0.7);
            let crack = if self.rng.f() > 0.9985 - roll * 0.002 {
                self.rng.f() * 0.8
            } else {
                0.0
            };
            let mut sheet = 0.0;
            for (line, i) in self.combs.iter_mut() {
                let v = line[*i];
                line[*i] = n * 0.02 * roll + crack * 0.3 + v * 0.993;
                *i = (*i + 1) % line.len();
                sheet += v;
            }
            s += (lo2 * 2.2 + crack * 0.25 + sheet * 0.12) * roll.min(1.0).sqrt();
        }
        // the valves: a chuff and a thump, as fast as the grinding
        let g = self.grind.min(1.0);
        if g > 0.01 {
            let before = self.valve_ph;
            self.valve_ph = (self.valve_ph + dt * (2.5 + 6.0 * g)).fract();
            if self.valve_ph < before {
                self.valve_env = 1.0;
            }
            self.valve_env *= 1.0 - dt * 14.0;
            let chuff = self.rng.f() * self.valve_env * 0.3;
            let thump = (self.valve_env * 60.0 * tau * self.t as f32).sin() * self.valve_env;
            s += (chuff + thump * 0.6) * g * 0.6;
        }
        // the organ: a low fifth, drawbars opening with the swell
        let sw = 0.12 + self.swell.min(1.0) * 0.88;
        let vib = 1.0 + 0.004 * (self.t as f32 * 6.2 * tau).sin();
        let notes = [73.42, 110.0];
        let bars = [1.0, 2.0, 3.0];
        let mut o = 0.0;
        for (k, ph) in self.organ_ph.iter_mut().enumerate() {
            let f = notes[k / 3] * bars[k % 3] * vib;
            *ph = (*ph + f * dt).fract();
            let open = if k % 3 == 0 {
                1.0
            } else {
                sw * 0.6 / bars[k % 3]
            };
            o += (*ph * tau).sin() * open;
        }
        s += o * 0.035 * (0.4 + sw);
        s
    }
}

impl Synth for Studio {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // nothing here allocates or frees: the cues wait in a list made with room for them (any past it
        // are dropped), and they start in place
        if let Ok(mut sh) = self.shared.try_lock() {
            for c in sh.cues.drain(..) {
                if self.pending.len() < PENDING {
                    self.pending.push(c);
                }
            }
            self.target = [sh.roll, sh.grind, sh.swell];
        }
        let rate_f = rate as f32;
        let dt = 1.0 / rate_f;
        let block = (out.len() / channels.max(1)) as f32 * dt;
        let mut k = 0;
        while k < self.pending.len() {
            self.pending[k].0 -= block;
            if self.pending[k].0 <= 0.0 {
                let c = self.pending.remove(k).1;
                self.start(c, rate_f);
            } else {
                k += 1;
            }
        }
        let tau = std::f32::consts::TAU;
        for frame in out.chunks_mut(channels.max(1)) {
            let k = (dt * 8.0).min(1.0);
            self.roll += (self.target[0] - self.roll) * k;
            self.grind += (self.target[1] - self.grind) * k;
            self.swell += (self.target[2] - self.swell) * (dt * 2.0).min(1.0);
            let x = self.voice(dt, rate_f);
            // onto tape: it saturates
            let x = (x * 1.3).tanh() / 1.3;
            // wow and flutter: the tape's speed wavers, so read it back a varying moment late
            let n = self.tape.len();
            self.tape[self.tape_i] = x;
            let t = self.t as f32;
            let delay = rate_f
                * (0.008 + 0.0007 * (t * 0.55 * tau).sin() + 0.00012 * (t * 7.3 * tau).sin());
            let pos = self.tape_i as f32 - delay;
            let pos = pos.rem_euclid(n as f32);
            let i0 = pos as usize % n;
            let fr = pos - pos.floor();
            let y = self.tape[i0] * (1.0 - fr) + self.tape[(i0 + 1) % n] * fr;
            self.tape_i = (self.tape_i + 1) % n;
            // the optical track's band: the lows and the top rolled off; and the hiss
            self.hp += (y - self.hp) * (2.0 * std::f32::consts::PI * 55.0 * dt);
            let y = y - self.hp;
            self.lp += (y - self.lp) * (2.0 * std::f32::consts::PI * 7000.0 * dt).min(1.0);
            let y = self.lp + self.rng.f() * 0.0035;
            // the band's filters can overshoot the tape's ceiling: a soft knee holds the peaks under full scale
            let a = y.abs();
            let y = if a > 0.85 {
                y.signum() * (0.85 + 0.13 * ((a - 0.85) / 0.13).tanh())
            } else {
                y
            };
            let y = if y.is_finite() {
                y.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            for c in frame.iter_mut() {
                *c = y;
            }
            self.t += dt as f64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pluck_sounds_and_the_studio_stays_finite() {
        let ears = Ears::default();
        let mut s = ears.synth();
        ears.cue(0.0, Cue::Pluck(spinet_note(3), 0.8));
        ears.cue(0.0, Cue::Glide(2000.0, 90.0, 1.0, 0.5));
        ears.cue(0.0, Cue::Splash(1.0));
        ears.levels(1.0, 0.5, 0.5);
        let mut buf = vec![0.0f32; 48_000 * 2];
        s.render(&mut buf, 2, 48_000.0);
        let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.05 && peak <= 1.0, "peak {peak}");
        assert!(buf.iter().all(|x| x.is_finite()));
    }
}
