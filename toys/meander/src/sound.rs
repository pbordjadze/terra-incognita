//! Meander's sound, in its style's material: Leaf made *Sand, or Peter and the Wolf* (1969) by pushing
//! beach sand on a light box with her fingers, and nothing found says what the film's soundtrack was
//! (SOURCES.md). So the sound is the sand's and the fable's convention: the grains themselves hissing
//! and ticking on the glass as a finger pushes them, as many as it moves, and, as the fable gives each
//! of its characters an instrument, one voice for each thing here (never Prokofiev's tunes): the river
//! a reed, its every stretch under the finger a note rising, a touch a low one; a bend cut off into a
//! lake the horns, low, swelling and falling away, as the sand of the neck runs back into a pile.

use std::sync::Arc;
use toy_kit::voice::{sine, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// The reed's scale: G major pentatonic over G3, as semitones.
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];
const G3: f32 = 196.0;

fn step_hz(step: i32) -> f32 {
    let o = step.div_euclid(5);
    G3 * 2f32.powf(o as f32 + SCALE[step.rem_euclid(5) as usize] / 12.0)
}

/// What the sound hears.
#[derive(Default)]
pub struct Ears {
    /// sand a finger moves (0..1 of a hard push) and where (-1..1)
    pub sand: Ear,
    pub sand_pan: Ear,
    /// the river stretched under a finger: notes since the sound last looked, the last one's step, where
    pub stretches: Ear,
    pub stretch_step: Ear,
    pub stretch_pan: Ear,
    /// touches near the river since the sound last looked
    pub touches: Ear,
    /// bends cut off since the sound last looked, and the last one's place
    pub cuts: Ear,
    pub cut_pan: Ear,
    /// which of the five chords the last cut sounds
    pub cut_chord: Ear,
}

/// What the toy keeps for the sound: its ears, and the points the fingers pushed sand since the last
/// step and where the last was (-1..1).
#[derive(Default)]
pub struct Heard {
    pub ears: Arc<Ears>,
    pub moved: f64,
    pub pan: f32,
}

/// The reed: a square-ish wave (odd harmonics) through a gentle low-pass, breathing in and dying away.
#[derive(Default, Clone, Copy)]
struct Reed {
    ph: f32,
    hz: f32,
    amp: f32,
    t: f32,
    len: f32,
    pan: f32,
    lp: OnePole,
    live: bool,
}

impl Reed {
    fn tick(&mut self, sr: f32) -> f32 {
        if !self.live {
            return 0.0;
        }
        let dt = 1.0 / sr;
        self.ph = (self.ph + self.hz * dt).fract();
        // the clarinet's odd partials
        let w = sine(self.ph) + 0.33 * sine(self.ph * 3.0) + 0.15 * sine(self.ph * 5.0);
        let env = (self.t / 0.03).min(1.0) * (-self.t / self.len).exp();
        self.t += dt;
        if self.t > self.len * 8.0 {
            self.live = false;
            self.lp = OnePole::default();
            return 0.0;
        }
        self.lp.low(w, self.hz * 4.0, sr) * env * self.amp
    }
}

/// The horns: a few brass voices on one chord, a slow swell and a long fall, brighter as they swell.
#[derive(Default, Clone, Copy)]
struct Horns {
    ph: [f32; 3],
    hz: [f32; 3],
    amp: f32,
    t: f32,
    pan: f32,
    lp: OnePole,
    live: bool,
}

/// The cut's chords: three horns each, low (Hz).
const CHORDS: [[f32; 3]; 5] = [
    [98.0, 146.83, 196.0],
    [110.0, 164.81, 220.0],
    [130.81, 196.0, 261.63],
    [146.83, 220.0, 293.66],
    [98.0, 123.47, 146.83],
];

impl Horns {
    fn tick(&mut self, sr: f32) -> f32 {
        if !self.live {
            return 0.0;
        }
        let dt = 1.0 / sr;
        let swell = (self.t / 0.25).min(1.0);
        let env = swell * (-self.t / 2.5).exp();
        let mut s = 0.0;
        for (ph, hz) in self.ph.iter_mut().zip(self.hz) {
            *ph = (*ph + hz * dt).fract();
            // a brass-ish saw, its partials summed from the sine table (a few, so it never aliases)
            for k in 1..=6 {
                s += sine(*ph * k as f32) / k as f32;
            }
        }
        self.t += dt;
        if self.t > 14.0 {
            self.live = false;
            self.lp = OnePole::default();
            return 0.0;
        }
        self.lp.low(s / 3.0, 300.0 + 1200.0 * env, sr) * env * self.amp
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    /// the sand: how much is moving now, where, the next grain's wait, and the grains' ring
    sand: f32,
    sand_pan: f32,
    grain_wait: f32,
    grain: f32,
    grain_ring: Svf,
    hiss: Svf,
    hiss_live: bool,
    reeds: [Reed; 6],
    next_reed: usize,
    /// two sets of horns in turn, so a new cut never cuts off the last
    horns: [Horns; 2],
    next_horns: usize,
    /// the cut's sand running back: how long it still runs
    pile: f32,
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            noise: Noise::new(0x1969_5A4D),
            sand: 0.0,
            sand_pan: 0.0,
            grain_wait: 0.0,
            grain: 0.0,
            grain_ring: Svf::default(),
            hiss: Svf::default(),
            hiss_live: false,
            reeds: [Reed::default(); 6],
            next_reed: 0,
            horns: [Horns::default(); 2],
            next_horns: 0,
            pile: 0.0,
        }
    }

    fn reed(&mut self, hz: f32, amp: f32, len: f32, pan: f32) {
        // the quietest reed gives way (a silent one first), so a ringing note is never cut off
        let level = |r: &Reed| {
            if r.live {
                (-r.t / r.len).exp() * r.amp
            } else {
                -1.0
            }
        };
        self.next_reed = (0..self.reeds.len())
            .min_by(|&a, &b| level(&self.reeds[a]).total_cmp(&level(&self.reeds[b])))
            .unwrap_or(0);
        self.reeds[self.next_reed] = Reed {
            hz,
            amp,
            len,
            pan,
            live: true,
            ..Reed::default()
        };
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let dt = 1.0 / sr;
        let e = self.ears.clone();
        let sand = clean(e.sand.get()).clamp(0.0, 1.0);
        let sand_pan = clean(e.sand_pan.get()).clamp(-1.0, 1.0);
        if e.stretches.take() >= 1.0 {
            // (two octaves and a step at most: higher, the reed's upper partials would fold back down)
            let step = clean(e.stretch_step.get()).clamp(0.0, 14.0) as i32;
            let pan = clean(e.stretch_pan.get()).clamp(-1.0, 1.0);
            self.reed(step_hz(step + 5), 0.14, 0.18, pan);
        }
        if e.touches.take() >= 1.0 {
            self.reed(step_hz(0), 0.16, 0.45, 0.0);
        }
        if e.cuts.take() >= 1.0 {
            let k = clean(e.cut_chord.get()).max(0.0) as usize % CHORDS.len();
            self.next_horns = (self.next_horns + 1) % self.horns.len();
            self.horns[self.next_horns] = Horns {
                hz: CHORDS[k],
                amp: 0.3,
                pan: clean(e.cut_pan.get()).clamp(-1.0, 1.0),
                live: true,
                ..Horns::default()
            };
            self.pile = 0.9;
        }
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.sand += (sand - self.sand) * (dt / 0.06).min(1.0);
            if self.sand < 1e-5 && sand == 0.0 {
                self.sand = 0.0;
            }
            self.sand_pan += (sand_pan - self.sand_pan) * (dt / 0.05).min(1.0);
            // the grains: each a tick of sand on the glass, as many as the finger moves (and the neck's
            // sand running back into a pile after a cut)
            self.pile = (self.pile - dt).max(0.0);
            let moving = self.sand + self.pile * 0.6;
            let mut imp = 0.0;
            if moving > 0.0 {
                // a wait drawn while the sand was barely moving gives way as soon as it moves faster
                let mean = 1.0 / (20.0 + 500.0 * moving);
                self.grain_wait = self.grain_wait.min(3.0 * mean) - dt;
                if self.grain_wait <= 0.0 {
                    let r = self.noise.white() * 0.5 + 0.5;
                    // grains a second: a few hundred under a hard push
                    self.grain_wait = -(r.max(1e-4)).ln() * mean;
                    imp = (0.4 + 0.6 * (self.noise.white() * 0.5 + 0.5)) * moving.sqrt();
                }
            } else {
                self.grain_wait = 0.0;
            }
            if imp > 0.0 {
                // a grain rings a few milliseconds (then let go, before it can fall into subnormals)
                self.grain = 0.004 * sr;
            }
            let mut grains = 0.0;
            if self.grain > 0.0 {
                self.grain -= 1.0;
                grains = self.grain_ring.tick(imp, 4200.0, 0.5, sr).band * 0.5;
                if self.grain <= 0.0 {
                    self.grain_ring = Svf::default();
                }
            }
            // the sliding sand's hiss under the ticks
            if moving > 1e-3 {
                self.hiss_live = true;
                grains += self.hiss.tick(self.noise.white(), 2600.0, 1.2, sr).band * moving * 0.05;
            } else if self.hiss_live {
                self.hiss = Svf::default();
                self.hiss_live = false;
            }
            let (mut l, mut r) = (
                grains * (0.5 - 0.4 * self.sand_pan),
                grains * (0.5 + 0.4 * self.sand_pan),
            );
            for v in self.reeds.iter_mut() {
                let y = v.tick(sr);
                l += y * (0.5 - 0.4 * v.pan);
                r += y * (0.5 + 0.4 * v.pan);
            }
            for hs in self.horns.iter_mut() {
                let h = hs.tick(sr);
                l += h * (0.5 - 0.3 * hs.pan);
                r += h * (0.5 + 0.3 * hs.pan);
            }
            let (l, r) = (soft(l * 2.5), soft(r * 2.5));
            if channels >= 2 {
                out[f * channels] = l;
                out[f * channels + 1] = r;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = (l + r) * 0.5;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(buf: &[f32]) -> f32 {
        (buf.iter().map(|v| v * v).sum::<f32>() / buf.len() as f32).sqrt()
    }

    #[test]
    fn a_push_is_heard_at_once_and_stillness_is_silent() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 2048];
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) == 0.0);
        ears.sand.set(0.8);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.003, "{}", rms(&buf));
        ears.sand.set(0.0);
        for _ in 0..40 {
            s.render(&mut buf, 2, 48_000.0);
        }
        assert!(rms(&buf) == 0.0, "{}", rms(&buf));
    }

    #[test]
    fn a_cut_sounds_the_horns_and_stays_in_bounds() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 4800];
        ears.cuts.add(1.0);
        ears.stretches.add(1.0);
        ears.touches.add(1.0);
        ears.sand.set(1.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.02);
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }
    // Regression (9c8f0b76): reeds were taken in turn, so a seventh note cut off one still ringing even with
    // a silent reed free; the quietest (a silent one first) now gives way.
    #[test]
    fn a_new_reed_takes_a_silent_one_never_a_ringing_one() {
        let mut s = Sound::new(Arc::new(Ears::default()));
        for (k, r) in s.reeds.iter_mut().enumerate() {
            *r = Reed {
                hz: 220.0,
                amp: 0.14,
                len: 0.18,
                t: 0.01 * k as f32,
                live: k != 3,
                ..Reed::default()
            };
        }
        s.next_reed = 0;
        s.reed(330.0, 0.14, 0.18, 0.0);
        assert_eq!(s.reeds[3].hz, 330.0, "the silent reed should take the note");
        assert!(s
            .reeds
            .iter()
            .enumerate()
            .all(|(k, r)| k == 3 || r.hz == 220.0 && r.live));
        // all ringing: the one furthest faded gives way, not the loudest
        s.reed(440.0, 0.14, 0.18, 0.0);
        assert_eq!(s.reeds[5].hz, 440.0, "the quietest reed should give way");
        assert_eq!(s.reeds[0].hz, 220.0, "the loudest reed was cut off");
    }

    // Regression (9c8f0b76): one set of horns, so a second cut cut off the first's chord as it swelled.
    #[test]
    fn a_second_cut_leaves_the_first_horns_ringing() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 480];
        ears.cuts.add(1.0);
        s.render(&mut buf, 2, 48_000.0);
        let first = s
            .horns
            .iter()
            .position(|h| h.live)
            .expect("the first cut's horns");
        let t = s.horns[first].t;
        ears.cuts.add(1.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(
            s.horns.iter().all(|h| h.live),
            "both cuts' horns should ring"
        );
        assert!(
            s.horns[first].t > t,
            "the first cut's horns were started again"
        );
    }
}
