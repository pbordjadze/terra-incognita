//! The voice, as source and filter (Bergevin et al. 2020, eLife article 50476: "a linear source/filter
//! model" in which the vocal folds are the source and the tract the filter, its focused state "formed by
//! merging two formants", F3 moving down onto F2). Shared by the sound, which runs it sample by sample, and
//! the picture, which reads off the same filter how loud each harmonic is.
//!
//! The source is the glottal flow's derivative in Rosenberg's shape (an opening rise, a quicker fall, and
//! the sudden closure that gives a voice its harmonics), one pulse a period. The filter is five formants,
//! each a two-pole resonator of unit gain at DC as Klatt's cascade synthesiser has them (D. Klatt, "Software
//! for a cascade/parallel formant synthesizer", JASA 1980), so a cascade's peaks come out as a tract's do.

use std::f32::consts::{PI, TAU};

/// The drone: E below middle C (164.8 Hz). Two of the eLife singers droned at 164 Hz; Wikipedia's article
/// puts the usual fundamental "around E and G below middle C".
pub const F0: f32 = 164.81;

/// What the mouth is doing, as the sim sets it and the sound and the picture read it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouth {
    /// the focused formant's frequency (Hz); in kargyraa, the vowel's first formant
    pub focus: f32,
    /// how far F2 and F3 have merged: 0 an open vowel, 1 sygyt's whistle
    pub sharp: f32,
    /// kargyraa: the false folds closing on every other cycle (0..1)
    pub karg: f32,
}

/// The rules the tract follows, as switches can turn them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// the tongue can bring F3 down onto F2 (off: they stay a vowel's width apart)
    pub merge: bool,
    /// the folds vibrate (off: a whisper, breath alone through the same mouth)
    pub folds: bool,
    /// the false folds can join in below (off: no kargyraa's undertone)
    pub false_folds: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            merge: true,
            folds: true,
            false_folds: true,
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The five formants (frequency, bandwidth in Hz) for a mouth.
pub fn formants(m: Mouth, rules: Rules) -> [[f32; 2]; 5] {
    let ft = m.focus.clamp(200.0, 3000.0);
    let s = if rules.merge {
        m.sharp.clamp(0.0, 1.0)
    } else {
        0.0
    };
    // the throat's styles: the tongue tip at the ridge splits F2 from F3 by as little as a few tens of Hz
    let d = lerp(520.0, 36.0, s);
    let bw = lerp(120.0, 34.0, s);
    let f1 = (320.0 + 160.0 * (1.0 - s)).min(ft * 0.62);
    let high = [
        [f1, 70.0],
        [(ft - d * 0.5).max(f1 + 90.0), bw],
        [ft + d * 0.5, bw],
        [(ft + 1100.0).max(3300.0), 260.0],
        [(ft + 1900.0).max(4300.0), 320.0],
    ];
    // kargyraa's vowel: the focus is its first formant, an "u" at 300 Hz opening to an "a" at 800
    let v = ft.clamp(280.0, 820.0);
    let low = [
        [v, 85.0],
        [600.0 + v * 0.95, 110.0],
        [2450.0, 170.0],
        [3300.0, 260.0],
        [4300.0, 320.0],
    ];
    let k = m.karg.clamp(0.0, 1.0);
    let mut out = [[0.0; 2]; 5];
    for i in 0..5 {
        out[i] = [
            lerp(high[i][0], low[i][0], k),
            lerp(high[i][1], low[i][1], k),
        ];
    }
    out
}

/// A Klatt resonator's coefficients (y = a x + b y1 + c y2).
pub fn coefs(f: f32, bw: f32, sr: f32) -> [f32; 3] {
    let t = 1.0 / sr;
    let f = f.min(sr * 0.45);
    let c = -(-TAU * bw * t).exp();
    let b = 2.0 * (-PI * bw * t).exp() * (TAU * f * t).cos();
    [1.0 - b - c, b, c]
}

/// The cascade's coefficients for a set of formants, to read its gain at many frequencies.
pub fn cascade(fm: &[[f32; 2]; 5], sr: f32) -> [[f32; 3]; 5] {
    fm.map(|f| coefs(f[0], f[1], sr))
}

/// How strongly the cascade passes a frequency (linear gain).
pub fn gain_at(k: &[[f32; 3]; 5], hz: f32, sr: f32) -> f32 {
    let w = TAU * hz / sr;
    let (c1, s1, c2, s2) = (w.cos(), w.sin(), (2.0 * w).cos(), (2.0 * w).sin());
    let mut g = 1.0;
    for &[a, b, c] in k {
        // |1 - b z^-1 - c z^-2| at z = e^{jw}
        let re = 1.0 - b * c1 - c * c2;
        let im = b * s1 + c * s2;
        g *= a.abs() / (re * re + im * im).sqrt().max(1e-9);
    }
    g
}

/// The glottal source's shape for a style: the open quotient (the share of a period the folds are
/// apart) and the closing phase's length (shorter is a pressed, brighter voice).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glottis {
    pub open: f32,
    pub close: f32,
}

impl Glottis {
    /// Pressed for sygyt, modal for khoomei, slacker for kargyraa.
    pub fn of(m: Mouth) -> Glottis {
        let s = m.sharp.clamp(0.0, 1.0);
        let k = m.karg.clamp(0.0, 1.0);
        Glottis {
            open: lerp(lerp(0.58, 0.46, s), 0.62, k),
            close: lerp(lerp(0.15, 0.085, s), 0.13, k),
        }
    }
    /// Where in the period the folds close (the source's one jump).
    pub fn shut(&self) -> f32 {
        self.open
    }
}

/// The glottal flow's derivative at phase `p` (0..1) of a period: Rosenberg's rise over the open phase
/// less the closing, then the fall, then nothing while the folds are shut.
pub fn glottal(p: f32, g: Glottis) -> f32 {
    let tn = g.close.min(g.open * 0.5);
    let tp = g.open - tn;
    if p < tp {
        (PI / (2.0 * tp)) * (PI * p / tp).sin()
    } else if p < g.open {
        -(PI / (2.0 * tn)) * (PI * (p - tp) / (2.0 * tn)).sin()
    } else {
        0.0
    }
}

/// The jump the source makes at closure (from its fall back to nothing), for the band-limiting.
pub fn closure_step(g: Glottis) -> f32 {
    let tn = g.close.min(g.open * 0.5);
    PI / (2.0 * tn)
}

/// The source's harmonics: `out[n]` the amplitude of harmonic n (n = 0 unused), from one period sampled
/// finely (the picture's and the level's reading of the same source the sound plays).
pub fn source_spectrum(g: Glottis, out: &mut [f32]) {
    const N: usize = 512;
    let mut wave = [0.0f32; N];
    for (i, w) in wave.iter_mut().enumerate() {
        *w = glottal(i as f32 / N as f32, g) / N as f32;
    }
    for (n, o) in out.iter_mut().enumerate() {
        if n == 0 {
            *o = 0.0;
            continue;
        }
        // the DFT's one bin, its phasor turned by a multiplication a sample rather than a sine and cosine
        let dw = TAU * n as f32 / N as f32;
        let (cr, ci) = (dw.cos(), -dw.sin());
        let (mut pr, mut pi) = (1.0f32, 0.0f32);
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for w in &wave {
            re += w * pr;
            im += w * pi;
            (pr, pi) = (pr * cr - pi * ci, pr * ci + pi * cr);
        }
        *o = 2.0 * (re * re + im * im).sqrt();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_formants_single_out_one_harmonic() {
        let m = Mouth {
            focus: F0 * 10.0,
            sharp: 1.0,
            karg: 0.0,
        };
        let fm = formants(m, Rules::default());
        let sr = 48_000.0;
        let k = cascade(&fm, sr);
        let at = |n: f32| 20.0 * gain_at(&k, F0 * n, sr).log10();
        // the paper: the neighbours 15-35 dB down
        let drop = at(10.0) - at(9.0).max(at(11.0));
        assert!(drop > 15.0 && drop < 45.0, "drop {drop}");
    }

    #[test]
    fn source_has_falling_harmonics() {
        let mut s = [0.0; 40];
        source_spectrum(Glottis::of(Mouth::default()), &mut s);
        assert!(s[1] > 0.0 && s[2] > s[20] && s[20] > 0.0);
    }
}
