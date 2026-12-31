//! The pan: a low-C tenor (lead) pan's 29 notes as they lie in its face, in Anthony Williams's fourths and
//! fifths (Laventille, 1950s; the standard lead pan's layout since): round the outer circle twelve notes a
//! fifth apart from C4, the middle circle the same twelve an octave up, each inside its own name, and the
//! inner circle the first five notes of the chromatic scale in the third octave, C6 to E6 (Hansen and
//! Rossing, "The Caribbean Steelpan, and some Offsprings", Forum Acusticum 2005: "Note arrangement usually
//! follows a circle of fifths and fourths with the middle circle following the outer note circle in
//! octaves, and the inner circle in turn following with the first five notes of the chromatic scale in a
//! third octave").
//!
//! The face is a unit disc seen from above, the player standing at its foot: C4 at the far side (the top of
//! the screen), the fifths going clockwise. Each note is an ellipse, longer along the radius, larger the lower
//! it is ("The larger the oval, the lower the tone"), bounded by the chisel's groove.
//!
//! A note's lowest three partials are tuned 1:2:3, an octave and a twelfth ("Usually the lowest three
//! partials are tuned in octaves and twelfth", Hansen and Rossing), so a note's third partial is its
//! neighbour's second and the inner note's first: striking C4 sets G5 and C5 ringing a little, which is the
//! pan's own coupling (their G5 at 831 Hz, "the second partial of the adjacent G4 ... and also with the
//! third partial of the C4").

use std::f64::consts::{PI, TAU};

/// The fifths from C, as pitch classes (0 = C): C G D A E B F# C# G# D# A# F.
pub const FIFTHS: [u8; 12] = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5];

/// The same twelve in chromatic order: the face with its fourths and fifths switched off.
pub const CHROMATIC: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

/// The pitch classes' names, chromatic from C.
pub const NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "G#", "A", "Bb", "B",
];

/// How many notes: 12 + 12 + 5.
pub const COUNT: usize = 29;

/// One note area on the face.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// its centre on the face (unit disc; x right, y down the screen, toward the player)
    pub at: [f64; 2],
    /// half its length along the radius, and across it
    pub long: f64,
    pub wide: f64,
    /// the radius's direction (radians, screen: 0 right, π/2 down)
    pub angle: f64,
    /// 0 outer, 1 middle, 2 inner
    pub ring: usize,
    /// its place round the ring (0..12), the slot its pitch is laid in
    pub slot: usize,
}

/// The face's dents: where they are never changes; which pitch each holds does (`Layout`).
pub fn notes() -> [Note; COUNT] {
    let mut out = [Note {
        at: [0.0; 2],
        long: 0.0,
        wide: 0.0,
        angle: 0.0,
        ring: 0,
        slot: 0,
    }; COUNT];
    for (i, n) in out.iter_mut().enumerate() {
        let (ring, slot) = match i {
            0..=11 => (0, i),
            12..=23 => (1, i - 12),
            // the inner five sit inside C, C#, D, Eb and E: slots 0, 7, 2, 9 and 4 round the fifths
            _ => (2, [0, 7, 2, 9, 4][i - 24]),
        };
        let a = -PI / 2.0 + TAU * slot as f64 / 12.0;
        let (r, long, wide) = match ring {
            0 => (0.745, 0.205, 0.172),
            1 => (0.445, 0.112, 0.103),
            _ => (0.19, 0.083, 0.072),
        };
        *n = Note {
            at: [r * a.cos(), r * a.sin()],
            long,
            wide,
            angle: a,
            ring,
            slot,
        };
    }
    out
}

/// The note under a point of the face, if it lies in one: its index. `slack` grows each ellipse (1.0: the
/// groove itself), so a finger near a note still finds it.
pub fn under(notes: &[Note; COUNT], p: [f64; 2], slack: f64) -> Option<usize> {
    let mut best = None;
    let mut best_d = f64::MAX;
    for (i, n) in notes.iter().enumerate() {
        let d = ellipse(n, p);
        if d < slack * slack && d < best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best
}

/// Where `p` lies against a note's oval: below 1 inside, squared.
pub fn ellipse(n: &Note, p: [f64; 2]) -> f64 {
    let d = [p[0] - n.at[0], p[1] - n.at[1]];
    let (c, s) = (n.angle.cos(), n.angle.sin());
    let along = d[0] * c + d[1] * s;
    let across = -d[0] * s + d[1] * c;
    (along / n.long).powi(2) + (across / n.wide).powi(2)
}

/// Which pitch each dent holds, as MIDI numbers: the fourths and fifths, or (switched off) the same notes laid
/// round in chromatic order, so neighbours are a semitone apart.
pub fn pitches(fifths: bool) -> [u8; COUNT] {
    let order = if fifths { FIFTHS } else { CHROMATIC };
    let mut out = [0u8; COUNT];
    for (i, o) in out.iter_mut().enumerate() {
        *o = match i {
            0..=11 => 60 + order[i],
            12..=23 => 72 + order[i - 12],
            // the inner five are the chromatic C6..E6 either way, inside their names when in fifths
            _ => 84 + [0, 1, 2, 3, 4][i - 24],
        };
    }
    if !fifths {
        // laid chromatically, the inner five go inside the slots that now hold C, C#, D, Eb and E: the same
        // dents, just new pitches (the face's dents never move)
        for (k, i) in (24..COUNT).enumerate() {
            out[i] = 84 + k as u8;
        }
    }
    out
}

/// A MIDI note's frequency, A4 = 440 Hz.
pub fn hz(midi: u8) -> f64 {
    440.0 * 2f64.powf((midi as f64 - 69.0) / 12.0)
}

/// The notes whose tuned partials meet `midi`'s (an octave, a twelfth, or the fundamental below one of
/// them): each with which of its partials (1..3) rings and how strongly. The pan's coupling.
pub fn rings_with(pitches: &[u8; COUNT], midi: u8) -> [(usize, u8, f32); 4] {
    let mut out = [(usize::MAX, 0u8, 0.0f32); 4];
    let mut k = 0;
    // the struck note's partials as semitones above it: 0, 12, 19
    for (i, &m) in pitches.iter().enumerate() {
        if m == midi || k == out.len() {
            continue;
        }
        // which of the other note's partials lands on one of ours
        for (pk, up) in [(1u8, 0i32), (2, 12), (3, 19)] {
            let theirs = m as i32 + up;
            let hit = [0i32, 12, 19]
                .iter()
                .any(|ours| midi as i32 + ours == theirs);
            if hit {
                // their fundamental on our partial rings best; a shared overtone, less
                let w = if pk == 1 { 0.10 } else { 0.05 };
                out[k] = (i, pk, w);
                k += 1;
                break;
            }
        }
        if k == out.len() {
            break;
        }
    }
    out
}

/// The colour of a pitch class: its place round the fifths, as a wheel of D'Avino's bright enamels, so the
/// face in fifths paints as one turning wheel and a chord's notes are neighbouring colours.
pub fn colour(pc: u8) -> [f32; 3] {
    let k = FIFTHS.iter().position(|&f| f == pc % 12).unwrap_or(0);
    PAINTS[k]
}

/// Twelve paints, round the fifths: the strong, flat colours of 1960s hobby enamels and poster paint.
pub const PAINTS: [[f32; 3]; 12] = [
    [0.86, 0.13, 0.12], // C: vermilion
    [0.95, 0.42, 0.08], // G: orange
    [0.98, 0.76, 0.10], // D: chrome yellow
    [0.62, 0.78, 0.16], // A: lime
    [0.12, 0.60, 0.28], // E: emerald
    [0.05, 0.56, 0.58], // B: turquoise
    [0.10, 0.38, 0.78], // F#: cobalt
    [0.20, 0.20, 0.58], // C#: ultramarine
    [0.50, 0.20, 0.62], // G#: violet
    [0.80, 0.22, 0.55], // Eb: magenta
    [0.96, 0.52, 0.62], // Bb: pink
    [0.64, 0.10, 0.20], // F: crimson
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_fifths() {
        let p = pitches(true);
        for i in 0..12 {
            let a = p[i] as i32;
            let b = p[(i + 1) % 12] as i32;
            assert_eq!((b - a).rem_euclid(12), 7);
            // the middle note is the outer one an octave up
            assert_eq!(p[12 + i] as i32 - a, 12);
        }
    }

    #[test]
    fn notes_do_not_overlap_their_neighbours() {
        let n = notes();
        for i in 0..COUNT {
            for j in 0..COUNT {
                if i != j {
                    assert!(ellipse(&n[j], n[i].at) > 1.0, "{i} inside {j}");
                }
            }
            assert_eq!(under(&n, n[i].at, 1.0), Some(i));
        }
    }

    #[test]
    fn c4_rings_its_octave_and_twelfth() {
        let p = pitches(true);
        let r = rings_with(&p, 60);
        let hit: Vec<u8> = r
            .iter()
            .filter(|x| x.0 != usize::MAX)
            .map(|x| p[x.0])
            .collect();
        assert!(hit.contains(&72), "{hit:?}");
        assert!(hit.contains(&79), "{hit:?}");
    }
}
