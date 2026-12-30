//! The North Atlantic of the Norse route, roughly: the coasts the chart is cut from and the heights a crew
//! sees over the horizon (SOURCES.md: drawn from the charts by hand, to a few kilometres), the sun's place
//! over 61° N at the equinox, and the sea's flat frame the voyage runs in.

/// The latitude the crossing holds (Száz and Horváth's voyages ran along it, near enough: SOURCES.md).
pub const LAT: f64 = 61.0;
/// Kilometres a degree of longitude at that latitude, and a degree of latitude.
pub const KM_LON: f64 = 53.97;
pub const KM_LAT: f64 = 111.2;
/// Where a round begins: off the Norwegian coast west of Hernar, at 61° N.
pub const START_LON: f64 = 4.0;
/// The Earth's radius with the air's usual bending of light (k = 0.13), km: what hides a far hill.
const R_SEEN: f64 = 6371.0 / (1.0 - 0.13);
/// The eye over the sea, km.
const EYE: f64 = 0.0026;

/// Longitude and latitude to the voyage's flat frame, km east and north of (61° N, 0°).
pub fn km(lat: f64, lon: f64) -> [f64; 2] {
    [lon * KM_LON, (lat - LAT) * KM_LAT]
}

/// The frame back to latitude and longitude.
pub fn latlon(p: [f64; 2]) -> (f64, f64) {
    (LAT + p[1] / KM_LAT, p[0] / KM_LON)
}

/// Greenland's east coast north of Cape Farewell, (lat, lon) south to north.
pub const EAST_COAST: [(f64, f64); 14] = [
    (59.77, -43.9),
    (59.9, -43.4),
    (60.1, -43.1),
    (60.4, -42.95),
    (60.8, -42.8),
    (61.2, -42.55),
    (61.6, -42.3),
    (62.0, -42.2),
    (62.5, -42.0),
    (63.0, -41.6),
    (63.5, -41.0),
    (64.0, -40.5),
    (64.5, -39.9),
    (65.0, -39.4),
];

/// Greenland's south, a closed outline (lat, lon): the east coast, round the cape and up the west.
pub const GREENLAND: [(f64, f64); 24] = [
    (59.77, -43.9),
    (59.9, -43.4),
    (60.1, -43.1),
    (60.4, -42.95),
    (60.8, -42.8),
    (61.2, -42.55),
    (61.6, -42.3),
    (62.0, -42.2),
    (62.5, -42.0),
    (63.0, -41.6),
    (63.5, -41.0),
    (64.0, -40.5),
    (64.5, -39.9),
    (65.0, -39.4),
    (65.6, -37.6),
    (67.0, -34.0),
    (67.0, -54.0),
    (64.0, -51.8),
    (62.5, -50.0),
    (61.6, -48.4),
    (60.9, -47.0),
    (60.6, -46.2),
    (60.2, -45.3),
    (59.9, -44.6),
];

pub const ICELAND: [(f64, f64); 17] = [
    (63.4, -20.0),
    (63.8, -22.7),
    (64.1, -22.0),
    (64.4, -24.0),
    (65.0, -23.8),
    (65.5, -24.5),
    (66.1, -23.0),
    (66.4, -21.0),
    (66.2, -18.0),
    (66.5, -16.0),
    (66.2, -14.6),
    (65.6, -13.6),
    (64.7, -13.6),
    (64.3, -14.8),
    (64.0, -16.3),
    (63.6, -17.8),
    (63.4, -18.8),
];

pub const FAROES: [(f64, f64); 6] = [
    (62.35, -7.0),
    (62.1, -6.4),
    (61.4, -6.75),
    (61.4, -6.95),
    (62.0, -7.5),
    (62.3, -7.4),
];

pub const SHETLAND: [(f64, f64); 6] = [
    (60.85, -0.8),
    (60.5, -1.0),
    (59.85, -1.3),
    (60.1, -1.4),
    (60.5, -1.6),
    (60.7, -1.2),
];

pub const NORWAY: [(f64, f64); 12] = [
    (57.0, 15.0),
    (58.0, 7.5),
    (58.5, 5.6),
    (59.3, 5.2),
    (60.4, 4.95),
    (61.0, 4.9),
    (61.9, 5.0),
    (62.4, 5.6),
    (63.0, 7.0),
    (64.0, 9.5),
    (66.5, 12.5),
    (66.5, 15.0),
];

/// The longitude of Greenland's east coast at a latitude, if the coast runs there.
pub fn coast_lon(lat: f64) -> Option<f64> {
    let c = &EAST_COAST;
    if !(c[0].0..=c[c.len() - 1].0).contains(&lat) {
        return None;
    }
    for w in c.windows(2) {
        let (a, b) = (w[0], w[1]);
        if lat <= b.0 {
            let u = (lat - a.0) / (b.0 - a.0).max(1e-9);
            return Some(a.1 + (b.1 - a.1) * u);
        }
    }
    None
}

/// Where the sailing directions bring a ship to Greenland: its east coast at the latitude held.
pub fn landing() -> [f64; 2] {
    km(LAT, coast_lon(LAT).unwrap_or(-42.55))
}

/// A height a crew might see across the water: where, how high (km), how wide (km).
#[derive(Clone, Copy)]
pub struct Height {
    pub at: [f64; 2],
    pub high: f64,
    pub wide: f64,
    /// Which land it belongs to (Shetland, the Faroes, Iceland, Greenland).
    pub land: u8,
}

const fn h(lat: f64, lon: f64, high: f64, wide: f64, land: u8) -> (f64, f64, f64, f64, u8) {
    (lat, lon, high, wide, land)
}

/// The heights, (lat, lon, km high, km wide, land).
const HEIGHTS: [(f64, f64, f64, f64, u8); 18] = [
    // Shetland: Saxa Vord on Unst, Ronas Hill on the Mainland
    h(60.83, -0.84, 0.285, 6.0, 0),
    h(60.53, -1.45, 0.45, 9.0, 0),
    // the Faroes: Slættaratindur, the heights of Vágar, Sandoy and Suðuroy
    h(62.21, -7.0, 0.88, 14.0, 1),
    h(62.07, -7.3, 0.72, 10.0, 1),
    h(61.83, -6.8, 0.48, 8.0, 1),
    h(61.5, -6.8, 0.61, 10.0, 1),
    // Iceland's south: Eyjafjallajökull, Mýrdalsjökull, Öræfajökull, the Westman Islands
    h(63.63, -19.6, 1.65, 30.0, 2),
    h(63.65, -19.1, 1.49, 40.0, 2),
    h(64.0, -16.65, 2.11, 40.0, 2),
    h(63.43, -20.27, 0.28, 6.0, 2),
    // Greenland's south-east: the mountains along the coast and the ice behind them
    h(59.9, -43.6, 1.2, 20.0, 3),
    h(60.3, -43.2, 1.6, 30.0, 3),
    h(60.7, -43.1, 1.9, 30.0, 3),
    h(61.1, -42.8, 2.0, 35.0, 3),
    h(61.5, -42.6, 1.8, 35.0, 3),
    h(61.9, -42.5, 2.1, 30.0, 3),
    h(62.4, -42.3, 1.9, 35.0, 3),
    h(62.9, -41.9, 2.0, 35.0, 3),
];

pub fn heights() -> impl Iterator<Item = Height> {
    HEIGHTS.iter().map(|&(lat, lon, high, wide, land)| Height {
        at: km(lat, lon),
        high,
        wide,
        land,
    })
}

/// How much of a height `d` km away is under the horizon, km.
pub fn hidden(d: f64) -> f64 {
    let horizon = (2.0 * R_SEEN * EYE).sqrt();
    let beyond = (d - horizon).max(0.0);
    beyond * beyond / (2.0 * R_SEEN)
}

/// The sun's bearing and height (degrees) over 61° N at an equinox, at hour angle `h` (degrees, 0 at
/// noon, -90 at six in the morning).
pub fn sun(h: f64) -> (f64, f64) {
    let (phi, h) = (LAT.to_radians(), h.to_radians());
    let el = (phi.cos() * h.cos()).asin();
    let az = h.sin().atan2(h.cos() * phi.sin()).to_degrees() + 180.0;
    (az.rem_euclid(360.0), el.to_degrees())
}

/// A bearing difference wrapped to (-180, 180].
pub fn wrap(d: f64) -> f64 {
    let d = (d + 180.0).rem_euclid(360.0) - 180.0;
    if d <= -180.0 {
        d + 360.0
    } else {
        d
    }
}

/// The bearing (degrees from north, clockwise) from `a` to `b` in the flat frame.
pub fn bearing(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0])
        .atan2(b[1] - a[1])
        .to_degrees()
        .rem_euclid(360.0)
}

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_rises_east_stands_south_and_sets_west() {
        let (az, el) = sun(-90.0);
        assert!((az - 90.0).abs() < 0.01 && el.abs() < 0.01);
        let (az, el) = sun(0.0);
        assert!((az - 180.0).abs() < 0.01 && (el - 29.0).abs() < 0.01);
        let (az, _) = sun(90.0);
        assert!((az - 270.0).abs() < 0.01);
    }

    #[test]
    fn the_faroes_show_half_their_height_from_the_route() {
        // Suðuroy's 610 m from 61° N, about 55 km off: the sea hides a good part of it
        let d = dist(km(LAT, -6.8), km(61.5, -6.8));
        let gone = hidden(d);
        assert!(gone > 0.1 && gone < 0.4, "{gone}");
    }

    #[test]
    fn the_coast_is_found_where_it_runs() {
        assert!(coast_lon(61.0).is_some_and(|l| (-43.0..-42.0).contains(&l)));
        assert!(coast_lon(58.0).is_none());
        assert!((wrap(350.0) + 10.0).abs() < 1e-9 && (wrap(-180.0) - 180.0).abs() < 1e-9);
    }
}
