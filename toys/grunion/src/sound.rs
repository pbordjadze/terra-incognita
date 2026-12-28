//! The sound, in the voice of Kentridge's films and his studio (SOURCES.md, "The sound"): Philip Miller's
//! string trio for *Felix in Exile* (1994) gives the instruments, a cello held low under the sea, swelling as
//! each wave breaks, and each grunion that finishes spawning plucks the next note of a pentatonic tune on
//! the strings (Paint by Moonlight's note a fill); hatchlings a run of harmonics; eggs dug out too soon one
//! dull, muted pluck. The studio itself is heard: the charcoal's scratch as the hand draws what moved and
//! the eraser's rub as it takes the old place out, as loud as the change between exposures. The sea is a
//! brushed hiss: the break, the swash rushing up the sand, its drain; the fish slap the sand as they flip.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The tune each spawning plucks the next note of: D major pentatonic, in the viola's and cello's range
/// (MIDI notes).
const TUNE: [u8; 16] = [
    62, 64, 66, 69, 71, 69, 66, 64, 62, 59, 57, 59, 62, 64, 66, 64,
];

#[derive(Clone, Copy, Debug)]
pub enum Note {
    /// a spawning: the tune's next note, pan
    Pluck(f32),
    /// a nest hatching: harmonics
    Hatch(f32),
    /// eggs lost: a dull muted pluck
    Lost(f32),
    /// a wave breaking (strength), its brushed hiss
    Break(f32),
}

#[derive(Default)]
struct Shared {
    notes: Vec<Note>,
    /// the swash rushing (0..1), fish flipping (count), the charcoal drawn and the eraser's rub this
    /// exposure (0..1), the pan of the swash
    swash: f32,
    flips: f32,
    scratch: f32,
    rub: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn send(&self, n: Note) {
        if let Ok(mut s) = self.0.lock() {
            if s.notes.len() < 64 {
                s.notes.push(n);
            }
        }
    }
    pub fn levels(&self, swash: f32, flips: f32, scratch: f32, rub: f32) {
        if let Ok(mut s) = self.0.lock() {
            s.swash = swash;
            s.flips = flips;
            s.scratch = scratch;
            s.rub = rub;
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Voice {
            shared: self.0.clone(),
            seed: 0x2545_F491,
            strings: Vec::with_capacity(STRINGS),
            lines: (0..=STRINGS).map(|_| Vec::with_capacity(LINE)).collect(),
            brushes: Vec::with_capacity(8),
            tune: 0,
            lv: [0.0; 4],
            f: [0.0; 12],
            cello: [0.0; 3],
            swell: 0.0,
            clock: 0.0,
            pending: Vec::with_capacity(64),
        })
    }
}

/// At most this many strings ring; a new one past it takes the oldest's place.
const STRINGS: usize = 12;
/// The longest delay line a string has.
const LINE: usize = 2400;

/// A plucked string (Karplus–Strong): a delay line of noise, averaged as it goes round.
struct Pluck {
    line: Vec<f32>,
    at: usize,
    gain: f32,
    damp: f32,
    pan: f32,
    life: f32,
    delay: f32,
}

impl Pluck {
    /// A string plucked on `line`, a delay line with room for `LINE` (taken from the voice's, never made here:
    /// a string is plucked on the audio thread).
    fn new(
        mut line: Vec<f32>,
        hz: f32,
        rate: f32,
        (gain, damp): (f32, f32),
        pan: f32,
        seed: &mut u32,
    ) -> Pluck {
        let n = ((rate / hz) as usize).clamp(8, LINE);
        line.clear();
        let mut lp = 0.0;
        for _ in 0..n {
            // a finger's pluck: noise, a little softened
            lp += (rnd(seed) - lp) * 0.6;
            line.push(lp);
        }
        Pluck {
            line,
            at: 0,
            gain,
            damp,
            pan,
            life: 2.4,
            delay: 0.0,
        }
    }
    fn next(&mut self) -> f32 {
        let n = self.line.len();
        let a = self.line[self.at];
        let b = self.line[(self.at + 1) % n];
        self.line[self.at] = (a + b) * 0.5 * self.damp;
        self.at = (self.at + 1) % n;
        a * self.gain
    }
}

/// A brushed hiss: a wave's break or its swash.
struct Brush {
    t: f32,
    amp: f32,
    rise: f32,
    fall: f32,
}

fn rnd(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn midi(n: u8) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    seed: u32,
    strings: Vec<Pluck>,
    /// The strings' delay lines not in use, each with room for `LINE`, made once: a string takes one and gives
    /// it back when it ends, so the audio thread never allocates or frees.
    lines: Vec<Vec<f32>>,
    brushes: Vec<Brush>,
    tune: usize,
    /// smoothed levels: swash, flips, scratch, rub
    lv: [f32; 4],
    /// filter states
    f: [f32; 12],
    /// the cello's phase, its vibrato's, its bow noise's filter
    cello: [f32; 3],
    swell: f32,
    clock: f64,
    /// notes taken from the main thread, waiting to start (kept, so the audio thread never allocates)
    pending: Vec<Note>,
}

impl Voice {
    fn take(&mut self, rate: f32) {
        let Ok(mut s) = self.shared.try_lock() else {
            return;
        };
        let target = [s.swash, s.flips, s.scratch, s.rub];
        self.pending.append(&mut s.notes);
        drop(s);
        for (l, t) in self.lv.iter_mut().zip(target) {
            *l = rest(*l + (t - *l) * 0.3);
        }
        let mut pending = std::mem::take(&mut self.pending);
        for n in pending.drain(..) {
            self.start(n, rate);
        }
        self.pending = pending;
    }

    /// A string plucked on a line from the voice's own: none when every line rings.
    fn pluck(&mut self, hz: f32, rate: f32, tone: (f32, f32), pan: f32) -> Option<Pluck> {
        let line = self.lines.pop()?;
        Some(Pluck::new(line, hz, rate, tone, pan, &mut self.seed))
    }

    fn start(&mut self, n: Note, rate: f32) {
        if self.strings.len() >= STRINGS {
            let old = self.strings.remove(0);
            self.lines.push(old.line);
        }
        match n {
            Note::Pluck(pan) => {
                let hz = midi(TUNE[self.tune % TUNE.len()]);
                self.tune += 1;
                if let Some(p) = self.pluck(hz, rate, (0.6, 0.997), pan) {
                    self.strings.push(p);
                }
            }
            Note::Hatch(pan) => {
                let root = midi(TUNE[self.tune % TUNE.len()]) * 2.0;
                for (k, m) in [1.0f32, 1.5, 2.0, 3.0].iter().enumerate() {
                    if self.strings.len() >= STRINGS {
                        break;
                    }
                    if let Some(mut p) = self.pluck(root * m, rate, (0.22, 0.994), pan) {
                        p.delay = k as f32 * 0.11;
                        self.strings.push(p);
                    }
                }
            }
            Note::Lost(pan) => {
                if let Some(mut p) = self.pluck(midi(45), rate, (0.24, 0.975), pan) {
                    p.life = 0.8;
                    self.strings.push(p);
                }
            }
            Note::Break(s) => {
                if self.brushes.len() < 8 {
                    self.brushes.push(Brush {
                        t: 0.0,
                        amp: 0.1 + 0.12 * s.min(1.2),
                        rise: 0.18,
                        fall: 2.6,
                    });
                }
                self.swell = (self.swell + 0.5 * s).min(1.0);
            }
        }
    }

    /// One sample, left and right.
    fn sample(&mut self, dt: f32) -> (f32, f32) {
        let n = rnd(&mut self.seed);
        let f = &mut self.f;
        // the sea's bed: a low roar always there
        f[0] += (n - f[0]) * 0.02;
        f[1] += (f[0] - f[1]) * 0.05;
        let mut mono = f[1] * 0.3;
        // the brushes: band of noise for each break
        f[2] += (n - f[2]) * 0.35;
        let band = f[2] - f[3];
        f[3] += (f[2] - f[3]) * 0.04;
        let mut brush = 0.0;
        for b in &mut self.brushes {
            b.t += dt;
            let e = if b.t < b.rise {
                b.t / b.rise
            } else {
                (-(b.t - b.rise) / b.fall * 2.5).exp()
            };
            brush += e * b.amp;
        }
        self.brushes.retain(|b| b.t < b.rise + b.fall * 2.0);
        mono += band * brush * 1.2;
        // the swash rushing up the sand: higher hiss
        // (a band of noise, 800 Hz to 5 kHz: sand and water, not air)
        f[4] += (n - f[4]) * 0.45;
        f[10] += (f[4] - f[10]) * 0.1;
        let hi = f[4] - f[10];
        mono += hi * self.lv[0] * 0.09;
        // the charcoal's scratch: crackling grains of high noise
        let grain = if rnd(&mut self.seed) > 0.93 { n } else { 0.0 };
        f[5] += (grain - f[5]) * 0.55;
        f[11] += (f[5] - f[11]) * 0.15;
        mono += (f[5] - f[11]) * self.lv[2] * 0.1;
        // the eraser's rub: a rubbery low-mid noise, back and forth
        f[6] += (n - f[6]) * 0.08;
        f[7] += (f[6] - f[7]) * 0.08;
        let rub = (f[6] - f[7])
            * (0.5
                + 0.5
                    * (self.clock as f32 * 7.0 * std::f32::consts::TAU)
                        .sin()
                        .abs());
        mono += rub * self.lv[3] * 0.5;
        // the fish slapping the sand as they flip
        let slap = if rnd(&mut self.seed) > 1.0 - 0.00012 * self.lv[1].min(20.0) {
            1.0
        } else {
            0.0
        };
        // (the slaps' ring and its noise come to rest at zero, never in slow subnormal numbers)
        f[8] = rest(f[8] * 0.985 + slap);
        f[9] = rest(f[9] + (n * f[8] - f[9]) * 0.3);
        mono += f[9] * 0.05;
        // the cello, bowed low under it all, swelling with each break
        self.swell = rest(self.swell * (1.0 - dt * 0.18));
        let vib = (self.cello[1]).sin() * 0.004;
        self.cello[1] += dt * 5.3 * std::f32::consts::TAU;
        self.cello[0] = (self.cello[0] + dt * midi(38) * (1.0 + vib)).fract();
        let saw = self.cello[0] * 2.0 - 1.0;
        self.cello[2] += (saw - self.cello[2]) * 0.03;
        let bow = 0.02 + 0.06 * self.swell;
        mono += self.cello[2] * bow;
        // the strings
        let (mut l, mut r) = (mono, mono);
        for s in &mut self.strings {
            if s.delay > 0.0 {
                s.delay -= dt;
                continue;
            }
            s.life -= dt;
            let v = s.next();
            l += v * (1.0 - s.pan) * 0.5;
            r += v * (1.0 + s.pan) * 0.5;
        }
        // (the ended strings' lines back with the others, their room kept: nothing freed here)
        let mut k = 0;
        while k < self.strings.len() {
            if self.strings[k].life > 0.0 {
                k += 1;
            } else {
                let old = self.strings.remove(k);
                self.lines.push(old.line);
            }
        }
        (l, r)
    }
}

impl Synth for Voice {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.take(rate as f32);
        let dt = (1.0 / rate) as f32;
        let ch = channels.max(1);
        for frame in out.chunks_mut(ch) {
            let (l, r) = self.sample(dt);
            self.clock += dt as f64;
            let (l, r) = ((l * 0.9).tanh(), (r * 0.9).tanh());
            if ch == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                for x in frame.iter_mut().skip(2) {
                    *x = 0.0;
                }
            }
        }
    }
}
