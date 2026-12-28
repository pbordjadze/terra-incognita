//! The sky over Lalibela's eastern ridge: where the sun comes up over it on any day of the year.
//!
//! The ridge is the real one, seen from the rock by Bete Giyorgis (`data/horizon.json`, built from the
//! AWS Terrain Tiles by `tools/toys/gates/horizon.py`): its height above the level, degree by degree of
//! azimuth. The sun's declination is NOAA's (General Solar Position Calculations); on a day it climbs
//! from below the level along the path the latitude gives it, and where its upper limb first clears the
//! ridge is that day's sunrise. Through the year that point walks north and south along the ridge,
//! quickly round the equinoxes and hardly at all for weeks round each solstice.
//!
//! The year is cut into twelve months from the June solstice (a twelfth of the tropical year each), so
//! the sunrise passes six spans of the ridge going south and the same six coming back. The seven points
//! between them are marked on the ridge (`Year::marks`): the spans near the solstices are narrow, those
//! near the equinoxes wide, as on every horizon calendar.

use serde::Deserialize;

/// Bete Giyorgis' terrace, the eye's latitude (degrees).
pub const LAT: f64 = 12.032;
/// The tropical year, days.
pub const YEAR: f64 = 365.2422;
/// The June solstice, days from January 1 (June 21).
pub const JUNE: f64 = 171.0;
/// The sun's radius, degrees (its upper limb is what clears the ridge).
pub const SUN_R: f64 = 0.27;
/// The months a gate: six spans each way.
pub const GATES: usize = 6;

#[derive(Deserialize)]
struct Profile {
    az0: f64,
    step: f64,
    alt: Vec<f64>,
}

/// The ridge's height (degrees) by azimuth (degrees east of north).
pub struct Ridge {
    az0: f64,
    step: f64,
    alt: Vec<f64>,
}

impl Ridge {
    pub fn load() -> Ridge {
        let p: Profile =
            serde_json::from_str(include_str!("../data/horizon.json")).unwrap_or(Profile {
                az0: 40.0,
                step: 1.0,
                alt: vec![10.0; 101],
            });
        Ridge {
            az0: p.az0,
            step: p.step.max(1e-3),
            alt: if p.alt.len() > 1 {
                p.alt
            } else {
                vec![10.0; 2]
            },
        }
    }

    /// The ridge's height at `az`, linearly between the profile's samples (held at its ends).
    pub fn at(&self, az: f64) -> f64 {
        let f = ((az - self.az0) / self.step).clamp(0.0, (self.alt.len() - 1) as f64);
        let i = (f.floor() as usize).min(self.alt.len() - 2);
        let t = f - i as f64;
        self.alt[i] * (1.0 - t) + self.alt[i + 1] * t
    }

    /// The azimuths the profile covers.
    pub fn span(&self) -> (f64, f64) {
        (self.az0, self.az0 + self.step * (self.alt.len() - 1) as f64)
    }
}

/// The sun's declination (degrees) on day `d` from January 1 (NOAA's series in the fractional year).
pub fn declination(d: f64) -> f64 {
    let g = std::f64::consts::TAU / 365.0 * d.rem_euclid(YEAR);
    let r = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2.0 * g).cos()
        + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos()
        + 0.00148 * (3.0 * g).sin();
    r.to_degrees()
}

/// The morning sun's azimuth (degrees east of north) at altitude `alt` for declination `dec`.
pub fn azimuth(dec: f64, alt: f64) -> f64 {
    let (phi, d, h) = (LAT.to_radians(), dec.to_radians(), alt.to_radians());
    let c = (d.sin() - phi.sin() * h.sin()) / (phi.cos() * h.cos());
    c.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Where the sun's upper limb first clears the ridge: (azimuth, altitude of its centre), degrees.
pub fn rising(ridge: &Ridge, dec: f64) -> (f64, f64) {
    let mut h = -1.0;
    while h < 30.0 {
        let az = azimuth(dec, h);
        if h + SUN_R >= ridge.at(az) {
            return (az, h);
        }
        h += 0.02;
    }
    (azimuth(dec, h), h)
}

/// The year as the ridge reads it: its seven marks and where each day's sunrise falls among them.
pub struct Year {
    /// The marks' azimuths, north to south: the June solstice's sunrise, the five between, December's.
    pub marks: [f64; GATES + 1],
    /// Each day's sunrise (azimuth, altitude), a day a step, for the tilted Earth.
    days: Vec<(f64, f64)>,
    /// The sunrise with the Earth upright (the equinox's, every day).
    pub upright: (f64, f64),
}

impl Year {
    pub fn new(ridge: &Ridge) -> Year {
        let days: Vec<(f64, f64)> = (0..=366)
            .map(|d| rising(ridge, declination(d as f64)))
            .collect();
        let mut marks = [0.0; GATES + 1];
        for (k, m) in marks.iter_mut().enumerate() {
            *m = rising(ridge, declination(JUNE + k as f64 * YEAR / 12.0)).0;
        }
        Year {
            marks,
            days,
            upright: rising(ridge, 0.0),
        }
    }

    /// Day `d`'s sunrise (azimuth, altitude), between the table's days.
    pub fn sunrise(&self, d: f64) -> (f64, f64) {
        let d = d.rem_euclid(YEAR);
        let i = (d.floor() as usize).min(self.days.len() - 2);
        let t = d - i as f64;
        let (a, b) = (self.days[i], self.days[i + 1]);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }

    /// The span (0 the northernmost .. 5) an azimuth falls in.
    pub fn gate(&self, az: f64) -> usize {
        (1..GATES).filter(|&k| az > self.marks[k]).count()
    }
}

/// The season the highlands have on day `d`: the long rains (June to September), the dry season
/// (October to January), the short rains (February to May).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Rains,
    Dry,
    Short,
}

/// The month (0 January) of day `d`.
pub fn month(d: f64) -> usize {
    const STARTS: [f64; 12] = [
        0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0,
    ];
    let d = d.rem_euclid(YEAR);
    STARTS.iter().filter(|&&s| d >= s).count().saturating_sub(1)
}

pub fn season(d: f64) -> Season {
    match month(d) {
        5..=8 => Season::Rains,
        9..=11 | 0 => Season::Dry,
        _ => Season::Short,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sunrise_walks_about_twenty_four_degrees_each_way() {
        let ridge = Ridge::load();
        let y = Year::new(&ridge);
        let (n, s) = (y.marks[0], y.marks[GATES]);
        assert!((66.0..70.0).contains(&n), "June {n}");
        assert!((114.0..119.0).contains(&s), "December {s}");
        // the spans by the solstices are narrower than those by the equinoxes
        assert!(y.marks[1] - y.marks[0] < y.marks[3] - y.marks[2]);
    }

    #[test]
    fn it_lingers_at_the_solstice() {
        let ridge = Ridge::load();
        let y = Year::new(&ridge);
        let near = (y.sunrise(JUNE + 7.0).0 - y.sunrise(JUNE).0).abs();
        let equinox = (y.sunrise(265.0 + 7.0).0 - y.sunrise(265.0).0).abs();
        assert!(near < 0.5 && equinox > 2.0, "{near} {equinox}");
    }

    #[test]
    fn the_seasons() {
        assert_eq!(season(200.0), Season::Rains);
        assert_eq!(season(336.0), Season::Dry);
        assert_eq!(season(100.0), Season::Short);
        assert_eq!(month(0.5), 0);
        assert_eq!(month(364.9), 11);
    }
}
