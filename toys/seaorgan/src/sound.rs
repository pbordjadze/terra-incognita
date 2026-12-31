//! The sound: the organ itself, modelled (`organ.rs`), heard through its stone channels, in the
//! resonating cavity under the steps, with the sea slapping the steps and drawing back, a gull now and
//! then and a ferry's horn out in the channel; then put on a 1961 35 mm print's optical track, as Zagreb
//! Film's sound was (Mladen Prebil recorded *Surogat*'s): a band from about 60 Hz to 7 kHz, its grain's
//! hiss, a soft limit where the track's light is driven to the edge.
//!
//! The simulation writes into `Ears` (lock-free numbers) and the audio thread reads them each block, so
//! a touch is heard in the next block after its frame. Everything the audio thread needs is made here,
//! before it starts, for the highest rate a device plays: nothing is allocated while it plays.

use crate::organ::{pitch, Pipe, Voicing, MAX_RATE, PER, PIPES, SECTIONS};
use std::sync::Arc;
use toy_kit::voice::{optical, put, rest, settled, soft, Ear, Glide, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

/// What the simulation tells the sound.
pub struct Ears {
    /// each pipe's wind: the sea's push on its air (negative: drawn back in)
    pub wind: [Ear; PIPES],
    /// water slapping each section's steps (added to, taken by the sound)
    pub slap: [Ear; SECTIONS],
    /// how much the sea moves at all (0..1): its wash
    pub sea: Ear,
    /// a gull's call (taken), its pan in `gull_pan`
    pub gull: Ear,
    pub gull_pan: Ear,
    /// a ferry's horn (taken)
    pub horn: Ear,
    /// 1 tuned, 0 the pipes cut anyhow
    pub tuned: Ear,
}

impl Ears {
    pub fn new() -> Arc<Ears> {
        let e = Ears {
            wind: std::array::from_fn(|_| Ear::default()),
            slap: std::array::from_fn(|_| Ear::default()),
            sea: Ear::default(),
            gull: Ear::default(),
            gull_pan: Ear::default(),
            horn: Ear::default(),
            tuned: Ear::default(),
        };
        e.tuned.set(1.0);
        Arc::new(e)
    }
}

/// A small room's reverberation: four combs in parallel, two all-passes after (Schroeder's), each channel
/// its own lengths. The cavity under the steps.
struct Cavity {
    buf: Vec<f32>,
    /// (start, length at 48 kHz) of each line in `buf`
    lines: [(usize, usize); 6],
    len: [usize; 6],
    pos: [usize; 6],
    damp: [f32; 4],
}

const CAVITY_MS: [f32; 6] = [23.1, 27.7, 31.9, 36.3, 5.1, 1.7];

impl Cavity {
    fn new() -> Cavity {
        let mut lines = [(0, 0); 6];
        let mut at = 0;
        for (i, ms) in CAVITY_MS.iter().enumerate() {
            let n = (ms * 0.001 * MAX_RATE * 1.05) as usize + 4;
            lines[i] = (at, n);
            at += n;
        }
        Cavity {
            buf: vec![0.0; at],
            lines,
            len: [1; 6],
            pos: [0; 6],
            damp: [0.0; 4],
        }
    }
    fn tune(&mut self, rate: f32, spread: f32) {
        for i in 0..6 {
            let n = (CAVITY_MS[i] * spread * 0.001 * rate) as usize;
            self.len[i] = n.clamp(1, self.lines[i].1 - 1);
            self.pos[i] %= self.len[i];
        }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let mut sum = 0.0;
        for i in 0..4 {
            let (s, _) = self.lines[i];
            let j = s + self.pos[i];
            let y = self.buf[j];
            // stone: the highs die faster than the lows
            self.damp[i] = rest(self.damp[i] + (y - self.damp[i]) * 0.45);
            self.buf[j] = settled(rest(x + self.damp[i] * 0.78));
            self.pos[i] = (self.pos[i] + 1) % self.len[i];
            sum += y;
        }
        let mut y = sum * 0.25;
        for i in 4..6 {
            let (s, _) = self.lines[i];
            let j = s + self.pos[i];
            let d = self.buf[j];
            let v = y + 0.6 * d;
            self.buf[j] = settled(rest(v));
            y = d - 0.6 * v;
            self.pos[i] = (self.pos[i] + 1) % self.len[i];
        }
        y
    }
}

/// The openings in the top step's face: each is small beside the wavelengths the pipes sound (a 98 Hz
/// note is 3.5 m long), and a small opening radiates a note the better the higher it is (its radiation
/// rising some 6 dB an octave until the opening is a sizeable part of the wavelength). So what reaches the
/// promenade is the pipes' partials more than their fundamentals: a lift from about 160 Hz to 1.4 kHz.
#[derive(Default)]
struct Openings {
    lo: [f32; 2],
    hi: [f32; 2],
    k_lo: f32,
    k_hi: f32,
}

impl Openings {
    const LIFT: f32 = 4.0;
    fn tune(&mut self, rate: f32) {
        self.k_lo = 1.0 - (-std::f32::consts::TAU * 160.0 / rate).exp();
        self.k_hi = 1.0 - (-std::f32::consts::TAU * 1400.0 / rate).exp();
    }
    #[inline]
    fn tick(&mut self, c: usize, x: f32) -> f32 {
        self.lo[c] = settled(rest(self.lo[c] + (x - self.lo[c]) * self.k_lo));
        self.hi[c] = settled(rest(self.hi[c] + (x - self.hi[c]) * self.k_hi));
        (x + Self::LIFT * (self.hi[c] - self.lo[c])) / (1.0 + 0.35 * Self::LIFT)
    }
}

/// A gull's call: a falling, nasal cry, its pitch through a formant (a few in a row).
#[derive(Default)]
struct Gull {
    t: f32,
    cries: u32,
    pan: f32,
    phase: f32,
    f: Svf,
    g: Svf,
}

/// A ferry's horn: two reeds a fifth apart, beating, through the air's low-pass.
#[derive(Default)]
struct Horn {
    t: f32,
    on: bool,
    ph: [f32; 2],
    lp: OnePole,
}

pub struct Voice {
    ears: Arc<Ears>,
    pipes: Vec<Pipe>,
    voicing: [Voicing; PIPES],
    tuned: bool,
    slaps: [f32; SECTIONS],
    slap_f: [Svf; SECTIONS],
    wash: Glide,
    wash_f: [Svf; 2],
    pink: [Pink; 2],
    cavity: [Cavity; 2],
    openings: Openings,
    gull: Gull,
    horn: Horn,
    track: [optical::Track; 2],
    hp: [OnePole; 2],
    noise: Noise,
    rate: f32,
    /// the level the whole organ is held under (a slow limiter, so many pipes at once never pile up)
    gain: f32,
}

/// Where section `s` sits left to right (-1..1).
fn pan_of(s: usize) -> f32 {
    (s as f32 - 3.0) / 3.6
}

impl Voice {
    pub fn new(ears: Arc<Ears>) -> Voice {
        let mut v = Voice {
            ears,
            pipes: (0..PIPES)
                .map(|i| Pipe::new(0x9E37 + i as u32 * 7919))
                .collect(),
            voicing: [Voicing::default(); PIPES],
            tuned: true,
            slaps: [0.0; SECTIONS],
            slap_f: Default::default(),
            wash: Glide::default(),
            wash_f: Default::default(),
            pink: Default::default(),
            cavity: [Cavity::new(), Cavity::new()],
            openings: Openings::default(),
            gull: Gull::default(),
            horn: Horn::default(),
            track: [optical::Track::new(7000.0, 0.0025); 2],
            hp: Default::default(),
            noise: Noise::new(0x5EA0),
            rate: 0.0,
            gain: 1.0,
        };
        v.prepare(48_000.0);
        v
    }

    fn retune(&mut self) {
        for p in 0..PIPES {
            self.voicing[p] = Voicing::new(pitch(p, self.tuned), self.rate);
        }
    }

    /// The organ: every pipe that has wind or is still ringing, into its section's place, and the
    /// cavity's echo of them.
    fn organ(&mut self, frame: &mut [f32; 2], winds: &[f32; PIPES]) {
        let rate = self.rate;
        let mut l = 0.0;
        let mut r = 0.0;
        for s in 0..SECTIONS {
            let mut x = 0.0;
            for p in s * PER..(s + 1) * PER {
                if self.pipes[p].awake(winds[p]) {
                    x += self.pipes[p].tick(&self.voicing[p], winds[p], rate);
                }
            }
            let (a, b) = toy_kit::voice::pan(pan_of(s));
            l += x * a;
            r += x * b;
        }
        let l = self.openings.tick(0, l);
        let r = self.openings.tick(1, r);
        // the slow limiter: the organ held under a level, whatever the sea does
        let level = (l.abs() + r.abs()) * 0.5 * 0.16;
        let want = if level * self.gain > 0.55 {
            0.55 / level.max(1e-6)
        } else {
            1.0
        };
        let k = if want < self.gain { 0.004 } else { 0.00003 };
        self.gain = settled(self.gain + (want.min(1.0) - self.gain) * k).clamp(0.05, 1.0);
        let dl = l * 0.22 * self.gain;
        let dr = r * 0.22 * self.gain;
        let wet = [
            self.cavity[0].tick(dl + 0.3 * dr),
            self.cavity[1].tick(dr + 0.3 * dl),
        ];
        frame[0] += dl * 0.75 + wet[0] * 0.55;
        frame[1] += dr * 0.75 + wet[1] * 0.55;
    }

    /// The sea on the steps: its constant wash, and the slap where a swell meets a section.
    fn sea(&mut self, frame: &mut [f32; 2]) {
        let rate = self.rate;
        let wash = self.wash.to(self.ears.sea.get().clamp(0.0, 1.5), 0.0005);
        for c in 0..2 {
            let w = self.noise.white();
            let p = self.pink[c].tick(w);
            let f = self.wash_f[c].tick(p, 380.0 + 260.0 * wash, 1.2, rate);
            frame[c] += f.low * wash * 0.025;
        }
        for s in 0..SECTIONS {
            if self.slaps[s] < 1e-5 {
                continue;
            }
            let w = self.noise.white();
            let f = self.slap_f[s].tick(w, 900.0 + 300.0 * s as f32 / 7.0, 0.9, rate);
            let x = (f.band + 0.4 * f.low) * self.slaps[s] * 0.08;
            self.slaps[s] = rest(self.slaps[s] * (1.0 - 9.0 / rate));
            let (a, b) = toy_kit::voice::pan(pan_of(s));
            frame[0] += x * a;
            frame[1] += x * b;
        }
    }

    fn birds_and_boats(&mut self, frame: &mut [f32; 2]) {
        let rate = self.rate;
        let g = &mut self.gull;
        if g.cries > 0 {
            g.t += 1.0 / rate;
            // each cry 0.32 s: up fast, then a long fall from about 1.9 kHz
            let u = g.t / 0.32;
            let hz = 1250.0 + 650.0 * (1.0 - u).max(0.0).sqrt() - 300.0 * u;
            g.phase = (g.phase + hz / rate).fract();
            let saw = 2.0 * g.phase - 1.0;
            let env = (u * 12.0).min(1.0) * (1.0 - u).max(0.0);
            let a = g.f.tick(saw, 2600.0, 0.35, rate).band;
            let b = g.g.tick(saw, 1500.0, 0.5, rate).band;
            let x = (a + 0.6 * b) * env * 0.05;
            let (pl, pr) = toy_kit::voice::pan(g.pan);
            frame[0] += x * pl;
            frame[1] += x * pr;
            if g.t > 0.42 {
                g.t = 0.0;
                g.cries -= 1;
            }
        }
        let h = &mut self.horn;
        if h.on {
            h.t += 1.0 / rate;
            let env = (h.t / 0.25).min(1.0) * ((2.6 - h.t) / 0.5).clamp(0.0, 1.0);
            let mut x = 0.0;
            for (i, hz) in [146.8f32, 220.4].iter().enumerate() {
                h.ph[i] = (h.ph[i] + hz / rate).fract();
                x += if h.ph[i] < 0.42 { 1.0 } else { -0.7 };
            }
            let y = h.lp.low(x, 700.0, rate) * env * 0.05;
            frame[0] += y * 0.9;
            frame[1] += y * 0.7;
            if h.t > 2.7 {
                h.on = false;
            }
        }
    }

    fn take(&mut self) {
        let tuned = self.ears.tuned.get() > 0.5;
        if tuned != self.tuned {
            self.tuned = tuned;
            self.retune();
        }
        for s in 0..SECTIONS {
            let a = self.ears.slap[s].take();
            if a > 0.0 {
                self.slaps[s] = (self.slaps[s] + a).min(1.5);
            }
        }
        let gull = self.ears.gull.take();
        if gull > 0.0 && self.gull.cries == 0 {
            self.gull.cries = 2 + (gull as u32).min(3);
            self.gull.t = 0.0;
            self.gull.pan = self.ears.gull_pan.get().clamp(-1.0, 1.0);
        }
        if self.ears.horn.take() > 0.0 && !self.horn.on {
            self.horn.on = true;
            self.horn.t = 0.0;
        }
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        let rate = (rate as f32).clamp(8_000.0, MAX_RATE);
        if (rate - self.rate).abs() < 0.5 {
            return;
        }
        self.rate = rate;
        self.retune();
        self.pipes.iter_mut().for_each(Pipe::hush);
        self.cavity[0].tune(rate, 1.0);
        self.cavity[1].tune(rate, 1.07);
        self.openings.tune(rate);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // (a rate not told beforehand: the columns are made for any rate up to 96 kHz, so this allocates nothing)
        self.prepare(rate);
        self.take();
        let mut winds = [0.0f32; PIPES];
        for (w, e) in winds.iter_mut().zip(&self.ears.wind) {
            let x = e.get();
            *w = if x.is_finite() {
                x.clamp(-0.6, 1.8)
            } else {
                0.0
            };
        }
        let ch = channels.max(1);
        for f in out.chunks_mut(ch) {
            let mut frame = [0.0f32; 2];
            self.organ(&mut frame, &winds);
            self.sea(&mut frame);
            self.birds_and_boats(&mut frame);
            let rate = self.rate;
            let mut o = [0.0; 2];
            for c in 0..2 {
                // the track: its low end rolled off, its highs and its grain, then the light's soft limit
                let x = frame[c] - self.hp[c].low(frame[c], 55.0, rate);
                let y = self.track[c].tick(x, rate);
                o[c] = soft(y * 1.1) * 0.95;
            }
            put(f, o[0], o[1]);
        }
    }
}
