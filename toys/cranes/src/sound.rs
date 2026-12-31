//! The sound, as a picture house of 1915 played a silent cartoon: a photoplayer, the piano and pipes in the
//! pit played from a roll (`piano.rs`), and its operator at the effects, pulling a cord for each sound the
//! picture makes. The cranes' calls are his bird call, a reed blown by a bellows: each pull a gust, the reed
//! rolled into a rattle (the crane's rolled "r"), the hen's call quicker and higher, two notes to the
//! cock's one, so a pair's unison call is heard as one. The far roost is the same call, a long way off and
//! many at once. A leap's wings are the wind machine's cloth drum turned a turn; a tossed stick the
//! woodblock; a crane coming down on the water a splash; a wave lifting off the cloth drum beaten in
//! wingbeats over a soft roll on the clockwork drum, and a chord rolled on the piano.
//!
//! Every voice is a fixed array: nothing is allocated on the audio thread. A hundred people calling at once
//! are heard as the roost is, the nearest few clearly and the rest as its din: the calls take the fourteen
//! call voices by loudness, and the whole is held under full scale by a soft limit.

use crate::piano::Piano;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, Ear, Noise};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a crane's call: where (pan), how loud (by distance), the hen's or the cock's, how near (brightness)
    Call {
        pan: f32,
        gain: f32,
        hen: bool,
        near: f32,
    },
    /// a wingbeat: `dull` for one far off or someone else's (lower, softer)
    Wings {
        pan: f32,
        gain: f32,
        dull: bool,
    },
    Stick {
        pan: f32,
        gain: f32,
    },
    Splash {
        pan: f32,
        gain: f32,
    },
    /// a wave up: its size (0..1)
    Wave {
        size: f32,
    },
}

const MAX_HITS: usize = 64;
const CALLS: usize = 14;
const BEADS: usize = 24;
const GUSTS: usize = 6;
/// The level the operator rides toward (RMS of the two channels together, before the soft limit).
const RIDE_TO: f32 = 0.2;

#[derive(Default)]
pub struct Ears {
    /// the far roost's calling (0..1)
    pub din: Ear,
    /// 0 dusk, 1 night, 2 before dawn, 3 dawn
    pub scene: Ear,
    pub stir: Ear,
    /// how much of the picture is open (the iris)
    pub open: Ear,
    /// cranes in the air (0..1)
    pub air: Ear,
}

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound {
    shared: Arc<Mutex<Shared>>,
    pub ears: Arc<Ears>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.shared.lock() {
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.shared.clone(), self.ears.clone()))
    }
}

/// A two-pole resonator, its coefficients made when it is struck.
#[derive(Clone, Copy, Default)]
struct Reson {
    a1: f32,
    a2: f32,
    y1: f32,
    y2: f32,
    g: f32,
}

impl Reson {
    fn new(hz: f32, decay_s: f32, rate: f32) -> Reson {
        let r = (-1.0 / (decay_s * rate)).exp();
        let w = TAU * hz.min(rate * 0.45) / rate;
        Reson {
            a1: 2.0 * r * w.cos(),
            a2: r * r,
            y1: 0.0,
            y2: 0.0,
            g: 1.0 - r,
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = rest(self.g * x + self.a1 * self.y1 - self.a2 * self.y2);
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// One pull of the bird call: a gust through the reed, rattled.
#[derive(Clone, Copy, Default)]
struct Call {
    on: bool,
    t: f32,
    long: f32,
    note: f32,
    f0: f32,
    phase: f32,
    gain: f32,
    lr: (f32, f32),
    lp: f32,
    lpk: f32,
    formant: Reson,
    rattle: f32,
}

/// A short gust of the cloth drum (wings) or the splash: noise through a resonance, enveloped.
#[derive(Clone, Copy, Default)]
struct Gust {
    on: bool,
    t: f32,
    long: f32,
    gain: f32,
    lr: (f32, f32),
    body: Reson,
    beats: u8,
}

pub struct Voice {
    shared: Arc<Mutex<Shared>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    rate: f32,
    calls: [Call; CALLS],
    beads: [Call; BEADS],
    gusts: [Gust; GUSTS],
    block: Reson,
    block2: Reson,
    roll_left: f32,
    roll_next: f32,
    roll_gain: f32,
    roll_long: f32,
    snare: Reson,
    drum: Reson,
    wind: Reson,
    wind_gain: f32,
    crank: f32,
    piano: Piano,
    noise: Noise,
    bead_in: f32,
    open: f32,
    /// the operator riding the level: the mix's power, slowly followed, and the gain it asks for
    power: f32,
    ride: f32,
}

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>, ears: Arc<Ears>) -> Voice {
        let rate = 48_000.0;
        Voice {
            shared,
            ears,
            pending: Vec::with_capacity(MAX_HITS),
            rate,
            calls: [Call::default(); CALLS],
            beads: [Call::default(); BEADS],
            gusts: [Gust::default(); GUSTS],
            block: Reson::default(),
            block2: Reson::default(),
            roll_left: 0.0,
            roll_next: 0.0,
            roll_gain: 0.0,
            roll_long: 1.0,
            snare: Reson::new(1100.0, 0.006, rate),
            drum: Reson::new(160.0, 0.08, rate),
            wind: Reson::new(1100.0, 0.0012, rate),
            wind_gain: 0.0,
            crank: 0.0,
            piano: Piano::new(),
            noise: Noise::new(0xC4A7E),
            bead_in: 0.0,
            open: 0.0,
            power: 0.01,
            ride: 1.0,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.noise.uniform()
    }

    fn set_rate(&mut self, rate: f32) {
        if (rate - self.rate).abs() > 1.0 {
            self.rate = rate;
            self.calls = [Call::default(); CALLS];
            self.beads = [Call::default(); BEADS];
            self.gusts = [Gust::default(); GUSTS];
            self.snare = Reson::new(1100.0, 0.006, rate);
            self.drum = Reson::new(160.0, 0.08, rate);
            self.wind = Reson::new(1100.0, 0.0012, rate);
        }
        self.piano.set_rate(rate);
    }

    fn call(&mut self, p: f32, gain: f32, hen: bool, near: f32, bead: bool) {
        let rate = self.rate;
        // a cock's notes about a third of a second, a hen's half that: two to his one
        let note = if hen { 0.17 } else { 0.34 } * (0.92 + 0.16 * self.rnd());
        let notes = if bead {
            1.0
        } else {
            3.0 + (self.rnd() * 3.0).floor()
        };
        let f0 = if hen { 880.0 } else { 690.0 } * (0.93 + 0.14 * self.rnd());
        let cut = 1000.0 + 3000.0 * near * near;
        let c = Call {
            on: true,
            t: 0.0,
            long: note * if hen { notes * 2.0 } else { notes },
            note,
            f0,
            phase: self.rnd(),
            gain,
            lr: pan(p),
            lp: 0.0,
            lpk: 1.0 - (-TAU * cut / rate).exp(),
            formant: Reson::new(f0 * 2.6, 0.0016, rate),
            rattle: if hen { 31.0 } else { 26.0 } * (0.9 + 0.2 * self.rnd()),
        };
        let pool: &mut [Call] = if bead {
            &mut self.beads
        } else {
            &mut self.calls
        };
        // a free voice, or the quietest gives way to a louder
        let mut slot = None;
        let mut quiet = f32::INFINITY;
        for (i, v) in pool.iter().enumerate() {
            if !v.on {
                slot = Some(i);
                break;
            }
            let g = v.gain * (1.0 - v.t / v.long.max(0.01));
            if g < quiet {
                quiet = g;
                slot = Some(i);
            }
        }
        if let Some(i) = slot {
            if !pool[i].on || quiet < gain {
                pool[i] = c;
            }
        }
    }

    fn gust(&mut self, p: f32, gain: f32, hz: f32, long: f32, beats: u8) {
        let rate = self.rate;
        if let Some(g) = self.gusts.iter_mut().find(|g| !g.on) {
            *g = Gust {
                on: true,
                t: 0.0,
                long,
                gain,
                lr: pan(p),
                body: Reson::new(hz, 0.0015, rate),
                beats,
            };
        }
    }

    fn take_hits(&mut self) {
        match self.shared.try_lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Call {
                    pan,
                    gain,
                    hen,
                    near,
                } => self.call(pan, gain, hen, near, false),
                Hit::Wings { pan, gain, dull } => {
                    if dull {
                        self.gust(pan, gain * 0.55, 300.0, 0.5, 2)
                    } else {
                        self.gust(pan, gain, 520.0, 0.5, 2)
                    }
                }
                Hit::Stick { gain, .. } => {
                    // the woodblock: two of its modes rung by one stroke
                    let rate = self.rate;
                    self.block = Reson::new(1180.0, 0.05, rate);
                    self.block2 = Reson::new(1760.0, 0.03, rate);
                    self.block.tick(gain * 0.6);
                    self.block2.tick(gain * 0.42);
                }
                Hit::Splash { pan, gain } => self.gust(pan, gain * 0.7, 1500.0, 0.22, 1),
                Hit::Wave { size } => {
                    let long = 0.8 + 1.2 * size;
                    if self.roll_left <= 0.0 {
                        self.roll_long = long;
                        self.roll_left = long;
                    } else if self.roll_left < long * 0.5 {
                        // a wave on a wave: the roll carried on, not begun again
                        self.roll_left = long * 0.5;
                        self.roll_long = self.roll_long.max(self.roll_left);
                    }
                    self.roll_gain = self.roll_gain.max(0.1 + 0.15 * size);
                    // and the cloth drum turned for the wingbeats going up, which carry it
                    let beats = (long * 2.8).round().max(2.0) as u8;
                    self.gust(0.0, 0.3 + 0.3 * size, 300.0, long, beats);
                    let sc = self.ears.scene.get() as u8;
                    let chord = self.piano.now_chord(sc);
                    self.piano.flourish(chord);
                }
            }
        }
        self.pending.clear();
    }

    /// One pull of the bird call, a sample.
    #[inline]
    fn call_tick(c: &mut Call, rate: f32, breath: f32) -> f32 {
        c.t += 1.0 / rate;
        if c.t >= c.long {
            c.on = false;
            return 0.0;
        }
        let k = (c.t / c.note).floor();
        let u = c.t / c.note - k;
        // each note: up a little and back, the reed's pitch sagging as the bellows empties
        let f = c.f0 * (1.0 + 0.07 * (PI * u).sin() - 0.025 * k);
        c.phase += f / rate;
        c.phase -= c.phase.floor();
        let saw = 2.0 * c.phase - 1.0;
        let note_env = (PI * u).sin().max(0.0).sqrt();
        // the bellows filling: a gust that swells in over a twelfth of a second, no click at the pull
        let on = (c.t / 0.08).min(1.0);
        let gust = on * on * (3.0 - 2.0 * on) * ((c.long - c.t) / 0.06).min(1.0);
        let roll = 0.5 + 0.5 * (TAU * c.rattle * c.t).sin();
        let am = 0.35 + 0.65 * roll * roll;
        let x = saw * 0.6 + breath * 0.25;
        let y = x + 1.1 * c.formant.tick(x);
        c.lp += c.lpk * (y - c.lp);
        rest(c.lp) * note_env * gust * am * c.gain
    }

    fn effects(&mut self) -> [f32; 2] {
        let rate = self.rate;
        let mut l = 0.0;
        let mut r = 0.0;
        for i in 0..GUSTS {
            if !self.gusts[i].on {
                continue;
            }
            let n = self.noise.white();
            let g = &mut self.gusts[i];
            g.t += 1.0 / rate;
            if g.t >= g.long {
                g.on = false;
                continue;
            }
            let u = g.t / g.long * g.beats as f32;
            let env = (PI * (u - u.floor())).sin().powi(2) * (1.0 - g.t / g.long);
            let s = g.body.tick(n) * 6.0 * env * g.gain;
            l += s * g.lr.0;
            r += s * g.lr.1;
        }
        let b = self.block.tick(0.0) + self.block2.tick(0.0);
        l += b * 18.0;
        r += b * 18.0;
        // the clockwork drum: a strike every sixteenth of a second while the roll lasts
        if self.roll_left > 0.0 {
            self.roll_left -= 1.0 / rate;
            self.roll_next -= 1.0 / rate;
            let mut x = 0.0;
            // the roll swells in and dies away (the drummer's crescendo and fall), never a flat wash
            let k = 1.0 - (self.roll_left / self.roll_long.max(0.1)).clamp(0.0, 1.0);
            let swell = (PI * k.powf(0.7)).sin();
            if self.roll_next <= 0.0 {
                self.roll_next = 1.0 / 16.0;
                x = self.roll_gain * (0.7 + 0.3 * self.rnd()) * swell;
            }
            let n = self.noise.white();
            let s = self.snare.tick(n * x * 40.0) * 0.5 + self.drum.tick(x * 30.0) * 0.25;
            if self.roll_left <= 0.0 {
                self.roll_gain = 0.0;
            }
            l += s;
            r += s;
        } else {
            self.snare.tick(0.0);
            self.drum.tick(0.0);
        }
        // the wind machine turning while cranes are in the air
        // (by the root of how many are up, so a sky full is a breeze and not a gale; the crank's turn heard)
        let turn = 0.75 + 0.25 * (TAU * 0.7 * self.crank).sin();
        self.crank = (self.crank + 1.0 / rate) % 100.0;
        let want = self.ears.air.get().clamp(0.0, 1.0).sqrt() * 0.2 * turn;
        self.wind_gain += (want - self.wind_gain) * (1.0 / (0.4 * rate));
        if self.wind_gain > 1e-4 {
            let n = self.noise.white();
            let w = self.wind.tick(n) * 2.6 * self.wind_gain;
            l += w;
            r += w * 0.9;
        }
        [l, r]
    }

    fn din(&mut self) {
        let din = self.ears.din.get().clamp(0.0, 1.0) * self.open;
        self.bead_in -= 1.0;
        if din > 0.01 && self.bead_in <= 0.0 {
            self.bead_in = self.rate / (6.0 + 40.0 * din) * (0.5 + self.rnd());
            let p = self.rnd() * 2.0 - 1.0;
            let hen = self.rnd() < 0.5;
            let g = 0.05 + 0.06 * self.rnd() * din;
            self.call(p * 0.8, g, hen, 0.05, true);
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.set_rate(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.set_rate(rate as f32);
        self.take_hits();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let scene = self.ears.scene.get().clamp(0.0, 3.0) as u8;
        let stir = self.ears.stir.get().clamp(0.0, 1.0);
        let open_to = self.ears.open.get().clamp(0.0, 1.0);
        let rate = self.rate;
        for f in 0..frames {
            self.open += (open_to - self.open) * (1.0 / (0.3 * rate));
            self.din();
            let breath = self.noise.white();
            let mut l = 0.0;
            let mut r = 0.0;
            for c in self.calls.iter_mut().chain(self.beads.iter_mut()) {
                if c.on {
                    let s = Voice::call_tick(c, rate, breath);
                    l += s * c.lr.0;
                    r += s * c.lr.1;
                }
            }
            let fx = self.effects();
            let pn = self.piano.tick(scene, stir, self.open > 0.2);
            let g = 0.42;
            let lo = (l * 0.55 + fx[0] + pn[0] * 0.8) * g;
            let ro = (r * 0.55 + fx[1] + pn[1] * 0.8) * g;
            // riding the level, as the operator did by ear: the mix's power followed over some seconds,
            // the gain brought toward a steady level, never more than 6 dB either way
            self.power += (lo * lo + ro * ro - self.power) * (1.0 / (3.0 * rate));
            let want = (RIDE_TO / self.power.max(1e-6).sqrt()).clamp(0.5, 2.0);
            self.ride += (want - self.ride) * (1.0 / (1.5 * rate));
            let (lo, ro) = (lo * self.ride, ro * self.ride);
            // the soft limit, and under it a ceiling a decibel and more below full scale
            let lo = 0.88 * lo / (1.0 + lo.abs());
            let ro = 0.88 * ro / (1.0 + ro.abs());
            let frame = &mut out[f * ch..f * ch + ch];
            toy_kit::voice::put(frame, lo, ro);
        }
    }
}
