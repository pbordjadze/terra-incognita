//! The bells: which notes they ring, how each mode answers where the mallet lands, and where each hangs.
//!
//! The set of Marquis Yi of Zeng (Leigudun Tomb 1, Suizhou, 433 BCE) hangs 64 bells and the bo bell on
//! three tiers of an L-shaped rack. Here are two tiers' worth for a phone: six bells of the middle tier
//! (the melody, played with T-shaped wooden mallets) and four big bells of the bottom tier (the bass, played
//! with long wooden poles). Each bell is almond-shaped in section, so each of its modes is a pair: struck at
//! the centre of its striking face (zhenggu) it rings its A-tone; struck at the side (cegu), its B-tone, a
//! third above. The faces here give the pentatonic on C that the set gives over five octaves; the sides each
//! a third above, major or minor as the bell is cast (SOURCES.md says which choices are ours).
//!
//! The modes are measured: the spectrum of a niuzhong of the Taichung replica struck at its face and at its
//! side (Wang et al., 2022, table 2): the same twelve modes either way, in different strengths.

/// A bell's notes and where it hangs.
#[derive(Clone, Copy, Debug)]
pub struct Bell {
    /// the A-tone (struck at the centre) and the B-tone (at the side), Hz
    pub face: f32,
    pub side: f32,
    /// the tier: 0 the middle tier's melody, 1 the bottom tier's bass
    pub tier: usize,
}

/// C4 D4 E4 G4 A4 C5 at the centres; E4 F4 G4 B4 C5 E5 at the sides.
pub const MIDDLE: [(f32, f32); 6] = [
    (261.63, 329.63),
    (293.66, 349.23),
    (329.63, 392.00),
    (392.00, 493.88),
    (440.00, 523.25),
    (523.25, 659.26),
];
/// C3 D3 G3 A3 at the centres; E3 F3 B3 C4 at the sides.
pub const BOTTOM: [(f32, f32); 4] = [
    (130.81, 164.81),
    (146.83, 174.61),
    (196.00, 246.94),
    (220.00, 261.63),
];
pub const COUNT: usize = MIDDLE.len() + BOTTOM.len();

pub fn bell(i: usize) -> Bell {
    let i = i.min(COUNT - 1);
    if i < MIDDLE.len() {
        Bell {
            face: MIDDLE[i].0,
            side: MIDDLE[i].1,
            tier: 0,
        }
    } else {
        let (face, side) = BOTTOM[i - MIDDLE.len()];
        Bell {
            face,
            side,
            tier: 1,
        }
    }
}

/// The measured bell's modes (Hz; A-tone 1099, B-tone 1376) and their levels (dB) struck at the face and at
/// the side; `None` where the mode didn't show above the noise. Wang et al. 2022, table 2, three strikes
/// averaged.
pub const MODES: [(f32, Option<f32>, Option<f32>); 12] = [
    (1099.0, Some(66.2), Some(49.5)),
    (1376.0, Some(51.0), Some(70.2)),
    (2852.0, Some(48.9), Some(51.5)),
    (2885.0, Some(42.7), Some(38.7)),
    (2955.0, Some(57.5), Some(52.8)),
    (3100.0, Some(38.2), Some(41.9)),
    (4396.0, None, Some(41.7)),
    (4452.0, None, Some(33.3)),
    (4532.0, Some(32.0), None),
    (4623.0, Some(24.1), Some(41.8)),
    (4968.0, Some(26.9), Some(40.2)),
    (5174.0, Some(36.3), None),
];
pub const PARTIALS: usize = MODES.len();

/// Where on the striking face (-1 the left corner, 0 the centre, 1 the right) the side points are.
pub const SIDE_AT: f32 = 0.62;
/// How wide (in the same measure) a strike point's sweet spot is.
const SPOT: f32 = 0.24;

/// How much the centre's modes and the side's modes a strike at `x` across the face rings (0..1 each). The
/// centre is near a node of the B-modes, so a centre strike rings little B-tone (the replica: 15 dB down); a side strike rings a little of
/// the A-tone (the replica: 17 to 21 dB down); between, a little of both, and more of the mallet's knock.
pub fn reach(x: f32) -> (f32, f32) {
    let x = if x.is_finite() {
        x.clamp(-1.2, 1.2)
    } else {
        0.0
    };
    let f = (-(x / SPOT).powi(2)).exp();
    let s = (-((x.abs() - SIDE_AT) / SPOT).powi(2)).exp();
    (f, s)
}

/// The strike counts as at the side (for the game's ear and the hint) past halfway to the side point.
pub fn is_side(x: f32) -> bool {
    x.abs() > SIDE_AT * 0.5
}

fn db(l: Option<f32>) -> f32 {
    l.map(|l| 10f32.powf((l - 70.2) / 20.0)).unwrap_or(0.0)
}

/// One mode of one strike: its frequency (Hz), loudness and ring time (seconds to fall 60 dB).
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub hz: f32,
    pub amp: f32,
    pub t60: f32,
}

/// How the rules are set (the switches).
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    /// the almond section: two tones a bell (off: a round bell, one tone wherever it's struck)
    pub almond: bool,
    /// the bosses (mei) that damp the upper modes (off: they ring on)
    pub bosses: bool,
    /// the founders' filing in tune (off: each bell as it came from the mould)
    pub filed: bool,
}

impl Default for Cast {
    fn default() -> Cast {
        Cast {
            almond: true,
            bosses: true,
            filed: true,
        }
    }
}

/// How far each bell came out of the mould off its note, in semitones (an invented spread of a third of a
/// semitone each way, fixed so the same bell is always the same wrong).
const AS_CAST: [f32; COUNT] = [
    0.31, -0.22, 0.37, -0.34, 0.18, -0.28, -0.33, 0.27, -0.19, 0.35,
];

/// The modes a strike at `x` on bell `i` rings, as `cast` has the rules, into `out`: the count written.
pub fn strike_modes(i: usize, x: f32, force: f32, cast: Cast, out: &mut [Mode; PARTIALS]) -> usize {
    let b = bell(i);
    let (mut f, mut s) = reach(x);
    let detune = if cast.filed {
        1.0
    } else {
        2f32.powf(AS_CAST[i.min(COUNT - 1)] / 12.0)
    };
    // a round bell: its pairs are one mode each, and it rings the same wherever it's struck
    let (fa, fb) = if cast.almond {
        (b.face, b.side)
    } else {
        f = 1.0;
        s = 0.0;
        (b.face, b.face)
    };
    // the upper modes scale with the bell (from the measured bell's tones' middle)
    let up = (fa * fb).sqrt() / (1099.0f32 * 1376.0).sqrt();
    // the bell's ring time: low bells ring longest (seconds for the A-tone to fall 60 dB)
    let base = 5.5 * (196.0 / fa).powf(0.45);
    let mut n = 0;
    for (k, &(hz, lf, ls)) in MODES.iter().enumerate() {
        let hz = match k {
            0 => fa,
            1 => fb,
            _ => hz * up,
        } * detune;
        // the wooden mallet is soft: it rolls off the highest modes
        let mallet = 1.0 / (1.0 + (hz / (2600.0 + 2200.0 * force)).powi(2));
        let amp = (db(lf) * f + db(ls) * s) * mallet * force;
        if amp < 1e-4 || hz > 16000.0 {
            continue;
        }
        // the bosses damp the upper modes hard; the side's B-tone rings shorter than the A-tone
        // (the replica's decay rates)
        let mut t60 = base * (fa / hz).powf(if cast.bosses { 1.3 } else { 0.35 });
        if k == 1 && cast.almond {
            t60 *= 0.65;
        }
        if !cast.almond {
            t60 *= 1.6;
        }
        out[n] = Mode { hz, amp, t60 };
        n += 1;
    }
    n
}

/// A bell's place on the screen (points): its centre across, the top of its body, its body's width and
/// height, and the beam it hangs from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub cx: f64,
    pub top: f64,
    pub w: f64,
    pub h: f64,
    pub beam: f64,
}

impl Place {
    /// Where across the face (−1..1) and whether it's on this bell's part of the rack, for a point.
    pub fn across(&self, p: [f64; 2]) -> f64 {
        (p[0] - self.cx) / (self.w * 0.5)
    }
    /// The striking point at `x` across (the band near the mouth), in points.
    pub fn spot(&self, x: f32) -> [f64; 2] {
        let x = x as f64;
        [
            self.cx + x * self.w * 0.5 * 0.86,
            self.top + self.h * (0.80 - 0.07 * x * x),
        ]
    }
    /// The bell's slot: the part of the screen a finger may strike it in.
    pub fn slot(&self, gap: f64) -> [f64; 4] {
        [
            self.cx - self.w * 0.5 - gap * 0.5,
            self.beam,
            self.w + gap,
            self.top + self.h * 1.12 - self.beam,
        ]
    }
}

/// The rack laid out for a screen `size` points.
#[derive(Clone, Debug, Default)]
pub struct Rack {
    pub places: Vec<Place>,
    /// each tier's beam (y), and its gap between bells
    pub beams: [f64; 2],
    pub gaps: [f64; 2],
    pub size: [f64; 2],
}

impl Rack {
    pub fn new(size: [f64; 2]) -> Rack {
        let [w, h] = [size[0].max(1.0), size[1].max(1.0)];
        // clear of the frame's corner buttons at the top, and the foot for the drum and the marks
        let top = (h * 0.11).clamp(10.0, 120.0);
        let foot = (h * 0.12).clamp(8.0, 130.0);
        let body = (h - top - foot).max(10.0);
        let tiers = [body * 0.40, body * 0.60];
        let mut places = Vec::with_capacity(COUNT);
        let mut beams = [0.0; 2];
        let mut gaps = [0.0; 2];
        let margin = (w * 0.05).max(4.0);
        for tier in 0..2 {
            let n = if tier == 0 {
                MIDDLE.len()
            } else {
                BOTTOM.len()
            };
            let beam = top + if tier == 0 { 0.0 } else { tiers[0] } + tiers[tier] * 0.04;
            beams[tier] = beam;
            let slot = (w - 2.0 * margin) / n as f64;
            gaps[tier] = slot * 0.14;
            let low = if tier == 0 { MIDDLE[0].0 } else { BOTTOM[0].0 };
            for k in 0..n {
                let i = if tier == 0 { k } else { MIDDLE.len() + k };
                let b = bell(i);
                // a bell's size goes as its note's wavelength, gentler on a phone than in bronze
                let grow = (low / b.face).powf(0.32) as f64;
                let bw0 = slot * 0.86;
                let bh0 = (tiers[tier] * 0.70).min(bw0 * 2.0);
                let (bw, bh) = (bw0 * (0.78 + 0.22 * grow), bh0 * (0.70 + 0.30 * grow));
                // the shank and its hook above the body
                let hang = tiers[tier] * 0.13;
                places.push(Place {
                    cx: margin + slot * (k as f64 + 0.5),
                    top: beam + hang,
                    w: bw,
                    h: bh,
                    beam,
                });
            }
        }
        Rack {
            places,
            beams,
            gaps,
            size: [w, h],
        }
    }

    /// The bell under a point (its slot), and where across its face (−1..1); a point between a tier's
    /// bells strikes the nearer at its edge.
    pub fn hit(&self, p: [f64; 2]) -> Option<(usize, f32)> {
        if !(p[0].is_finite() && p[1].is_finite()) {
            return None;
        }
        for (i, pl) in self.places.iter().enumerate() {
            let [x, y, w, h] = pl.slot(self.gaps[bell(i).tier]);
            if p[0] >= x && p[0] <= x + w && p[1] >= y && p[1] <= y + h {
                return Some((i, pl.across(p).clamp(-1.2, 1.2) as f32));
            }
        }
        if p[1] < self.beams[0] - 8.0 || p[1] > self.floor() {
            return None;
        }
        let tier = self.tier_at(p[1]);
        let (from, to) = if tier == 0 {
            (0, MIDDLE.len())
        } else {
            (MIDDLE.len(), COUNT)
        };
        (from..to)
            .min_by(|&a, &b| {
                let d = |i: usize| (self.places[i].cx - p[0]).abs();
                d(a).total_cmp(&d(b))
            })
            .map(|i| (i, self.places[i].across(p).clamp(-0.9, 0.9) as f32))
    }

    /// Below this (points) is the floor: the drum and the players, under the bottom tier's mouths.
    pub fn floor(&self) -> f64 {
        self.places[MIDDLE.len()..]
            .iter()
            .map(|p| p.top + p.h * 1.08)
            .fold(self.beams[1], f64::max)
    }

    /// The tier a point is in (by height), for a finger that missed every bell.
    pub fn tier_at(&self, y: f64) -> usize {
        if y < self.beams[1] {
            0
        } else {
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_rings_a_side_rings_b() {
        let mut m = [Mode::default(); PARTIALS];
        let n = strike_modes(0, 0.0, 1.0, Cast::default(), &mut m);
        let a = m[..n].iter().find(|m| (m.hz - 261.63).abs() < 1.0).unwrap();
        let b = m[..n].iter().find(|m| (m.hz - 329.63).abs() < 1.0);
        assert!(b.map(|b| b.amp < a.amp * 0.25).unwrap_or(true));
        let n = strike_modes(0, SIDE_AT, 1.0, Cast::default(), &mut m);
        let a = m[..n].iter().find(|m| (m.hz - 261.63).abs() < 1.0).unwrap();
        let b = m[..n].iter().find(|m| (m.hz - 329.63).abs() < 1.0).unwrap();
        assert!(b.amp > a.amp * 4.0);
    }

    #[test]
    fn every_bell_has_a_place_and_is_hit_there() {
        let r = Rack::new([390.0, 844.0]);
        assert_eq!(r.places.len(), COUNT);
        for (i, p) in r.places.iter().enumerate() {
            let s = p.spot(0.0);
            assert_eq!(r.hit(s).map(|h| h.0), Some(i));
        }
        assert!(r.hit([f64::NAN, 1.0]).is_none());
    }
}
