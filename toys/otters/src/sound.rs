//! The sound, as Carl Stalling scored the Iwerks studio's cartoons in those years (he was its musical
//! director from 1930): a small band that plays the picture itself, every blow and bite on the beat of
//! something, on the optical track of Pat Powers' Cinephone, its highs gone and its hiss and crackle left.
//!
//! - A two-beat oom-pah under everything at 120 to the minute: two beats a second, the pace sea otters
//!   pound at, so the band keeps the rhythm a knocking otter wants.
//! - Each blow a note: the first otter's on the xylophone, the second's on a lower marimba, climbing the
//!   bar's chord, louder and higher for a blow from the top. Under each, the stone's own clack.
//! - A shell giving is a cymbal and a crunch; each bite a muted trumpet's "wah"; a reach a slide whistle up,
//!   a theft the bulb horn, an empty paw the whistle falling; a dive a run of bubbles.
//! - The count-in three bell notes and a crash; a round's winner gets a three-note rise in their voice, a
//!   level round the trombone's "wah-wah"; the match's winner the oldest tag ending in the cartoons'
//!   books, five notes and two, and the band's last chord.
//!
//! All drawn from sines, a few harmonic tables and noise (`toy_kit::voice`), nothing recorded.

use std::sync::{Arc, Mutex};
use toy_kit::voice::music::{Osc, Table};
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, put, rest, sine, soft, Glide, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the picture tells the band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Blow { who: usize, hard: f32 },
    Crack { who: usize },
    Bite { who: usize },
    Reach { who: usize },
    Stole { who: usize },
    Empty { who: usize },
    Dive { who: usize },
    Beat(u32),
    Go,
    Point(Option<usize>),
    Won(Option<usize>),
}

const MAX_CUES: usize = 32;

#[derive(Default)]
pub struct Ears {
    pub cues: Vec<Cue>,
    /// The current's strength (0..1), and whether the band plays (not while counting in).
    pub flow: f32,
    pub band: bool,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Ears>>);

impl Sound {
    pub fn tell(&self, cues: &mut Vec<Cue>, flow: f32, band: bool) {
        if let Ok(mut e) = self.0.lock() {
            for c in cues.drain(..) {
                if e.cues.len() < MAX_CUES {
                    e.cues.push(c);
                }
            }
            e.flow = flow;
            e.band = band;
        } else {
            cues.clear();
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// F major's bars, a bar each (two beats): F, D7, G minor, C7, as semitones above F3.
const BARS: [[i32; 4]; 4] = [[0, 4, 7, 12], [-3, 1, 4, 7], [2, 5, 9, 14], [-5, -1, 2, 7]];
const F3: f32 = 174.61;
/// The oldest tag: five notes and two (semitones above F4, and beats).
const TAG: [(i32, f32); 7] = [
    (7, 1.0),
    (2, 0.5),
    (2, 0.5),
    (4, 1.0),
    (2, 1.0),
    (-99, 1.0),
    (6, 1.0),
];
const BEAT_S: f32 = 0.5;

fn note(semis: i32, base: f32) -> f32 {
    base * 2f32.powf(semis as f32 / 12.0)
}

/// A struck bar: three partials, each dying at its own rate (a xylophone's are tuned 1, 3 and 6).
#[derive(Clone, Copy, Default)]
struct Bar {
    ph: [f32; 3],
    hz: f32,
    amp: f32,
    age: f32,
    pan: f32,
    ratios: [f32; 3],
    decay: [f32; 3],
}

impl Bar {
    fn tick(&mut self, sr: f32) -> f32 {
        if self.amp <= 0.0 {
            return 0.0;
        }
        self.age += 1.0 / sr;
        let mut s = 0.0;
        for k in 0..3 {
            self.ph[k] = (self.ph[k] + self.hz * self.ratios[k] / sr).fract();
            let w = [1.0, 0.4, 0.18][k] * (-self.age / self.decay[k]).exp();
            s += w * sine(self.ph[k]);
        }
        if self.age > self.decay[0] * 7.0 {
            self.amp = 0.0;
        }
        s * self.amp
    }
}

/// A short tone from a table, with an attack and a fall (the tuba, the trumpet, the horn, the trombone).
#[derive(Clone, Copy, Default)]
struct Toot {
    osc: Osc,
    hz: f32,
    to_hz: f32,
    amp: f32,
    age: f32,
    len: f32,
    table: u8,
    /// the trumpet's mute opening (wah), the horn's two reeds' beat
    wah: f32,
    pan: f32,
}

#[derive(Clone, Copy, Default)]
struct Whistle {
    ph: f32,
    hz: Glide,
    to: f32,
    amp: f32,
    left: f32,
}

struct Band {
    ears: Arc<Mutex<Ears>>,
    cues: Vec<Cue>,
    tables: [Table; 4],
    bars: [Bar; 10],
    toots: [Toot; 8],
    whistles: [Whistle; 2],
    filt: [Svf; 8],
    noise: Noise,
    track: Track,
    /// the cymbal's and crunch's envelopes; the bubbles' run
    crash: f32,
    crunch: f32,
    clack: [f32; 2],
    clack_f: [Svf; 2],
    bubbles: (f32, f32, f32),
    water: OnePole,
    flow: f32,
    band: bool,
    /// the beat clock: seconds into the beat, beats so far
    beat_t: f32,
    beats: u32,
    /// each otter's next melody step
    step: [usize; 2],
    /// the tag being played: its note and seconds into it
    tag: Option<(usize, f32)>,
    crackle: f32,
    sr: f32,
    level: f32,
}

impl Band {
    fn new(ears: Arc<Mutex<Ears>>) -> Band {
        Band {
            ears,
            cues: Vec::with_capacity(MAX_CUES),
            tables: [
                // tuba, muted trumpet, bulb horn, trombone
                Table::harmonics(&[1.0, 0.6, 0.3, 0.15, 0.08]),
                Table::harmonics(&[1.0, 0.7, 0.6, 0.5, 0.4, 0.3, 0.25, 0.2]),
                Table::harmonics(&[1.0, 0.1, 0.5, 0.05, 0.3, 0.03, 0.2]),
                Table::harmonics(&[1.0, 0.8, 0.5, 0.35, 0.2, 0.1]),
            ],
            bars: [Bar::default(); 10],
            toots: [Toot::default(); 8],
            whistles: [Whistle::default(); 2],
            filt: [Svf::default(); 8],
            noise: Noise::new(0x07e2_5ea1),
            track: Track::new(5_500.0, 0.004),
            crash: 0.0,
            crunch: 0.0,
            clack: [0.0; 2],
            clack_f: [Svf::default(); 2],
            bubbles: (0.0, 0.0, 0.0),
            water: OnePole::default(),
            flow: 0.0,
            band: true,
            beat_t: 0.0,
            beats: 0,
            step: [0, 2],
            tag: None,
            crackle: 0.3,
            sr: 48_000.0,
            level: 1.0,
        }
    }

    fn strike(&mut self, hz: f32, amp: f32, pan: f32, low: bool) {
        let i = (0..self.bars.len())
            .min_by(|&a, &b| self.bars[a].amp.total_cmp(&self.bars[b].amp))
            .unwrap_or(0);
        let (ratios, decay) = if low {
            ([1.0, 4.0, 9.9], [0.5, 0.12, 0.05])
        } else {
            ([1.0, 3.0, 6.0], [0.35, 0.1, 0.04])
        };
        self.bars[i] = Bar {
            ph: [0.0; 3],
            hz,
            amp,
            age: 0.0,
            pan,
            ratios,
            decay,
        };
    }

    fn toot(&mut self, table: u8, hz: f32, to_hz: f32, amp: f32, len: f32, pan: f32) {
        let i = (0..self.toots.len())
            .min_by(|&a, &b| {
                let left = |t: &Toot| if t.amp > 0.0 { t.len - t.age } else { -1.0 };
                left(&self.toots[a]).total_cmp(&left(&self.toots[b]))
            })
            .unwrap_or(0);
        self.toots[i] = Toot {
            osc: Osc::default(),
            hz,
            to_hz,
            amp,
            age: 0.0,
            len,
            table,
            wah: 0.0,
            pan,
        };
    }

    fn bar_now(&self) -> [i32; 4] {
        BARS[(self.beats / 2) as usize % BARS.len()]
    }

    fn take(&mut self) {
        if let Ok(mut e) = self.ears.try_lock() {
            self.cues.extend(e.cues.drain(..).take(MAX_CUES));
            self.flow = if e.flow.is_finite() { e.flow } else { 0.0 };
            self.band = e.band;
        }
    }

    fn hear(&mut self, cue: Cue) {
        let side = |who: usize| if who == 0 { -0.35 } else { 0.35 };
        match cue {
            Cue::Blow { who, hard } => self.blow(who.min(1), hard),
            Cue::Crack { .. } => {
                self.crash = 1.0;
                self.crunch = 1.0;
            }
            Cue::Bite { who } => {
                let hz = note(self.bar_now()[1] + 12, F3);
                self.toot(1, hz, hz * 0.94, 0.22, 0.2, side(who));
            }
            Cue::Reach { who } => self.whistle(who, 600.0, 1500.0, 0.42),
            Cue::Stole { who } => {
                self.toot(2, 330.0, 300.0, 0.35, 0.28, side(who));
                self.toot(2, 392.0, 360.0, 0.25, 0.28, side(who));
            }
            Cue::Empty { who } => self.whistle(who, 1400.0, 450.0, 0.5),
            Cue::Dive { .. } => self.bubbles = (1.0, 0.0, 0.0),
            Cue::Beat(n) => self.strike(
                note(12 + 4 * (3 - n.min(3) as i32), F3 * 2.0),
                0.4,
                0.0,
                false,
            ),
            Cue::Go => {
                self.crash = 0.8;
                self.beat_t = 0.0;
                for s in [0, 4, 7] {
                    let hz = note(s, F3);
                    self.toot(3, hz, hz, 0.18, 0.5, 0.0);
                }
            }
            Cue::Point(Some(who)) => {
                for (k, s) in [0, 4, 7].iter().enumerate() {
                    let hz = note(*s + 12, F3);
                    self.strike(hz, 0.35, side(who), who == 1);
                    let _ = k;
                }
                self.toot(3, note(7, F3), note(12, F3), 0.22, 0.45, side(who));
            }
            Cue::Point(None) => {
                self.toot(3, note(4, F3), note(3, F3), 0.25, 0.35, 0.0);
                self.toot(3, note(3, F3), note(1, F3), 0.25, 0.7, 0.0);
            }
            Cue::Won(_) => self.tag = Some((0, 0.0)),
        }
    }

    fn blow(&mut self, who: usize, hard: f32) {
        let chord = self.bar_now();
        let k = self.step[who];
        self.step[who] = (k + 1) % 8;
        let oct = if hard > 0.8 { 12 } else { 0 };
        let semis = chord[k % 4] + 12 * (k as i32 / 4) + oct;
        let (base, low) = if who == 0 {
            (F3 * 2.0, false)
        } else {
            (F3, true)
        };
        let amp = 0.12 + 0.3 * hard;
        self.strike(
            note(semis, base),
            amp,
            if who == 0 { -0.4 } else { 0.4 },
            low,
        );
        self.clack[who] = 0.4 + 0.6 * hard;
    }

    fn whistle(&mut self, who: usize, from: f32, to: f32, s: f32) {
        let w = &mut self.whistles[who.min(1)];
        w.hz = Glide { v: from };
        w.to = to;
        w.amp = 0.16;
        w.left = s;
    }

    /// The band's own beat: the tuba's oom on one, the pah of a chord on two.
    fn clock(&mut self, dt: f32) {
        if !self.band {
            return;
        }
        self.beat_t += dt;
        if self.beat_t < BEAT_S {
            return;
        }
        self.beat_t -= BEAT_S;
        self.beats = self.beats.wrapping_add(1);
        let chord = self.bar_now();
        if self.beats.is_multiple_of(2) {
            let hz = note(chord[0], F3 * 0.5);
            self.toot(0, hz, hz, 0.32, 0.32, 0.0);
        } else {
            let hz = note(chord[2] - 12, F3 * 0.5);
            self.toot(0, hz, hz, 0.22, 0.22, 0.0);
            for s in &chord[1..3] {
                self.strike(note(*s, F3), 0.05, 0.1, true);
            }
        }
    }

    fn tagging(&mut self, dt: f32) {
        let Some((i, t)) = self.tag else {
            return;
        };
        let (semis, beats) = TAG[i];
        if t == 0.0 && semis > -99 {
            self.strike(note(semis, F3 * 2.0), 0.4, 0.0, false);
            self.toot(3, note(semis, F3), note(semis, F3), 0.15, 0.3 * beats, 0.0);
        }
        let t = t + dt;
        if t >= beats * 0.28 {
            self.tag = if i + 1 < TAG.len() {
                Some((i + 1, 0.0))
            } else {
                None
            };
        } else {
            self.tag = Some((i, t));
        }
    }

    fn toots(&mut self, sr: f32) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for (k, t) in self.toots.iter_mut().enumerate() {
            if t.amp <= 0.0 {
                continue;
            }
            t.age += 1.0 / sr;
            if t.age >= t.len {
                t.amp = 0.0;
                continue;
            }
            let u = t.age / t.len;
            let env = (t.age / 0.02).min(1.0) * (1.0 - u).powf(1.5);
            let hz = t.hz + (t.to_hz - t.hz) * u;
            let mut s = t.osc.tick(&self.tables[t.table as usize % 4], hz, 1.0, sr);
            if t.table == 1 {
                // the mute opened and closed: a "wah"
                t.wah = (std::f32::consts::PI * u).sin();
                s = self.filt[k].tick(s, 500.0 + 1500.0 * t.wah, 0.5, sr).band * 2.0;
            }
            let (pl, pr) = pan(t.pan);
            let v = s * t.amp * env;
            l += v * pl;
            r += v * pr;
        }
        (l, r)
    }

    fn noises(&mut self, sr: f32) -> f32 {
        let n = self.noise.white();
        let mut s = 0.0;
        if self.crash > 1e-4 {
            self.crash *= 1.0 - 4.0 / sr;
            s += n * self.crash * 0.25;
        }
        if self.crunch > 1e-4 {
            self.crunch *= 1.0 - 14.0 / sr;
            let gate = if self.noise.uniform() < 0.02 {
                1.0
            } else {
                0.25
            };
            s += n * self.crunch * gate * 0.45;
        }
        for who in 0..2 {
            if self.clack[who] > 1e-4 {
                self.clack[who] *= 1.0 - 45.0 / sr;
                let hz = if who == 0 { 2300.0 } else { 1700.0 };
                s += self.clack_f[who]
                    .tick(n * self.clack[who], hz, 0.12, sr)
                    .band
                    * 0.5;
            }
        }
        // bubbles: a few quick rising blips
        let (b, ph, age) = self.bubbles;
        if b > 0.0 {
            let age = age + 1.0 / sr;
            let k = (age / 0.09).floor();
            let u = (age / 0.09).fract();
            let hz = 300.0 + 120.0 * k + 900.0 * u;
            let ph = (ph + hz / sr).fract();
            s += sine(ph) * 0.18 * (1.0 - u);
            self.bubbles = if age > 0.55 {
                (0.0, 0.0, 0.0)
            } else {
                (b, ph, age)
            };
        }
        // the slough's lap, louder as the current runs
        let lap = self.water.low(n, 400.0, sr);
        s += lap * (0.05 + 0.08 * self.flow.abs());
        s
    }

    fn whistles(&mut self, sr: f32) -> f32 {
        let mut s = 0.0;
        for w in &mut self.whistles {
            if w.left <= 0.0 {
                continue;
            }
            w.left -= 1.0 / sr;
            let hz = w.hz.to(w.to, Glide::rate(0.12, sr));
            w.ph = (w.ph + hz / sr).fract();
            let env = (w.left / 0.08).min(1.0);
            s += sine(w.ph) * w.amp * env;
        }
        s
    }
}

impl Synth for Band {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate.clamp(8_000.0, 384_000.0) as f32;
        self.sr = sr;
        let channels = channels.max(1);
        self.take();
        let mut cues = std::mem::take(&mut self.cues);
        for c in cues.drain(..) {
            self.hear(c);
        }
        self.cues = cues;
        let frames = out.len() / channels;
        let block_dt = frames as f32 / sr;
        self.clock(block_dt);
        self.tagging(block_dt);
        for f in 0..frames {
            let (mut l, mut r) = self.toots(sr);
            for b in &mut self.bars {
                let v = b.tick(sr);
                let (pl, pr) = pan(b.pan);
                l += v * pl;
                r += v * pr;
            }
            let mono = self.noises(sr) + self.whistles(sr);
            l += mono;
            r += mono;
            // the optical track: one band-limited channel, a little of its stereo kept for the two seats
            let m = self.track.tick(0.5 * (l + r), sr);
            let side = 0.35 * (l - r);
            self.crackle -= 1.0 / sr;
            let pop = if self.crackle <= 0.0 {
                self.crackle = 0.05 + 0.6 * self.noise.uniform();
                0.03 * (self.noise.uniform() - 0.5)
            } else {
                0.0
            };
            let gain = self.level;
            let lo = rest(soft((m + side + pop) * gain));
            let ro = rest(soft((m - side + pop) * gain));
            put(&mut out[f * channels..(f + 1) * channels], lo, ro);
        }
        self.settle();
    }
}

impl Band {
    /// Quiet voices are let go exactly, never left as slow subnormals.
    fn settle(&mut self) {
        for b in &mut self.bars {
            b.amp = rest(b.amp);
        }
        self.crash = rest(self.crash);
        self.crunch = rest(self.crunch);
        for c in &mut self.clack {
            *c = rest(*c);
        }
    }
}
