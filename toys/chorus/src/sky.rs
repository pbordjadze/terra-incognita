//! The sun over the whole Earth and the eye on it: where the sun stands overhead at a moment (its
//! declination and the equation of time, the low-precision formulas of the Astronomical Almanac), how high it
//! is anywhere, and an orthographic view of the globe (a place to a screen point and back).

use std::f64::consts::PI;

const RAD: f64 = PI / 180.0;

/// A point on the unit sphere: x toward lon 0 on the equator, y toward lon 90 E, z north.
pub fn unit(lon: f64, lat: f64) -> [f64; 3] {
    let (lo, la) = (lon * RAD, lat * RAD);
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}

pub fn lonlat(p: [f64; 3]) -> (f64, f64) {
    let lat = p[2].clamp(-1.0, 1.0).asin() / RAD;
    let lon = p[1].atan2(p[0]) / RAD;
    (lon, lat)
}

pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Where the sun stands overhead `days` after 2000-01-01 12:00 UT (J2000): (lon, lat) in degrees.
pub fn subsolar(days: f64) -> (f64, f64) {
    let g = (357.529 + 0.985_600_28 * days).rem_euclid(360.0) * RAD;
    let q = (280.459 + 0.985_647_36 * days).rem_euclid(360.0);
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()) * RAD;
    let e = (23.439 - 0.000_000_36 * days) * RAD;
    let dec = (e.sin() * l.sin()).asin() / RAD;
    let ra = (e.cos() * l.sin()).atan2(l.cos()) / RAD;
    // the equation of time (minutes): the mean sun's longitude less the true right ascension
    let eot = ((q - ra + 540.0).rem_euclid(360.0) - 180.0) * 4.0;
    let ut_h = (days + 0.5).rem_euclid(1.0) * 24.0;
    let lon = -15.0 * (ut_h - 12.0 + eot / 60.0);
    (((lon + 540.0).rem_euclid(360.0)) - 180.0, dec)
}

/// The sun's height over the horizon (degrees) at a place, the sun overhead at `sun` (a unit vector).
pub fn altitude(place: [f64; 3], sun: [f64; 3]) -> f64 {
    dot(place, sun).clamp(-1.0, 1.0).asin() / RAD
}

/// Days since J2000 for a Unix time (seconds).
pub fn days_of(unix: f64) -> f64 {
    (unix - 946_728_000.0) / 86_400.0
}

/// The eye: the globe's centre and radius on screen (points) and the place at the disc's centre.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub c: [f64; 2],
    pub r: f64,
    /// screen right, up and toward the eye, as unit vectors on the Earth
    pub e: [f64; 3],
    pub n: [f64; 3],
    pub f: [f64; 3],
}

impl View {
    /// Looking at (lon, lat), north up.
    pub fn new(lon: f64, lat: f64, c: [f64; 2], r: f64) -> View {
        let f = unit(lon, lat);
        let e = [-(lon * RAD).sin(), (lon * RAD).cos(), 0.0];
        let n = [
            f[1] * e[2] - f[2] * e[1],
            f[2] * e[0] - f[0] * e[2],
            f[0] * e[1] - f[1] * e[0],
        ];
        View { c, r, e, n, f }
    }

    /// A point of the Earth on screen (points) and how far it faces the eye (1 centre, 0 limb, <0 behind).
    pub fn project(&self, p: [f64; 3]) -> ([f64; 2], f64) {
        let x = dot(p, self.e);
        let y = dot(p, self.n);
        (
            [self.c[0] + x * self.r, self.c[1] - y * self.r],
            dot(p, self.f),
        )
    }

    /// The point of the Earth under a screen point, if it is on the disc.
    pub fn unproject(&self, s: [f64; 2]) -> Option<[f64; 3]> {
        let x = (s[0] - self.c[0]) / self.r;
        let y = (self.c[1] - s[1]) / self.r;
        let d = x * x + y * y;
        if d.is_nan() || d > 1.0 {
            return None;
        }
        let z = (1.0 - d).sqrt();
        Some([
            self.e[0] * x + self.n[0] * y + self.f[0] * z,
            self.e[1] * x + self.n[1] * y + self.f[1] * z,
            self.e[2] * x + self.n[2] * y + self.f[2] * z,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_june_solstice_sun_is_on_the_tropic() {
        // 2026-06-21 12:00 UT: the sun near 23.4 N, near the Greenwich meridian (within the equation of time)
        let d = days_of(1_782_043_200.0);
        let (lon, lat) = subsolar(d);
        assert!((lat - 23.43).abs() < 0.1, "dec {lat}");
        assert!(lon.abs() < 1.0, "lon {lon}");
    }

    #[test]
    fn a_view_round_trips() {
        let v = View::new(-20.0, 35.0, [195.0, 400.0], 180.0);
        let p = unit(-1.0, 51.1);
        let (s, d) = v.project(p);
        assert!(d > 0.0);
        let q = v.unproject(s).unwrap();
        assert!((dot(p, q) - 1.0).abs() < 1e-9);
    }
}
