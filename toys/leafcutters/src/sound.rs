//! The sound, as the Shanghai studio scored its paper-cut films: *Pigsy Eats Watermelon*'s music took the
//! style of Chinese opera, and its sound effects were played on opera percussion. Here the sim plays the
//! ensemble: every mandible closing on a leaf is a woodblock's tock (a cutting ant really does
//! stridulate in time with its jaws), a piece coming free the clappers (paiban), a leaf let fall the
//! small gong (xiaoluo, whose pitch jumps up as it rings), a trail wiped the cymbals and the big gong
//! (daluo, whose pitch falls), ants lost the drum's roll (bangu), the trail found again two strokes of
//! the small gong, a leaf all carried off a suona's flourish, and a phorid's dive its whine; a minim's
//! snap is a dry stroke on the drum. Under it, the patter of feet and the optical track's hiss.
//! Mono, through the band an optical track of the 1950s carried (about 90 Hz to 6 kHz). All
//! synthesised: struck modes, filtered noise, an additive reed.

use std::sync::{Arc, Mutex};
use toy_kit::voice::rest;
use toy_kit::Synth;

/// One stroke on the ensemble.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// The woodblock (a cut): `high` for a small ant's.
    Wood { high: bool, vel: f32 },
    /// The clappers (a piece came free).
    Clap,
    /// The small gong (a leaf let fall, or landing).
    SmallGong { vel: f32 },
    /// Cymbals and the big gong (the trail wiped).
    Crash,
    /// Two strokes of the small gong (found again).
    Found,
    /// The suona's flourish (a leaf all carried home).
    Suona,
    /// The drum, dry (a minim's snap) or dull (a fly's strike).
    Drum { dry: bool },
}

/// What the sim says each frame.
#[derive(Clone, Default)]
pub struct Mix {
    pub hits: Vec<Hit>,
    /// The nearest fly's dive (0..1).
    pub whine: f32,
    /// Ants lost and casting about.
    pub lost: f32,
    /// Ants walking.
    pub walking: f32,
}

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Mix>>);

impl Sound {
    /// Adds this frame's strokes (kept to a few dozen if the audio thread falls behind) and levels.
    pub fn send(&self, hits: &[Hit], whine: f32, lost: f32, walking: f32) {
        if let Ok(mut m) = self.0.lock() {
            for &h in hits {
                if m.hits.len() < 48 {
                    m.hits.push(h);
                }
            }
            m.whine = whine;
            m.lost = lost;
            m.walking = walking;
        }
    }

    pub fn synth(&self) -> Box<dyn Synth> {
        Box::new(Ensemble {
            mix: self.0.clone(),
            inbox: Vec::with_capacity(48),
            voices: Vec::with_capacity(VOICES),
            reed: None,
            seed: 0x0c0f_fee1,
            whine: 0.0,
            whine_ph: [0.0; 2],
            lost: 0.0,
            walking: 0.0,
            roll_owed: 0.0,
            feet_owed: 0.0,
            hp: 0.0,
            hp_in: 0.0,
            lp: [0.0; 2],
            hiss: [0.0; 2],
            crackle: 0.0,
            t: 0.0,
            wood_slot: -1,
        })
    }
}

const VOICES: usize = 40;
/// An eighth note of the cutters' beat, seconds (about 132 beats a minute, an opera's quick time).
const BEAT: f64 = 0.227;

/// A struck thing: its modes (frequency, decay seconds, amplitude), a glide of pitch (gongs), and a
/// noise part (bandpass centre, its width, decay, amplitude).
#[derive(Clone, Copy)]
struct Voice {
    modes: [[f32; 3]; 6],
    n: usize,
    phase: [f32; 6],
    glide: f32,
    glide_tau: f32,
    noise: [f32; 4],
    bp: [f32; 2],
    t: f32,
    delay: f32,
    gain: f32,
}

impl Voice {
    fn new(modes: &[[f32; 3]], glide: f32, glide_tau: f32, noise: [f32; 4], gain: f32) -> Voice {
        let mut m = [[0.0; 3]; 6];
        for (d, s) in m.iter_mut().zip(modes) {
            *d = *s;
        }
        Voice {
            modes: m,
            n: modes.len().min(6),
            phase: [0.0; 6],
            glide,
            glide_tau,
            noise,
            bp: [0.0; 2],
            t: 0.0,
            delay: 0.0,
            gain,
        }
    }

    fn after(mut self, s: f32) -> Voice {
        self.delay = s;
        self
    }

    /// How long it still sounds.
    fn left(&self) -> f32 {
        self.delay + self.longest() * Self::LIFE - self.t
    }

    /// The longest decay among its modes and its noise, in seconds.
    fn longest(&self) -> f32 {
        self.modes[..self.n]
            .iter()
            .map(|m| m[1])
            .fold(self.noise[2], f32::max)
    }

    /// A voice sounds for this many of its longest decays, faded out over the last one: by then a
    /// gong's tail is under the print's hiss, and a ringing nobody hears costs the audio thread nothing.
    const LIFE: f32 = 4.0;

    fn sample(&mut self, dt: f32, white: f32) -> f32 {
        if self.delay > 0.0 {
            self.delay -= dt;
            return 0.0;
        }
        self.t += dt;
        // (the glide's settling, once settled, held at its end rather than taken into subnormal numbers)
        let u = self.t / self.glide_tau.max(1e-3);
        let g = 1.0 + self.glide * if u > 40.0 { 1.0 } else { 1.0 - (-u).exp() };
        let mut out = 0.0;
        for k in 0..self.n {
            let [f, d, a] = self.modes[k];
            self.phase[k] = (self.phase[k] + f * g * dt).fract();
            // (a mode rung out is left alone: its envelope would sink into subnormal numbers)
            let env = (-self.t / d).exp();
            if env > 1e-6 {
                out += (self.phase[k] * std::f32::consts::TAU).sin() * a * env;
            }
        }
        let [fc, q, nd, na] = self.noise;
        if na > 0.0 {
            // a two-pole bandpass over white noise (a state-variable filter)
            let f = 2.0 * (std::f32::consts::PI * fc * dt).sin();
            let hp = white - self.bp[1] - q * self.bp[0];
            self.bp[0] = rest(self.bp[0] + f * hp);
            self.bp[1] = rest(self.bp[1] + f * self.bp[0]);
            let env = (-self.t / nd).exp();
            if env > 1e-6 {
                out += self.bp[0] * na * env;
            }
        }
        let d = self.longest();
        let fade = ((Self::LIFE * d - self.t) / d.max(1e-4)).clamp(0.0, 1.0);
        out * self.gain * fade
    }
}

/// A formant's bell curve at `f`, zero far from its centre (where `exp` would give subnormal numbers).
fn bump(f: f32, centre: f32, width: f32) -> f32 {
    let x = ((f - centre) / width).powi(2);
    if x > 40.0 {
        0.0
    } else {
        (-x).exp()
    }
}

/// The suona: an additive double reed, nasal and bright, sliding between the notes of a flourish.
struct Reed {
    notes: [f32; 7],
    t: f32,
    phase: f32,
}

impl Reed {
    const NOTE_S: f32 = 0.17;

    fn sample(&mut self, dt: f32) -> Option<f32> {
        self.t += dt;
        let k = (self.t / Self::NOTE_S) as usize;
        if k >= self.notes.len() + 2 {
            return None;
        }
        let i = k.min(self.notes.len() - 1);
        let u = (self.t / Self::NOTE_S).fract();
        let prev = self.notes[i.saturating_sub(1)];
        // a quick slide into each note, then a wide vibrato on the last
        let f0 = prev + (self.notes[i] - prev) * (u * 5.0).min(1.0);
        let vib = if k >= self.notes.len() - 1 {
            0.03 * (self.t * 38.0).sin()
        } else {
            0.006 * (self.t * 40.0).sin()
        };
        let f = f0 * (1.0 + vib);
        self.phase = (self.phase + f * dt).fract();
        let mut s = 0.0;
        for h in 1..14 {
            let fh = f * h as f32;
            // the reed's formants near 1.3 and 2.8 kHz
            let fm = bump(fh, 1300.0, 700.0) + 0.6 * bump(fh, 2800.0, 900.0);
            let a = (0.35 / h as f32 + fm * 0.5) * if fh < 9000.0 { 1.0 } else { 0.0 };
            s += (self.phase * h as f32 * std::f32::consts::TAU).sin() * a;
        }
        let total = self.notes.len() as f32 * Self::NOTE_S;
        let env = (self.t / 0.03).min(1.0)
            * (1.0 - ((self.t - total) / (2.0 * Self::NOTE_S)).clamp(0.0, 1.0));
        Some(s * env * 0.16)
    }
}

struct Ensemble {
    mix: Arc<Mutex<Mix>>,
    /// the hits taken from the mix, swapped with it so neither side allocates on the audio thread
    inbox: Vec<Hit>,
    voices: Vec<Voice>,
    reed: Option<Reed>,
    seed: u32,
    whine: f32,
    whine_ph: [f32; 2],
    lost: f32,
    walking: f32,
    roll_owed: f32,
    feet_owed: f32,
    hp: f32,
    hp_in: f32,
    lp: [f32; 2],
    hiss: [f32; 2],
    crackle: f32,
    /// Seconds since the track began, in f64 so it keeps counting all night.
    t: f64,
    /// The beat's slot the last woodblock stroke went in.
    wood_slot: i64,
}

impl Ensemble {
    fn white(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn add(&mut self, v: Voice) {
        if self.voices.len() >= VOICES {
            // the one nearest its end makes way
            if let Some((k, _)) = self
                .voices
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.left().total_cmp(&b.1.left()))
            {
                self.voices.swap_remove(k);
            }
        }
        self.voices.push(v);
    }

    /// The muyu on the cutters' beat.
    fn wood(&mut self, high: bool, vel: f32, r: f32) {
        // the muyu: a hollow block, two modes, gone in a breath
        // on the beat: the next free eighth note, one stroke a slot, the rest let go
        let now = (self.t / BEAT).ceil() as i64;
        let slot = now.max(self.wood_slot + 1);
        if slot > now + 1 {
            return;
        }
        self.wood_slot = slot;
        let accent = slot % 4 == 0;
        let f = if high && !accent { 1720.0 } else { 1180.0 } * (1.0 + r * 0.04);
        let v = Voice::new(
            &[[f, 0.035, 1.0], [f * 2.43, 0.016, 0.35]],
            0.0,
            1.0,
            [f * 1.5, 1.2, 0.004, 0.6],
            0.13 * vel * if accent { 1.4 } else { 0.85 },
        );
        self.add(v.after((slot as f64 * BEAT - self.t).max(0.0) as f32));
    }

    /// The naobo's crash and the daluo's falling boom.
    fn crash(&mut self) {
        // the naobo's crash and the daluo's falling boom together
        let c = Voice::new(
            &[
                [3150.0, 0.6, 0.25],
                [4370.0, 0.45, 0.2],
                [5610.0, 0.35, 0.15],
            ],
            0.0,
            1.0,
            [5200.0, 1.6, 0.7, 1.4],
            0.15,
        );
        let f = 172.0;
        let g = [
            [f, 2.2, 1.0],
            [f * 1.52, 1.5, 0.6],
            [f * 2.26, 1.0, 0.4],
            [f * 3.08, 0.7, 0.25],
            [f * 4.15, 0.45, 0.15],
        ];
        self.add(c);
        self.add(Voice::new(&g, -0.13, 0.45, [900.0, 1.2, 0.08, 0.5], 0.26));
    }

    fn strike(&mut self, h: Hit) {
        let r = self.white();
        match h {
            Hit::Wood { high, vel } => self.wood(high, vel, r),
            Hit::Clap => {
                // the paiban: hardwood slabs clapped, twice quickly
                let v = Voice::new(
                    &[[2400.0, 0.012, 0.3]],
                    0.0,
                    1.0,
                    [2300.0, 0.7, 0.014, 2.2],
                    0.30,
                );
                self.add(v);
                self.add(v.after(0.028));
            }
            Hit::SmallGong { vel } => {
                // the xiaoluo: its pitch jumps up as it rings
                let f = 640.0 * (1.0 + r * 0.02);
                let m = [
                    [f, 0.9, 1.0],
                    [f * 1.48, 0.55, 0.5],
                    [f * 2.09, 0.38, 0.35],
                    [f * 2.71, 0.25, 0.22],
                    [f * 3.43, 0.16, 0.15],
                ];
                self.add(Voice::new(
                    &m,
                    0.16,
                    0.10,
                    [3200.0, 1.0, 0.05, 0.3],
                    0.28 * vel,
                ));
            }
            Hit::Crash => self.crash(),
            Hit::Found => {
                let f = 700.0;
                let m = [
                    [f, 0.7, 1.0],
                    [f * 1.48, 0.45, 0.5],
                    [f * 2.09, 0.3, 0.3],
                    [f * 2.71, 0.2, 0.2],
                ];
                let v = Voice::new(&m, 0.16, 0.10, [3200.0, 1.0, 0.04, 0.3], 0.22);
                self.add(v);
                self.add(v.after(0.21));
            }
            Hit::Suona => {
                // a rising flourish in the gong-shang-jue-zhi-yu pentatonic, ending on a shake
                let d = 587.3;
                let notes = [
                    d,
                    d * 9.0 / 8.0,
                    d * 5.0 / 4.0,
                    d * 3.0 / 2.0,
                    d * 5.0 / 3.0,
                    d * 2.0,
                    d * 2.0,
                ];
                self.reed = Some(Reed {
                    notes,
                    t: 0.0,
                    phase: 0.0,
                });
            }
            Hit::Drum { dry } => {
                // the bangu: a high, dry crack (or a dull one, struck off-centre)
                let f = if dry { 980.0 } else { 520.0 };
                let m = [[f, 0.05, 1.0], [f * 1.59, 0.03, 0.5], [f * 2.31, 0.02, 0.3]];
                self.add(Voice::new(
                    &m,
                    0.0,
                    1.0,
                    [3000.0, 1.0, 0.008, 1.0],
                    if dry { 0.15 } else { 0.13 },
                ));
            }
        }
    }

    /// The beds: the drum's roll while ants are lost, the feet's patter, the fly's whine, the track's hiss.
    fn beds(&mut self, dt: f32) -> f32 {
        // the roll: soft quick strokes, more of them the more are lost
        self.roll_owed += dt * (self.lost.min(12.0) * 1.6);
        if self.roll_owed >= 1.0 {
            self.roll_owed -= 1.0;
            let r = self.white();
            let f = 900.0 * (1.0 + r * 0.05);
            let m = [[f, 0.03, 1.0], [f * 1.59, 0.02, 0.4]];
            self.add(Voice::new(&m, 0.0, 1.0, [3000.0, 1.0, 0.004, 0.6], 0.07));
        }
        // the feet: tiny brushed ticks
        self.feet_owed += dt * self.walking.min(90.0) * 0.6;
        if self.feet_owed >= 1.0 {
            self.feet_owed -= 1.0;
            let r = self.white();
            self.add(Voice::new(
                &[],
                0.0,
                1.0,
                [5200.0 + r * 1500.0, 1.4, 0.003, 0.5],
                0.05,
            ));
        }
        // the phorid: a thin buzzing whine, rising as it dives
        // (sounded every sample, even silent between dives, so the audio thread's cost doesn't
        // follow the flies)
        let w = if self.whine > 0.01 { self.whine } else { 0.0 };
        let mut out = 0.0;
        {
            let f = 610.0
                * (1.0 + 0.35 * w)
                * (1.0 + 0.02 * ((self.t * 31.0) % std::f64::consts::TAU).sin() as f32);
            self.whine_ph[0] = (self.whine_ph[0] + f * dt).fract();
            self.whine_ph[1] = (self.whine_ph[1] + 190.0 * dt).fract();
            let buzz = 0.6 + 0.4 * (self.whine_ph[1] * std::f32::consts::TAU).sin();
            let p = self.whine_ph[0] * std::f32::consts::TAU;
            out += (p.sin() + 0.5 * (2.0 * p).sin() + 0.3 * (3.0 * p).sin()) * buzz * w * 0.05;
        }
        // the optical track's hiss and an occasional crackle of the print
        let n = self.white();
        self.hiss[0] = rest(self.hiss[0] + (n - self.hiss[0]) * 0.35);
        out += self.hiss[0] * 0.0035;
        self.crackle = rest(self.crackle * 0.9);
        if self.white() > 0.99985 {
            self.crackle = self.white() * 0.08;
        }
        out + self.crackle
    }
}

impl Synth for Ensemble {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        // never wait on the sim's thread here: a busy lock leaves the hits for the next block
        if let Ok(mut m) = self.mix.try_lock() {
            self.whine = rest(self.whine + (m.whine - self.whine) * 0.5);
            self.lost = m.lost;
            self.walking = m.walking;
            std::mem::swap(&mut m.hits, &mut self.inbox);
        }
        let mut hits = std::mem::take(&mut self.inbox);
        for h in hits.drain(..) {
            self.strike(h);
        }
        self.inbox = hits;
        let dt = 1.0 / rate.max(1.0) as f32;
        let ch = channels.max(1);
        // the band an optical track carries: one-pole highpass at ~90 Hz, two-pole lowpass at ~6 kHz
        let a_hp = 1.0 / (1.0 + std::f32::consts::TAU * 90.0 * dt);
        let a_lp = 1.0 - (-std::f32::consts::TAU * 6000.0 * dt).exp();
        for frame in out.chunks_mut(ch) {
            self.t += dt as f64;
            let mut s = self.beds(dt);
            let mut k = 0;
            while k < self.voices.len() {
                let white = self.white();
                s += self.voices[k].sample(dt, white);
                if self.voices[k].left() <= 0.0 {
                    self.voices.swap_remove(k);
                } else {
                    k += 1;
                }
            }
            if let Some(r) = self.reed.as_mut() {
                match r.sample(dt) {
                    Some(v) => s += v,
                    None => self.reed = None,
                }
            }
            self.hp = rest(a_hp * (self.hp + s - self.hp_in));
            self.hp_in = s;
            self.lp[0] = rest(self.lp[0] + (self.hp - self.lp[0]) * a_lp);
            self.lp[1] = rest(self.lp[1] + (self.lp[0] - self.lp[1]) * a_lp);
            // the track's gentle saturation
            let y = (self.lp[1] * 2.6).tanh() * 0.8;
            for c in frame.iter_mut() {
                *c = y;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stroke_sounds_and_ends() {
        let s = Sound::default();
        let mut synth = s.synth();
        let all = [
            Hit::Wood {
                high: true,
                vel: 1.0,
            },
            Hit::Clap,
            Hit::SmallGong { vel: 1.0 },
            Hit::Crash,
            Hit::Found,
            Hit::Suona,
            Hit::Drum { dry: true },
        ];
        for h in all {
            s.send(&[h], 0.0, 0.0, 0.0);
            let mut buf = vec![0.0; 4800 * 2];
            synth.render(&mut buf, 2, 48000.0);
            let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.01, "{h:?} silent");
            assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        }
        // and then it falls quiet again
        let mut buf = vec![0.0; 48000 * 2 * 8];
        synth.render(&mut buf, 2, 48000.0);
        let tail = buf[buf.len() - 4800..]
            .iter()
            .fold(0.0f32, |m, v| m.max(v.abs()));
        // only the hiss and a crackle of the print are left
        assert!(tail < 0.18, "{tail}");
    }
}
