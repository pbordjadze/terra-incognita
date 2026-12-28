//! The calls a lyrebird copies, each as the two graphs of Grainger and Cross's Kangaroo-Pouch machine
//! would carry it: a pitch graph (the top edge of a piece of coloured paper cut into hills and dales, ridden
//! by a tone arm that turns an oscillator's pitch) and a tone-strength graph (pink paper, ridden the same
//! way, turning its loudness). The same two curves cut the paper on the screen and drive the sound, so the
//! picture is the score.
//!
//! The shapes follow what the models sing (SOURCES.md): the songs a male sings in his recital, to be heard
//! far off, and the alarm calls he sings only while dancing on his mound (Dalziell, Welbergen & Magrath
//! 2022). Pitch is 0..1 on the oscillator's dial ([`hz`]); strength 0..1.

/// How the birds are singing: a recital of other birds' songs, or the dance's alarm calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Recital,
    Dance,
}

/// How many calls each bird has (its four buttons).
pub const CALLS: usize = 4;

/// What one call is: its models' names (for SOURCES and the screen reader) and how long it lasts.
pub struct Call {
    pub name: &'static str,
    pub seconds: f32,
}

pub const RECITAL: [Call; CALLS] = [
    Call {
        name: "eastern whipbird",
        seconds: 0.95,
    },
    Call {
        name: "laughing kookaburra",
        seconds: 1.05,
    },
    Call {
        name: "grey shrike-thrush",
        seconds: 0.9,
    },
    Call {
        name: "pilotbird",
        seconds: 0.8,
    },
];

pub const DANCE: [Call; CALLS] = [
    Call {
        name: "white-browed scrubwren",
        seconds: 0.6,
    },
    Call {
        name: "brown thornbill",
        seconds: 0.62,
    },
    Call {
        name: "eastern whipbird's alarm",
        seconds: 0.5,
    },
    Call {
        name: "eastern yellow robin's alarm",
        seconds: 0.62,
    },
];

pub fn call(mode: Mode, k: usize) -> &'static Call {
    let k = k % CALLS;
    match mode {
        Mode::Recital => &RECITAL[k],
        Mode::Dance => &DANCE[k],
    }
}

/// The oscillator's frequency for a place on the pitch graph: 330 Hz at its foot to 3.3 kHz at its top,
/// evenly in octaves (a dial marked in pitch, as Grainger's graph paper was).
pub fn hz(p: f32) -> f32 {
    330.0 * 10f32.powf(p.clamp(0.0, 1.0))
}

/// A note of a call: from `a` to `b` (shares of the call), its pitch gliding `p0` to `p1`.
#[derive(Clone, Copy)]
struct Note {
    a: f32,
    b: f32,
    p0: f32,
    p1: f32,
}

const fn n(a: f32, b: f32, p0: f32, p1: f32) -> Note {
    Note { a, b, p0, p1 }
}

// eastern whipbird: a long whistle, then the whip-crack, a sweep up almost too fast to follow
const WHIP: [Note; 2] = [n(0.02, 0.6, 0.40, 0.47), n(0.66, 0.76, 0.18, 1.0)];
// grey shrike-thrush: three pips on one note, then a rich "ho-eee" sliding up
const SHRIKE: [Note; 5] = [
    n(0.02, 0.1, 0.56, 0.58),
    n(0.16, 0.24, 0.56, 0.58),
    n(0.3, 0.38, 0.56, 0.58),
    n(0.48, 0.62, 0.36, 0.3),
    n(0.64, 0.96, 0.32, 0.82),
];
// pilotbird: "guinea-a-week", the last note a long slide up
const PILOT: [Note; 3] = [
    n(0.02, 0.2, 0.5, 0.56),
    n(0.27, 0.37, 0.36, 0.34),
    n(0.45, 0.94, 0.44, 0.9),
];
// eastern whipbird's alarm: two hard low "chuk"s
const CHUK: [Note; 2] = [n(0.04, 0.26, 0.34, 0.2), n(0.52, 0.74, 0.32, 0.18)];
// eastern yellow robin's alarm: a piped note, "chop chop chop"
const CHOP: [Note; 3] = [
    n(0.03, 0.17, 0.52, 0.5),
    n(0.37, 0.51, 0.52, 0.5),
    n(0.71, 0.85, 0.52, 0.5),
];

/// A strength's rise and fall inside a note, `w` the share it takes to rise.
fn swell(u: f32, a: f32, b: f32) -> f32 {
    let w = ((b - a) * 0.25).min(0.03).max(1e-4);
    ((u - a) / w).min((b - u) / w).clamp(0.0, 1.0)
}

/// The two graphs read through a list of notes: inside a note its glide, between notes the edge runs
/// straight on to the next one's start (the arm rides it with the strength at nothing).
fn through(notes: &[Note], u: f32) -> (f32, f32) {
    let mut prev: Option<&Note> = None;
    for note in notes {
        if u < note.a {
            let p = match prev {
                Some(q) => {
                    let s = (u - q.b) / (note.a - q.b).max(1e-4);
                    q.p1 + (note.p0 - q.p1) * s
                }
                None => note.p0,
            };
            return (p, 0.0);
        }
        if u <= note.b {
            let s = (u - note.a) / (note.b - note.a).max(1e-4);
            return (note.p0 + (note.p1 - note.p0) * s, swell(u, note.a, note.b));
        }
        prev = Some(note);
    }
    (prev.map_or(0.4, |q| q.p1), 0.0)
}

/// A laugh of `k` rising-and-falling "ha"s, louder and higher in the middle (the kookaburra).
fn laugh(u: f32) -> (f32, f32) {
    let k = 9.0;
    let x = (u / 0.96).clamp(0.0, 1.0) * k;
    let i = x.floor();
    let f = x - i;
    let arc = (std::f32::consts::PI * (i + 0.5) / k).sin();
    let centre = 0.22 + 0.36 * arc;
    // each "ha" leaps up and falls back
    let tri = 1.0 - (2.0 * f - 0.6).abs().min(1.0);
    let p = centre + 0.13 * tri;
    let s = if f < 0.72 && u < 0.96 {
        (0.55 + 0.45 * arc) * (f / 0.08).min((0.72 - f) / 0.12).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p, s)
}

/// A scolding churr: one buzzing note, its pitch shaken fast (the scrubwren).
fn churr(u: f32) -> (f32, f32) {
    let shake = (u * 46.0 * std::f32::consts::TAU).sin();
    let p = 0.66 + 0.05 * shake - 0.06 * u;
    let s = swell(u, 0.03, 0.92) * (0.62 + 0.38 * (u * 23.0 * std::f32::consts::TAU).sin().abs());
    (p, s)
}

/// Sharp downward flicks, "tchik tchik" (the thornbill).
fn tchik(u: f32) -> (f32, f32) {
    let x = u / 0.24;
    let i = x.floor();
    let f = x - i;
    if i >= 4.0 {
        return (0.78, 0.0);
    }
    let p = 0.9 - 0.16 * (f / 0.3).min(1.0);
    let s = if f < 0.3 {
        (f / 0.04).min((0.3 - f) / 0.06).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p, s)
}

/// Call `k` read at share `u` of its length: (pitch 0..1, strength 0..1).
pub fn graph(mode: Mode, k: usize, u: f32) -> (f32, f32) {
    let u = if u.is_finite() {
        u.clamp(0.0, 1.0)
    } else {
        0.0
    };
    match (mode, k % CALLS) {
        (Mode::Recital, 0) => through(&WHIP, u),
        (Mode::Recital, 1) => laugh(u),
        (Mode::Recital, 2) => through(&SHRIKE, u),
        (Mode::Recital, _) => through(&PILOT, u),
        (Mode::Dance, 0) => churr(u),
        (Mode::Dance, 1) => tchik(u),
        (Mode::Dance, 2) => through(&CHUK, u),
        (Mode::Dance, _) => through(&CHOP, u),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_graph_stays_on_its_paper() {
        for mode in [Mode::Recital, Mode::Dance] {
            for k in 0..CALLS {
                let mut loud = 0.0f32;
                for i in 0..=400 {
                    let (p, s) = graph(mode, k, i as f32 / 400.0);
                    assert!((0.0..=1.0).contains(&p), "{mode:?} {k} pitch {p}");
                    assert!((0.0..=1.0).contains(&s), "{mode:?} {k} strength {s}");
                    loud = loud.max(s);
                }
                assert!(loud > 0.5, "{mode:?} {k} is never heard");
                // a call ends silent, so the next can follow without a click
                assert!(graph(mode, k, 1.0).1 < 0.05, "{mode:?} {k}");
            }
        }
    }
}
