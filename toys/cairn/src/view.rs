//! Where the camera stands and where the sun is: the picture's layout on the screen (metres to pixels and
//! back), and the sun over Cairn Gorm at a moment, from its date and hour.

use crate::physics::V2;

/// Cairn Gorm's summit (lon, lat).
pub const PLACE: (f64, f64) = (-3.6423, 57.1171);
/// The camera's eye height, where the horizon falls (m): a little under the cairn's top, so the cairn
/// stands up into the sky and the far hills run behind its middle.
pub const HORIZON: f64 = 1.05;

/// The picture on a screen: pixels a metre, and the world point at its middle.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub size: [f64; 2],
    pub ppp: f64,
    pub scale: f64,
    pub center: V2,
}

impl Layout {
    pub fn new(size: [u32; 2], ppp: f64) -> Layout {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        // the cairn across two thirds of the width, with the summit to either side of it, on any screen
        let scale = (w / 2.75).min(h / 4.4).max(1e-3);
        // the cairn's foot two thirds of the way down: the summit's snow and blocks in front of it
        let center = [0.0, (h * 0.66 - h * 0.5) / scale];
        Layout {
            size: [w, h],
            ppp: if ppp.is_finite() && ppp > 0.0 {
                ppp
            } else {
                1.0
            },
            scale,
            center,
        }
    }
    /// The world (m) under a point (in points from the top left).
    pub fn world(&self, pt: [f64; 2]) -> V2 {
        let px = [pt[0] * self.ppp, pt[1] * self.ppp];
        [
            self.center[0] + (px[0] - 0.5 * self.size[0]) / self.scale,
            self.center[1] - (px[1] - 0.5 * self.size[1]) / self.scale,
        ]
    }
    /// A world point (m) on the screen, in points.
    pub fn point(&self, w: V2) -> [f64; 2] {
        let px = [
            (w[0] - self.center[0]) * self.scale + 0.5 * self.size[0],
            0.5 * self.size[1] - (w[1] - self.center[1]) * self.scale,
        ];
        [px[0] / self.ppp, px[1] / self.ppp]
    }
    /// The screen in points.
    pub fn points(&self) -> [f64; 2] {
        [self.size[0] / self.ppp, self.size[1] / self.ppp]
    }
}

/// The sun at `secs` (since 1970): its elevation and azimuth (radians, azimuth from north through east).
pub fn sun_at(secs: f64) -> (f64, f64) {
    let days = secs / 86_400.0;
    let doy = (days + 0.5).rem_euclid(365.2425);
    let decl = (23.44f64).to_radians() * (std::f64::consts::TAU * (doy - 81.0) / 365.2425).sin();
    let hours = (days.rem_euclid(1.0)) * 24.0 + PLACE.0 / 15.0;
    let h = (hours - 12.0) * 15f64.to_radians();
    let lat = PLACE.1.to_radians();
    let el = (lat.sin() * decl.sin() + lat.cos() * decl.cos() * h.cos()).asin();
    let az = (-h.sin()).atan2(decl.tan() * lat.cos() - lat.sin() * h.cos());
    (el, az.rem_euclid(std::f64::consts::TAU))
}

/// Where the camera looks: north-west from the summit (radians from north), past the weather station (off to
/// the left, out of the picture) and over the lip of the north corries to Glenmore and Loch Morlich (which
/// lies at 328°, 6.5 km off).
pub const FACING: f64 = 7.0 * std::f64::consts::FRAC_PI_4;

/// The light a calotype is made by: the sun now if it is up, or else the day's noon sun (a paper negative
/// needs daylight). As the shader takes it (the camera looks north-west, so the midday sun stands behind it
/// to the left: x is north-east across the picture, y up, z south-east toward the camera), and how
/// strong.
pub fn light(secs: f64) -> ([f64; 3], f64) {
    let (mut el, mut az) = sun_at(secs);
    if el < 0.07 {
        let noon = (secs / 86_400.0).floor() * 86_400.0 + (12.0 - PLACE.0 / 15.0) * 3600.0;
        (el, az) = sun_at(noon);
    }
    let el = el.max(0.05);
    let v = [
        (az - FACING).sin() * el.cos(),
        el.sin(),
        -(az - FACING).cos() * el.cos(),
    ];
    (v, (0.55 + 1.6 * el.sin()).min(1.0))
}

/// The exposure the calotypist gives for the day's light (1 at the light the toy was made in): longer in a
/// dull light, shorter in a bright one, judged on the cairn's stones, as the light on a camera-facing face of
/// granite (`light.wgsl`'s fs_stone: the sky's share and the sun's), so the stones print in the same tones
/// whatever day it is and the days passing over the cairn darken or pale none of it.
pub fn meter(sun: [f64; 3], strength: f64) -> f64 {
    let face = |sun: [f64; 3], strength: f64| {
        let n = [0.0, 0.35, 0.937];
        let lit = (n[1] * sun[1] + n[2] * sun[2]).max(0.0);
        0.17 + 2.2 * lit * strength
    };
    // (the made-in light: a low winter sun behind the camera, through a little cloud)
    (face([-0.65, 0.17, 0.74], 0.66) / face(sun, strength)).clamp(0.6, 1.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_print_is_exposed_for_the_stones_whatever_the_light() {
        let lit = |sun: [f64; 3], strength: f64| {
            meter(sun, strength) * (0.17 + 2.2 * (0.35 * sun[1] + 0.937 * sun[2]) * strength)
        };
        let (a, b) = (
            lit([-0.65, 0.17, 0.74], 0.66),
            lit([-0.64, 0.24, 0.73], 0.76),
        );
        assert!((a - b).abs() < 1e-9, "{a} {b}");
    }

    #[test]
    fn the_sun_is_low_at_midwinter_noon_and_high_at_midsummer() {
        // 2026-12-21 and 2027-06-21, 12:15 UTC
        let (w, _) = sun_at(1_797_855_300.0);
        let (s, az) = sun_at(1_813_580_100.0);
        assert!((w.to_degrees() - 9.5).abs() < 1.5, "{}", w.to_degrees());
        assert!((s.to_degrees() - 56.3).abs() < 1.5, "{}", s.to_degrees());
        assert!(
            (az.to_degrees() - 180.0).abs() < 10.0,
            "{}",
            az.to_degrees()
        );
    }

    #[test]
    fn points_and_metres_go_both_ways() {
        let l = Layout::new([1179, 2556], 3.0);
        let w = l.world([100.0, 700.0]);
        let p = l.point(w);
        assert!((p[0] - 100.0).abs() < 1e-9 && (p[1] - 700.0).abs() < 1e-9);
    }
}
