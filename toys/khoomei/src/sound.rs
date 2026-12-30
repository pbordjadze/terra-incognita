//! The sound: two throat singers, each a glottal source through a five-formant tract (`tract.rs`), the
//! steppe's wind, and the whole of it mono on a 1930s sound film's variable-area track (`track.rs`), read
//! back as a projector reads it.
//!
//! The sim writes what each singer's folds and mouth are doing into `Ear`s (no lock); the audio thread
//! glides to them, so a finger's touch is in the very next block. Kargyraa is the false folds closing on
//! every other cycle of the true ones (Lindestad et al., cited by Bergevin et al.): every second pulse
//! weaker and a little late, which puts an undertone an octave below the drone and its harmonics
//! between the drone's.

use crate::track::{Scope, Track};
use crate::tract::{self, Glottis, Mouth, Rules};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use toy_kit::voice::{rest, Ear, Glide, Noise, Pink};
use toy_kit::Synth;

/// What the sim tells one singer's voice.
#[derive(Default)]
pub struct VoiceEars {
    /// how loud the voice is (0 silent)
    pub amp: Ear,
    /// the drone's pitch (Hz)
    pub f0: Ear,
    pub focus: Ear,
    pub sharp: Ear,
    pub karg: Ear,
    /// the level that brings this mouth to the film's standard loudness
    pub gain: Ear,
    /// breath alone: an inhale between phrases (0..1)
    pub breath: Ear,
}

#[derive(Default)]
pub struct Ears {
    pub v: [VoiceEars; 2],
    pub wind: Ear,
    pub merge: AtomicBool,
    pub folds: AtomicBool,
    pub false_folds: AtomicBool,
}

impl Ears {
    pub fn rules(&self) -> Rules {
        Rules {
            merge: !self.merge.load(Ordering::Relaxed),
            folds: !self.folds.load(Ordering::Relaxed),
            false_folds: !self.false_folds.load(Ordering::Relaxed),
        }
    }
    /// The switches (stored as "off", so a default Ears has every rule on).
    pub fn set_rules(&self, r: Rules) {
        self.merge.store(!r.merge, Ordering::Relaxed);
        self.folds.store(!r.folds, Ordering::Relaxed);
        self.false_folds.store(!r.false_folds, Ordering::Relaxed);
    }
}

/// The samples between the filters' new coefficients.
const SUB: usize = 16;

#[derive(Default, Clone, Copy)]
struct Reson {
    k: [f32; 3],
    y: [f32; 2],
}

impl Reson {
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.k[0] * x + self.k[1] * self.y[0] + self.k[2] * self.y[1];
        self.y = [rest(y), self.y[0]];
        y
    }
}

/// One singer on the audio thread.
struct Voice {
    phase: f32,
    odd: bool,
    jitter: f32,
    amp: Glide,
    f0: Glide,
    focus: Glide,
    sharp: Glide,
    karg: Glide,
    gain: Glide,
    breath: Glide,
    voiced: Glide,
    res: [Reson; 5],
    sub: usize,
    noise: Noise,
    glottis: Glottis,
}

impl Voice {
    fn new(seed: u32) -> Voice {
        Voice {
            phase: 0.0,
            odd: false,
            jitter: 0.0,
            amp: Glide::default(),
            f0: Glide { v: tract::F0 },
            focus: Glide { v: 1300.0 },
            sharp: Glide::default(),
            karg: Glide::default(),
            gain: Glide::default(),
            breath: Glide::default(),
            voiced: Glide { v: 1.0 },
            res: [Reson::default(); 5],
            sub: 0,
            noise: Noise::new(seed),
            glottis: Glottis::of(Mouth::default()),
        }
    }

    /// Every few samples: the mouth's glides and the filters they give.
    fn steer(&mut self, e: &VoiceEars, rules: Rules, sr: f32) {
        // a tongue moves in about 20 ms: quick enough that a touch is heard at once, slow enough not to click
        let q = Glide::rate(0.018 / SUB as f32, sr);
        let focus = self.focus.to(e.focus.get().clamp(200.0, 3000.0), q);
        let sharp = self.sharp.to(e.sharp.get().clamp(0.0, 1.0), q);
        let k = if rules.false_folds { e.karg.get() } else { 0.0 };
        let karg = self
            .karg
            .to(k.clamp(0.0, 1.0), Glide::rate(0.12 / SUB as f32, sr));
        let m = Mouth { focus, sharp, karg };
        self.glottis = Glottis::of(m);
        let fm = tract::formants(m, rules);
        for (r, f) in self.res.iter_mut().zip(fm.iter()) {
            r.k = tract::coefs(f[0], f[1], sr);
        }
    }

    #[inline]
    fn tick(&mut self, e: &VoiceEars, rules: Rules, sr: f32, scope: Option<&Scope>) -> f32 {
        if self.sub == 0 {
            self.steer(e, rules, sr);
        }
        self.sub = (self.sub + 1) % SUB;
        let amp = self
            .amp
            .to(e.amp.get().clamp(0.0, 1.0), Glide::rate(0.012, sr));
        let breath = self
            .breath
            .to(e.breath.get().clamp(0.0, 1.0), Glide::rate(0.08, sr));
        if amp < 1e-5 && breath < 1e-5 && self.res[4].y[0] == 0.0 && self.res[0].y[0].abs() < 1e-7 {
            self.phase = 0.0;
            return 0.0;
        }
        let gain = self
            .gain
            .to(e.gain.get().clamp(0.0, 40.0), Glide::rate(0.03, sr));
        let voiced = self
            .voiced
            .to(if rules.folds { 1.0 } else { 0.0 }, Glide::rate(0.05, sr));
        let f0 = self
            .f0
            .to(e.f0.get().clamp(40.0, 400.0), Glide::rate(0.05, sr));
        let karg = self.karg.v;
        // every other cycle a little longer under the false folds
        let stretch = if self.odd {
            1.0 + 0.03 * karg
        } else {
            1.0 - 0.03 * karg
        };
        let dt = f0 * (1.0 + self.jitter) / (sr * stretch);
        let g = self.glottis;
        let shut = g.shut();
        let before = self.phase;
        self.phase += dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.odd = !self.odd;
            // the folds never quite repeat themselves: a fraction of a percent of jitter
            self.jitter = 0.003 * self.noise.white();
        }
        let mut src = tract::glottal(self.phase, g);
        // band-limit the closure's jump (a polyBLEP), so the high harmonics don't fold back down
        let step = tract::closure_step(g);
        let t = self.phase - shut;
        let t = if t < 0.0 { t + 1.0 } else { t };
        src += 0.5 * step * blep(t, dt);
        if before < shut && self.phase >= shut || (before > self.phase && self.phase >= shut) {
            if let Some(s) = scope {
                s.epoch();
            }
        }
        let weak = if self.odd { 1.0 - 0.55 * karg } else { 1.0 };
        let open = if self.phase < shut { 1.0 } else { 0.25 };
        let rough = 1.0 + karg * 0.35 * self.noise.white();
        let asp = self.noise.white() * (0.9 * open + 1.6 * (1.0 - voiced)) * step * 0.05;
        let x =
            (src * weak * rough * voiced + asp) * amp * gain + self.noise.white() * breath * 0.08;
        let mut y = x;
        for r in &mut self.res {
            y = r.run(y);
        }
        y
    }
}

/// The polyBLEP residual for a unit step at phase 0, `t` the phase since it (0..1), `dt` a sample's.
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    let dt = dt.clamp(1e-6, 0.5);
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

struct Wind {
    noise: Noise,
    pink: Pink,
    band: Reson,
    sway: f32,
    sub: usize,
}

impl Wind {
    fn tick(&mut self, level: f32, sr: f32) -> f32 {
        if self.sub == 0 {
            self.sway = (self.sway + SUB as f32 * 0.07 / sr).fract();
            let f = 420.0 + 180.0 * (std::f32::consts::TAU * self.sway).sin();
            self.band.k = tract::coefs(f, 260.0, sr);
        }
        self.sub = (self.sub + 1) % SUB;
        let n = self.pink.tick(self.noise.white());
        self.band.run(n) * level
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    voices: [Voice; 2],
    wind: Wind,
    wind_level: Glide,
    track: Track,
    scope: Arc<Scope>,
    rate: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>, scope: Arc<Scope>) -> Sound {
        let mut track = Track::new(scope.clone());
        track.prepare(48_000.0);
        Sound {
            ears,
            voices: [Voice::new(0x7135_A11E), Voice::new(0x5EC0_0D02)],
            wind: Wind {
                noise: Noise::new(0x57E9_9E00),
                pink: Pink::default(),
                band: Reson::default(),
                sway: 0.0,
                sub: 0,
            },
            wind_level: Glide::default(),
            track,
            scope,
            rate: 48_000.0,
        }
    }
}

impl Synth for Sound {
    fn prepare(&mut self, rate: f64) {
        self.rate = rate as f32;
        self.track.prepare(rate as f32);
    }

    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if (sr - self.rate).abs() > 1.0 {
            // a rate we weren't told of: take it (nothing here allocates)
            self.rate = sr;
            self.track.prepare(sr);
        }
        let rules = self.ears.rules();
        let ch = channels.max(1);
        let wl = self.ears.wind.get().clamp(0.0, 1.0) * 0.05;
        for frame in out.chunks_mut(ch) {
            let a = self.voices[0].tick(&self.ears.v[0], rules, sr, Some(&self.scope));
            let b = self.voices[1].tick(&self.ears.v[1], rules, sr, None);
            let w = self.wind_level.to(wl, Glide::rate(0.5, sr));
            let wind = self.wind.tick(w, sr);
            // the recordist's level: never past the track's full width; the second singer a little under
            // the first in the duet, as loud as him alone
            let duck = 1.0 - 0.2 * self.voices[0].amp.v.min(1.0);
            let mix = soft(a + b * duck + wind);
            let y = self.track.tick(mix * 0.92);
            for s in frame.iter_mut() {
                *s = y;
            }
        }
    }
}

/// A gentle limit at the top of the track (a cubic soft clip).
#[inline]
fn soft(x: f32) -> f32 {
    let x = x.clamp(-1.5, 1.5);
    x - x * x * x * (4.0 / 27.0)
}
