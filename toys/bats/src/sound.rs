//! What you hear, as Alexeieff and Parker's film was heard: Night on Bald Mountain (1933) was cut to a
//! gramophone record, His Master's Voice, the London Symphony Orchestra under Albert Coates playing
//! Rimsky-Korsakov's arrangement of Mussorgsky (SOURCES.md). So the dusk is an orchestra coming off a
//! 78 rpm disc. The column is the strings, a whirling figure in D minor, more desks joining and the octave
//! above doubling as the column thickens; the hawk's dive is the brass, struck the moment a finger goes
//! down and swelling as it stoops; each swerve that runs down the stream is a woodwind run tumbling down
//! the scale; a bat taken, the timpani and a cymbal (and the challenge's count-in, soft drum taps). All of it through the disc: the band a 1930s
//! recording held, the needle's crackle and hiss, the turntable's wow once a turn, and the tick of a
//! scratch on the shellac at every revolution.

use std::sync::Arc;
use toy_kit::voice::analog::{Ladder, Vco, Wave};
use toy_kit::voice::{pan, sine, soft, Ear, Glide, Noise, OnePole};
use toy_kit::Synth;

/// What the sound hears from the dusk, set each step.
#[derive(Default)]
pub struct Ears {
    /// The column by the cave mouth, 0 empty .. 1 at its thickest.
    pub column: Ear,
    /// Dives begun, swerves, bats taken (counts since the sound last looked).
    pub dives: Ear,
    pub swerves: Ear,
    pub taken: Ear,
    /// The challenge: a beat of its count-in (a soft drum tap), and its end as the dark comes (2: a best).
    pub beat: Ear,
    pub dark: Ear,
    /// The fastest hawk, 0 still .. 1 stooping flat out; where it is, -1 left .. 1 right.
    pub stoop: Ear,
    pub hawk_pan: Ear,
}

/// D harmonic minor, in semitones over D.
const SCALE: [i32; 7] = [0, 2, 3, 5, 7, 8, 11];
/// The strings' figure, in steps of the scale: a turn about the tonic, round and round.
const FIGURE: [i32; 8] = [0, 1, 2, 1, 0, -1, 0, 1];
const D4: f32 = 293.66;
/// Sixteenths of a fast Allegro (a note in this long, s).
const NOTE_S: f32 = 0.125;
/// The turntable: 78 turns a minute.
const TURN_HZ: f32 = 78.0 / 60.0;
/// The brass's chord: D2, A2, D3, F3 (Hz).
const BRASS_HZ: [f32; 4] = [73.42, 110.0, 146.83, 174.61];

fn degree(step: i32) -> f32 {
    let o = step.div_euclid(7);
    let s = SCALE[step.rem_euclid(7) as usize] + 12 * o;
    D4 * 2f32.powf(s as f32 / 12.0)
}

/// A brass or woodwind note: an oscillator, its envelope (level, per-sample fall), pitch and place.
#[derive(Clone, Copy, Default)]
struct Note {
    vco: Vco,
    hz: f32,
    amp: f32,
    fall: f32,
    /// Its place, as (left, right) gains.
    gains: (f32, f32),
}

pub struct Sound {
    ears: Arc<Ears>,
    column: Glide,
    stoop: Glide,
    hawk_pan: Glide,
    /// The strings: three desks on each of two octaves, slightly apart in tune.
    desks: [Vco; 6],
    bow: f32,
    step: usize,
    into: f32,
    hz: f32,
    strings_lp: Ladder,
    /// The brass's chord (D, A, D, F), and the woodwinds' runs.
    brass: [Vco; 4],
    brass_amp: f32,
    brass_lp: Ladder,
    winds: [Note; 6],
    wind_next: usize,
    /// A run still to play: notes left, the step it is on, samples to the next.
    run: (u32, i32, f32),
    /// The timpani and the cymbal: level and the drum's phase.
    timp: (f32, f32),
    cymbal: f32,
    cymbal_hp: OnePole,
    /// The disc: its band, the wow's phase, the turn's scratch, the crackle.
    band_lo: OnePole,
    band_hi: [OnePole; 2],
    wow: f32,
    noise: Noise,
    tick: f32,
}

impl Sound {
    pub fn new(ears: Arc<Ears>) -> Sound {
        sine(0.0); // the sine table, built here rather than on the audio thread
        Sound {
            ears,
            column: Glide::default(),
            stoop: Glide::default(),
            hawk_pan: Glide::default(),
            desks: [Vco::default(); 6],
            bow: 0.0,
            step: 0,
            into: 0.0,
            hz: D4,
            strings_lp: Ladder::default(),
            brass: [Vco::default(); 4],
            brass_amp: 0.0,
            brass_lp: Ladder::default(),
            winds: [Note::default(); 6],
            wind_next: 0,
            run: (0, 0, 0.0),
            timp: (0.0, 0.0),
            cymbal: 0.0,
            cymbal_hp: OnePole::default(),
            band_lo: OnePole::default(),
            band_hi: [OnePole::default(); 2],
            wow: 0.0,
            noise: Noise::new(0x9E37_79B9),
            tick: 0.0,
        }
    }

    fn listen(&mut self) {
        let e = self.ears.clone();
        if e.dives.take() >= 1.0 {
            // the brass struck at once: a dive begun
            self.brass_amp = self.brass_amp.max(0.7);
        }
        let swerves = e.swerves.take();
        if swerves >= 1.0 && self.run.0 == 0 {
            // a run down from high in the scale, longer the more bats swerved
            self.run = (6 + (swerves as u32).min(10), 14, 0.0);
        }
        if e.taken.take() >= 1.0 {
            self.timp.0 = 1.0;
            self.cymbal = 0.6;
        }
        if e.beat.take() >= 1.0 {
            self.timp.0 = self.timp.0.max(0.35);
        }
        let dark = e.dark.take();
        if dark >= 1.0 {
            // the last stroke of the go; a best gets the cymbal with it
            self.timp.0 = 0.9;
            if dark >= 2.0 {
                self.cymbal = 0.8;
            }
        }
    }

    /// The strings, the brass, the winds, the drums: one sample, before the disc.
    fn orchestra(&mut self, sr: f32, wow: f32) -> (f32, f32) {
        let col = self.column.v;
        // the figure goes round at the Allegro's pace
        self.into += 1.0;
        if self.into >= NOTE_S * sr {
            self.into = 0.0;
            self.step = (self.step + 1) % FIGURE.len();
            self.hz = degree(FIGURE[self.step]);
        }
        // bowed tremolo: the bow's strokes, a dozen a second (each half of the sine's turn a stroke)
        self.bow = (self.bow + 6.0 / sr).fract();
        let trem = 0.55 + 0.45 * (sine(self.bow)).abs();
        let mut strings = 0.0;
        for (k, d) in self.desks.iter_mut().enumerate() {
            let octave = if k < 3 { 1.0 } else { 2.0 };
            let detune = 1.0 + 0.004 * (k as f32 % 3.0 - 1.0);
            // the octave above comes in only as the column thickens
            let lvl = if k < 3 {
                1.0
            } else {
                (col * 2.0 - 0.8).clamp(0.0, 1.0)
            };
            strings += d.tick(Wave::Saw, self.hz * octave * detune * wow, sr) * lvl;
        }
        let strings = self.strings_lp.tick(
            strings * trem * (0.5 + 0.5 * col) * 0.16,
            1800.0 + 1500.0 * col,
            0.2,
            sr,
        );
        // the brass: a low D minor chord, swelling with the stoop, bright as it is loud
        let stoop = self.stoop.v;
        self.brass_amp = (self.brass_amp * (1.0 - 1.5 / sr)).max(stoop * 0.6);
        if self.brass_amp < 1e-5 {
            // died away: exactly silent, not slow subnormal numbers (wasm has no flush-to-zero)
            self.brass_amp = 0.0;
        }
        let mut brass = 0.0;
        for (b, hz) in self.brass.iter_mut().zip(BRASS_HZ) {
            brass += b.tick(Wave::Saw, hz * wow, sr);
        }
        let ba = self.brass_amp;
        let brass = self
            .brass_lp
            .tick(brass * ba * 0.5, 250.0 + 2600.0 * ba * ba, 0.3, sr);
        // the winds' run: a note each sixteenth's half, down the scale
        if self.run.0 > 0 {
            self.run.2 -= 1.0;
            if self.run.2 <= 0.0 {
                self.run.2 = NOTE_S * 0.5 * sr;
                let n = &mut self.winds[self.wind_next];
                n.hz = degree(self.run.1);
                n.amp = 0.25;
                n.fall = (-1.0 / (0.09 * sr)).exp();
                n.gains = pan((self.run.1 as f32 - 7.0) / 10.0);
                self.wind_next = (self.wind_next + 1) % self.winds.len();
                self.run.1 -= 1;
                self.run.0 -= 1;
            }
        }
        let (mut wl, mut wr) = (0.0, 0.0);
        for n in self.winds.iter_mut().filter(|n| n.amp > 0.0) {
            let s = n.vco.tick(Wave::Triangle, n.hz * wow, sr) * n.amp;
            n.amp *= n.fall;
            if n.amp < 1e-5 {
                n.amp = 0.0;
            }
            let (gl, gr) = n.gains;
            wl += s * gl;
            wr += s * gr;
        }
        // the timpani, a low D falling a little as it rings; the cymbal, bright noise
        let mut drums = 0.0;
        if self.timp.0 > 0.0 {
            self.timp.1 = (self.timp.1 + 73.42 * (1.0 + 0.1 * self.timp.0) / sr).fract();
            drums += sine(self.timp.1) * self.timp.0 * 0.6;
            self.timp.0 *= (-1.0 / (0.6 * sr)).exp();
            if self.timp.0 < 1e-5 {
                self.timp.0 = 0.0;
            }
        }
        if self.cymbal > 0.0 {
            let n = self.noise.white();
            drums += (n - self.cymbal_hp.low(n, 3000.0, sr)) * self.cymbal;
            self.cymbal *= (-1.0 / (0.8 * sr)).exp();
            if self.cymbal < 1e-5 {
                self.cymbal = 0.0;
            }
        }
        let (bl, br) = pan(self.hawk_pan.v * 0.6);
        (
            strings + brass * bl + wl + drums,
            strings + brass * br + wr + drums,
        )
    }

    /// The disc: the band it holds, its crackle, hiss and the scratch once a turn.
    fn disc(&mut self, x: f32, sr: f32) -> f32 {
        // a 1930s electrical recording's band, roughly a hundred hertz to five thousand
        let lo = self.band_lo.low(x, 100.0, sr);
        let y = self.band_hi[0].low(x - lo, 5000.0, sr);
        let y = self.band_hi[1].low(y, 5000.0, sr);
        // the needle in the groove: a little hiss, now and then a crackle
        let n = self.noise.white();
        let crackle = if n > 0.9993 {
            0.4 * self.noise.white()
        } else {
            0.0
        };
        // a scratch across the shellac, ticking once a turn
        self.tick = (self.tick + TURN_HZ / sr).fract();
        let scratch = if self.tick < 0.002 { 0.06 } else { 0.0 };
        y + n * 0.006 + crackle + scratch
    }
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

impl Synth for Sound {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let sr = rate as f32;
        self.listen();
        let e = self.ears.clone();
        let (col, stoop) = (
            clean(e.column.get()).clamp(0.0, 1.0),
            clean(e.stoop.get()).clamp(0.0, 1.0),
        );
        let hp = clean(e.hawk_pan.get()).clamp(-1.0, 1.0);
        let follow = Glide::rate(0.15, sr);
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            self.column.to(col, follow);
            self.stoop.to(stoop, follow);
            self.hawk_pan.to(hp, follow);
            // the turntable's wow: a few parts in a thousand, once a turn
            self.wow = (self.wow + TURN_HZ / sr).fract();
            let wow = 1.0 + 0.003 * sine(self.wow);
            let (l, r) = self.orchestra(sr, wow);
            // one groove, so the disc is heard much as mono; the orchestra's places kept a little
            let mid = self.disc((l + r) * 0.5, sr);
            let side = (l - r) * 0.25;
            let (l, r) = (soft((mid + side) * 1.3), soft((mid - side) * 1.3));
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
    fn a_dive_is_heard_in_the_first_buffer() {
        let run = |dive: bool| {
            let ears = Arc::new(Ears::default());
            let mut s = Sound::new(ears.clone());
            let mut buf = vec![0.0f32; 2 * 2048];
            s.render(&mut buf, 2, 48_000.0);
            if dive {
                ears.dives.add(1.0);
            }
            s.render(&mut buf, 2, 48_000.0);
            assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            rms(&buf)
        };
        let (with, without) = (run(true), run(false));
        assert!(with > 1.5 * without, "{with} {without}");
    }

    #[test]
    fn the_scale_is_d_harmonic_minor() {
        assert!((degree(0) - D4).abs() < 1e-3);
        assert!((degree(7) - 2.0 * D4).abs() < 1e-2);
        // the raised seventh, C sharp, a semitone under D
        assert!((degree(-1) * 2f32.powf(1.0 / 12.0) - D4).abs() < 1e-2);
    }
}
