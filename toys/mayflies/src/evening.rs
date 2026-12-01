//! The evening's clock and the place's sky: one June evening on the Tisza at Nagykörű, run about 120
//! times fast (an hour in 30 s), and where the sun stands in it (the NOAA solar position formulas,
//! SOURCES.md). The swarm's schedule is kept in *show seconds* (`sigma`): one a second while the evening
//! runs by itself, so the flies' own motions (a zigzag, a wingbeat, a flight upstream) keep their own pace
//! while the evening hurries.

/// Where it is: the Tisza at Nagykörű, Jász-Nagykun-Szolnok, Hungary (lon, lat).
pub const PLACE: (f64, f64) = (20.4472, 47.2764);
/// The day: June 15, in the week the swarm usually comes (mid-June; SOURCES.md).
const DAY_OF_YEAR: f64 = 166.0;
/// Central European Summer Time, UTC+2.
const UTC_OFFSET: f64 = 2.0;
/// Hours a show second: an hour in 30 s.
pub const HOURS_PER_SIGMA: f64 = 1.0 / 30.0;
/// The evening as shown: from this hour (CEST) ...
pub const START_HOUR: f64 = 17.5;
/// ... to this one, then the next evening.
pub const END_HOUR: f64 = 21.75;
/// The hour it opens on: the swarm already rising.
pub const OPENING_HOUR: f64 = 18.85;
/// Which way the eye looks, degrees from north: west-north-west across the river from its left bank,
/// with the current running to the left (drawn, SOURCES.md).
pub const HEADING_DEG: f64 = 284.0;

/// Show seconds since the evening's start, for an hour.
pub fn sigma_of(hour: f64) -> f64 {
    (hour - START_HOUR) / HOURS_PER_SIGMA
}

/// The hour of a show second.
pub fn hour_of(sigma: f64) -> f64 {
    START_HOUR + sigma * HOURS_PER_SIGMA
}

/// The evening's last show second.
pub fn sigma_end() -> f64 {
    sigma_of(END_HOUR)
}

/// The sun at a local hour (CEST): its elevation and its azimuth, degrees (NOAA's approximations).
pub fn sun(hour: f64) -> (f64, f64) {
    let (lon, lat) = PLACE;
    let g = std::f64::consts::TAU / 365.0 * (DAY_OF_YEAR - 1.0 + (hour - UTC_OFFSET - 12.0) / 24.0);
    let eot = 229.18
        * (0.000075 + 0.001868 * g.cos()
            - 0.032077 * g.sin()
            - 0.014615 * (2.0 * g).cos()
            - 0.040849 * (2.0 * g).sin());
    let decl = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2.0 * g).cos()
        + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos()
        + 0.00148 * (3.0 * g).sin();
    let true_solar = (hour - UTC_OFFSET) * 60.0 + eot + 4.0 * lon;
    let ha = (true_solar / 4.0 - 180.0).to_radians();
    let la = lat.to_radians();
    let el = (la.sin() * decl.sin() + la.cos() * decl.cos() * ha.cos())
        .clamp(-1.0, 1.0)
        .asin();
    let az = ha
        .sin()
        .atan2(ha.cos() * la.sin() - decl.tan() * la.cos())
        .to_degrees()
        + 180.0;
    (el.to_degrees(), az)
}

/// A small, fast, seeded generator (splitmix64), so every evening is the same every run.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1.
    pub fn f(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    /// A normal deviate (Box–Muller).
    pub fn gauss(&mut self) -> f64 {
        let u = self.f().max(1e-12);
        let v = self.f();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

/// A hash of a few numbers to 0..1, for things drawn fresh each drawing without a generator.
pub fn hash(a: u64, b: u64) -> f64 {
    let mut r = Rng::new(a.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ b.rotate_left(29));
    r.bits();
    r.f()
}

pub fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sunset_is_about_twenty_to_nine() {
        // the sun's centre crosses the horizon (refraction aside) a little after 20:30 CEST
        let (e0, _) = sun(20.4);
        let (e1, _) = sun(20.7);
        assert!(e0 > 0.0 && e1 < 0.0, "{e0} {e1}");
        let (e, az) = sun(19.0);
        assert!(
            (e - 13.4).abs() < 1.0 && (az - 290.0).abs() < 2.0,
            "{e} {az}"
        );
    }
}
