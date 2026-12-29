//! The instrument and the piece: the nyunga nyunga mbira's fifteen keys as Dumisani Maraire numbered them
//! (1 to 15 from the player's left; the lower manual odd, the upper even) with their notes as Richard
//! Muranda's thesis lays them out (an instrument "in F": F doh, G re, A mi, C so, D la, E ti; no fourth),
//! and the two parts: kushaura, the one that leads, on the even pulses of a 12/8 cycle, and kutsinhira,
//! the one that answers, a pulse behind it, in the gaps. The harmony is the basic chords of Kukayiwa as
//! Muranda gives them in Maraire's numbers (right thumb 11 15 13 13 11 15 11 11 over the left thumb's
//! 5 1 1 1 5 1 3 3), split as he describes, the right thumb first and then the left; the high line on the
//! upper manual and the kutsinhira's own notes are ours (SOURCES.md).

/// The keys, from the player's left: (Maraire's number, the upper manual?, the note as semitones from F3).
/// Lower: 1 A, 3 G, 5 F, 7 A, (low), 9 F, (the lowest), 11 C, 13 D, 15 E (an octave below the left's);
/// upper: 2 E, 4 D, 6 C, 8 F' (the highest, in the middle), 10 C, 12 D, 14 E.
pub const KEYS: [(u8, bool, i32); 15] = [
    (1, false, 16),
    (2, true, 23),
    (3, false, 14),
    (4, true, 21),
    (5, false, 12),
    (6, true, 19),
    (7, false, 4),
    (8, true, 24),
    (9, false, 0),
    (10, true, 19),
    (11, false, 7),
    (12, true, 21),
    (13, false, 9),
    (14, true, 23),
    (15, false, 11),
];

/// The lowest key, F3 (Hz): "Lowest note is F" (mbira.org's listings); the octave is our reading.
pub const F3: f64 = 174.614;

/// Each instrument's tuning by hand, cents off equal temperament for each key (a maker tunes by ear and a
/// file; two instruments never agree exactly, so the parts beat a little against each other).
const CENTS: [[f64; 15]; 2] = [
    [
        4.0, -3.0, 2.0, 5.0, -2.0, 3.0, -4.0, 1.0, 0.0, -5.0, 3.0, -1.0, 2.0, 6.0, -3.0,
    ],
    [
        -2.0, 4.0, -5.0, 1.0, 3.0, -4.0, 2.0, -3.0, 5.0, 2.0, -2.0, 4.0, -6.0, -1.0, 3.0,
    ],
];

/// A key's frequency on instrument `m` (Hz).
pub fn freq(m: usize, k: usize) -> f64 {
    let semis = KEYS[k].2 as f64 + CENTS[m % 2][k] / 100.0;
    F3 * (semis / 12.0).exp2()
}

/// The index (0..15) of the key Maraire numbered `n`.
pub const fn key(n: u8) -> usize {
    (n - 1) as usize
}

/// One pulse a second, about seven: a 12/8 cycle of 48 pulses in some seven seconds.
pub const PULSE: f64 = 0.15;
/// Pulses in a cycle: four phrases of twelve.
pub const CYCLE: usize = 48;

/// A part's note: the key and how hard (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub key: usize,
    pub vel: f32,
}

/// The eight split chords of the basic pattern: (the right thumb's key, the left thumb's).
const CHORDS: [(u8, u8); 8] = [
    (11, 5),
    (15, 1),
    (13, 1),
    (13, 1),
    (11, 5),
    (15, 1),
    (11, 3),
    (11, 3),
];

/// The kushaura's high line: a key on the upper manual for each chord (the right index finger), ours.
const HIGH: [u8; 8] = [8, 14, 12, 12, 8, 14, 10, 10];
/// The kutsinhira's high line, a note against each of the kushaura's, ours.
const ANSWER: [u8; 8] = [10, 2, 4, 6, 10, 2, 14, 2];

/// Part `m` (0 kushaura, 1 kutsinhira) on its own pulse `j` of the chord (0, 1, 2: the right thumb, the left
/// thumb, the high line), for chord `c`.
fn voice(m: usize, c: usize, j: usize, full: bool) -> Option<Note> {
    let (r, l) = CHORDS[c % 8];
    let (n, vel) = match (m, j) {
        (0, 0) => (r, 0.85),
        (0, 1) => (l, 0.72),
        (0, _) => (HIGH[c % 8], 0.55),
        // the answer leans on the chord's other note first, and plays its high line only when the playing is full
        (_, 0) => (l, 0.7),
        (_, 1) => (r, 0.62),
        (_, _) if full => (ANSWER[c % 8], 0.5),
        _ => return None,
    };
    Some(Note { key: key(n), vel })
}

/// What part `m` plays on pulse `p` of the cycle, if anything. The kushaura plays the even pulses, the
/// kutsinhira the odd ones (a pulse behind), or the same even ones with `interlock` off.
pub fn part(m: usize, p: usize, interlock: bool, full: bool) -> Option<Note> {
    let p = p % CYCLE;
    let own = if m == 1 && interlock {
        if p.is_multiple_of(2) {
            return None;
        }
        p - 1
    } else {
        if p % 2 == 1 {
            return None;
        }
        p
    };
    // six pulses a chord: three notes of each part
    let c = own / 6;
    let j = (own % 6) / 2;
    voice(m, c, j, full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_has_no_fourth_and_spans_two_octaves() {
        for &(_, _, s) in &KEYS {
            // degrees 1 2 3 5 6 7 of F: F G A C D E
            assert!([0, 2, 4, 7, 9, 11].contains(&s.rem_euclid(12)), "{s}");
        }
        let hi = KEYS.iter().map(|k| k.2).max().unwrap();
        assert_eq!(hi, 24);
        assert_eq!(KEYS[key(9)].2, 0);
        assert_eq!(KEYS[key(8)].2, 24);
    }

    #[test]
    fn the_parts_interlock() {
        for p in 0..CYCLE {
            let a = part(0, p, true, true).is_some();
            let b = part(1, p, true, true).is_some();
            assert!(a != b, "pulse {p}");
        }
        // with the interlock off the answer plays on the lead's pulses
        assert!(part(1, 0, false, true).is_some());
        assert!(part(1, 1, false, true).is_none());
    }

    #[test]
    fn tuning_is_near_equal_temperament() {
        let f = freq(0, key(8));
        assert!((f / (F3 * 4.0) - 1.0).abs() < 0.01);
    }
}
