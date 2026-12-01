//! Pando's sound, in its style's voice: Csuri and Shaffer's Hummingbird (1967) is catalogued as silent
//! (SOURCES.md), so the long way is near silence, and the only sound the machine that made its frames: a
//! microfilm plotter, which drew with no pen but a cathode-ray tube's beam, swung line by line by its
//! deflection coils and exposed straight onto the film, its camera then advancing to the next frame. Here a
//! new drawing is made as often as the wind gusts over its mean (none in the steady breeze, many in a
//! gust); each begins with the camera's advance, a clunk of the claw and the film, and then the beam draws
//! its lines one after another, as many as the drawing has, each a thin whine of the coils swinging it. A
//! finger put down starts a drawing at once; a dive to the next scale winds the film on with the motor's
//! whirr.

use std::sync::Arc;
use toy_kit::voice::{sine, soft, Ear, Noise, OnePole, Svf};
use toy_kit::Synth;

/// What the sound hears, set each step and each drawing.
#[derive(Default)]
pub struct Ears {
    /// The wind where we are (m/s).
    pub wind: Ear,
    /// The lines in the drawing on screen.
    pub lines: Ear,
    /// Fingers put down and dives begun (counts since the sound last looked).
    pub downs: Ear,
    pub dives: Ear,
}

/// Drawings a second: none at the grove's mean wind, up to a dozen in a gust of `GUST` m/s; fewer than
/// `FEWEST` a second is none.
const DRAWINGS: f32 = 12.0;
const GUST: f32 = 9.0;
const FEWEST: f32 = 0.3;
/// The beam's gaps: before a drawing's first stroke, and between strokes (on average), seconds.
const LEAD_S: f32 = 0.02;
const GAP_S: f32 = 0.009;
/// The most strokes heard in one drawing.
const STROKES: u32 = 14;

pub struct Sound {
    ears: Arc<Ears>,
    noise: Noise,
    /// Seconds to the next drawing (with no wind, none comes).
    next: f32,
    /// The camera's advance: the clunk's level and the drum's phase.
    clunk: f32,
    clunk_phase: f32,
    /// The beam: strokes left in this drawing, samples left of this stroke and of the gap after it, its
    /// pitch, and how long a stroke lasts (seconds).
    strokes: u32,
    stroke_left: f32,
    gap_left: f32,
    stroke_hz: f32,
    pen: f32,
    beam_phase: f32,
    band: Svf,
    /// The motor winding on: its level, phase.
    whirr: f32,
    whirr_phase: f32,
    whirr_lp: OnePole,
    lines: f32,
    /// Drawings made, for the tests.
    drawn: u32,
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
            noise: Noise::new(0x2545_f491),
            next: 0.0,
            clunk: 0.0,
            clunk_phase: 0.0,
            strokes: 0,
            stroke_left: 0.0,
            gap_left: 0.0,
            stroke_hz: 2500.0,
            pen: 0.0,
            beam_phase: 0.0,
            band: Svf::default(),
            whirr: 0.0,
            whirr_phase: 0.0,
            whirr_lp: OnePole::default(),
            lines: 0.0,
            drawn: 0,
        }
    }

    /// A new drawing: the camera advances, and the beam has this many strokes to make in `secs`.
    fn drawing(&mut self, secs: f32, sr: f32) {
        self.drawn = self.drawn.wrapping_add(1);
        self.clunk = 1.0;
        self.clunk_phase = 0.0;
        // the strokes and the gaps between them fit in the drawing's time, so the next drawing never cuts
        // this one short: as many strokes as the drawing has lines, as far as the time allows
        let room = (secs * 0.8 - LEAD_S).max(0.0);
        let fit = (room / (0.008 + GAP_S)).floor() as u32;
        let want = ((self.lines / 25.0).ceil() as u32).clamp(2, STROKES);
        self.strokes = want.min(fit.max(1));
        let each = (room / self.strokes as f32 - GAP_S).clamp(0.008, 0.06);
        // a stroke still being drawn is finished, then the new drawing's first waits its lead
        if self.stroke_left <= 0.0 {
            self.gap_left = LEAD_S * sr;
        }
        self.pen = each;
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        let e = self.ears.clone();
        let wind = clean(e.wind.get()).max(0.0);
        self.lines = clean(e.lines.get()).max(0.0);
        // the grove's steady breeze draws nothing; only what gusts over it
        let gust = ((wind - crate::wind::MEAN) / (GUST - crate::wind::MEAN)).clamp(0.0, 1.0);
        let per_s = DRAWINGS * gust;
        if e.downs.take() >= 1.0 {
            self.drawing(0.25, sr);
            self.next = 0.25;
        }
        if e.dives.take() >= 1.0 {
            self.whirr = 1.0;
        }
        let frames = out.len() / channels.max(1);
        let dt = 1.0 / sr;
        let clunk_k = (-1.0 / (0.03 * sr)).exp();
        let whirr_k = (-1.0 / (0.35 * sr)).exp();
        for f in 0..frames {
            // a new drawing as often as the wind moves the grove
            if per_s > FEWEST {
                // a rising wind does not wait out the calmer wind's longer interval
                self.next = self.next.min(1.0 / per_s);
                self.next -= dt;
                if self.next <= 0.0 {
                    let secs = 1.0 / per_s;
                    self.next += secs;
                    self.drawing(secs, sr);
                }
            }
            let mut s = 0.0;
            // the camera: a dull knock of the claw, and the click of the film seating
            if self.clunk > 0.0 {
                self.clunk_phase = (self.clunk_phase + 70.0 * dt).fract();
                let knock = (self.clunk_phase * std::f32::consts::TAU).sin() * self.clunk * 0.35;
                let click = if self.clunk > 0.97 {
                    self.noise.white() * 0.25
                } else {
                    0.0
                };
                s += knock + click;
                self.clunk *= clunk_k;
                if self.clunk < 1e-4 {
                    self.clunk = 0.0;
                }
            }
            // the beam: one line after another, the coils' thin whine as they swing it, and the hiss of
            // its switching on
            if self.stroke_left > 0.0 {
                self.stroke_left -= 1.0;
                self.beam_phase = (self.beam_phase + self.stroke_hz * dt).fract();
                let n = self.noise.white();
                let b = self.band.tick(n, self.stroke_hz * 2.0, 0.3, sr).band;
                s += sine(self.beam_phase) * 0.1 + b * 0.08;
                if self.stroke_left <= 0.0 {
                    self.gap_left = (0.004 + 0.01 * (self.noise.white() * 0.5 + 0.5)) * sr;
                }
            } else if self.gap_left > 0.0 {
                self.gap_left -= 1.0;
                if self.gap_left <= 0.0 && self.strokes > 0 {
                    self.strokes -= 1;
                    self.stroke_left = self.pen * (0.5 + (self.noise.white() * 0.5 + 0.5)) * sr;
                    // each line at its own speed: the coils swung faster whine higher
                    self.stroke_hz = 2400.0 + 3600.0 * (self.noise.white() * 0.5 + 0.5);
                }
            }
            // the film wound on: the motor's whirr
            if self.whirr > 0.0 {
                self.whirr_phase = (self.whirr_phase + 95.0 * dt).fract();
                let saw = self.whirr_phase * 2.0 - 1.0;
                s += self.whirr_lp.low(saw, 900.0, sr) * self.whirr * 0.3;
                self.whirr *= whirr_k;
                if self.whirr < 1e-4 {
                    self.whirr = 0.0;
                }
            }
            let y = soft(s * 0.7);
            if channels >= 2 {
                out[f * channels] = y;
                out[f * channels + 1] = y;
                for c in 2..channels {
                    out[f * channels + c] = 0.0;
                }
            } else if channels == 1 {
                out[f] = y;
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
    fn a_calm_is_silent_and_a_finger_is_heard_at_once() {
        let ears = Arc::new(Ears::default());
        ears.lines.set(200.0);
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 2048];
        for _ in 0..10 {
            s.render(&mut buf, 2, 48_000.0);
        }
        assert!(rms(&buf) < 1e-6, "{}", rms(&buf));
        ears.downs.add(1.0);
        s.render(&mut buf, 2, 48_000.0);
        assert!(rms(&buf) > 0.01, "{}", rms(&buf));
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }

    #[test]
    fn a_gust_draws_more_often() {
        let count = |wind: f32| {
            let ears = Arc::new(Ears::default());
            ears.wind.set(crate::wind::MEAN + wind);
            let mut s = Sound::new(ears.clone());
            let mut buf = vec![0.0f32; 2 * 480];
            for _ in 0..200 {
                s.render(&mut buf, 2, 48_000.0);
            }
            s.drawn
        };
        assert!(count(9.0) > count(2.0));
    }

    /// The grove's steady breeze drew without end (only the wind over its mean should), and a gust rising
    /// from a breeze waited out the breeze's longer interval (steam press: regression).
    #[test]
    fn the_steady_breeze_draws_nothing_and_a_gust_draws_at_once() {
        let ears = Arc::new(Ears::default());
        ears.lines.set(200.0);
        ears.wind.set(crate::wind::MEAN);
        let mut s = Sound::new(ears.clone());
        let mut buf = vec![0.0f32; 2 * 480];
        for _ in 0..300 {
            s.render(&mut buf, 2, 48_000.0);
        }
        assert_eq!(s.drawn, 0, "the mean wind drew {}", s.drawn);
        // a light air over the mean, then a full gust: drawn within a tenth of a second
        ears.wind
            .set(crate::wind::MEAN + 0.2 * (GUST - crate::wind::MEAN));
        for _ in 0..20 {
            s.render(&mut buf, 2, 48_000.0);
        }
        let before = s.drawn;
        ears.wind.set(GUST);
        for _ in 0..10 {
            s.render(&mut buf, 2, 48_000.0);
        }
        assert!(s.drawn > before, "a gust waited out the breeze's interval");
    }
}
