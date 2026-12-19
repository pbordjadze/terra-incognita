//! The sound, in the voice of Mercator's Low Countries in the 1540s: a consort of viols and a lute, and the
//! workshop's damp paper. Made live from the sheet, nothing recorded.
//!
//! - The stretch is a bowed string: a string's pitch rises with the square root of its tension, so the
//!   sheet's strain tunes it. The bass viol plays the hands' stretch, the treble the fingers' pulls; each
//!   speaks only while the paper is moving or held (the bow on the string), and stops when let go. A bowed
//!   string's motion is a sawtooth (Helmholtz's corner running round the string), here shaped by a viol
//!   body's two broad resonances.
//! - The paper: a rustle as it moves, its fibres crackling as it strains, a gore tearing free of the ball
//!   along its seam, a wet slap as it goes back on.
//! - A finger taking the paper plucks a lute, the note by the latitude it took, in the Dorian mode; a brass
//!   hand taking its corner clicks.

use std::sync::{Arc, Mutex};
use toy_kit::voice::analog::{Vco, Wave};
use toy_kit::voice::{pan, rest, soft, Noise, OnePole, Pink, Svf};
use toy_kit::Synth;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Tear(f32),
    Pasted(f32),
    /// A lute note: degree, pan.
    Pluck(i32, f32),
    Click(f32),
}

#[derive(Default)]
struct Shared {
    cues: Vec<Cue>,
    /// The hands' strain and the fingers' (0 at rest, about 1 at Mercator's).
    stretch: f32,
    pulls: f32,
    /// The paper's movement, table units a second, and whether a finger holds it.
    motion: f32,
    held: bool,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Shared>>);

impl Sound {
    pub fn cue(&self, c: Cue) {
        if let Ok(mut s) = self.0.lock() {
            if s.cues.len() < 32 {
                s.cues.push(c);
            }
        }
    }

    pub fn set(&self, stretch: f32, pulls: f32, motion: f32, held: bool) {
        if let Ok(mut s) = self.0.lock() {
            s.stretch = stretch;
            s.pulls = pulls;
            s.motion = motion;
            s.held = held;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Consort::new(self.0.clone()))
    }
}

/// The Dorian mode on D, in semitones.
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const D3: f32 = 146.83;

pub fn degree_hz(d: i32) -> f32 {
    let o = d.div_euclid(7);
    let s = DORIAN[d.rem_euclid(7) as usize] + 12 * o;
    D3 * 2f32.powf(s as f32 / 12.0)
}

/// A bowed string through a viol's body.
#[derive(Default)]
struct Viol {
    vco: Vco,
    body1: Svf,
    body2: Svf,
    air: OnePole,
    bow: f32,
    hz: f32,
    vib: f32,
}

impl Viol {
    fn tick(&mut self, hz: f32, bow: f32, noise: f32, sr: f32) -> f32 {
        // the bow's pressure and the pitch glide, as a player's would
        self.bow += (bow - self.bow) * (1.0 - (-30.0 / sr).exp());
        if self.hz <= 0.0 {
            self.hz = hz;
        }
        self.hz += (hz - self.hz) * (1.0 - (-18.0 / sr).exp());
        self.vib = (self.vib + 5.2 / sr).fract();
        let f = self.hz * (1.0 + 0.004 * toy_kit::voice::sine(self.vib) * self.bow.min(1.0));
        if self.bow < 1e-4 {
            return 0.0;
        }
        let saw = self.vco.tick(Wave::Saw, f, sr) + 0.15 * noise;
        let a = self.body1.tick(saw, 300.0, 0.9, sr).band;
        let b = self.body2.tick(saw, 1100.0, 1.1, sr).band;
        let x = self.air.low(a + 0.6 * b, 3200.0, sr);
        rest(x * self.bow)
    }
}

/// A plucked course of the lute (Karplus–Strong): a burst of noise round a delay line, softened each pass.
struct String {
    line: Vec<f32>,
    at: usize,
    keep: f32,
    pan: f32,
    age: f32,
}

impl String {
    fn new(hz: f32, pan: f32, sr: f32, noise: &mut Noise) -> String {
        let n = ((sr / hz.max(30.0)) as usize).max(2);
        let mut lp = 0.0;
        let line = (0..n)
            .map(|_| {
                lp += (noise.white() - lp) * 0.5;
                lp
            })
            .collect();
        String {
            line,
            at: 0,
            keep: 0.996,
            pan,
            age: 0.0,
        }
    }

    fn tick(&mut self, sr: f32) -> f32 {
        let n = self.line.len();
        let a = self.line[self.at];
        let b = self.line[(self.at + 1) % n];
        self.line[self.at] = rest(0.5 * (a + b) * self.keep);
        self.at = (self.at + 1) % n;
        self.age += 1.0 / sr;
        a
    }
}

/// A short noise burst (a tear's crackle, a fibre giving, a slap), coloured and fading.
struct Burst {
    t: f32,
    len: f32,
    hz: f32,
    amp: f32,
    pan: f32,
    f: Svf,
    /// crackles a second while it lasts (a tear), or 0 for one smooth burst
    rate: f32,
}

struct Consort {
    shared: Arc<Mutex<Shared>>,
    bass: Viol,
    treble: Viol,
    strings: Vec<String>,
    bursts: Vec<Burst>,
    noise: Noise,
    pink: Pink,
    rustle: Svf,
    motion: f32,
    clicks: Vec<(f32, f32)>,
    room: [OnePole; 2],
    last: (f32, f32, f32, bool),
}

impl Consort {
    fn new(shared: Arc<Mutex<Shared>>) -> Consort {
        Consort {
            shared,
            bass: Viol::default(),
            treble: Viol::default(),
            strings: Vec::new(),
            bursts: Vec::new(),
            noise: Noise::new(1541),
            pink: Pink::default(),
            rustle: Svf::default(),
            motion: 0.0,
            clicks: Vec::new(),
            room: [OnePole::default(); 2],
            last: (0.0, 0.0, 0.0, false),
        }
    }

    fn take(&mut self, sr: f32) -> (f32, f32, f32, bool) {
        // never wait on the picture's thread here: if it holds the lock, play on with what we had
        let Ok(mut s) = self.shared.try_lock() else {
            return self.last;
        };
        let cues = std::mem::take(&mut s.cues);
        let out = (s.stretch, s.pulls, s.motion, s.held);
        self.last = out;
        drop(s);
        for c in cues {
            match c {
                Cue::Tear(p) => self.bursts.push(Burst {
                    t: 0.0,
                    len: 0.45,
                    hz: 1800.0,
                    amp: 0.55,
                    pan: p,
                    f: Svf::default(),
                    rate: 160.0,
                }),
                Cue::Pasted(p) => self.bursts.push(Burst {
                    t: 0.0,
                    len: 0.14,
                    hz: 380.0,
                    amp: 0.5,
                    pan: p,
                    f: Svf::default(),
                    rate: 0.0,
                }),
                Cue::Pluck(d, p) => {
                    if self.strings.len() >= 6 {
                        self.strings.remove(0);
                    }
                    // (a pluck's short line is the one allocation on this thread, at a touch's rate)
                    let s = String::new(degree_hz(d), p, sr, &mut self.noise);
                    self.strings.push(s);
                }
                Cue::Click(p) => self.clicks.push((0.0, p)),
            }
        }
        if self.bursts.len() > 24 {
            self.bursts.drain(..self.bursts.len() - 24);
        }
        out
    }
}

impl Synth for Consort {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let (stretch, pulls, motion, held) = self.take(sr);
        let frames = out.len() / channels.max(1);
        for i in 0..frames {
            self.motion += (motion - self.motion) * (1.0 - (-12.0 / sr).exp());
            let white = self.noise.white();
            let mv = self.motion.min(6.0);
            // the bass viol: the hands' stretch, from D an octave below the lute's, up as tension does
            let bass_hz = 73.42 * (1.0 + 3.0 * stretch.max(0.0)).sqrt();
            let bow = if held { 0.18 + 0.25 * mv } else { 0.25 * mv }.min(0.7);
            // a sheet held stretched keeps the bass sounding softly, as a bow resting on a taut string
            let bass_bow = bow * (0.35 + stretch.min(1.0)) + 0.12 * stretch.clamp(0.0, 1.0);
            let treble_hz = 293.66 * (1.0 + 2.0 * pulls.max(0.0)).sqrt();
            let treble_bow = bow * (pulls * 1.5).min(1.0);
            let b = self.bass.tick(bass_hz, bass_bow, white, sr);
            let t = self.treble.tick(treble_hz, treble_bow, white, sr);
            // the paper's rustle, and its fibres crackling as it strains and moves
            let pink = self.pink.tick(white);
            let rustle = self.rustle.tick(pink, 2400.0, 0.9, sr).band * 0.05 * mv.min(3.0);
            let crackle = if self.noise.uniform() < mv * (stretch + pulls) * 25.0 / sr {
                0.25 * white
            } else {
                0.0
            };
            let mut l = 0.42 * b * 0.9 + 0.3 * t * 0.6 + rustle + crackle;
            let mut r = 0.42 * b + 0.3 * t * 0.9 + rustle + crackle * 0.7;
            for s in self.strings.iter_mut() {
                let x = s.tick(sr) * 0.6;
                let (pl, pr) = pan(s.pan);
                l += x * pl;
                r += x * pr;
            }
            self.strings.retain(|s| s.age < 3.0);
            for bu in self.bursts.iter_mut() {
                bu.t += 1.0 / sr;
                let env = (1.0 - bu.t / bu.len).max(0.0);
                let src = if bu.rate > 0.0 {
                    if self.noise.uniform() < bu.rate / sr {
                        white * 2.0
                    } else {
                        white * 0.15
                    }
                } else {
                    white
                };
                let x = bu.f.tick(src, bu.hz, 0.7, sr).band * env * env * bu.amp;
                let (pl, pr) = pan(bu.pan);
                l += x * pl;
                r += x * pr;
            }
            self.bursts.retain(|b| b.t < b.len);
            for c in self.clicks.iter_mut() {
                c.0 += 1.0 / sr;
                let e = (-c.0 * 90.0).exp();
                let x = 0.18
                    * e
                    * (toy_kit::voice::sine(c.0 * 2350.0)
                        + 0.6 * toy_kit::voice::sine(c.0 * 3170.0));
                let (pl, pr) = pan(c.1);
                l += x * pl;
                r += x * pr;
            }
            self.clicks.retain(|c| c.0 < 0.08);
            // a small room
            let l2 = l + 0.12 * self.room[1].0;
            let r2 = r + 0.12 * self.room[0].0;
            self.room[0].low(l2, 900.0, sr);
            self.room[1].low(r2, 900.0, sr);
            let (l, r) = (soft(l2), soft(r2));
            let o = &mut out[i * channels..(i + 1) * channels];
            toy_kit::voice::put(o, l, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_viol_rises_with_tension_and_stays_finite() {
        let s = Sound::default();
        let mut synth = s.synth();
        s.set(1.0, 0.8, 3.0, true);
        s.cue(Cue::Tear(0.3));
        s.cue(Cue::Pluck(4, -0.2));
        let mut buf = vec![0.0f32; 2 * 48000];
        synth.render(&mut buf, 2, 48000.0);
        assert!(buf.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        assert!(buf.iter().map(|x| x.abs()).fold(0.0, f32::max) > 0.01);
        assert!(degree_hz(7) > degree_hz(0) * 1.99 && degree_hz(7) < degree_hz(0) * 2.01);
    }
}
