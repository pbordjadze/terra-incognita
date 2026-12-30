//! The gamelan's sound, every instrument a struck body's modes (`modes.rs`) rung by its beater, in an open
//! pendapa at night: a roof over the players and the village's crickets and frogs round it.
//!
//! The simulation tells the sound each stroke a little before it falls, with how long until it does
//! ([`Hit::delay`]); the sound counts that many samples into the next block it plays and strikes it there,
//! so the beat lands where the picture puts it however the frames fall. A finger's stroke is told with no
//! delay and starts in the next block.

use crate::cycle::{Drum, Inst};
use crate::modes::{self, Body};
use std::sync::{Arc, Mutex};
use toy_kit::voice::{pan, rest, soft, Noise, OnePole};
use toy_kit::Synth;

/// How a stroke is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub inst: Inst,
    /// seconds from now until it sounds (0: at once)
    pub delay: f32,
    /// how hard, 0 to 1
    pub vel: f32,
    /// a dead stroke: the beater on a body still held (the sound of a miss)
    pub dead: bool,
}

/// What the toy's switches set in the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// each new note on a keyed instrument damps the last (the player's other hand)
    pub damp: bool,
    /// the gongs' two halves are a hair apart in pitch, so they beat (ombak)
    pub ombak: bool,
}

/// The most strokes queued for the audio thread.
const MAX_HITS: usize = 96;

struct Shared {
    hits: Vec<Hit>,
    rules: Rules,
}

/// The simulation's end of the sound.
#[derive(Clone)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Default for Sound {
    fn default() -> Sound {
        Sound(Arc::new(Mutex::new(Shared {
            hits: Vec::with_capacity(MAX_HITS),
            rules: Rules {
                damp: true,
                ombak: true,
            },
        })))
    }
}

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            // a storm of fingers can't queue forever: the audio thread takes them every few ms
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }

    pub fn rules(&self, r: Rules) {
        if let Ok(mut s) = self.0.lock() {
            s.rules = r;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice::new(self.0.clone()))
    }
}

/// The most bodies ringing at once: past it the quietest is let go.
const MAX_NOTES: usize = 40;
/// Strokes waiting for their sample.
const MAX_WAIT: usize = 128;

/// One delay line of the roof's reverberation.
struct Line {
    /// made once for the highest rate; `len` of it is used at the rate now
    buf: Vec<f32>,
    len: usize,
    at: usize,
    lp: OnePole,
}

/// The highest rate the roof's lines are made for.
const MOST_RATE: f32 = 192_000.0;

impl Line {
    fn new(ms: f32) -> Line {
        Line {
            buf: vec![0.0; (ms * 0.001 * MOST_RATE) as usize + 1],
            len: 1,
            at: 0,
            lp: OnePole::default(),
        }
    }
    /// The line's length for `sr` (no memory asked: the audio thread may call it).
    fn tune(&mut self, ms: f32, sr: f32) {
        self.len = ((ms * 0.001 * sr) as usize).clamp(1, self.buf.len());
        self.at = 0;
        self.buf.iter_mut().for_each(|x| *x = 0.0);
    }
    fn out(&self) -> f32 {
        self.buf[self.at]
    }
    fn push(&mut self, x: f32, sr: f32) {
        let y = self.lp.low(x, 4200.0, sr);
        self.buf[self.at] = rest(y);
        self.at = (self.at + 1) % self.len;
    }
}

/// The night round the pendapa: crickets and, now and then, a frog.
#[derive(Default)]
struct Night {
    t: f32,
    chirp: f32,
    frog: f32,
    frog_next: f32,
    ph: f32,
    bp: [f32; 2],
}

impl Night {
    fn tick(&mut self, n: &mut Noise, sr: f32) -> [f32; 2] {
        let dt = 1.0 / sr;
        // the clock wraps every 100 s (whole cycles of the cricket's 2.1 Hz and the croak's 11 Hz), so an f32
        // keeps its step: unwrapped, past about 512 s `t + dt == t` and the night stood still
        self.t += dt;
        if self.t >= 100.0 {
            self.t -= 100.0;
            self.frog_next -= 100.0;
        }
        // a field cricket: trains of three pulses about 4.6 kHz, twice a second
        let in_train = (self.t * 2.1).fract();
        let pulse = (in_train * 21.0).floor();
        let on = pulse < 3.0 && (in_train * 21.0).fract() < 0.55;
        self.chirp += ((if on { 1.0 } else { 0.0 }) - self.chirp) * 0.004;
        self.ph = (self.ph + 4630.0 * dt).fract();
        let cricket = toy_kit::voice::sine(self.ph) * self.chirp * 0.006;
        // a frog: two low croaks, every so often
        if self.t > self.frog_next {
            self.frog = 1.0;
            self.frog_next = self.t + 3.0 + 6.0 * n.uniform();
        }
        let f = self.frog;
        self.frog = rest(self.frog * (1.0 - 6.0 * dt));
        let croak_gate = if (self.t * 11.0).fract() < 0.5 {
            f
        } else {
            0.0
        };
        // noise through a low two-pole resonance near 520 Hz
        let w = 2.0 * std::f32::consts::PI * 520.0 * dt;
        let x = n.white() * croak_gate;
        let y = x + 1.94 * (w.cos()) * self.bp[0] * 0.985 - 0.97 * self.bp[1];
        self.bp[1] = rest(self.bp[0]);
        self.bp[0] = rest(y);
        let frog = y * 0.0035;
        [cricket * 0.8 + frog, cricket + frog * 0.7]
    }
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    rules: Rules,
    notes: Vec<Body>,
    wait: Vec<(u32, Hit)>,
    taken: Vec<Hit>,
    noise: Noise,
    roof: Vec<Line>,
    night: Night,
    rate: f32,
    /// the last body struck on each keyed instrument (for the damping hand)
    last: [Option<(u8, i8, u32)>; 4],
    serial: u32,
}

const ROOF_MS: [f32; 4] = [29.7, 37.1, 41.9, 53.3];

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        let mut v = Voice {
            shared,
            rules: Rules {
                damp: true,
                ombak: true,
            },
            notes: (0..MAX_NOTES).map(|_| Body::default()).collect(),
            wait: Vec::with_capacity(MAX_WAIT),
            taken: Vec::with_capacity(MAX_HITS),
            noise: Noise::new(0x6A3E),
            roof: ROOF_MS.iter().map(|&ms| Line::new(ms)).collect(),
            night: Night::default(),
            rate: 0.0,
            last: [None; 4],
            serial: 0,
        };
        v.prepare(48_000.0);
        v
    }

    fn keyed(inst: Inst) -> Option<(usize, u8, i8)> {
        match inst {
            Inst::Saron(n, o) => Some((0, n, o)),
            Inst::Demung(n, o) => Some((1, n, o)),
            Inst::Peking(n, o) => Some((2, n, o)),
            Inst::Bonang(n, o) => Some((3, n, o)),
            _ => None,
        }
    }

    /// Strikes a body now.
    fn strike(&mut self, h: Hit) {
        let sr = self.rate;
        // the damping hand: the key struck before on this instrument is stopped as the next sounds
        self.serial = self.serial.wrapping_add(1);
        if let Some((k, n, o)) = Self::keyed(h.inst) {
            if self.rules.damp {
                if let Some((pn, po, id)) = self.last[k] {
                    if (pn, po) != (n, o) || h.dead {
                        for b in self.notes.iter_mut().filter(|b| b.id == id) {
                            b.damp(0.06, sr);
                        }
                    }
                }
            }
            self.last[k] = Some((n, o, self.serial));
        }
        // the slot: a silent one, or the quietest
        let i = (0..self.notes.len())
            .min_by(|&a, &b| self.notes[a].level().total_cmp(&self.notes[b].level()))
            .unwrap_or(0);
        let ombak = self.rules.ombak;
        let n = &mut self.notes[i];
        modes::ring(n, h, ombak, sr);
        n.id = self.serial;
        if matches!(h.inst, Inst::Kendhang(Drum::Tak | Drum::Ket | Drum::Dhah)) || h.dead {
            n.click = 1.0;
        }
    }

    fn take(&mut self) {
        if let Ok(mut s) = self.shared.try_lock() {
            self.rules = s.rules;
            std::mem::swap(&mut self.taken, &mut s.hits);
        }
        let sr = self.rate;
        for h in self.taken.drain(..) {
            let d = (h.delay.clamp(0.0, 1.0) * sr) as u32;
            if self.wait.len() < MAX_WAIT {
                self.wait.push((d, h));
            }
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let sr = (rate as f32).clamp(8000.0, 192_000.0);
        if (sr - self.rate).abs() < 1.0 {
            return;
        }
        self.rate = sr;
        for (line, &ms) in self.roof.iter_mut().zip(ROOF_MS.iter()) {
            line.tune(ms, sr);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let channels = channels.max(1);
        if (rate as f32 - self.rate).abs() >= 1.0 {
            // (a toy alone, told no rate: rebuilt here once)
            self.prepare(rate);
        }
        self.take();
        let sr = self.rate;
        for frame in out.chunks_mut(channels) {
            // strokes whose sample has come
            let mut j = 0;
            while j < self.wait.len() {
                if self.wait[j].0 == 0 {
                    let (_, h) = self.wait.swap_remove(j);
                    self.strike(h);
                } else {
                    self.wait[j].0 -= 1;
                    j += 1;
                }
            }
            let mut l = 0.0;
            let mut r = 0.0;
            for b in self.notes.iter_mut().filter(|b| b.sounding()) {
                let x = b.tick(&mut self.noise);
                let (gl, gr) = pan(b.pan);
                l += x * gl;
                r += x * gr;
            }
            // the roof: four lines fed by the sum, mixed (a small Householder feedback)
            let ins = (l + r) * 0.5;
            let outs: [f32; 4] = [0, 1, 2, 3].map(|k| self.roof[k].out());
            let sum = (outs[0] + outs[1] + outs[2] + outs[3]) * 0.5;
            for (k, line) in self.roof.iter_mut().enumerate() {
                line.push(ins * 0.35 + (outs[k] - sum) * 0.62, sr);
            }
            let wet = [outs[0] + outs[2], outs[1] + outs[3]];
            let night = self.night.tick(&mut self.noise, sr);
            let gain = 0.85;
            let ol = soft((l + wet[0] * 0.22) * gain + night[0]);
            let or = soft((r + wet[1] * 0.22) * gain + night[1]);
            toy_kit::voice::put(frame, ol, or);
        }
    }
}
