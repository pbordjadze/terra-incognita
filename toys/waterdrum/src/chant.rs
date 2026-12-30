//! The women's voices: the leader's call and the others' answer, a short intoned phrase on vowels over the
//! water (song.rs), sung by four voices made the long way: a glottal pulse (Rosenberg's shape: the folds
//! opening slowly and closing fast) through the three formant resonances of a woman's vowel (Peterson and
//! Barney's averages for women), each voice a little apart in pitch and onset, as a group singing in
//! unison never quite is.

use crate::song::{Vowel, ROOT};
use toy_kit::voice::{rest, Noise, Svf};

/// The formants of a woman's vowel (Hz) and their bandwidths' Q.
fn formants(v: Vowel) -> [f32; 3] {
    match v {
        Vowel::A => [850.0, 1220.0, 2810.0],
        Vowel::E => [610.0, 2330.0, 2990.0],
        Vowel::O => [590.0, 920.0, 2710.0],
    }
}

/// A note waiting for its sample: she goes on singing the one before until then.
#[derive(Clone, Copy, Default)]
struct Next {
    aim: f32,
    form: [f32; 3],
    loud: f32,
    left: f32,
    wait: u32,
}

#[derive(Clone, Copy, Default)]
struct Singer {
    /// the note: pitch now and aimed at (Hz), loudness now and aimed at, seconds left to hold it
    f0: f32,
    aim: f32,
    amp: f32,
    loud: f32,
    left: f32,
    next: Option<Next>,
    form: [f32; 3],
    form_aim: [f32; 3],
    phase: f32,
    last: f32,
    vib: f32,
    f: [Svf; 3],
    /// her own detune (a ratio) and her vibrato's rate
    own: f32,
    vib_hz: f32,
}

pub struct Chant {
    singers: [Singer; 4],
    noise: Noise,
    sr: f32,
}

impl Chant {
    pub fn new(sr: f32) -> Chant {
        let own = [1.0, 1.0035, 0.9968, 1.0055];
        let vib = [5.3, 5.9, 4.8, 5.6];
        let mut singers = [Singer::default(); 4];
        for (i, s) in singers.iter_mut().enumerate() {
            s.own = own[i];
            s.vib_hz = vib[i];
            s.f0 = ROOT;
            s.aim = ROOT;
            s.form = formants(Vowel::A);
            s.form_aim = s.form;
        }
        Chant {
            singers,
            noise: Noise::new(0xC4A7),
            sr,
        }
    }

    pub fn set_rate(&mut self, sr: f32) {
        *self = Chant::new(sr);
    }

    /// A note `semis` above D4 for `secs`, by the leader (`group` false) or by all four, `wait` s from now.
    pub fn sing(&mut self, semis: i32, vowel: Vowel, secs: f32, group: bool, wait: f32) {
        let hz = ROOT * 2f32.powf(semis as f32 / 12.0);
        let n = if group { 4 } else { 1 };
        for i in 0..n {
            // the others come in a hair after the leader, each when she does
            let late = if i == 0 {
                0.0
            } else {
                0.012 + 0.02 * self.noise.uniform()
            };
            let s = &mut self.singers[i];
            s.next = Some(Next {
                aim: hz * s.own,
                form: formants(vowel),
                loud: if i == 0 { 1.0 } else { 0.7 },
                left: secs * 0.92,
                wait: ((wait + late).max(0.0) * self.sr) as u32,
            });
        }
    }

    /// The leader's count-in call: a short high "e", higher on the last.
    pub fn call(&mut self, k: u32, wait: f32) {
        let semis = if k >= 3 { 12 } else { 9 };
        self.sing(semis, Vowel::E, 0.14, false, wait);
    }

    #[inline]
    pub fn tick(&mut self) -> f32 {
        let sr = self.sr;
        let mut y = 0.0;
        for s in self.singers.iter_mut() {
            // her next note when its sample comes; until then the one before goes on (and dies away)
            if let Some(n) = s.next {
                if n.wait > 0 {
                    s.next = Some(Next {
                        wait: n.wait - 1,
                        ..n
                    });
                } else {
                    s.next = None;
                    s.aim = n.aim;
                    if s.amp < 1e-3 {
                        s.f0 = n.aim * 0.97;
                    }
                    s.form_aim = n.form;
                    s.loud = n.loud;
                    s.left = n.left;
                }
            }
            let on = s.left > 0.0;
            s.left -= 1.0 / sr;
            let target = if on { s.loud } else { 0.0 };
            // 40 ms in, 120 ms out
            let k = if on {
                1.0 / (0.04 * sr)
            } else {
                1.0 / (0.12 * sr)
            };
            s.amp = rest(s.amp + (target - s.amp) * k.min(1.0));
            if s.amp < 1e-5 {
                continue;
            }
            s.f0 += (s.aim - s.f0) * (1.0 / (0.03 * sr));
            for j in 0..3 {
                s.form[j] += (s.form_aim[j] - s.form[j]) * (1.0 / (0.05 * sr));
            }
            s.vib = (s.vib + s.vib_hz / sr).fract();
            let vib = 1.0 + 0.006 * toy_kit::voice::sine(s.vib);
            s.phase = (s.phase + s.f0 * vib / sr).fract();
            // Rosenberg's pulse: open over 40% of the cycle, closing over 16%, shut for the rest
            let p = s.phase;
            let g = if p < 0.4 {
                0.5 * (1.0 - (std::f32::consts::PI * p / 0.4).cos())
            } else if p < 0.56 {
                (std::f32::consts::FRAC_PI_2 * (p - 0.4) / 0.16).cos()
            } else {
                0.0
            };
            // what the lips radiate is the flow's change
            let d = g - s.last;
            s.last = g;
            let breath = 0.02 * self.noise.white();
            let x = d + breath * g;
            let mut v = 0.0;
            for (j, gain) in [1.0, 0.6, 0.25].iter().enumerate() {
                let q = [0.12, 0.09, 0.06][j];
                v += s.f[j].tick(x, s.form[j], q, sr).band * gain;
            }
            y += v * s.amp;
        }
        y * 0.6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(c: &mut Chant, n: usize) -> f32 {
        ((0..n).map(|_| c.tick().powi(2)).sum::<f32>() / n as f32).sqrt()
    }

    #[test]
    fn a_note_waiting_for_its_sample_does_not_cut_the_one_before() {
        let mut c = Chant::new(48_000.0);
        c.sing(0, Vowel::A, 0.5, true, 0.0);
        rms(&mut c, 9_600);
        let before = rms(&mut c, 960);
        // the next note, taken in a block 20 ms before it is due: the first goes on meanwhile
        c.sing(2, Vowel::O, 0.5, true, 0.02);
        let waiting = rms(&mut c, 960);
        assert!(waiting > 0.5 * before, "{waiting} against {before}");
        // and the next comes in
        rms(&mut c, 4_800);
        assert!(rms(&mut c, 960) > 0.5 * before);
    }
}
