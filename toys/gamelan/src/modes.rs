//! Each instrument as a struck body: its vibrating modes (frequencies as ratios of the lowest, how loudly
//! the beater wakes each, how long each rings), rung by the beater's contact.
//!
//! The beater is modelled the long way: it touches the body for a short time (a hard wooden saron mallet a
//! millisecond, the padded gong beater ten or more), and a contact that long is a half-sine pulse whose
//! spectrum falls away above about 1 / contact: so the padded beater wakes the low modes and leaves the high
//! ones quiet, the wooden one rings them all, and a harder stroke (a shorter contact) is brighter as well as
//! louder. The gongs' modes come in pairs a hair apart when the ombak switch is on, so the body beats as the
//! makers tune it to; the gong ageng's upper modes swell after the stroke as energy passes up from the lowest.
//! The kendhang's two heads are circular membranes (the Bessel zeros' ratios), their pitch dropping a
//! little as the stroke's stretch eases.
//!
//! Measured: the gong ageng's lowest tone, 44.5 Hz, and "about a dozen prominent exponentially decaying
//! partials" (a gong in Delft's Nusantara museum, Wikipedia, "Gong ageng"); the membrane's ratios are
//! physics. Our own reading, said in SOURCES.md: the bars' and kettles' ratios (gamelan bars' ratios
//! differ from a glockenspiel's "with much more variability", BYU's acoustics group), the decay times, the
//! contact times, the beat rates and our gamelan's slendro.

use crate::cycle::{Drum, Inst};
use crate::sound::Hit;
use std::f32::consts::{PI, TAU};
use toy_kit::voice::{rest, Noise};

/// The most modes a body rings (a gong ageng's dozen, in beating pairs).
pub const MODES: usize = 24;

/// Our gamelan's slendro, cents up from the low nem (6) of the saron's octave: steps of 236, 247, 238,
/// 251 and 240 cents, an octave stretched a little past 1200 as Javanese octaves often are.
const SLENDRO: [(u8, f32); 6] = [
    (6, 0.0),
    (1, 236.0),
    (2, 483.0),
    (3, 721.0),
    (5, 972.0),
    (6, 1212.0),
];
/// The saron barung's low nem (Hz).
const NEM: f32 = 446.0;

/// The saron's pitch of slendro note `n` in its middle octave (the balungan's register: 1 2 3 5 and the
/// high 6), moved `oct` octaves of our stretched octave.
pub fn pitch(n: u8, oct: i8) -> f32 {
    let c = SLENDRO[1..]
        .iter()
        .find(|(k, _)| *k == n)
        .map(|(_, c)| *c)
        .unwrap_or(0.0);
    NEM * 2f32.powf((c + oct as f32 * 1212.0) / 1200.0)
}

#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    decay: f32,
    /// rad a sample, for a bend
    w: f32,
    /// the swell (0 none): the mode's level grows toward 1 by this a sample
    bloom: f32,
    grown: f32,
}

/// One struck body ringing.
#[derive(Clone, Copy)]
pub struct Body {
    modes: [Mode; MODES],
    n: usize,
    pub pan: f32,
    pub id: u32,
    /// the beater's contact noise, its level and fall a sample
    pub click: f32,
    click_fall: f32,
    click_lp: f32,
    /// the contact's rise: samples it lasts and how far in
    rise: f32,
    age: f32,
    /// the pitch's bend: how far above, falling by this a sample
    bend: f32,
    bend_fall: f32,
    loud: f32,
}

impl Default for Body {
    fn default() -> Body {
        Body {
            modes: [Mode::default(); MODES],
            n: 0,
            pan: 0.0,
            id: 0,
            click: 0.0,
            click_fall: 0.0,
            click_lp: 0.0,
            rise: 1.0,
            age: 0.0,
            bend: 0.0,
            bend_fall: 0.0,
            loud: 0.0,
        }
    }
}

impl Body {
    pub fn sounding(&self) -> bool {
        self.n > 0
    }

    /// How loud it is now (for letting the quietest go).
    pub fn level(&self) -> f32 {
        if self.n == 0 {
            0.0
        } else {
            self.loud
        }
    }

    /// The hand stops it: every mode falls with time constant `tau` (seconds) from now.
    pub fn damp(&mut self, tau: f32, sr: f32) {
        let d = (-1.0 / (tau * sr)).exp();
        for m in &mut self.modes[..self.n] {
            m.decay = m.decay.min(d);
        }
    }

    /// One sample.
    pub fn tick(&mut self, noise: &mut Noise) -> f32 {
        self.age += 1.0;
        let bending = self.bend > 1e-4;
        if bending && (self.age as u32).is_multiple_of(16) {
            let k = 1.0 + self.bend;
            for m in &mut self.modes[..self.n] {
                let w = m.w * k;
                m.c = w.cos();
                m.s = w.sin();
            }
        }
        self.bend *= self.bend_fall;
        let mut y = 0.0;
        let mut loud = 0.0;
        for m in &mut self.modes[..self.n] {
            let re = m.re * m.c - m.im * m.s;
            let im = m.re * m.s + m.im * m.c;
            m.re = rest(re * m.decay);
            m.im = rest(im * m.decay);
            let g = if m.bloom > 0.0 {
                m.grown += (1.0 - m.grown) * m.bloom;
                m.grown
            } else {
                1.0
            };
            y += m.im * g;
            loud += m.re.abs() + m.im.abs();
        }
        // the contact's rise (a half-sine's first half)
        let r = (self.age / self.rise).min(1.0);
        let shape = if r < 1.0 { (r * PI * 0.5).sin() } else { 1.0 };
        let mut out = y * shape;
        if self.click > 1e-5 {
            // the beater's knock: noise, a little low-passed
            self.click_lp += (noise.white() - self.click_lp) * 0.45;
            out += self.click_lp * self.click;
            self.click *= self.click_fall;
        } else {
            self.click = 0.0;
        }
        self.loud = loud;
        if (self.age as u32).is_multiple_of(256) && loud < 1e-4 && self.click == 0.0 {
            self.n = 0;
        }
        out
    }
}

/// A contact `tc` seconds long, as a half-sine pulse: how much of frequency `f` it carries (1 at 0 Hz).
fn contact(f: f32, tc: f32) -> f32 {
    let x = 2.0 * f * tc;
    let d = 1.0 - x * x;
    if d.abs() < 1e-3 {
        PI / 4.0
    } else {
        ((PI * f * tc).cos() / d).abs()
    }
}

/// A body's modes: (ratio, how loud, how long it rings against the lowest).
type Table = &'static [(f32, f32, f32)];

/// A saron's key: a curved bronze bar over its trough (the lowest mode helped by the trough's air).
const BAR: Table = &[
    (1.0, 1.0, 1.0),
    (2.71, 0.32, 0.32),
    (5.33, 0.13, 0.14),
    (8.86, 0.05, 0.07),
];
/// A kettle gong with its boss (bonang, kenong, kethuk).
const KETTLE: Table = &[
    (1.0, 1.0, 1.0),
    (1.52, 0.16, 0.45),
    (2.04, 0.34, 0.6),
    (2.98, 0.12, 0.32),
    (3.94, 0.06, 0.2),
    (5.12, 0.03, 0.12),
];
/// A hanging gong (kempul).
const KEMPUL: Table = &[
    (1.0, 1.0, 1.0),
    (2.01, 0.42, 0.55),
    (2.83, 0.12, 0.3),
    (3.92, 0.1, 0.25),
    (5.24, 0.05, 0.15),
    (6.31, 0.03, 0.1),
];
/// The gong ageng: a dozen partials, some near harmonic, some not.
const GONG: Table = &[
    (1.0, 1.0, 1.0),
    (1.99, 0.62, 0.8),
    (2.93, 0.3, 0.55),
    (3.97, 0.34, 0.5),
    (4.61, 0.16, 0.36),
    (5.94, 0.15, 0.3),
    (6.83, 0.1, 0.24),
    (7.96, 0.09, 0.2),
    (9.12, 0.06, 0.16),
    (10.33, 0.05, 0.13),
    (11.8, 0.035, 0.1),
    (13.6, 0.025, 0.08),
];
/// A circular membrane's modes (ratios of the Bessel zeros: (0,1), (1,1), (2,1), (0,2), (3,1), (1,2)...).
const MEMBRANE: Table = &[
    (1.0, 1.0, 1.0),
    (1.594, 0.6, 0.7),
    (2.136, 0.38, 0.5),
    (2.296, 0.22, 0.4),
    (2.653, 0.22, 0.35),
    (2.918, 0.15, 0.3),
    (3.156, 0.12, 0.26),
    (3.501, 0.08, 0.22),
];

/// How an instrument is struck: its lowest mode, its table, how long its lowest rings, the contact, the
/// beat between its pairs (0 none), how loud, where it sits, how hard its knock, the bend.
struct Play {
    f0: f32,
    table: Table,
    tau: f32,
    tc: f32,
    beat: f32,
    gain: f32,
    pan: f32,
    knock: f32,
    bend: f32,
}

fn play_of(inst: Inst) -> Play {
    let p = |f0, table, tau, tc, beat, gain, pan, knock| Play {
        f0,
        table,
        tau,
        tc,
        beat,
        gain,
        pan,
        knock,
        bend: 0.0,
    };
    match inst {
        Inst::Saron(n, o) => p(pitch(n, o), BAR, 2.2, 0.0009, 0.0, 0.34, 0.0, 0.05),
        Inst::Demung(n, o) => p(pitch(n, o - 1), BAR, 2.6, 0.0012, 0.0, 0.16, -0.12, 0.03),
        Inst::Peking(n, o) => p(pitch(n, o + 1), BAR, 1.3, 0.0007, 0.0, 0.1, 0.22, 0.02),
        Inst::Bonang(n, o) => p(pitch(n, o), KETTLE, 1.5, 0.0028, 0.0, 0.11, -0.3, 0.01),
        Inst::Kethuk => p(pitch(2, -2), KETTLE, 0.16, 0.003, 0.0, 0.3, -0.45, 0.04),
        Inst::Kenong(n) => p(pitch(n, -1), KETTLE, 3.4, 0.004, 3.1, 0.2, -0.5, 0.0),
        Inst::Kempul(n) => p(pitch(n, -2), KEMPUL, 3.6, 0.007, 2.2, 0.3, 0.15, 0.0),
        Inst::Gong => p(44.5, GONG, 7.0, 0.013, 1.3, 0.75, 0.0, 0.0),
        Inst::Kendhang(d) => {
            let (f0, tau, tc, gain, knock, bend) = match d {
                Drum::Dhung => (96.0, 0.42, 0.004, 0.5, 0.01, 0.06),
                Drum::Dhah => (92.0, 0.36, 0.0035, 0.55, 0.05, 0.08),
                Drum::Tak => (318.0, 0.07, 0.0016, 0.3, 0.09, 0.02),
                Drum::Ket => (330.0, 0.025, 0.002, 0.16, 0.05, 0.0),
            };
            Play {
                bend,
                ..p(f0, MEMBRANE, tau, tc, 0.0, gain, 0.5, knock)
            }
        }
    }
}

/// A hash of the instrument and note, for each key's own small differences.
fn grain(f0: f32, k: usize) -> f32 {
    let x = (f0 * 12.9898 + k as f32 * 78.233).sin() * 43758.547;
    x.fract() * 2.0 - 1.0
}

/// Strikes `b` with `h`.
pub fn ring(b: &mut Body, h: Hit, ombak: bool, sr: f32) {
    let pl = play_of(h.inst);
    let vel = h.vel.clamp(0.05, 1.0);
    // a harder stroke: a shorter contact, so brighter
    let tc = pl.tc * (1.25 - 0.4 * vel);
    let mut n = 0;
    let nyq = sr * 0.45;
    let dead = if h.dead { 0.045 } else { 1.0 };
    for (k, &(ratio, amp, tau_k)) in pl.table.iter().enumerate() {
        // each body's ratios a little its own (cast and filed by hand)
        let ratio = if k == 0 {
            1.0
        } else {
            ratio * (1.0 + 0.012 * grain(pl.f0, k))
        };
        let f = pl.f0 * ratio;
        if f > nyq {
            break;
        }
        let tau = (pl.tau * tau_k * dead).max(0.012);
        let a = amp * contact(f, tc) * pl.gain * vel * if h.dead { 0.8 } else { 1.0 };
        // the upper modes of a big gong swell as the lowest feeds them
        let bloom = if matches!(h.inst, Inst::Gong) && k > 0 {
            1.0 - (-1.0 / ((0.18 + 0.04 * k as f32) * sr)).exp()
        } else {
            0.0
        };
        let pairs: &[(f32, f32)] = if ombak && pl.beat > 0.0 && !h.dead {
            // the two halves a beat apart: the beat slower in the upper modes' proportion
            &[(-0.5, 0.55), (0.5, 0.55)]
        } else {
            &[(0.0, 1.0)]
        };
        for &(side, share) in pairs {
            if n >= MODES {
                break;
            }
            let fk = f + side * pl.beat * (1.0 + 0.3 * k as f32);
            let w = TAU * fk / sr;
            let ph = grain(pl.f0 + side, k + 7) * PI;
            b.modes[n] = Mode {
                re: a * share * ph.cos(),
                im: a * share * ph.sin(),
                c: w.cos(),
                s: w.sin(),
                decay: (-1.0 / (tau * sr)).exp(),
                w,
                bloom,
                grown: if bloom > 0.0 { 0.0 } else { 1.0 },
            };
            n += 1;
        }
    }
    b.n = n;
    b.pan = pl.pan;
    b.age = 0.0;
    b.rise = (tc * sr * 0.5).max(1.0);
    b.click = pl.knock * vel * if h.dead { 3.5 } else { 1.0 };
    b.click_fall = (-1.0 / (0.0025 * sr)).exp();
    b.bend = pl.bend * vel;
    b.bend_fall = (-1.0 / (0.05 * sr)).exp();
    b.loud = 1.0;
    if b.bend > 0.0 {
        let k = 1.0 + b.bend;
        for m in &mut b.modes[..n] {
            m.c = (m.w * k).cos();
            m.s = (m.w * k).sin();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slendro_steps_are_near_equal() {
        for w in SLENDRO.windows(2) {
            let step = w[1].1 - w[0].1;
            assert!((220.0..270.0).contains(&step), "{step}");
        }
        assert!(pitch(6, 0) > pitch(5, 0));
        assert!((pitch(1, 1) / pitch(1, 0) - 2.0).abs() < 0.02);
    }

    #[test]
    fn a_padded_beater_is_darker() {
        assert!(contact(2000.0, 0.012) < contact(2000.0, 0.001));
    }

    #[test]
    fn every_body_rings_and_stops() {
        let mut noise = Noise::new(1);
        for inst in [
            Inst::Gong,
            Inst::Saron(3, 0),
            Inst::Kendhang(Drum::Tak),
            Inst::Kenong(6),
        ] {
            let mut b = Body::default();
            ring(
                &mut b,
                Hit {
                    inst,
                    delay: 0.0,
                    vel: 1.0,
                    dead: false,
                },
                true,
                48_000.0,
            );
            let mut peak = 0.0f32;
            for _ in 0..48_000 * 90 {
                peak = peak.max(b.tick(&mut noise).abs());
                if !b.sounding() {
                    break;
                }
            }
            // (the kenong's long ring is set softest, about 0.004 at full stroke, under the mix)
            assert!(peak > 0.002 && peak < 1.5, "{inst:?} {peak}");
            assert!(!b.sounding(), "{inst:?} still rings after 90 s");
        }
    }
}
