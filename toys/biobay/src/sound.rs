//! The bay's sound, drawn as Oskar Fischinger drew sound (Ornament Sound, Berlin, c. 1932; SOURCES.md):
//! ornaments cut as templates and photographed onto the soundtrack one frame at a time, so what is drawn
//! is what is heard. Four tracks run side by side, as he foresaw "several 3mm soundtracks running parallel",
//! one for each quarter of the bay, left to right. Each track's ornament is the template its colour wheel
//! has turned to (a round lid, a triangle, a block, a tooth; a wheel between two crosses them); its
//! repeat, so its pitch, is where that quarter's light stands, higher up the screen higher; and its shape
//! follows his rules: the faint light draws flat, shallow figures (soft), bright light sharp points with
//! deep troughs (loud). It changes only once a frame, at twenty-four frames a second, stepping as a
//! photographed track steps, and the track is read through an optical slit with its grain's hiss.
//!
//! A finger put in stamps a lid ornament at once where it went in; each shower drop is one frame's spike;
//! a fish darting from the finger, two frames of block, rising.

use std::sync::Arc;
use toy_kit::voice::optical::Track;
use toy_kit::voice::{pan, soft, Ear, Noise};
use toy_kit::Synth;

pub const TRACKS: usize = 4;
/// The camera photographed a template a frame, and the projector reads it at this rate.
const FPS: f32 = 24.0;
/// The drawn points in one repeat of an ornament.
const N: usize = 256;
/// The pitches an ornament's repeat can take, a minor pentatonic over D3 (Hz).
const SCALE: [f32; 11] = [
    146.8, 174.6, 196.0, 220.0, 261.6, 293.7, 349.2, 392.0, 440.0, 523.3, 587.3,
];

/// What the sound hears from the bay, set each step.
#[derive(Default)]
pub struct Ears {
    /// Each quarter's light, 0..1.
    pub level: [Ear; TRACKS],
    /// Where in it the light stands, 0 at the bottom .. 1 at the top.
    pub height: [Ear; TRACKS],
    /// Its brightest cell, 0..1: the ornament's sharpness.
    pub peak: [Ear; TRACKS],
    /// Each colour wheel's place (`Wheels::at`).
    pub wheel: [Ear; TRACKS],
    /// Fingers put in since the sound last looked, and where the last one went (0..1 across, 0..1 up).
    pub stamps: Ear,
    pub stamp_x: Ear,
    pub stamp_y: Ear,
    /// Shower drops and darting fish since it last looked.
    pub drops: Ear,
    pub darts: Ear,
    pub dart_x: Ear,
}

/// One template, at 0..1 of its repeat, -1..1.
fn template(k: usize, x: f32) -> f32 {
    match k % 4 {
        // the round lid: two half-discs, up then down
        0 => {
            let u = (x * 2.0).fract() * 2.0 - 1.0;
            let h = (1.0 - u * u).max(0.0).sqrt();
            if x < 0.5 {
                h
            } else {
                -h
            }
        }
        // the triangle
        1 => 1.0 - 4.0 * (x - 0.5).abs(),
        // the block
        2 => {
            if x < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        // the tooth: a slow rise and a sheer drop
        _ => 2.0 * x - 1.0,
    }
}

/// An ornament for a frame: the wheel's template (crossing to the next as it turns), sharpened by
/// `sharp` (0 flat .. 1 pointed, deep troughs) and drawn `deep` (0..1).
fn draw(out: &mut [f32; N], wheel: f32, sharp: f32, deep: f32) {
    // the wheels' filters go round and round: only the place on the wheel matters
    let wheel = if wheel.is_finite() {
        wheel.rem_euclid(4.0)
    } else {
        0.0
    };
    let (k, mix) = (wheel.floor() as usize % 4, wheel.fract());
    let sharp = if sharp.is_finite() {
        sharp.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let p = 0.5 + 2.5 * sharp;
    let (mut plain, mut shaped) = (0.0f32, 0.0f32);
    for (i, v) in out.iter_mut().enumerate() {
        let x = i as f32 / N as f32;
        let t = template(k, x) * (1.0 - mix) + template(k + 1, x) * mix;
        // a flat figure squashes its points; a sharp one leaves only the points
        *v = t.signum() * t.abs().powf(p);
        plain += t * t;
        shaped += *v * *v;
    }
    // and, by his rule, the sharper the louder
    let gain = deep * (plain / shaped.max(1e-9)).sqrt() * (0.6 + 0.6 * sharp);
    out.iter_mut().for_each(|v| *v *= gain);
}

/// A short ornament stamped over the tracks for a few frames: a template, its pitch and pan, how
/// loud, the frames left and what each one keeps of the last.
#[derive(Clone, Copy, Default)]
struct Grain {
    template: usize,
    hz: f32,
    rise: f32,
    pan: f32,
    amp: f32,
    frames: u32,
    keep: f32,
    phase: f32,
    /// Samples left of its present frame (-1 not begun): a grain keeps its own frames, from the
    /// moment it begins, not the tracks'.
    left: f32,
}

pub struct Sound {
    ears: Arc<Ears>,
    tables: [[f32; N]; TRACKS],
    phase: [f32; TRACKS],
    hz: [f32; TRACKS],
    grains: [Grain; 8],
    /// Samples into the current frame.
    into: f32,
    track: [Track; 2],
    noise: Noise,
    /// Each track's place, left to right ((left, right) gains).
    pans: [(f32, f32); TRACKS],
}

fn note(height: f32) -> f32 {
    let h = if height.is_finite() { height } else { 0.0 };
    SCALE[((h.clamp(0.0, 1.0) * (SCALE.len() - 1) as f32).round() as usize).min(SCALE.len() - 1)]
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        Sound {
            ears,
            tables: [[0.0; N]; TRACKS],
            phase: [0.0; TRACKS],
            hz: [SCALE[0]; TRACKS],
            grains: [Grain::default(); 8],
            into: f32::MAX,
            track: [Track::new(6500.0, 0.003), Track::new(6500.0, 0.003)],
            noise: Noise::new(0x0b1b_a7a0),
            pans: std::array::from_fn(|k| pan(-0.75 + 0.5 * k as f32)),
        }
    }

    fn grain(&mut self, g: Grain) {
        // a free one, or else the quietest
        let i = (0..self.grains.len())
            .min_by(|a, b| {
                let (ga, gb) = (&self.grains[*a], &self.grains[*b]);
                let la = if ga.frames == 0 { -1.0 } else { ga.amp };
                let lb = if gb.frames == 0 { -1.0 } else { gb.amp };
                la.total_cmp(&lb)
            })
            .unwrap_or(0);
        self.grains[i] = g;
    }

    /// A finger going in is heard at once, not at the next frame.
    fn listen(&mut self) {
        let e = &self.ears;
        if e.stamps.take() >= 1.0 {
            let (x, y) = (e.stamp_x.get(), e.stamp_y.get());
            self.grain(Grain {
                template: 0,
                hz: note(y) * 0.5,
                rise: 1.0,
                pan: (x * 2.0 - 1.0) * 0.8,
                amp: 0.55,
                frames: 5,
                keep: 0.62,
                phase: 0.0,
                left: -1.0,
            });
        }
    }

    /// A new frame: every ornament redrawn from what the bay is doing now.
    fn frame(&mut self) {
        let e = self.ears.clone();
        for k in 0..TRACKS {
            let level = e.level[k].get();
            let level = if level.is_finite() {
                level.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let sharp = e.peak[k].get();
            draw(&mut self.tables[k], e.wheel[k].get(), sharp, level.sqrt());
            self.hz[k] = note(e.height[k].get());
        }
        // the shower: a frame of spike each, high up, three a frame at most
        let drops = e.drops.take().min(3.0) as u32;
        for _ in 0..drops {
            let pick = ((self.noise.white() * 0.5 + 0.5) * 4.0) as usize;
            let hz = SCALE[(6 + pick).min(SCALE.len() - 1)] * 2.0;
            let pan = self.noise.white() * 0.8;
            self.grain(Grain {
                template: 3,
                hz,
                rise: 1.0,
                pan,
                amp: 0.22,
                frames: 1,
                keep: 0.0,
                phase: 0.0,
                left: -1.0,
            });
        }
        if e.darts.take() >= 1.0 {
            self.grain(Grain {
                template: 2,
                hz: SCALE[4],
                rise: 1.26,
                pan: (e.dart_x.get() * 2.0 - 1.0) * 0.8,
                amp: 0.2,
                frames: 2,
                keep: 0.8,
                phase: 0.0,
                left: -1.0,
            });
        }
    }

    fn tick(&mut self, sr: f32) -> (f32, f32) {
        let frame = sr / FPS;
        if self.into >= frame {
            self.into = 0.0;
            self.frame();
        }
        self.into += 1.0;
        let (mut l, mut r) = (0.0, 0.0);
        for k in 0..TRACKS {
            self.phase[k] = (self.phase[k] + self.hz[k] / sr).fract();
            let s = self.tables[k][(self.phase[k] * N as f32) as usize % N] * 0.4;
            let (gl, gr) = self.pans[k];
            l += s * gl;
            r += s * gr;
        }
        for g in self.grains.iter_mut().filter(|g| g.frames > 0) {
            if g.left < 0.0 {
                g.left = frame;
            }
            g.left -= 1.0;
            if g.left <= 0.0 {
                g.left += frame;
                g.frames -= 1;
                g.amp *= g.keep;
                g.hz *= g.rise;
                if g.frames == 0 {
                    continue;
                }
            }
            g.phase = (g.phase + g.hz / sr).fract();
            let s = template(g.template, g.phase) * g.amp;
            let (gl, gr) = pan(g.pan);
            l += s * gl;
            r += s * gr;
        }
        (self.track[0].tick(l, sr), self.track[1].tick(r, sr))
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        self.listen();
        let sr = rate as f32;
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let (l, r) = self.tick(sr);
            let (l, r) = (soft(l), soft(r));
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

    #[test]
    fn a_sharp_ornament_is_louder_than_a_flat_one_of_the_same_depth() {
        // Fischinger: "flat and shallow figures produce soft or distant-sounding tones … sharply-pointed
        // shapes with deep troughs create the loudest volume".
        let rms = |t: &[f32; N]| (t.iter().map(|v| v * v).sum::<f32>() / N as f32).sqrt();
        let (mut flat, mut sharp, mut shallow) = ([0.0; N], [0.0; N], [0.0; N]);
        draw(&mut flat, 1.0, 0.0, 0.8);
        draw(&mut sharp, 1.0, 1.0, 0.8);
        draw(&mut shallow, 1.0, 0.0, 0.2);
        assert!(rms(&sharp) > 1.5 * rms(&flat));
        assert!(rms(&flat) > 3.0 * rms(&shallow));
        let mut odd = [0.0; N];
        draw(&mut odd, 1e30, f32::NAN, 0.5);
        assert!(odd.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn a_touch_is_heard_in_the_first_buffer_and_silence_stays_finite() {
        let ears = Arc::new(Ears::default());
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 512];
        s.render(&mut buf, 2, 48_000.0);
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        ears.stamps.add(1.0);
        ears.stamp_y.set(0.5);
        s.render(&mut buf, 2, 48_000.0);
        let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.1, "{peak}");
    }
}
