//! The music the four women play: one cycle of eight pulses, each woman's stroke on her own pulses of it, so
//! that the four parts interlock into one continuous pattern none of them plays alone, and over it a short
//! chanted phrase, the leader calling and the others answering.
//!
//! Attested (SOURCES.md): the women stand "in a circle or semi-circle in waist-deep water" and play pieces of
//! "a minute or two", each with "a distinct rhythm (or set of rhythms)" and "a simple chanted or intoned
//! melodic phrase", playing "in unison and in dialogue"; the strokes are slaps (flat and cupped), plunges and
//! a plough of the hand through the water, and handfuls thrown. Invented here: these four parts, the cycle
//! of eight, the tempi and the phrase (no recorded piece is copied; the syllables are vowels, not words).

/// A woman's stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// both hands driven deep: a deep cavity that closes, the low drum
    Plunge,
    /// flat palms on the surface: a wide shallow cavity, the crack
    Slap,
    /// cupped palms: a deeper pocket of air, the hollow note
    Cup,
    /// a handful scooped and thrown: the patter of the spray coming down
    Scoop,
}

/// Each seat's woman and her stroke: the bottom, right, top and left of an upright phone.
pub const PART: [Kind; 4] = [Kind::Plunge, Kind::Slap, Kind::Cup, Kind::Scoop];

/// Pulses in the cycle.
pub const PULSES: i64 = 8;

/// The pulses of the cycle a seat's woman strikes on: each her own (`interlock`), or all of them together on
/// the beat (the rule switched off: four women playing one part).
pub fn pulses(seat: usize, interlock: bool) -> &'static [i64] {
    if !interlock {
        return &[0, 2, 4, 6];
    }
    match seat % 4 {
        0 => &[0, 3, 6],
        1 => &[1, 4, 7],
        2 => &[2, 5],
        _ => &[0, 4],
    }
}

/// Whether seat `seat` strikes on pulse `n` (counted from any start: the cycle repeats).
pub fn strikes(seat: usize, n: i64, interlock: bool) -> bool {
    pulses(seat, interlock).contains(&n.rem_euclid(PULSES))
}

/// A steady pulse: pulse 0 at `start` (s, the toy's clock), `pulse` seconds apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    pub start: f64,
    pub pulse: f64,
}

impl Clock {
    /// Quarter notes a minute; the pulse is the eighth.
    pub fn new(start: f64, bpm: f64) -> Clock {
        Clock {
            start,
            pulse: 30.0 / bpm.clamp(40.0, 240.0),
        }
    }
    pub fn at(&self, n: i64) -> f64 {
        self.start + n as f64 * self.pulse
    }
    /// The pulse sounding at `t` (the last one at or before it).
    pub fn pulse_of(&self, t: f64) -> i64 {
        ((t - self.start) / self.pulse).floor().clamp(-1e9, 1e9) as i64
    }
    pub fn bar(&self) -> f64 {
        self.pulse * PULSES as f64
    }
}

/// A sung vowel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vowel {
    A,
    E,
    O,
}

/// One note of the phrase: on which pulse of its bar, how many pulses long, the pitch (semitones from D4)
/// and the vowel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub pulse: i64,
    pub len: i64,
    pub semis: i32,
    pub vowel: Vowel,
}

const fn n(pulse: i64, len: i64, semis: i32, vowel: Vowel) -> Note {
    Note {
        pulse,
        len,
        semis,
        vowel,
    }
}

/// D4, the floor of the phrase (Hz).
pub const ROOT: f32 = 293.66;

// a pentatonic on D: D E G A B (0 2 5 7 9)
const CALL: [Note; 4] = [
    n(0, 3, 7, Vowel::A),
    n(3, 1, 7, Vowel::E),
    n(4, 2, 5, Vowel::A),
    n(6, 2, 2, Vowel::O),
];
const CALL_HIGH: [Note; 4] = [
    n(0, 2, 9, Vowel::E),
    n(2, 2, 7, Vowel::A),
    n(4, 2, 5, Vowel::E),
    n(6, 2, 7, Vowel::O),
];
const ANSWER: [Note; 3] = [
    n(0, 2, 5, Vowel::E),
    n(2, 2, 2, Vowel::A),
    n(4, 4, 0, Vowel::A),
];

/// The phrase's notes for bar `bar` (bars counted from the phrase's start), and whether the whole group sings
/// them (the answer) or only the leader (the call).
pub fn phrase(bar: i64) -> (&'static [Note], bool) {
    match bar.rem_euclid(4) {
        0 => (&CALL, false),
        2 => (&CALL_HIGH, false),
        _ => (&ANSWER, true),
    }
}

/// The leader's count-in: her call on the first three quarter notes of the bar before a piece.
pub const COUNT: [i64; 3] = [0, 2, 4];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_interlock_into_every_pulse() {
        // the drum, the crack and the hollow note between them fill every pulse; the scoop doubles the beats
        let mut seen = [0; PULSES as usize];
        for s in 0..3 {
            for &p in pulses(s, true) {
                seen[p as usize] += 1;
            }
        }
        assert!(seen.iter().all(|&c| c == 1), "{seen:?}");
        assert!(strikes(3, 8, true) && strikes(3, 12, true) && !strikes(3, 9, true));
    }

    #[test]
    fn the_clock_counts_pulses() {
        let c = Clock::new(10.0, 100.0);
        assert!((c.pulse - 0.3).abs() < 1e-12);
        assert_eq!(c.pulse_of(10.0), 0);
        assert_eq!(c.pulse_of(10.29), 0);
        assert_eq!(c.pulse_of(10.31), 1);
        assert_eq!(c.pulse_of(9.9), -1);
        assert!((c.at(8) - 12.4).abs() < 1e-12);
    }
}
