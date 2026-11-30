//! The Hoh's sound, in its style's voice: Bartosch's L'Idée had Honegger's score (1934), "one of the first
//! instances of electronic music being used in film", for the ondes Martenot (SOURCES.md). So the forest
//! is played on an ondes, one line. Its pitch is the ring slid along the wire, and the ring follows the
//! young trees' race: the tallest of them still growing, higher as it climbs, gliding as the years run.
//! The left hand's drawer sets the loudness: a finger on the screen presses it (the line swells at once),
//! and the faster the drag runs the years, the louder and the wider the keyboard's side-to-side vibrato.
//! It sounds through two of Martenot's diffuseurs: the Palme, a chamber strung with twelve strings, one
//! for each semitone, so a note played in tune sets its string chiming, and as the line glides the strings
//! it passes through ring after it; and the Métallique, a gong for a speaker cone. A giant felled is the
//! ring run down the wire as the tree goes over, slowly then all at once, through the gong, and its
//! landing the gong struck.

use std::sync::Arc;
use toy_kit::voice::{sine, soft, Ear, Glide};
use toy_kit::Synth;

/// What the sound hears from the forest.
#[derive(Default)]
pub struct Ears {
    /// The tallest young tree still racing (m), 0 when there is none.
    pub young: Ear,
    /// How hard the years are being run, 0 at the resting pace .. 1 at the fastest.
    pub hurry: Ear,
    /// 1 while a finger is down.
    pub pressed: Ear,
    /// Giants that have started down, and that have landed (counts since the sound looked), and the
    /// last one's height (m).
    pub cracks: Ear,
    pub thuds: Ear,
    pub size: Ear,
}

/// The ring's lowest note, a young tree's first metre, and the height that is an octave higher (m).
const LOW_HZ: f32 = 196.0;
const OCTAVE_M: f32 = 14.0;
use crate::forest::FALL_S;
/// The rounded sine's scale back to a peak of one (1 / tanh 1.6).
const ROUND: f32 = 1.084_989;

/// A string or a gong's mode: a two-pole resonator at a fixed pitch, worked out once.
#[derive(Clone, Copy, Default)]
struct Res {
    a1: f32,
    a2: f32,
    gain: f32,
    /// What a struck impulse is multiplied by for the mode to ring at the strike's own size.
    kick: f32,
    y: [f32; 2],
}

impl Res {
    /// At `hz`, ringing down to a thousandth in `ring` seconds.
    fn new(hz: f32, ring: f32, sr: f32) -> Res {
        let r = (-6.9 / (ring.max(1e-3) * sr)).exp();
        let w = std::f32::consts::TAU * hz.min(sr * 0.45) / sr;
        Res {
            a1: 2.0 * r * w.cos(),
            a2: r * r,
            // unity at its own pitch
            gain: (1.0 - r) * 2.0 * w.sin().max(1e-4),
            // an impulse x rings at about gain·x / sin w, so this kick makes it ring at x
            kick: 1.0 / (2.0 * (1.0 - r)).max(1e-9),
            y: [0.0; 2],
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = self.gain * x + self.a1 * self.y[0] - self.a2 * self.y[1];
        // rung out with nothing coming in: exactly still, so no slow subnormal numbers linger (wasm has
        // no flush-to-zero)
        if x == 0.0 && y.abs() < 1e-7 && self.y[0].abs() < 1e-7 {
            y = 0.0;
            self.y[0] = 0.0;
        }
        self.y = [y, self.y[0]];
        y
    }
}

pub struct Sound {
    ears: Arc<Ears>,
    rate: f32,
    phase: f32,
    vib: f32,
    ring: Glide,
    level: Glide,
    width: Glide,
    /// The Palme's twelve strings, and the Métallique's gong.
    palme: [Res; 12],
    gong: [Res; 5],
    /// Seconds into a giant's fall (None when nothing is falling), and the note it fell from.
    falling: Option<f32>,
    from: f32,
    /// Giants started down and not yet landed: the fall ends when the last one lands.
    falls: u32,
    strike: f32,
}

/// The Métallique's modes over its fundamental: a gong's, not in whole numbers.
const GONG: [(f32, f32); 5] = [
    (1.0, 3.5),
    (1.47, 2.6),
    (2.09, 2.0),
    (2.56, 1.4),
    (3.38, 0.9),
];
const GONG_HZ: f32 = 92.0;

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            rate: 0.0,
            phase: 0.0,
            vib: 0.0,
            ring: Glide { v: LOW_HZ },
            level: Glide::default(),
            width: Glide::default(),
            palme: [Res::default(); 12],
            gong: [Res::default(); 5],
            falling: None,
            from: LOW_HZ,
            falls: 0,
            strike: 0.0,
        }
    }

    /// The resonators are tuned for the rate the audio runs at, once it is known.
    fn tune(&mut self, sr: f32) {
        self.rate = sr;
        for (k, s) in self.palme.iter_mut().enumerate() {
            // the strings: the octave up from the line's foot, G3, in equal semitones
            *s = Res::new(LOW_HZ * 2f32.powf(k as f32 / 12.0), 1.8, sr);
        }
        for (g, (ratio, ring)) in self.gong.iter_mut().zip(GONG) {
            *g = Res::new(GONG_HZ * ratio, ring, sr);
        }
    }

    fn get(e: &Ear) -> f32 {
        let v = e.get();
        if v.is_finite() {
            v
        } else {
            0.0
        }
    }

    /// The ring's note for the tallest young tree.
    fn note(young: f32) -> f32 {
        LOW_HZ * 2f32.powf((young.clamp(0.0, 3.0 * OCTAVE_M)) / OCTAVE_M)
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        if sr != self.rate {
            self.tune(sr);
        }
        let e = self.ears.clone();
        let (young, hurry) = (Self::get(&e.young), Self::get(&e.hurry).clamp(0.0, 1.0));
        let pressed = Self::get(&e.pressed) > 0.5;
        let thuds = e.thuds.take().max(0.0) as u32;
        if thuds > 0 {
            let size = Self::get(&e.size);
            self.strike = (0.4 + size / 80.0).min(1.2) * 0.012;
            self.falls = self.falls.saturating_sub(thuds);
            if self.falls == 0 {
                self.falling = None;
            }
        }
        let cracks = e.cracks.take().max(0.0) as u32;
        if cracks > 0 {
            // a giant felled while another is still going over: the ring keeps on down
            if self.falling.is_none() {
                self.falling = Some(0.0);
                self.from = self.ring.v.max(LOW_HZ);
            }
            self.falls = self.falls.saturating_add(cracks);
        }
        // the drawer: a soft line always; pressed, at once louder; hurried, louder and wider
        let level = 0.1 + if pressed { 0.3 } else { 0.0 } + 0.3 * hurry;
        let width = 0.15 + 0.6 * hurry;
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / sr;
        let (glide, swell) = (Glide::rate(0.25, sr), Glide::rate(0.03, sr));
        for f in 0..frames {
            let target = match self.falling.as_mut() {
                Some(t) => {
                    *t += dt;
                    // over slowly, then all at once: the ring run down two octaves and more
                    let u = (*t / FALL_S).min(1.0);
                    self.from * 2f32.powf(-2.5 * u * u * u)
                }
                None => Self::note(young),
            };
            let hz = self
                .ring
                .to(target, if self.falling.is_some() { 1.0 } else { glide });
            let amp = self.level.to(level, swell);
            let w = self.width.to(width, glide);
            self.vib = (self.vib + 5.6 * dt).fract();
            // the keyboard rocked side to side: a few tenths of a semitone (2^x ≈ 1 + x ln 2 this near 0)
            let hz = hz * (1.0 + w * sine(self.vib) / 12.0 * std::f32::consts::LN_2);
            self.phase = (self.phase + hz * dt).fract();
            // a valve's sine, a little rounded off at its peaks
            let s = sine(self.phase);
            let y = (s * 1.6).tanh() * ROUND * amp;
            // the Palme: every string hears the line, and the one it is in tune with answers
            let mut chime = 0.0;
            for st in self.palme.iter_mut() {
                chime += st.tick(y);
            }
            // the Métallique: the gong carries the line while a giant falls, and is struck as it lands
            let into = if self.falling.is_some() { y * 0.8 } else { 0.0 };
            let mut gong = 0.0;
            for g in self.gong.iter_mut() {
                gong += g.tick(into + self.strike * g.kick);
            }
            self.strike = 0.0;
            let l = soft((y * 0.55 + chime * 4.0 + gong * 10.0) * 1.2);
            let r = soft((y * 0.45 + chime * 5.0 + gong * 10.0) * 1.2);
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
    fn a_finger_down_swells_the_line_in_the_first_buffers() {
        let ears = Arc::new(Ears::default());
        ears.young.set(10.0);
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 4800];
        s.render(&mut buf, 2, 48_000.0);
        let rest = rms(&buf);
        ears.pressed.set(1.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 1.8 * rest, "{} {rest}", rms(&buf));
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn a_landing_strikes_the_gong_at_any_rate() {
        let peak_at = |sr: f64| {
            let ears = Arc::new(Ears::default());
            let mut s = Sound::new(ears.clone());
            let mut buf = vec![0.0f32; 2 * 2048];
            s.render(&mut buf, 2, sr);
            let quiet = rms(&buf);
            ears.size.set(70.0);
            ears.thuds.add(1.0);
            s.render(&mut buf, 2, sr);
            (rms(&buf), quiet)
        };
        let (a, quiet) = peak_at(48_000.0);
        let (b, _) = peak_at(22_050.0);
        assert!(a > 3.0 * quiet, "{a} {quiet}");
        assert!((a / b - 1.0).abs() < 0.5, "{a} {b}");
    }

    #[test]
    fn an_in_tune_note_sets_its_palme_string_ringing() {
        // A3 is one of the strings; a quarter-tone off, between two, rings far less
        let ring = |hz: f32| {
            let mut st = Res::new(220.0, 1.8, 48_000.0); // A3, one of the strings
            let mut p = 0.0f32;
            let mut peak = 0.0f32;
            for _ in 0..48_000 {
                p = (p + hz / 48_000.0).fract();
                peak = peak.max(st.tick(sine(p)).abs());
            }
            peak
        };
        assert!(ring(220.0) > 4.0 * ring(220.0 * 2f32.powf(0.5 / 12.0)));
    }
}
