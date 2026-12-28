//! The sound: the place's own, as Ezra Wube's films carry the sounds he recorded where he painted, cut in
//! with the frames. Here nothing is recorded; it is all made from the herd as it moves, as a hand-held field
//! recorder on the near bank would take it: the river's low roar and gurgle, the herd's nasal grunting
//! (thicker as it grows restless), the zebras' barking yelps, hooves, the splash of each one hitting the water
//! (a leap off the cut louder than a slide), the slosh of the swimmers, and a heavy swirl where one goes
//! under. The recorder's own: wind on its microphone, and the cut between takes every several seconds, the
//! next take a little nearer or further, warmer or brighter, as an edit between recordings is.
//!
//! A finger is heard at once: the reader's own animal grunts close by as it is pushed on.

use crate::herd::{Beast, Herd, State, Who};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{fall, pan, put, rest, settled, soft, Noise, OnePole, Svf};
use toy_kit::Synth;

/// Something heard once.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Grunt { pan: f32, near: bool },
    Bark { pan: f32 },
    Splash { big: bool, pan: f32 },
    Under { pan: f32 },
}

const MOST_HITS: usize = 48;

/// What the herd is doing, read by the sound each block.
#[derive(Default)]
struct Ears {
    excite: AtomicU32,
    swimmers: AtomicU32,
    running: AtomicU32,
    pushing: AtomicU32,
}

fn put_f(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get_f(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

#[derive(Clone, Default)]
pub struct Sound {
    hits: Arc<Mutex<Vec<Hit>>>,
    ears: Arc<Ears>,
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.hits.lock() {
            // a hundred people's animals at once can't queue more than the audio thread takes
            if v.len() < MOST_HITS {
                v.push(h);
            }
        }
    }

    /// The herd as the sound hears it this frame.
    pub fn listen(&self, h: &Herd, me: Option<&Beast>) {
        let swim = h.b.iter().filter(|a| a.state == State::Swim).count();
        let run =
            h.b.iter()
                .filter(|a| a.speed() > 1.2 && a.state != State::Swim)
                .count();
        put_f(&self.ears.excite, h.excite.min(2.0) as f32);
        put_f(&self.ears.swimmers, swim as f32);
        put_f(&self.ears.running, run as f32);
        let push = me.is_some_and(|a| a.hold && a.who == Who::Me);
        put_f(&self.ears.pushing, f32::from(u8::from(push)));
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.hits.clone(), self.ears.clone()))
    }
}

/// One grunt or bark: a pulse train through two formants, its pitch sliding down.
#[derive(Clone, Copy, Default)]
struct Call {
    on: bool,
    t: f32,
    len: f32,
    f0: [f32; 2],
    formant: [f32; 2],
    phase: f32,
    gain: f32,
    pan: f32,
    /// a zebra's call is two syllables
    two: bool,
    filt: [Svf; 2],
    near: OnePole,
}

/// A splash: noise dropping through a sweeping band, and a thump under it.
#[derive(Clone, Copy, Default)]
struct Splash {
    on: bool,
    t: f32,
    len: f32,
    gain: f32,
    pan: f32,
    low: f32,
    band: Svf,
    thump: f32,
}

const CALLS: usize = 14;
const SPLASHES: usize = 12;

struct Voice {
    hits: Arc<Mutex<Vec<Hit>>>,
    ears: Arc<Ears>,
    pending: Vec<Hit>,
    rate: f32,
    noise: Noise,
    calls: [Call; CALLS],
    splashes: [Splash; SPLASHES],
    river: [Svf; 2],
    brown: [f32; 2],
    gurgle: [Svf; 3],
    gurgle_hz: [f32; 3],
    slosh: Svf,
    slosh_lfo: f32,
    hooves: OnePole,
    thud: f32,
    thud_ring: Svf,
    wind: OnePole,
    gust: f32,
    gust_to: f32,
    /// the take: its level, brightness and width, and when the next cut comes
    take: [f32; 3],
    take_to: [f32; 3],
    next_cut: f32,
    hp: [OnePole; 2],
    tone: [OnePole; 2],
    murmur: f32,
}

impl Voice {
    fn new(hits: Arc<Mutex<Vec<Hit>>>, ears: Arc<Ears>) -> Voice {
        Voice {
            hits,
            ears,
            pending: Vec::with_capacity(MOST_HITS),
            rate: 48_000.0,
            noise: Noise::new(0x5EED),
            calls: [Call::default(); CALLS],
            splashes: [Splash::default(); SPLASHES],
            river: [Svf::default(); 2],
            brown: [0.0; 2],
            gurgle: [Svf::default(); 3],
            gurgle_hz: [420.0, 610.0, 880.0],
            slosh: Svf::default(),
            slosh_lfo: 0.0,
            hooves: OnePole::default(),
            thud: 0.0,
            thud_ring: Svf::default(),
            wind: OnePole::default(),
            gust: 0.3,
            gust_to: 0.3,
            take: [1.0, 0.5, 0.7],
            take_to: [1.0, 0.5, 0.7],
            next_cut: 8.0,
            hp: [OnePole::default(); 2],
            tone: [OnePole::default(); 2],
            murmur: 0.0,
        }
    }

    fn u(&mut self) -> f32 {
        self.noise.uniform()
    }

    fn call(&mut self, pan: f32, near: bool, zebra: bool) {
        // a free voice; if none, a close call takes the one furthest through, a far one is left out
        let free = self.calls.iter().position(|c| !c.on);
        let oldest = || {
            (0..CALLS).max_by(|&a, &b| {
                let (x, y) = (&self.calls[a], &self.calls[b]);
                (x.t / x.len).total_cmp(&(y.t / y.len))
            })
        };
        let Some(slot) = free.or_else(|| if near { oldest() } else { None }) else {
            return;
        };
        let (a, b, c) = (self.u(), self.u(), self.u());
        let (f0, formant, len, gain) = if zebra {
            ([420.0 + 60.0 * a, 260.0], [1050.0, 2300.0], 0.34, 0.11)
        } else {
            // the wildebeest's low nasal "gnu": a buzz in the nose
            let f = if near { 82.0 } else { 92.0 + 30.0 * a };
            (
                [f, f * 0.78],
                [360.0 + 80.0 * b, 980.0 + 200.0 * c],
                0.3 + 0.3 * b,
                0.1,
            )
        };
        let far = if near { 1.0 } else { 0.25 + 0.35 * c };
        self.calls[slot] = Call {
            on: true,
            t: 0.0,
            len,
            f0,
            formant,
            phase: 0.0,
            gain: gain * far * if near { 2.6 } else { 1.0 },
            pan: if near { pan * 0.5 } else { pan },
            two: zebra,
            filt: [Svf::default(); 2],
            near: OnePole::default(),
        };
    }

    fn splash(&mut self, big: bool, pan: f32, under: bool) {
        let slot = self
            .splashes
            .iter()
            .position(|s| !s.on)
            .unwrap_or_else(|| (self.noise.uniform() * SPLASHES as f32) as usize % SPLASHES);
        let a = self.u();
        self.splashes[slot] = Splash {
            on: true,
            t: 0.0,
            len: if under {
                1.6
            } else if big {
                0.9
            } else {
                0.5
            },
            gain: if under {
                0.3
            } else if big {
                0.34
            } else {
                0.18
            } * (0.7 + 0.3 * a),
            pan,
            low: if under { 1.0 } else { 0.6 },
            band: Svf::default(),
            thump: if big || under { 1.0 } else { 0.5 },
        };
    }

    fn take_hits(&mut self) {
        match self.hits.try_lock() {
            Ok(mut v) => self.pending.append(&mut v),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Grunt { pan, near } => self.call(pan, near, false),
                Hit::Bark { pan } => self.call(pan, false, true),
                Hit::Splash { big, pan } => self.splash(big, pan, false),
                Hit::Under { pan } => self.splash(true, pan, true),
            }
        }
        self.pending.clear();
    }

    fn calls(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for c in self.calls.iter_mut().filter(|c| c.on) {
            c.t += dt;
            let u = (c.t / c.len).min(1.0);
            let syl = if c.two { (u * 2.0).fract() } else { u };
            let f = c.f0[0] + (c.f0[1] - c.f0[0]) * syl;
            c.phase += f * dt;
            // a glottal pulse: a short sharp click each period
            let ph = c.phase.fract();
            let pulse = if ph < 0.12 { 1.0 - ph / 0.12 } else { 0.0 } - 0.12;
            let env = (syl / 0.08).min(1.0) * (1.0 - syl).powf(1.6);
            let x = pulse * env;
            let a = c.filt[0].tick(x, c.formant[0], 0.35, rate).band;
            let b = c.filt[1].tick(x, c.formant[1], 0.5, rate).band;
            let y = c.near.low(a + 0.45 * b, 2600.0, rate) * c.gain;
            let (l, r) = pan(c.pan);
            out[0] += y * l;
            out[1] += y * r;
            if c.t >= c.len {
                c.on = false;
            }
        }
        out
    }

    fn splashes(&mut self, dt: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for k in 0..SPLASHES {
            if !self.splashes[k].on {
                continue;
            }
            let n = self.noise.white();
            let s = &mut self.splashes[k];
            s.t += dt;
            let u = s.t / s.len;
            let hz = 2600.0 - 1900.0 * u.min(1.0) * s.low;
            let body = s.band.tick(n, hz, 1.1, rate).band * fall(s.t, s.len * 0.3);
            let thump = (std::f32::consts::TAU * 58.0 * s.t).sin() * fall(s.t, 0.09) * s.thump;
            let y = (body * 1.6 + thump * 0.8) * s.gain;
            let (l, r) = pan(s.pan);
            out[0] += y * l;
            out[1] += y * r;
            if s.t > s.len * 2.0 {
                s.on = false;
            }
        }
        out
    }

    /// The river, the swimmers, the hooves: the bed of the recording.
    fn bed(&mut self, swim: f32, run: f32) -> [f32; 2] {
        let rate = self.rate;
        let mut out = [0.0; 2];
        for c in 0..2 {
            let w = self.noise.white();
            self.brown[c] = settled(rest(self.brown[c] * 0.996 + w * 0.06));
            let low = self.river[c].tick(self.brown[c], 380.0, 1.2, rate).low;
            out[c] = low * 0.05;
        }
        // gurgles: the water knocking over stones, a ping now and then
        for k in 0..3 {
            let kick = if self.noise.uniform() < 7.0 / rate {
                self.gurgle_hz[k] = 300.0 + 700.0 * self.noise.uniform();
                0.6
            } else {
                0.0
            };
            let g = self.gurgle[k]
                .tick(kick, self.gurgle_hz[k], 0.06, rate)
                .band
                * 0.018;
            out[k % 2] += g;
        }
        let n = self.noise.white();
        self.slosh_lfo += 1.0 / rate;
        let lfo = 0.6 + 0.4 * (self.slosh_lfo * 2.3).sin() * (self.slosh_lfo * 0.7).cos();
        let slosh = self.slosh.tick(n, 900.0, 0.9, rate).band * (swim.sqrt() * 0.012) * lfo;
        out[0] += slosh;
        out[1] += slosh * 0.8;
        // hooves: a low rumble and the thuds in it
        let h = self.hooves.low(self.noise.white(), 140.0, rate) * (run.sqrt() * 0.03);
        if self.noise.uniform() < run.min(40.0) * 0.4 / rate {
            self.thud = 0.5;
        }
        self.thud = rest(self.thud * 0.97);
        let t = self.thud_ring.tick(self.thud, 75.0, 0.3, rate).band * 0.25;
        out[0] += h + t;
        out[1] += h + t;
        out
    }

    /// The recorder: wind on the microphone, the cut between takes, its low cut and a gentle limit.
    fn recorder(&mut self, x: [f32; 2], dt: f32) -> [f32; 2] {
        let rate = self.rate;
        self.next_cut -= dt;
        if self.next_cut <= 0.0 {
            self.next_cut = 7.0 + 6.0 * self.noise.uniform();
            self.take_to = [
                0.85 + 0.3 * self.noise.uniform(),
                0.3 + 0.5 * self.noise.uniform(),
                0.5 + 0.4 * self.noise.uniform(),
            ];
        }
        // the edit is a cut, softened over a few milliseconds
        let k = (dt / 0.012).min(1.0);
        for (a, b) in self.take.iter_mut().zip(self.take_to) {
            *a += (b - *a) * k;
        }
        if self.noise.uniform() < 0.6 / rate {
            self.gust_to = self.noise.uniform();
        }
        self.gust += (self.gust_to - self.gust) * (dt / 1.5);
        let wind = self.wind.low(self.noise.white(), 45.0, rate) * 0.06 * self.gust;
        let mid = 0.5 * (x[0] + x[1]);
        let side = 0.5 * (x[0] - x[1]) * self.take[2] * 1.4;
        let mut out = [mid + side + wind, mid - side + wind];
        for c in 0..2 {
            let low = self.hp[c].low(out[c], 35.0, rate);
            let s = out[c] - low;
            let dull = self.tone[c].low(s, 2500.0, rate);
            let s = dull + (s - dull) * (0.5 + self.take[1]);
            out[c] = soft(s * 1.6 * self.take[0]) * 0.9;
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.rate = rate as f32;
        self.take_hits();
        let channels = channels.max(1);
        let dt = 1.0 / self.rate;
        let excite = get_f(&self.ears.excite);
        let swim = get_f(&self.ears.swimmers);
        let run = get_f(&self.ears.running);
        let push = get_f(&self.ears.pushing);
        let frames = out.len() / channels;
        // the herd's far grunting, thicker as it grows restless; and the reader's own, pushed on
        let chorus = (2.5 + 9.0 * excite) * frames as f32 * dt;
        self.murmur += chorus;
        while self.murmur >= 1.0 {
            self.murmur -= 1.0;
            let p = self.noise.white() * 0.9;
            self.call(p, false, false);
        }
        if push > 0.5 && self.noise.uniform() < 0.9 * frames as f32 * dt {
            self.call(0.0, true, false);
        }
        for f in 0..frames {
            let a = self.calls(dt);
            let b = self.splashes(dt);
            let c = self.bed(swim, run);
            let o = self.recorder([a[0] + b[0] + c[0], a[1] + b[1] + c[1]], dt);
            put(&mut out[f * channels..(f + 1) * channels], o[0], o[1]);
        }
    }
}
