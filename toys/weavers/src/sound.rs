//! The sound: penny whistle jive, as it was played on Johannesburg's street corners in the drawtoon's
//! years, through a cinema print's optical track. The weavers play it. Every straw poked into the thatch
//! is a whistled note on the next swung eighth, chosen from the chord the guitar is on by where along the
//! nest it went (left low, right high): yours loud and in the middle, everyone else's an octave lower,
//! soft and thinned, off to their side, the colony's a quick high chip. The guitar chops the shuffle only as hard as the colony
//! has been building lately, the string bass walks root and fifth under it while the sun is up, and when
//! the colony goes in for the night the band rests: crickets, the wind. A tap whistles a grace note at
//! once; the pygmy falcon calls kik-kik as it goes out.
//!
//! Everything is made live here, on the audio thread, with no allocation: the strings' delay lines and
//! every voice are made in `synth()`.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::{optical, rest, settled, sine, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the simulation tells the sound.
#[derive(Clone, Copy, Debug)]
pub enum Hit {
    /// a straw woven: by whom (0 you, 1 someone else, 2 the colony), where along the nest (0..1), and
    /// where in the stereo picture
    Straw {
        who: u8,
        x: f32,
        pan: f32,
    },
    /// a finger's tap: your bird's call, at once
    Call {
        x: f32,
    },
    Falcon,
}

const MAX_HITS: usize = 48;

#[derive(Default)]
pub struct Shared {
    hits: Mutex<Vec<Hit>>,
    /// how light it is (0 night), how busy the colony, the heat (0..1)
    pub light: Ear,
    pub busy: Ear,
    pub heat: Ear,
    pub mute: Ear,
}

#[derive(Clone, Default)]
pub struct Sound(pub Arc<Shared>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut v) = self.0.hits.lock() {
            if v.len() < MAX_HITS {
                v.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Band::new(self.0.clone()))
    }
}

/// The tempo (beats a minute) and its swing (the offbeat's place in the beat).
const BPM: f32 = 112.0;
const SWING: f32 = 0.64;

/// The chords, a bar each, in G: I IV I V (SOURCES.md: I–IV–V–I and I–I–IV–V are kwela's commonest).
const CHORDS: [[i32; 4]; 4] = [
    [0, 4, 7, 12],
    [5, 9, 12, 17],
    [0, 4, 7, 12],
    [7, 11, 14, 17],
];
const ROOT: f32 = 98.0; // G2

fn hz(semis: i32) -> f32 {
    ROOT * 2f32.powf(semis as f32 / 12.0)
}

/// A guitar string: a delay line plucked with noise and let ring (Karplus and Strong's string).
struct String6 {
    buf: Box<[f32]>,
    len: usize,
    i: usize,
    damp: f32,
    /// samples until it sounds (a strum's spread)
    wait: u32,
    pluck: f32,
    bright: f32,
    /// its output's swell from a pluck (0..1), and how much it grows a sample: a thumb, not a click
    att: f32,
    ramp: f32,
}

const STRING_BUF: usize = 4096;

impl String6 {
    fn new() -> String6 {
        String6 {
            buf: vec![0.0; STRING_BUF].into_boxed_slice(),
            len: 100,
            i: 0,
            damp: 0.996,
            wait: u32::MAX,
            pluck: 0.0,
            bright: 0.5,
            att: 1.0,
            ramp: 1.0,
        }
    }
    fn tick(&mut self, n: &mut Noise) -> f32 {
        if self.wait != u32::MAX {
            if self.wait == 0 {
                let mut lp = 0.0;
                for k in 0..self.len {
                    lp += (n.white() - lp) * self.bright;
                    self.buf[k] = lp * self.pluck;
                }
                self.i = 0;
                self.wait = u32::MAX;
                self.att = 0.0;
            } else {
                self.wait -= 1;
            }
        }
        let a = self.buf[self.i];
        let j = (self.i + 1) % self.len;
        let b = self.buf[j];
        self.buf[self.i] = settled(rest((a + b) * 0.5 * self.damp));
        self.i = j;
        self.att = (self.att + self.ramp).min(1.0);
        a * self.att
    }
}

/// A whistled note: a tin whistle's near-pure tone and its breath, bent up into the note as the jive's
/// players do, a little vibrato once it's held.
#[derive(Default)]
struct Whistle {
    f: f32,
    target: f32,
    phase: f32,
    t: f32,
    len: f32,
    vel: f32,
    pan: f32,
    breath: Svf,
    on: bool,
    /// samples until it starts (to the swung eighth)
    wait: u32,
    /// how much breath chiffs at its start (yours and the taps'; none for anyone else's)
    chiff: f32,
    /// the envelope as heard, eased, so a note begun over another never clicks
    gain: f32,
}

impl Whistle {
    fn start(&mut self, f: f32, len: f32, vel: f32, pan: f32, bend: f32, wait: u32) {
        self.chiff = 1.0;
        self.target = f;
        self.f = f * 2f32.powf(-bend / 12.0);
        self.t = 0.0;
        self.len = len;
        self.vel = vel;
        self.pan = pan;
        self.on = true;
        self.wait = wait;
    }
    fn tick(&mut self, sr: f32, n: f32) -> f32 {
        if !self.on {
            return 0.0;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return 0.0;
        }
        self.t += 1.0 / sr;
        self.f += (self.target - self.f) * (1.0 - (-1.0 / (0.035 * sr)).exp());
        let vib = if self.t > 0.13 {
            1.0 + 0.012 * (TAU * 5.6 * self.t).sin() * ((self.t - 0.13) * 6.0).min(1.0)
        } else {
            1.0
        };
        self.phase = settled((self.phase + self.f * vib / sr).fract());
        let att = (self.t / 0.012).min(1.0);
        let rel = ((self.len + 0.07 - self.t) / 0.07).clamp(0.0, 1.0);
        let env = att * rel * (1.0 - 0.25 * (self.t / self.len.max(0.01)).min(1.0));
        if self.t > self.len + 0.08 {
            self.on = false;
        }
        let tone = sine(self.phase) + 0.07 * sine(self.phase * 2.0) + 0.02 * sine(self.phase * 3.0);
        let b = self.breath.tick(n, self.f, 0.25, sr).band;
        // the chiff at its start (breath at the note, not a click), breath under the note
        let chiff = b * 1.6 * self.chiff * (1.0 - self.t / 0.03).max(0.0);
        self.gain += (env * self.vel - self.gain) * (1.0 - (-1.0 / (0.002 * sr)).exp());
        (tone * 0.85 + b * 0.35 + chiff) * self.gain
    }
}

struct Band {
    shared: Arc<Shared>,
    taken: Vec<Hit>,
    rate: f32,
    /// samples since it began, and the beat (in beats) now
    beat: f64,
    strings: [String6; 6],
    bass: (f32, f32, f32, f32),
    /// the bass's level as heard, eased, so a new pluck never steps
    bass_gain: f32,
    whistles: [Whistle; 6],
    falcon: (u32, u32),
    noise: Noise,
    track: optical::Track,
    hp: [OnePole; 1],
    /// the slit's further blur: the print's highs fall away steeply above the track's top
    slit: [OnePole; 2],
    crack: f32,
    groove: f32,
    wind: Svf,
    last_eighth: i64,
    /// the eighth others' notes last went on, and how many went on it (two at most, however many weave)
    other_eighth: i64,
    other_n: u8,
    side_lp: OnePole,
    /// how many others are weaving lately (0..1), and the shaker they bring: its level, its swell, its band
    crowd: f32,
    shake: (f32, f32),
    shake_bp: Svf,
    /// the limiter's gain
    lim: f32,
}

impl Band {
    fn new(shared: Arc<Shared>) -> Band {
        sine(0.0);
        Band {
            shared,
            taken: Vec::with_capacity(MAX_HITS),
            rate: 48_000.0,
            beat: 0.0,
            strings: std::array::from_fn(|_| String6::new()),
            bass: (0.0, 0.0, 0.0, 0.0),
            bass_gain: 0.0,
            whistles: Default::default(),
            falcon: (0, 0),
            noise: Noise::new(0x7EA_C4E5),
            track: optical::Track::new(4800.0, 0.004),
            hp: [OnePole::default()],
            slit: [OnePole::default(); 2],
            crack: 0.0,
            groove: 0.4,
            wind: Svf::default(),
            last_eighth: -1,
            other_eighth: -1,
            other_n: 0,
            side_lp: OnePole::default(),
            crowd: 0.0,
            shake: (0.0, 0.0),
            shake_bp: Svf::default(),
            lim: 1.0,
        }
    }

    fn chord(&self) -> [i32; 4] {
        CHORDS[((self.beat / 4.0).floor() as i64).rem_euclid(4) as usize]
    }

    /// The whistle's note for a place along the nest: the chord's tones from D5 to D7, left to right.
    fn note(&self, x: f32) -> f32 {
        let c = self.chord();
        let mut tones = [0f32; 16];
        let mut n = 0;
        for o in 2..6 {
            for t in c.iter().take(3) {
                let f = hz(t + 12 * o);
                if (580.0..2400.0).contains(&f) && n < tones.len() {
                    tones[n] = f;
                    n += 1;
                }
            }
        }
        tones[..n].sort_unstable_by(|a, b| a.total_cmp(b));
        let i = ((x.clamp(0.0, 1.0) * n as f32) as usize).min(n.saturating_sub(1));
        if n == 0 {
            880.0
        } else {
            tones[i]
        }
    }

    /// Samples until the next swung eighth.
    fn to_eighth(&self) -> u32 {
        let b = self.beat.fract() as f32;
        let next = if b < SWING { SWING - b } else { 1.0 - b };
        (next * 60.0 / BPM * self.rate) as u32
    }

    fn take(&mut self) {
        match self.shared.hits.try_lock() {
            Ok(mut v) => self.taken.append(&mut v),
            Err(_) => return,
        }
        for i in 0..self.taken.len() {
            let h = self.taken[i];
            match h {
                Hit::Straw { who, x, pan } => self.straw(who, x, pan),
                Hit::Call { x } => {
                    let f = self.note(x) * 2.0;
                    self.whistles[4].start(f, 0.06, 0.32, 0.0, 3.0, 0);
                }
                Hit::Falcon => self.falcon = (4, 0),
            }
        }
        self.taken.clear();
    }

    /// A straw woven: a whistled note on the next swung eighth. Yours loud, bright and in the middle;
    /// everyone else's an octave down, soft, without the chiff, two an eighth at most, to their side; the
    /// colony's a quick high chip.
    fn straw(&mut self, who: u8, x: f32, pan: f32) {
        let f = self.note(x);
        let wait = self.to_eighth();
        let eighth = self.last_eighth + 1;
        let (slot, len, vel, bend, f) = match who {
            0 => (0, 0.32, 0.5, 1.8, f),
            1 => {
                self.crowd = (self.crowd + 0.06).min(1.0);
                // a whistle section: one other on an eighth, two when the nest is busy, each where its
                // straw went, so a crowd plays in thirds and sixths under yours, softly
                if self.other_eighth != eighth {
                    self.other_eighth = eighth;
                    self.other_n = 0;
                }
                if self.other_n >= 2 {
                    return;
                }
                self.other_n += 1;
                (usize::from(self.other_n), 0.26, 0.19, 0.8, f * 0.5)
            }
            _ => (3, 0.05, 0.05, 0.4, f * 2.0),
        };
        self.groove = (self.groove
            + match who {
                0 => 0.18,
                1 => 0.05,
                _ => 0.03,
            })
        .min(1.0);
        let w = &mut self.whistles[slot];
        w.start(f, len, vel, pan, bend, wait);
        if who != 0 {
            w.chiff = 0.0;
        }
    }

    fn strum(&mut self, all: bool, vel: f32) {
        let c = self.chord();
        let sr = self.rate;
        // the shape: the root low, the chord's tones above it
        let shape = [c[0], c[0] + 7, c[0] + 12, c[1] + 12, c[2] + 12, c[0] + 24];
        let from = if all { 0 } else { 3 };
        for (k, s) in shape.iter().enumerate().skip(from) {
            let f = hz(*s + 12);
            let st = &mut self.strings[k];
            st.len = ((sr / f) as usize).clamp(2, STRING_BUF - 1);
            st.wait = ((k - from) as f32 * 0.006 * sr) as u32;
            st.pluck = vel * (0.8 + 0.2 * self.noise.uniform());
            // a thumb's pluck, not a pick's: the noise that starts a string is dark
            st.bright = if all { 0.16 } else { 0.22 };
            // the upstroke's chop is damped by the hand at once
            st.damp = if all { 0.9985 } else { 0.985 };
            // the flesh of the thumb: each string swells in over a few milliseconds
            st.ramp = 1.0 / ((if all { 0.006 } else { 0.004 }) * sr);
        }
    }

    /// The beat's events: the strums and the bass.
    fn on_eighth(&mut self, e: i64) {
        let busy = self.shared.busy.get().clamp(0.0, 1.0);
        let light = self.shared.light.get().clamp(0.0, 1.0);
        let play = light.min(1.0) * (0.25 + 0.75 * self.groove.max(busy * 0.6));
        let beat = e.div_euclid(2) % 4;
        let off = e.rem_euclid(2) == 1;
        if play > 0.05 {
            if !off && (beat == 0 || beat == 2) {
                self.strum(true, 0.32 * play);
            } else if off {
                self.strum(false, 0.42 * play);
            }
        }
        // the crowd's shaker: on every eighth while others weave, the offbeat leaning, as soft as they are few
        if self.crowd > 0.05 && light > 0.1 {
            let v = self.crowd.min(1.0) * light * if off { 1.0 } else { 0.55 };
            self.shake = (self.shake.0, 0.028 * v);
        }
        if !off && (beat == 0 || beat == 2) && light > 0.1 {
            let c = self.chord();
            let s = if beat == 0 { c[0] } else { c[0] - 5 };
            self.bass = (hz(s), self.bass.1, 1.0, 0.55 * light.min(1.0));
        }
    }

    fn sample(&mut self) -> [f32; 2] {
        let sr = self.rate;
        let mut l = 0.0;
        let mut r = 0.0;
        // the guitar, a little left
        let mut g = 0.0;
        for k in 0..6 {
            g += self.strings[k].tick(&mut self.noise);
        }
        l += g * 0.4;
        r += g * 0.25;
        // the string bass, plucked, in the middle
        let (f, ph, env, vel) = self.bass;
        let ph = settled((ph + f / sr).fract());
        let env = rest(env * (-1.0 / (0.45 * sr)).exp());
        self.bass_gain += (env * vel - self.bass_gain) * (1.0 - (-1.0 / (0.005 * sr)).exp());
        let b = (sine(ph) + 0.3 * sine(ph * 2.0)) * self.bass_gain * 0.4;
        self.bass = (f, ph, env, vel);
        l += b;
        r += b;
        // the whistles
        for k in 0..self.whistles.len() {
            let n = self.noise.white();
            let w = &mut self.whistles[k];
            let p = w.pan;
            let y = w.tick(sr, n);
            l += y * (0.5 - 0.4 * p);
            r += y * (0.5 + 0.4 * p);
        }
        // the shaker: seeds in a gourd, a band of noise swelling in over 4 ms and gone in some 40
        let (lvl, want) = self.shake;
        let lvl = if want > 0.0 {
            let up = lvl + 1.0 / (0.004 * sr) * want;
            if up >= want {
                self.shake.1 = 0.0;
                want.max(lvl)
            } else {
                up
            }
        } else {
            rest(lvl * (-1.0 / (0.035 * sr)).exp())
        };
        self.shake.0 = lvl;
        if lvl > 0.0 {
            let n = self.noise.white();
            let y = self.shake_bp.tick(n, 3300.0, 1.4, sr).band * lvl;
            l += y * 0.35;
            r += y * 0.65;
        }
        // the falcon's kik-kik-kik, whistled high
        if self.falcon.0 > 0 {
            self.falcon.1 += 1;
            let t = self.falcon.1 as f32 / sr;
            if t > 0.16 {
                self.falcon = (self.falcon.0 - 1, 0);
                if self.falcon.0 > 0 {
                    let f = 2550.0 - 60.0 * (4 - self.falcon.0) as f32;
                    self.whistles[5].start(f, 0.05, 0.12, 0.6, 0.8, 0);
                }
            }
        }
        // the night: crickets and the wind
        let night = 1.0 - self.shared.light.get().clamp(0.0, 1.0);
        if night > 0.01 {
            let t = (self.beat * 60.0 / BPM as f64) as f32;
            let chirp =
                ((t * 2.1).fract() < 0.18) as u8 as f32 * ((t * 32.0).fract() < 0.5) as u8 as f32;
            let c = sine(t * 4300.0) * chirp * 0.018 * night;
            let n = self.noise.white();
            let w = self.wind.tick(n, 420.0, 1.2, sr).band * 0.05 * night;
            l += c * 0.7 + w;
            r += c * 0.4 + w;
        }
        [l, r]
    }

    fn track(&mut self, x: [f32; 2]) -> [f32; 2] {
        let sr = self.rate;
        let n = self.noise.white();
        self.crack = rest(self.crack * 0.92);
        if n > 0.99996 {
            self.crack = 0.03;
        }
        let m = 0.5 * (x[0] + x[1]);
        let side = 0.5 * (x[0] - x[1]);
        // the print's track: mono in the hall, a narrow band; the stereo is the hall's, kept a little
        let y = self.track.tick(m + self.crack * n.signum(), sr);
        let y = y - self.hp[0].low(y, 70.0, sr);
        let y = self.slit[0].low(y, 5200.0, sr);
        let y = self.slit[1].low(y, 5200.0, sr);
        // the side through the same narrow band as the track, so nothing panned is brighter than the print
        let s = self.side_lp.low(side * 0.35, 3800.0, sr);
        [soft(y + s), soft(y - s)]
    }
}

impl Synth for Band {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if rate.is_finite() && rate > 1000.0 {
            self.rate = rate as f32;
        }
        let gain = if self.shared.mute.get() > 0.5 {
            0.0
        } else {
            1.0
        };
        let gain = gain * 1.95;
        self.take();
        let frames = out.len() / channels.max(1);
        let per = (BPM / 60.0 / self.rate) as f64;
        for f in 0..frames {
            self.beat += per;
            let eighth =
                (self.beat.floor() as i64) * 2 + i64::from(self.beat.fract() as f32 >= SWING);
            if eighth != self.last_eighth {
                self.last_eighth = eighth;
                self.on_eighth(eighth);
            }
            self.groove = rest(self.groove * (1.0 - 1.0 / (7.0 * self.rate)));
            self.crowd = rest(self.crowd * (1.0 - 1.0 / (9.0 * self.rate)));
            let s = self.sample();
            let o = self.track([s[0] * gain, s[1] * gain]);
            // a peak limiter at −1 dBFS: down at once, back up over a fifth of a second
            let peak = o[0].abs().max(o[1].abs());
            let want = if peak > 0.88 { 0.88 / peak } else { 1.0 };
            self.lim = if want < self.lim {
                want
            } else {
                self.lim + (want - self.lim) * (1.0 / (0.2 * self.rate))
            };
            let o = [o[0] * self.lim, o[1] * self.lim];
            let frame = &mut out[f * channels..(f + 1) * channels];
            toy_kit::voice::put(frame, o[0], o[1]);
        }
        if self.beat > 1.0e6 {
            // (a whole number of the progression's sixteen beats)
            self.beat -= 1.0e6;
        }
    }
}
