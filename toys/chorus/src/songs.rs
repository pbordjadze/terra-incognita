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
    const NEARCTIC: &[Song] = &[AmRobin, Cardinal, Dove, Wren];
    const NEOTROPIC: &[Song] = &[Sparrow, Dove, Blackbird];
    const AFROTROPIC: &[Song] = &[RobinChat, Dove];
    const INDOMALAYA: &[Song] = &[MagpieRobin, Koel, Dove];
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
        Robin => warble(&mut p, &mut r, k, (2600.0, 6800.0), 0.09, 10, 0.4),
        MagpieRobin => warble(&mut p, &mut r, k, (1500.0, 4200.0), 0.16, 8, 0.25),
        Blackbird => {
            let mut t = 0.0;
            for _ in 0..(4 + (r.uniform() * 3.0) as usize) {
                let d = u(&mut r, 0.16, 0.32);
                let f = u(&mut r, 1500.0, 2700.0) * k;
                p.push(whistle(t, d, f, f * u(&mut r, 0.85, 1.2), u(&mut r, 0.7, 1.0)));
                t += d + u(&mut r, 0.03, 0.09);
            }
            // the squeaky flourish it ends on
            for _ in 0..3 {
                let f = u(&mut r, 4500.0, 6500.0) * k;
                p.push(whistle(t, 0.05, f, f * 0.8, 0.35));
                t += 0.06;
            }
        }
        Thrush => {
            let mut t = 0.0;
            for _ in 0..3 {
                let reps = 2 + (r.uniform() * 2.0) as usize;
                let (f, d) = (u(&mut r, 2000.0, 5000.0) * k, u(&mut r, 0.07, 0.15));
                let g = f * u(&mut r, 0.7, 1.3);
                for _ in 0..reps {
                    p.push(whistle(t, d, f, g, 0.8));
                    t += d + 0.05;
                }
                t += 0.22;
            }
        }
        Wren => {
            let mut t = 0.0;
            for i in 0..NOTES {
                let f = u(&mut r, 4000.0, 7000.0) * k;
                let mut n = whistle(t, 0.035, f, f * u(&mut r, 0.8, 1.15), 0.9);
                if i % 7 == 6 {
                    n.dur = 0.22;
                    n.wob = 38.0;
                    n.depth = 0.08;
                }
                p.push(n);
                t += n.dur + 0.012;
            }
        }
        AmRobin => carol(&mut p, &mut r, k, 2000.0, 3000.0),
        Magpie => {
            let mut t = 0.0;
            for _ in 0..9 {
                let f = u(&mut r, 700.0, 2400.0) * k;
                let mut n = whistle(t, u(&mut r, 0.08, 0.26), f, f * u(&mut r, 0.6, 1.6), 0.8);
                n.wob = u(&mut r, 0.0, 24.0);
                n.depth = 0.04;
                n.harsh = 0.12;
                p.push(n);
                t += n.dur + u(&mut r, 0.0, 0.06);
            }
        }
        Cardinal => {
            let mut t = 0.0;
            let f = u(&mut r, 3600.0, 4300.0) * k;
            for _ in 0..(4 + (r.uniform() * 3.0) as usize) {
                p.push(whistle(t, 0.22, f, f * 0.45, 0.9));
                t += 0.3;
            }
        }
        Sparrow => {
            p.push(whistle(0.0, 0.3, 3200.0 * k, 4200.0 * k, 0.8));
            p.push(whistle(0.36, 0.3, 4400.0 * k, 3000.0 * k, 0.8));
            let mut n = whistle(0.74, 0.7, 5200.0 * k, 4200.0 * k, 0.6);
            n.wob = 22.0;
            n.depth = 0.12;
            p.push(n);
        }
        RobinChat => {
            let mut t = 0.0;
            let base = u(&mut r, 1500.0, 2200.0) * k;
            for rep in 0..4 {
                let a = 0.4 + 0.2 * rep as f32;
                p.push(whistle(t, 0.14, base, base * 1.25, a));
                p.push(whistle(t + 0.18, 0.12, base * 1.5, base * 1.3, a));
                p.push(whistle(t + 0.34, 0.2, base * 1.2, base * 0.9, a));
                t += 0.75;
            }
        }
        Dove => {
            let f = u(&mut r, 480.0, 560.0) * k;
            let shape = [(0.35, 1.0, 1.15), (0.55, 1.15, 0.9), (0.4, 0.95, 0.9), (0.4, 0.95, 0.88)];
            let mut t = 0.0;
            for (d, a, b) in shape {
                p.push(whistle(t, d, f * a, f * b, 0.85));
                t += d + 0.12;
            }
        }
        BushWarbler => {
            let mut n = whistle(0.0, 1.0, 900.0 * k, 1050.0 * k, 0.8);
            n.wob = 5.0;
            n.depth = 0.01;
            p.push(n);
            p.push(whistle(1.15, 0.12, 2600.0 * k, 1900.0 * k, 0.9));
            p.push(whistle(1.32, 0.12, 1700.0 * k, 1500.0 * k, 0.9));
            p.push(whistle(1.5, 0.3, 1500.0 * k, 2600.0 * k, 1.0));
        }
        Koel => {
            let mut t = 0.0;
            for rep in 0..5 {
                let up = 1.0 + 0.06 * rep as f32;
                p.push(whistle(t, 0.15, 650.0 * k * up, 700.0 * k * up, 0.7));
                p.push(whistle(t + 0.2, 0.32, 700.0 * k * up, 1050.0 * k * up, 0.8));
                t += 0.75 - 0.05 * rep as f32;
            }
        }
        Kookaburra => {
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
    }
    p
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

/// A run of varied high notes, glides and short trills (the robin's, the magpie-robin's).
fn warble(p: &mut Phrase, r: &mut Noise, k: f32, range: (f32, f32), long: f32, n: usize, trills: f32) {
    let mut t = 0.0;
    for _ in 0..n + (r.uniform() * 5.0) as usize {
        let d = u(r, 0.04, long);
        let f = u(r, range.0, range.1) * k;
        let mut note = whistle(t, d, f, f * u(r, 0.7, 1.4), u(r, 0.5, 1.0));
        if r.uniform() < trills {
            note.wob = u(r, 18.0, 45.0);
            note.depth = u(r, 0.03, 0.1);
        }
        p.push(note);
        t += d + u(r, 0.01, 0.08);
    }
}

/// Short rising-and-falling two-part notes in a run, a carol (the American robin's "cheerily").
fn carol(p: &mut Phrase, r: &mut Noise, k: f32, lo: f32, hi: f32) {
    let mut t = 0.0;
    for _ in 0..(3 + (r.uniform() * 3.0) as usize) {
        let f = u(r, lo, hi) * k;
        p.push(whistle(t, 0.12, f * 0.9, f * 1.1, 0.85));
        p.push(whistle(t + 0.13, 0.13, f * 1.1, f * 0.85, 0.85));
        t += 0.42;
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
