//! The birds: the wild ones on every land (sites.bin, built by tools/toys/chorus/earth.py), each starting to
//! sing as the sun climbs to its kind's height under the horizon and stopping once it is well up; mine; and the
//! singing they share. What a bird sings and when is the same rule for all three.

use crate::sky::{self, View};
use crate::songs::{self, Phrase, Song};
use crate::sound::Gramophone;
use toy_kit::voice::Noise;

const SITES: &[u8] = include_bytes!("../data/sites.bin");

/// The sun's height (degrees) by which the chorus has thinned out.
pub const DONE: f64 = 12.0;
/// The ear: birds on the side facing the eye this far round from the limb (the cosine of the angle from the
/// middle) are heard, the nearer the middle the louder; so wherever the band of song is in view, it is heard.
const EAR: f64 = 0.3;
/// If no wild bird has been heard for this long and one sings in view, it is heard whatever the count.
const QUIET: f64 = 0.9;
/// The most wild phrases started for the ear a second.
const HEARD_A_SECOND: usize = 5;

/// Whether the sun is rising at a place (the Earth turns it east, toward the sun): the dawn, not the dusk.
pub fn morning(p: [f64; 3], sun: [f64; 3]) -> bool {
    sun[1] * p[0] - sun[0] * p[1] > 0.0
}

/// How much a bird of kind `song` sings with the sun at `alt` (0..1) in the morning: rising from its waking
/// height, full through sunrise, thinning by [`DONE`].
pub fn eagerness(song: Song, alt: f64, morning: bool, first_light: bool) -> f64 {
    if !first_light {
        // any hour alike: a scatter of song all over the land, day and night
        return 0.3;
    }
    if !morning {
        return 0.0;
    }
    let w = song.wakes();
    let rise = ((alt - w) / 2.0).clamp(0.0, 1.0);
    let fall = ((DONE - alt) / 6.0).clamp(0.0, 1.0);
    rise * fall
}

/// When a bird sings: its phrase now (if any) and the next.
#[derive(Clone, Copy, Debug)]
pub struct Voice {
    pub t0: f64,
    pub len: f64,
    pub next: f64,
    pub seed: u32,
}

impl Voice {
    fn new(seed: u32, next: f64) -> Voice {
        Voice {
            t0: f64::NEG_INFINITY,
            len: 0.0,
            next,
            seed,
        }
    }

    pub fn singing(&self, t: f64) -> bool {
        t >= self.t0 && t < self.t0 + self.len
    }

    /// How bright its song shows now (0..1): note by note while it sings.
    pub fn glint(&self, t: f64) -> f32 {
        self.glint_of(t, 0)
    }

    /// The same for one of the several birds a site stands for (`who`), each flickering on its own notes.
    pub fn glint_of(&self, t: f64, who: u32) -> f32 {
        if !self.singing(t) {
            return 0.0;
        }
        let k = ((t - self.t0) * (7.0 + 3.0 * who as f64)).floor() as u32;
        let h = (self.seed ^ who.wrapping_mul(0x27D4_EB2F) ^ k.wrapping_mul(0x9E37_79B9))
            .wrapping_mul(0x85EB_CA6B)
            >> 16;
        let edge = ((t - self.t0) / 0.15)
            .min((self.t0 + self.len - t) / 0.3)
            .clamp(0.0, 1.0) as f32;
        (0.45 + 0.55 * (h & 0xFF) as f32 / 255.0) * edge
    }
}

pub struct Site {
    pub p: [f64; 3],
    pub lat: f64,
    pub song: Song,
    pub pitch: f32,
    pub voice: Voice,
    pub season: f64,
}

/// Every wild bird on Earth (one for each site: a voice standing for the many there).
pub struct Wild {
    pub sites: Vec<Site>,
    rng: Noise,
    heard_t: f64,
    heard_n: usize,
    last_heard: f64,
}

fn read_sites() -> Vec<(f64, f64)> {
    let n = SITES
        .get(..4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        .unwrap_or(0);
    SITES[4..]
        .as_chunks::<4>()
        .0
        .iter()
        .take(n)
        .map(|c| {
            let lon = i16::from_le_bytes([c[0], c[1]]) as f64 / 100.0;
            let lat = i16::from_le_bytes([c[2], c[3]]) as f64 / 100.0;
            (lon, lat)
        })
        .collect()
}

/// A place's singer kind and voice, the same on every phone (the place decides it).
pub fn kind_at(lon: f64, lat: f64) -> Song {
    let kinds = songs::region(lon, lat);
    let h = ((lon * 7.31 + lat * 13.7).sin() * 43_758.545).fract().abs();
    kinds[(h * kinds.len() as f64) as usize % kinds.len()]
}

impl Wild {
    pub fn new(doy: f64) -> Wild {
        let mut rng = Noise::new(0xC40_2005);
        let sites = read_sites()
            .into_iter()
            .map(|(lon, lat)| {
                let song = kind_at(lon, lat);
                let seed = (rng.uniform() * 1.0e9) as u32;
                Site {
                    p: sky::unit(lon, lat),
                    lat,
                    song,
                    pitch: 0.92 + 0.16 * rng.uniform(),
                    voice: Voice::new(seed, rng.uniform() as f64 * 0.5),
                    season: songs::season(lat, doy),
                }
            })
            .collect();
        Wild {
            sites,
            rng,
            heard_t: f64::NEG_INFINITY,
            heard_n: 0,
            last_heard: f64::NEG_INFINITY,
        }
    }

    pub fn reseason(&mut self, doy: f64) {
        for s in &mut self.sites {
            s.season = songs::season(s.lat, doy);
        }
    }

    /// The birds sing on: each in its window starts a phrase now and then; those near the ear are heard.
    pub fn step(&mut self, t: f64, sun: [f64; 3], rules: Rules, ear: &View, out: &Gramophone) {
        if t - self.heard_t >= 1.0 {
            (self.heard_t, self.heard_n) = (t, 0);
        }
        for s in &mut self.sites {
            if t < s.voice.next {
                continue;
            }
            let alt = sky::altitude(s.p, sun);
            let season = if rules.first_light { s.season } else { 1.0 };
            let eager = eagerness(s.song, alt, morning(s.p, sun), rules.first_light) * season;
            if eager <= 0.0 {
                // asleep: look again in a while (sooner as its light comes)
                s.voice.next = t + 0.25 + self.rng.uniform() as f64 * 0.5;
                continue;
            }
            // (a dove's coo is long and low: many at once would hum, so they coo seldom)
            let eager = if s.song == Song::Dove {
                eager * 0.3
            } else {
                eager
            };
            if (self.rng.uniform() as f64) > eager {
                s.voice.next = t + 1.0 + self.rng.uniform() as f64 * 2.0;
                continue;
            }
            let song = if rules.regions { s.song } else { Song::Robin };
            s.voice.seed = s
                .voice
                .seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let facing = sky::dot(s.p, ear.f);
            let p = songs::phrase(song, s.voice.seed, s.pitch);
            s.voice.t0 = t;
            s.voice.len = p.len() as f64;
            s.voice.next = t + s.voice.len + 0.3 + self.rng.uniform() as f64 * 1.6 / eager.max(0.3);
            let near = facing > EAR && self.heard_n < HEARD_A_SECOND;
            // (and never silence while any bird in view sings: the nearest of them, quietly, from the limb)
            let quiet = facing > 0.05 && t - self.last_heard > QUIET;
            if near || quiet {
                self.heard_n += 1;
                self.last_heard = t;
                let near = ((facing - EAR).max(0.0) / (1.0 - EAR)) as f32;
                let g = 0.1 + 0.32 * near * near;
                let g = if song == Song::Dove { g * 0.45 } else { g };
                out.sing(p, g, crate::sound::Who::Wild);
            }
        }
    }
}

/// The rules the sheet can switch off.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub first_light: bool,
    pub regions: bool,
}

/// A bird of a person's (mine, or someone else's): where it sits, its flight there, its voice.
#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub lon: f64,
    pub lat: f64,
    pub song: Song,
    pub pitch: f32,
    pub voice: Voice,
    /// the flight from (lon, lat) that began at `flew` and lasts `FLIGHT` seconds
    pub from: (f64, f64),
    pub flew: f64,
    /// who it is: its size, lean and facing come from this, the same every phrase
    pub id: u32,
}

pub const FLIGHT: f64 = 1.1;

impl Bird {
    pub fn new(lon: f64, lat: f64, song: Song, seed: u32, t: f64, from: (f64, f64)) -> Bird {
        Bird {
            lon,
            lat,
            song,
            pitch: 0.95 + 0.1 * ((seed >> 8) & 0xFF) as f32 / 255.0,
            voice: Voice::new(seed, t + FLIGHT),
            from,
            flew: t,
            id: seed,
        }
    }

    /// Where it is now (it may be in the air) and how high it flies (0 perched .. 1 mid-flight).
    pub fn at(&self, t: f64) -> ([f64; 3], f64) {
        let u = ((t - self.flew) / FLIGHT).clamp(0.0, 1.0);
        let b = sky::unit(self.lon, self.lat);
        if u >= 1.0 {
            return (b, 0.0);
        }
        let a = sky::unit(self.from.0, self.from.1);
        let e = u * u * (3.0 - 2.0 * u);
        let p = [
            a[0] + (b[0] - a[0]) * e,
            a[1] + (b[1] - a[1]) * e,
            a[2] + (b[2] - a[2]) * e,
        ];
        let l = sky::dot(p, p).sqrt().max(1e-6);
        (
            [p[0] / l, p[1] / l, p[2] / l],
            (std::f64::consts::PI * u).sin(),
        )
    }

    /// Sings now (a tap, or someone's call), whatever the hour.
    pub fn sing_now(&mut self, t: f64, seed: u32, rules: Rules) -> Phrase {
        let song = if rules.regions {
            self.song
        } else {
            Song::Robin
        };
        let p = songs::phrase(song, seed, self.pitch);
        self.voice.seed = seed;
        self.voice.t0 = t;
        self.voice.len = p.len() as f64;
        self.voice.next = self.voice.next.max(t + self.voice.len + 1.0);
        p
    }

    /// Sings at its dawn as a wild bird of its kind would, always eager (its person wants to hear it).
    pub fn step(&mut self, t: f64, sun: [f64; 3], rules: Rules, rng: &mut Noise) -> Option<Phrase> {
        if t < self.voice.next || t < self.flew + FLIGHT {
            return None;
        }
        let p = sky::unit(self.lon, self.lat);
        let alt = sky::altitude(p, sun);
        if eagerness(self.song, alt, morning(p, sun), rules.first_light) <= 0.0 {
            self.voice.next = t + 0.3;
            return None;
        }
        let seed = self
            .voice
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let p = self.sing_now(t, seed, rules);
        self.voice.next = t + self.voice.len + 0.8 + rng.uniform() as f64 * 2.0;
        Some(p)
    }

    /// Someone else's bird at its dawn: it sings the moment the light reaches it (so along the band the
    /// people's birds sing in turn, west with the dawn), then only now and then through its window, so each
    /// stands out as one voice and a crowd thickens the chorus without crowding it.
    pub fn step_other(
        &mut self,
        t: f64,
        sun: [f64; 3],
        rules: Rules,
        rng: &mut Noise,
    ) -> Option<Phrase> {
        let p = self.step(t, sun, rules, rng)?;
        self.voice.next = t + self.voice.len + 4.0 + rng.uniform() as f64 * 5.0;
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sites_are_on_land_everywhere() {
        let s = read_sites();
        assert!(s.len() > 4000, "{}", s.len());
        // Selborne's corner of England has birds; the middle of the Pacific none
        assert!(s
            .iter()
            .any(|&(lo, la)| (lo + 1.0).abs() < 2.0 && (la - 51.0).abs() < 1.5));
        assert!(!s
            .iter()
            .any(|&(lo, la)| (lo + 140.0).abs() < 5.0 && la.abs() < 5.0));
    }

    #[test]
    fn a_robin_sings_in_the_dawn_and_not_at_midnight_or_noon() {
        assert!(eagerness(Song::Robin, -5.0, true, true) > 0.5);
        assert_eq!(
            eagerness(Song::Robin, -5.0, false, true),
            0.0,
            "not at dusk"
        );
        assert_eq!(eagerness(Song::Robin, -20.0, true, true), 0.0);
        assert_eq!(eagerness(Song::Robin, 40.0, true, true), 0.0);
        assert!(
            eagerness(Song::Dove, -5.0, true, true) == 0.0,
            "the dove wakes later"
        );
        // with the sun over lon 0, a place at lon -90 is at dawn, lon 90 at dusk
        let sun = sky::unit(0.0, 0.0);
        assert!(morning(sky::unit(-90.0, 10.0), sun));
        assert!(!morning(sky::unit(90.0, 10.0), sun));
    }
}
