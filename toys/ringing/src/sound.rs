//! The sound: the eight bells themselves, made live from their partials, and the band's ropes, with the
//! conductor's calls played on a bassoon as Vernon Elliott scored Ivor the Engine for Smallfilms, all heard
//! through a 16 mm print's optical track (its narrow band, wow, hiss and soft limit).
//!
//! A church bell's sound is its partials: the hum two octaves below the nominal, the prime an octave below,
//! the tierce a minor third above the prime, the quint a fifth, the nominal, and the upper partials above it
//! (Hibbert). The ear hears the strike note about an octave below the nominal. At Boughton under Blean the
//! four bells of 1775 (Pack & Chapman, the 3rd to the 6th) and the tenor of 1886 (Warner) are old-style:
//! their hum sharp of two octaves down and their prime flat of an octave, so they sound older and sourer
//! than the 1979 and 2003 Whitechapel bells (the trebles and the 7th), tuned true-harmonic. Each partial
//! is a near pair that beats slowly, as a bell's do. A clapper's knock starts each blow.

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// The tenor's nominal (Dove's Guide: 752.0 Hz, F♯) and each bell's step above it in the scale of F♯ major.
pub const TENOR_NOMINAL: f32 = 752.0;
pub const STEPS: [f32; 8] = [12.0, 11.0, 9.0, 7.0, 5.0, 4.0, 2.0, 0.0];
/// Each bell's diameter (in), Dove's Guide.
pub const DIAMETER: [f32; 8] = [26.0, 26.75, 28.75, 30.75, 32.69, 33.75, 37.0, 41.38];
/// Old-style tuning (cast before true-harmonic tuning reached English founders): the 1775 and 1886 bells.
pub const OLD: [bool; 8] = [false, false, true, true, true, true, false, true];

#[derive(Clone, Copy, Debug)]
pub enum Hit {
    Bell {
        bell: usize,
        vel: f32,
        pan: f32,
    },
    /// a bell rung muffled (a leather pad on its clapper, as for a funeral): a lost touch's bells rung down
    Muffled {
        bell: usize,
        pan: f32,
    },
    /// a rope pulled: the sally's thump, the rope through its guide
    Pull {
        vel: f32,
        pan: f32,
    },
    /// a call on the bassoon
    Call(Phrase),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phrase {
    LookTo,
    Go,
    ThatsAll,
    Stand,
    /// a petal gilded: rounds, down the scale
    Gilded,
    /// the rose done
    Rose,
    /// a touch struck badly: the gold comes off
    Lost,
}

/// The phrases: (semitones above F♯2, beats). F♯2 is 92.5 Hz, low in the bassoon's voice.
fn notes(p: Phrase) -> &'static [(f32, f32)] {
    match p {
        // "Look to": the treble ringer's call, and its answer "treble's going, she's gone"
        Phrase::LookTo => &[
            (12.0, 0.7),
            (7.0, 0.7),
            (12.0, 0.45),
            (16.0, 0.45),
            (12.0, 1.3),
        ],
        Phrase::Go => &[(7.0, 0.5), (12.0, 1.2)],
        Phrase::ThatsAll => &[(16.0, 0.5), (12.0, 0.5), (7.0, 1.3)],
        Phrase::Stand => &[(7.0, 0.7), (0.0, 2.2)],
        Phrase::Gilded => &[
            (24.0, 0.5),
            (23.0, 0.5),
            (21.0, 0.5),
            (19.0, 0.5),
            (17.0, 0.5),
            (16.0, 0.5),
            (14.0, 0.5),
            (12.0, 1.4),
        ],
        Phrase::Rose => &[
            (12.0, 0.4),
            (16.0, 0.4),
            (19.0, 0.4),
            (24.0, 0.9),
            (19.0, 0.4),
            (24.0, 1.8),
        ],
        // low and slow, sagging down a minor scale to the bassoon's bottom: the melancholy end of a tune
        Phrase::Lost => &[
            (3.0, 0.9),
            (2.0, 0.9),
            (0.0, 0.9),
            (-2.0, 0.9),
            (-4.0, 0.9),
            (-5.0, 2.6),
        ],
    }
}

const MAX_HITS: usize = 96;

#[derive(Default)]
struct Shared {
    hits: Vec<Hit>,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() {
            if s.hits.capacity() < MAX_HITS {
                s.hits.reserve(MAX_HITS);
            }
            // a storm of fingers can't queue forever: the audio thread takes them every few ms
            if s.hits.len() < MAX_HITS {
                s.hits.push(h);
            }
        }
    }
    pub fn synth(&self) -> Box<dyn Synth> {
        if let Ok(mut s) = self.0.lock() {
            s.hits.reserve(MAX_HITS);
        }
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
        let w = TAU * freq.min(0.45 * rate) / rate;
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

const MAX_PARTS: usize = 18;
/// Notes sounding at most; past `KEEP`, the oldest is faded out (never cut: a cut clicks).
const MAX_NOTES: usize = 28;
const KEEP: usize = 18;
/// A blow's sound is let fade after this long (s).
const RING: f32 = 6.0;

struct Note {
    parts: [Partial; MAX_PARTS],
    len: usize,
    pan: f32,
    knock: f32,
    knock_bp: Biquad,
    age: f32,
    fade: f32,
    dying: bool,
}

/// A rope's sound: a burst of noise through a low wool thump and a rope-on-wood rub.
struct Rope {
    left: f32,
    vel: f32,
    pan: f32,
    lp: Biquad,
    bp: Biquad,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn bandpass(f: f32, q: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
        let al = w.sin() / (2.0 * q);
        let a0 = 1.0 + al;
        Biquad {
            b: [al / a0, 0.0, -al / a0],
            a: [-2.0 * w.cos() / a0, (1.0 - al) / a0],
            z: [0.0; 2],
        }
    }
    fn lowpass(f: f32, rate: f32) -> Biquad {
        let w = TAU * f.min(0.45 * rate) / rate;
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
        let w = TAU * f.min(0.45 * rate) / rate;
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

/// The bassoon: a reed's narrow pulse through the instrument's two formants, a little vibrato and breath.
struct Bassoon {
    phrase: Option<Phrase>,
    note: usize,
    left: f32,
    phase: f32,
    vib: f32,
    env: f32,
    f1: Biquad,
    f2: Biquad,
    lp: Biquad,
    hz: f32,
}

/// The 16 mm optical track: its band, its wow, its ground noise.
struct Track {
    hp: [Biquad; 2],
    lp: [Biquad; 2],
    delay: [[f32; 2]; 1024],
    write: usize,
    wow: f32,
    crackle: f32,
}

struct Voice {
    shared: Arc<Mutex<Shared>>,
    pending: Vec<Hit>,
    notes: Vec<Note>,
    ropes: Vec<Rope>,
    bassoon: Option<Bassoon>,
    track: Option<Track>,
    rate: f32,
    seed: u32,
}

/// One beat of the bassoon's phrases, in seconds.
const BEAT_S: f32 = 0.24;

impl Voice {
    fn new(shared: Arc<Mutex<Shared>>) -> Voice {
        Voice {
            shared,
            pending: Vec::with_capacity(MAX_HITS),
            notes: Vec::with_capacity(MAX_NOTES),
            ropes: Vec::with_capacity(12),
            bassoon: None,
            track: None,
            rate: 0.0,
            seed: 0x1775_BE11,
        }
    }

    fn build(&mut self, rate: f32) {
        self.rate = rate;
        self.notes.clear();
        self.ropes.clear();
        self.track = Some(Track {
            hp: [Biquad::highpass(90.0, rate); 2],
            lp: [Biquad::lowpass(6000.0, rate); 2],
            delay: [[0.0; 2]; 1024],
            write: 0,
            wow: 0.0,
            crackle: 0.0,
        });
        self.bassoon = Some(Bassoon {
            phrase: None,
            note: 0,
            left: 0.0,
            phase: 0.0,
            vib: 0.0,
            env: 0.0,
            f1: Biquad::bandpass(480.0, 2.2, rate),
            f2: Biquad::bandpass(1180.0, 3.0, rate),
            lp: Biquad::lowpass(2600.0, rate),
            hz: 92.5,
        });
    }

    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn bell(&mut self, b: usize, vel: f32, pan: f32, muffled: bool) {
        let rate = self.rate;
        let b = b.min(7);
        let nominal = TENOR_NOMINAL * 2f32.powf(STEPS[b] / 12.0);
        let size = DIAMETER[b] / DIAMETER[7];
        let old = OLD[b];
        let cents = |c: f32| 2f32.powf(c / 1200.0);
        // (ratio to the nominal, amplitude, decay s): hum, prime, tierce, quint, nominal, superquint,
        // octave nominal and two above
        let hum = 0.25 * if old { cents(160.0) } else { 1.0 };
        let prime = 0.5 * if old { cents(-140.0) } else { 1.0 };
        let table = [
            (hum, 0.42, 6.0),
            (prime, 0.36, 5.0),
            (0.5946, 0.4, 4.0),
            (0.749, 0.1, 2.4),
            (1.0, 0.55, 3.2),
            (1.5, 0.22, 1.5),
            (2.0, 0.15, 1.0),
            (2.52, 0.07, 0.6),
            (3.01, 0.04, 0.4),
        ];
        let mut parts = [Partial::default(); MAX_PARTS];
        let mut len = 0;
        let vel = vel.clamp(0.0, 1.2);
        for (k, &(r, a, tau)) in table.iter().enumerate() {
            // brighter when struck harder: the upper partials grow with the blow
            let a = a * if k >= 5 { vel } else { 1.0 } * vel * 0.23;
            // muffled: the leather kills the nominal and all above it, and the rest dies fast
            let a = if muffled && k >= 3 { a * 0.08 } else { a };
            let f = nominal * r;
            let tau = tau * (0.55 + 0.65 * size) * if muffled { 0.22 } else { 1.0 };
            // each partial a near pair, beating slowly
            let split = 0.4 + 0.9 * crate::cut::hash(b as f32, k as f32);
            for (i, df) in [-0.5 * split, 0.5 * split].iter().enumerate() {
                if len < MAX_PARTS {
                    let ph = self.noise() * 3.1;
                    parts[len] =
                        Partial::new(f + df, a * if i == 0 { 0.6 } else { 0.4 }, tau, rate, ph);
                    len += 1;
                }
            }
        }
        let knock_bp = if muffled {
            // the pad's thud, low
            Biquad::bandpass(nominal * 0.4, 1.2, rate)
        } else {
            Biquad::bandpass(nominal * 2.6, 2.0, rate)
        };
        self.push_note(Note {
            parts,
            len,
            pan,
            knock: if muffled { 0.35 } else { 0.12 * vel },
            knock_bp,
            age: 0.0,
            fade: 1.0,
            dying: false,
        });
    }

    fn push_note(&mut self, n: Note) {
        if self.notes.len() >= MAX_NOTES {
            let quiet = (0..self.notes.len())
                .min_by(|&a, &b| self.notes[a].fade.total_cmp(&self.notes[b].fade))
                .unwrap_or(0);
            self.notes.swap_remove(quiet);
        }
        if self.notes.len() >= KEEP {
            if let Some(o) = self
                .notes
                .iter_mut()
                .filter(|n| !n.dying)
                .max_by(|a, b| a.age.total_cmp(&b.age))
            {
                o.dying = true;
            }
        }
        self.notes.push(n);
    }

    fn take_hits(&mut self) {
        match self.shared.lock() {
            Ok(mut s) => self.pending.append(&mut s.hits),
            Err(_) => return,
        }
        for i in 0..self.pending.len() {
            match self.pending[i] {
                Hit::Bell { bell, vel, pan } => self.bell(bell, vel, pan, false),
                Hit::Muffled { bell, pan } => self.bell(bell, 0.9, pan, true),
                Hit::Pull { vel, pan } => {
                    if self.ropes.len() < 12 {
                        let rate = self.rate;
                        let f = 1100.0 + 300.0 * self.noise();
                        self.ropes.push(Rope {
                            left: 0.16,
                            vel: vel.min(1.0),
                            pan,
                            lp: Biquad::lowpass(260.0, rate),
                            bp: Biquad::bandpass(f, 1.6, rate),
                        });
                    }
                }
                Hit::Call(p) => {
                    if let Some(b) = self.bassoon.as_mut() {
                        b.phrase = Some(p);
                        b.note = 0;
                        b.left = notes(p)[0].1 * BEAT_S;
                    }
                }
            }
        }
        self.pending.clear();
    }

    fn rope(&mut self, dt: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        let mut i = 0;
        while i < self.ropes.len() {
            let n = self.noise();
            let r = &mut self.ropes[i];
            r.left -= dt;
            let t = 0.16 - r.left;
            // the thump at once, the rub through the guide a little after and longer
            let thump = (-t / 0.025).exp() * r.vel;
            let rub = (t / 0.03).min(1.0) * (-t / 0.07).exp() * r.vel * 0.25;
            let y = r.lp.run(n * thump) * 2.2 + r.bp.run(n * rub);
            out[0] += y * (0.5 - 0.35 * r.pan);
            out[1] += y * (0.5 + 0.35 * r.pan);
            if r.left < 0.0 {
                self.ropes.swap_remove(i);
            } else {
                i += 1;
            }
        }
        out
    }

    fn bassoon(&mut self, dt: f32) -> f32 {
        let breath = self.noise();
        let Some(b) = self.bassoon.as_mut() else {
            return 0.0;
        };
        let target = match b.phrase {
            Some(p) => {
                let ns = notes(p);
                b.left -= dt;
                if b.left <= 0.0 {
                    b.note += 1;
                    if b.note >= ns.len() {
                        b.phrase = None;
                    } else {
                        b.left = ns[b.note].1 * BEAT_S;
                    }
                }
                match b.phrase {
                    Some(_) if b.note < ns.len() => {
                        b.hz = 92.5 * 2f32.powf(ns[b.note].0 / 12.0);
                        // tongued: each note's start a breath quieter, then full
                        let into = ns[b.note].1 * BEAT_S - b.left;
                        if into < 0.03 {
                            0.4
                        } else if b.left < 0.04 {
                            0.5
                        } else {
                            1.0
                        }
                    }
                    _ => 0.0,
                }
            }
            None => 0.0,
        };
        b.env += (target - b.env) * (dt / 0.03).min(1.0);
        b.env = rest(b.env);
        if b.env < 1e-5 && b.phrase.is_none() {
            return 0.0;
        }
        b.vib = (b.vib + 5.2 * dt).fract();
        let hz = b.hz * (1.0 + 0.004 * (TAU * b.vib).sin());
        b.phase = (b.phase + hz * dt).fract();
        // a reed's narrow pulse, its mean taken out
        let pulse = if b.phase < 0.22 { 1.0 - 0.22 } else { -0.22 };
        let x = pulse + breath * 0.04;
        let y = b.f1.run(x) * 1.2 + b.f2.run(x) * 0.55 + b.lp.run(x) * 0.25;
        y * b.env * 0.32
    }

    fn track(&mut self, x: [f32; 2]) -> [f32; 2] {
        let rate = self.rate;
        let n = self.noise();
        let Some(tr) = self.track.as_mut() else {
            return x;
        };
        tr.wow += 0.55 / rate;
        if tr.wow > 1.0 {
            tr.wow -= 1.0;
        }
        let len = tr.delay.len();
        tr.delay[tr.write] = x;
        let lag = 200.0 + 50.0 * (TAU * tr.wow).sin();
        let pos = tr.write as f32 - lag;
        let i0 = pos.floor();
        let fr = pos - i0;
        let a = tr.delay[(i0 as isize).rem_euclid(len as isize) as usize];
        let b = tr.delay[((i0 as isize) + 1).rem_euclid(len as isize) as usize];
        tr.write = (tr.write + 1) % len;
        tr.crackle = rest(tr.crackle * 0.9);
        if n > 0.99985 {
            tr.crackle = 0.03;
        }
        let hiss = n * 0.003 + tr.crackle * n.signum();
        let mut out = [0.0; 2];
        for c in 0..2 {
            let s = a[c] + (b[c] - a[c]) * fr + hiss;
            let s = tr.lp[c].run(tr.hp[c].run(s));
            out[c] = s / (1.0 + s.abs());
        }
        out
    }
}

impl Synth for Voice {
    fn prepare(&mut self, rate: f64) {
        if (self.rate - rate as f32).abs() > 0.5 {
            self.build(rate as f32);
        }
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        if (self.rate - rate as f32).abs() > 0.5 || self.track.is_none() {
            self.build(rate as f32);
        }
        self.take_hits();
        let ch = channels.max(1);
        let frames = out.len() / ch;
        let dt = 1.0 / self.rate;
        for f in 0..frames {
            let mut l = 0.0;
            let mut r = 0.0;
            for k in 0..self.notes.len() {
                let kn = if self.notes[k].knock > 1e-5 {
                    self.noise()
                } else {
                    0.0
                };
                let note = &mut self.notes[k];
                let mut s: f32 = note.parts[..note.len].iter_mut().map(|p| p.tick()).sum();
                if note.knock > 1e-5 {
                    s += note.knock_bp.run(kn * note.knock);
                    note.knock = rest(note.knock * 0.993);
                }
                note.age += dt;
                if note.dying || note.age > RING {
                    note.fade = rest(note.fade * 0.9992);
                }
                s *= note.fade;
                l += s * (0.5 - 0.35 * note.pan);
                r += s * (0.5 + 0.35 * note.pan);
            }
            let rp = self.rope(dt);
            let bs = self.bassoon(dt);
            let o = self.track([l + rp[0] + bs, r + rp[1] + bs]);
            toy_kit::voice::put(&mut out[f * ch..(f + 1) * ch], o[0], o[1]);
        }
        self.notes.retain(|n| n.fade > 1e-4);
    }
}
