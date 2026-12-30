//! The songs: a kind of song for each region's dawn singers, and each phrase made from it as a short score of
//! whistled notes (a pitch gliding from one frequency to another, a warble, a loudness, a rasp) for the sound
//! to play. The kinds are drawn after what the field guides say of each bird's song (SOURCES.md, "The
//! birds"): a phrase's shape, its range and pace; no recording is used.

use toy_kit::voice::Noise;

/// Most notes in a phrase.
pub const NOTES: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Note {
    /// seconds from the phrase's start, and long
    pub t0: f32,
    pub dur: f32,
    /// Hz at the start and the end of the note
    pub f0: f32,
    pub f1: f32,
    /// a warble on it: its rate (Hz) and depth (a share of the pitch)
    pub wob: f32,
    pub depth: f32,
    pub amp: f32,
    /// 0 a pure whistle .. 1 a rasp (the kookaburra's laugh)
    pub harsh: f32,
    /// the pitch's arch over the note: up by this share at its middle (down if less than 0), so a note is a
    /// slur, not a straight sweep
    pub bend: f32,
    /// where the arch peaks: 1 its middle, under 1 early (a note that hooks up and falls away), over 1 late
    pub skew: f32,
    /// a trill's beat (Hz): the note pulsed that fast, a run of syllables too quick to count (0 none)
    pub beat: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Phrase {
    pub notes: [Note; NOTES],
    pub n: usize,
}

impl Phrase {
    pub fn len(&self) -> f32 {
        self.notes[..self.n]
            .iter()
            .map(|n| n.t0 + n.dur)
            .fold(0.0, f32::max)
    }

    fn push(&mut self, n: Note) {
        if self.n < NOTES && n.dur > 0.0 && n.f0.is_finite() && n.f1.is_finite() {
            self.notes[self.n] = n;
            self.n += 1;
        }
    }
}

/// A region's dawn singers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Song {
    Robin = 0,
    Blackbird,
    Thrush,
    Wren,
    AmRobin,
    Cardinal,
    Sparrow,
    RobinChat,
    Dove,
    MagpieRobin,
    BushWarbler,
    Magpie,
    Kookaburra,
    Koel,
}

pub const KINDS: u8 = 14;

impl Song {
    pub fn from_u8(k: u8) -> Option<Song> {
        use Song::*;
        Some(match k {
            0 => Robin,
            1 => Blackbird,
            2 => Thrush,
            3 => Wren,
            4 => AmRobin,
            5 => Cardinal,
            6 => Sparrow,
            7 => RobinChat,
            8 => Dove,
            9 => MagpieRobin,
            10 => BushWarbler,
            11 => Magpie,
            12 => Kookaburra,
            13 => Koel,
            _ => return None,
        })
    }

    /// The sun's height (degrees) at which this kind first sings: the bigger-eyed earlier.
    pub fn wakes(self) -> f64 {
        use Song::*;
        match self {
            Robin | Blackbird | AmRobin | Magpie => -7.0,
            Thrush | RobinChat | MagpieRobin | Kookaburra => -6.0,
            Cardinal | Sparrow | Koel => -5.0,
            Wren | BushWarbler => -4.0,
            Dove => -3.0,
        }
    }

    /// How a mark of it is tinted on the film (0 cool .. 1 warm): only a hint in the two records.
    pub fn warmth(self) -> f32 {
        (self as u8 as f32 * 0.37).fract()
    }
}

/// The singers of the region a place is in (lon, lat in degrees).
pub fn region(lon: f64, lat: f64) -> &'static [Song] {
    use Song::*;
    const PALEARCTIC: &[Song] = &[Robin, Blackbird, Thrush, Wren];
    const EAST_ASIA: &[Song] = &[BushWarbler, Thrush, Wren];
    // (a kind named twice is twice as common there; the doves are a few among many)
    const NEARCTIC: &[Song] = &[AmRobin, Cardinal, Wren, AmRobin, Cardinal, Dove];
    const NEOTROPIC: &[Song] = &[Sparrow, Blackbird, Sparrow, Blackbird, Dove];
    const AFROTROPIC: &[Song] = &[RobinChat, RobinChat, RobinChat, Dove];
    const INDOMALAYA: &[Song] = &[MagpieRobin, Koel, MagpieRobin, Dove];
    const AUSTRALASIA: &[Song] = &[Magpie, Kookaburra];
    if lon < -30.0 {
        if lat > 16.0 {
            NEARCTIC
        } else {
            NEOTROPIC
        }
    } else if lon > 110.0 && lat < -10.0 {
        AUSTRALASIA
    } else if lon > 95.0 && lat > 22.0 {
        EAST_ASIA
    } else if lon > 60.0 && lat < 28.0 {
        INDOMALAYA
    } else if lat < 17.0 && lon < 60.0 {
        AFROTROPIC
    } else {
        PALEARCTIC
    }
}

/// How full the chorus is at a latitude on a day of the year (0..365): the tropics' all year, the temperate
/// zones' in their spring and early summer, thin in winter.
pub fn season(lat: f64, doy: f64) -> f64 {
    let peak = |at: f64| {
        let c = (2.0 * std::f64::consts::PI * (doy - at) / 365.25).cos();
        0.15 + 0.85 * c.max(0.0).powf(1.5)
    };
    let temperate = if lat >= 0.0 { peak(130.0) } else { peak(312.0) };
    let w = ((lat.abs() - 18.0) / 12.0).clamp(0.0, 1.0);
    let w = w * w * (3.0 - 2.0 * w);
    0.75 * (1.0 - w) + temperate * w
}

fn u(rng: &mut Noise, a: f32, b: f32) -> f32 {
    a + (b - a) * rng.uniform()
}

fn whistle(t0: f32, dur: f32, f0: f32, f1: f32, amp: f32) -> Note {
    Note {
        t0,
        dur,
        f0,
        f1,
        wob: 0.0,
        depth: 0.0,
        amp,
        harsh: 0.0,
        bend: 0.0,
        skew: 1.0,
        beat: 0.0,
    }
}

/// A slurred note: arched by `bend` over its length.
fn slur(t0: f32, dur: f32, f0: f32, f1: f32, bend: f32, amp: f32) -> Note {
    // the arch's peak early or late by the note's own numbers (the same every time for the same note)
    let h = ((f0 * 0.013 + dur * 91.0).sin() * 43_758.5).fract().abs();
    Note {
        bend,
        skew: 0.4 + 2.2 * h,
        ..whistle(t0, dur, f0, f1, amp)
    }
}

/// A trill: one note pulsed `beat` times a second.
fn trill(t0: f32, dur: f32, f0: f32, f1: f32, beat: f32, amp: f32) -> Note {
    Note {
        beat,
        ..whistle(t0, dur, f0, f1, amp)
    }
}

/// One phrase of a kind, varied by `seed`; `pitch` moves it (an individual's voice, 0.9..1.1).
pub fn phrase(song: Song, seed: u32, pitch: f32) -> Phrase {
    let mut p = Phrase {
        notes: [Note::default(); NOTES],
        n: 0,
    };
    let mut r = Noise::new(seed | 1);
    let k = pitch.clamp(0.8, 1.25);
    use Song::*;
    match song {
        Robin => warble(&mut p, &mut r, k, (2600.0, 5600.0), 0.09, 10, 0.35),
        MagpieRobin => warble(&mut p, &mut r, k, (1500.0, 4200.0), 0.16, 8, 0.15),
        Blackbird => blackbird(&mut p, &mut r, k),
        Thrush => thrush(&mut p, &mut r, k),
        Wren => wren(&mut p, &mut r, k),
        AmRobin => carol(&mut p, &mut r, k, 2000.0, 3000.0),
        Magpie => magpie(&mut p, &mut r, k),
        Cardinal => cardinal(&mut p, &mut r, k),
        Sparrow => sparrow(&mut p, k),
        RobinChat => robin_chat(&mut p, &mut r, k),
        Dove => dove(&mut p, &mut r, k),
        BushWarbler => bush_warbler(&mut p, k),
        Koel => koel(&mut p, k),
        Kookaburra => kookaburra(&mut p, k),
    }
    p
}

fn blackbird(p: &mut Phrase, r: &mut Noise, k: f32) {
    // low, fluted, unhurried: each note an arch
    let mut t = 0.0;
    for _ in 0..(4 + (r.uniform() * 3.0) as usize) {
        let d = u(r, 0.14, 0.3);
        let f = u(r, 1300.0, 2600.0) * k;
        p.push(slur(
            t,
            d,
            f,
            f * u(r, 0.8, 1.2),
            u(r, -0.1, 0.16),
            u(r, 0.7, 1.0),
        ));
        t += d + u(r, 0.04, 0.1);
    }
    // the squeaky chuckle it ends on
    t += 0.05;
    for _ in 0..(3 + (r.uniform() * 3.0) as usize) {
        let f = u(r, 3800.0, 5000.0) * k;
        p.push(slur(t, 0.045, f, f * 0.75, 0.1, 0.35));
        t += 0.06;
    }
}

fn thrush(p: &mut Phrase, r: &mut Noise, k: f32) {
    // each motif said over two to four times, then a new one
    let mut t = 0.0;
    for _ in 0..3 {
        let reps = 2 + (r.uniform() * 3.0) as usize;
        let kind = (r.uniform() * 3.0) as u32;
        let (f, d) = (u(r, 2000.0, 4600.0) * k, u(r, 0.06, 0.14));
        let (g, bend) = (f * u(r, 0.7, 1.3), u(r, -0.2, 0.25));
        for _ in 0..reps {
            match kind {
                0 => p.push(slur(t, d, f, g, bend, 0.85)),
                1 => {
                    p.push(slur(t, 0.04, f * 1.3, f, 0.0, 0.8));
                    p.push(slur(t + 0.06, d, f, g, bend, 0.85));
                    t += 0.06;
                }
                _ => p.push(trill(t, d * 1.6, f, g, u(r, 28.0, 40.0), 0.75)),
            }
            t += d * if kind == 2 { 1.6 } else { 1.0 } + 0.06;
        }
        t += u(r, 0.18, 0.3);
    }
}

fn wren(p: &mut Phrase, r: &mut Noise, k: f32) {
    // loud and fast for so small a bird: a spray of notes, a hard reeling trill, more notes, a shorter trill
    let mut t = 0.0;
    for part in 0..4 {
        if part % 2 == 1 {
            let f = u(r, 4000.0, 4800.0) * k;
            let d = if part == 1 {
                u(r, 0.35, 0.55)
            } else {
                u(r, 0.2, 0.3)
            };
            p.push(trill(t, d, f, f * u(r, 0.92, 1.05), u(r, 45.0, 60.0), 0.9));
            t += d + 0.03;
        } else {
            for _ in 0..(4 + (r.uniform() * 4.0) as usize) {
                let f = u(r, 3500.0, 5600.0) * k;
                p.push(slur(
                    t,
                    0.035,
                    f,
                    f * u(r, 0.75, 1.2),
                    u(r, -0.1, 0.15),
                    0.9,
                ));
                t += 0.05;
            }
        }
    }
}

fn magpie(p: &mut Phrase, r: &mut Noise, k: f32) {
    let mut t = 0.0;
    for _ in 0..9 {
        let f = u(r, 700.0, 2400.0) * k;
        let mut n = slur(
            t,
            u(r, 0.08, 0.26),
            f,
            f * u(r, 0.6, 1.6),
            u(r, -0.2, 0.3),
            0.8,
        );
        n.wob = u(r, 0.0, 24.0);
        n.depth = 0.04;
        n.harsh = 0.12;
        p.push(n);
        t += n.dur + u(r, 0.0, 0.06);
    }
}

fn cardinal(p: &mut Phrase, r: &mut Noise, k: f32) {
    // "cheer, cheer, cheer", slurred down; then often a quicker "birdie, birdie"
    let mut t = 0.0;
    let f = u(r, 3600.0, 4300.0) * k;
    for _ in 0..(3 + (r.uniform() * 2.0) as usize) {
        p.push(slur(t, 0.2, f, f * 0.5, 0.06, 0.9));
        t += 0.28;
    }
    if r.uniform() < 0.7 {
        for _ in 0..(4 + (r.uniform() * 3.0) as usize) {
            p.push(slur(t, 0.06, f * 0.55, f * 0.75, 0.0, 0.8));
            p.push(slur(t + 0.07, 0.07, f * 0.85, f * 0.6, 0.08, 0.85));
            t += 0.17;
        }
    }
}

fn sparrow(p: &mut Phrase, k: f32) {
    // the rufous-collared sparrow: two or three slurred whistles, "tee-teeoo", and a dry trill falling away
    p.push(slur(0.0, 0.28, 3300.0 * k, 4000.0 * k, 0.06, 0.8));
    p.push(slur(0.36, 0.3, 4300.0 * k, 3100.0 * k, 0.1, 0.8));
    p.push(trill(0.76, 0.6, 4600.0 * k, 3500.0 * k, 22.0, 0.6));
}

fn robin_chat(p: &mut Phrase, r: &mut Noise, k: f32) {
    let mut t = 0.0;
    let base = u(r, 1500.0, 2200.0) * k;
    for rep in 0..4 {
        let a = 0.4 + 0.2 * rep as f32;
        p.push(slur(t, 0.14, base, base * 1.25, 0.1, a));
        p.push(slur(t + 0.18, 0.12, base * 1.5, base * 1.3, -0.08, a));
        p.push(slur(t + 0.34, 0.2, base * 1.2, base * 0.9, 0.15, a));
        t += 0.75;
    }
}

fn dove(p: &mut Phrase, r: &mut Noise, k: f32) {
    // each coo its own: the phrase's key, its count (three to five), the swell's place, each note's length,
    // slur and the gaps between, so a dove heard again a few seconds on never repeats itself
    let f = u(r, 440.0, 600.0) * k;
    let n = 3 + (r.uniform() * 3.0) as usize;
    let swell = 1 + (r.uniform() * 2.0) as usize;
    let mut t = u(r, 0.0, 0.25);
    for i in 0..n.min(5) {
        let d = if i == swell {
            u(r, 0.45, 0.65)
        } else {
            u(r, 0.28, 0.46)
        };
        let a = if i == swell {
            u(r, 1.08, 1.2)
        } else {
            u(r, 0.92, 1.04)
        };
        let b = a * u(r, 0.8, 1.0);
        p.push(slur(t, d, f * a, f * b, u(r, 0.02, 0.07), u(r, 0.7, 0.9)));
        t += d + u(r, 0.08, 0.22);
    }
}

fn bush_warbler(p: &mut Phrase, k: f32) {
    let mut n = whistle(0.0, 1.0, 900.0 * k, 1050.0 * k, 0.8);
    n.wob = 5.0;
    n.depth = 0.01;
    p.push(n);
    p.push(whistle(1.15, 0.12, 2600.0 * k, 1900.0 * k, 0.9));
    p.push(whistle(1.32, 0.12, 1700.0 * k, 1500.0 * k, 0.9));
    p.push(whistle(1.5, 0.3, 1500.0 * k, 2600.0 * k, 1.0));
}

fn koel(p: &mut Phrase, k: f32) {
    let mut t = 0.0;
    for rep in 0..5 {
        let up = 1.0 + 0.06 * rep as f32;
        p.push(whistle(t, 0.15, 650.0 * k * up, 700.0 * k * up, 0.7));
        p.push(slur(
            t + 0.2,
            0.32,
            700.0 * k * up,
            1050.0 * k * up,
            0.08,
            0.8,
        ));
        t += 0.75 - 0.05 * rep as f32;
    }
}

fn kookaburra(p: &mut Phrase, k: f32) {
    let mut t = 0.0;
    for i in 0..NOTES {
        let x = i as f32 / NOTES as f32;
        let f = (650.0 + 900.0 * (std::f32::consts::PI * x).sin()) * k;
        let d = 0.09 - 0.03 * (std::f32::consts::PI * x).sin();
        let mut n = whistle(t, d, f * 1.1, f * 0.8, 0.6 + 0.4 * x.min(0.7));
        n.harsh = 0.8;
        p.push(n);
        t += d + 0.03;
    }
}

/// A short contact call, the "tsip" a bird gives as it arrives.
pub fn tsip(pitch: f32) -> Phrase {
    let mut p = Phrase {
        notes: [Note::default(); NOTES],
        n: 0,
    };
    let k = pitch.clamp(0.8, 1.25);
    p.push(whistle(0.0, 0.06, 5200.0 * k, 4300.0 * k, 0.9));
    p.push(whistle(0.11, 0.05, 5000.0 * k, 4100.0 * k, 0.6));
    p
}

/// A run of varied high notes in short motifs, each a few slurred notes, a quick trill or one thin held
/// note, the pitch jumping between them (the robin's, the magpie-robin's).
fn warble(
    p: &mut Phrase,
    r: &mut Noise,
    k: f32,
    range: (f32, f32),
    long: f32,
    n: usize,
    trills: f32,
) {
    let mut t = 0.0;
    let motifs = 3 + (r.uniform() * 3.0) as usize;
    for _ in 0..motifs {
        if p.n >= n + 6 {
            break;
        }
        let f = u(r, range.0, range.1) * k;
        let roll = r.uniform();
        if roll < trills {
            let d = u(r, 0.12, 0.26);
            p.push(trill(
                t,
                d,
                f,
                f * u(r, 0.8, 1.1),
                u(r, 25.0, 45.0),
                u(r, 0.5, 0.8),
            ));
            t += d;
        } else if roll < trills + 0.25 {
            let d = u(r, long, long * 2.5);
            p.push(slur(
                t,
                d,
                f,
                f * u(r, 0.9, 1.1),
                u(r, -0.1, 0.12),
                u(r, 0.5, 0.8),
            ));
            t += d;
        } else {
            let down = r.uniform() < 0.6;
            let mut g = f;
            for _ in 0..(2 + (r.uniform() * 3.0) as usize) {
                let d = u(r, 0.04, long);
                let h = g * if down {
                    u(r, 0.8, 0.95)
                } else {
                    u(r, 1.05, 1.2)
                };
                p.push(slur(t, d, g, h, u(r, -0.15, 0.2), u(r, 0.6, 1.0)));
                g = h.clamp(range.0 * 0.8, range.1 * 1.1);
                t += d + 0.015;
            }
        }
        t += u(r, 0.04, 0.12);
    }
}

/// Short rising-and-falling two-part notes in a run, a carol (the American robin's "cheerily").
fn carol(p: &mut Phrase, r: &mut Noise, k: f32, lo: f32, hi: f32) {
    let mut t = 0.0;
    for _ in 0..(3 + (r.uniform() * 3.0) as usize) {
        let f = u(r, lo, hi) * k;
        // a two-note syllable, each arched ("cheer-ily")
        p.push(slur(t, 0.14, f * 0.92, f * 1.05, 0.12, 0.85));
        p.push(slur(t + 0.16, 0.13, f * 1.08, f * 0.85, 0.1, 0.75));
        t += 0.4;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_makes_a_short_audible_phrase() {
        for k in 0..KINDS {
            let s = Song::from_u8(k).unwrap();
            let p = phrase(s, 1234 + k as u32, 1.0);
            assert!(p.n > 0, "{s:?}");
            let len = p.len();
            assert!(len > 0.3 && len < 4.0, "{s:?} {len}");
            for n in &p.notes[..p.n] {
                assert!(n.f0 > 200.0 && n.f0 < 9000.0 && n.f1 > 200.0 && n.f1 < 9000.0);
            }
        }
        assert!(Song::from_u8(KINDS).is_none());
    }

    #[test]
    fn selborne_sings_as_europe_does_and_december_is_thin() {
        assert_eq!(region(-0.94, 51.1)[0], Song::Robin);
        assert_eq!(region(-74.0, 40.7)[0], Song::AmRobin);
        assert_eq!(region(151.2, -33.9)[0], Song::Magpie);
        assert!(season(51.1, 362.0) < 0.3);
        assert!(season(-33.9, 362.0) > 0.4);
        assert!((season(0.0, 10.0) - 0.75).abs() < 1e-9);
    }
}
