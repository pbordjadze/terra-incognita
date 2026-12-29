//! The day at the tree, sped up: a Kalahari day of our own within the year's measured range (SOURCES.md),
//! near freezing before dawn and near 37 °C by mid-afternoon. Daylight hours go by a little under ten
//! seconds an hour, the night's in a few seconds: a whole day in about two and a half minutes.

/// It opens at half past seven in the morning, the colony busy at the thatch.
pub const OPENING_HOUR: f64 = 7.5;

/// Seconds an hour by day and by night.
const DAY_S: f64 = 9.0;
const NIGHT_S: f64 = 3.6;

pub const SUNRISE: f64 = 6.2;
pub const SUNSET: f64 = 18.9;

#[derive(Clone, Debug)]
pub struct Day {
    /// hours since midnight, 0..24
    pub hour: f64,
    /// days gone by since it opened
    pub days: u32,
}

impl Day {
    pub fn new() -> Day {
        Day {
            hour: OPENING_HOUR,
            days: 0,
        }
    }
    pub fn run(&mut self, dt: f64) {
        let dark = light(self.hour) < 0.5;
        let s = if dark { NIGHT_S } else { DAY_S };
        self.hour += dt.max(0.0) / s;
        while self.hour >= 24.0 {
            self.hour -= 24.0;
            self.days = self.days.saturating_add(1);
        }
        if !self.hour.is_finite() {
            self.hour = OPENING_HOUR;
        }
    }
    pub fn outside(&self) -> f64 {
        outside(self.hour)
    }
}

impl Default for Day {
    fn default() -> Self {
        Day::new()
    }
}

/// The air in the shade (°C): coldest just before sunrise, hottest at three.
pub fn outside(h: f64) -> f64 {
    let (lo, hi) = (1.0, 37.0);
    let (tl, th) = (6.0, 15.0);
    let h = h.rem_euclid(24.0);
    if (tl..th).contains(&h) {
        let u = (h - tl) / (th - tl);
        lo + (hi - lo) * (0.5 - 0.5 * (std::f64::consts::PI * u).cos())
    } else {
        let d = if h >= th { h - th } else { h + 24.0 - th };
        let u = d / (24.0 - th + tl);
        hi + (lo - hi) * (0.5 - 0.5 * (std::f64::consts::PI * u).cos())
    }
}

/// How light it is: 0 night, 1 day, through the twilights.
pub fn light(h: f64) -> f64 {
    let h = h.rem_euclid(24.0);
    let up = ((h - (SUNRISE - 0.6)) / 1.2).clamp(0.0, 1.0);
    let down = (((SUNSET + 0.6) - h) / 1.2).clamp(0.0, 1.0);
    up.min(down)
}

/// Where the sun is: 0 at sunrise to 1 at sunset (None at night).
pub fn sun(h: f64) -> Option<f64> {
    let u = (h - SUNRISE) / (SUNSET - SUNRISE);
    (-0.05..=1.05).contains(&u).then_some(u)
}

/// How busy the colony is at the thatch (0..1): all morning and late afternoon, resting in the chambers
/// through the heat of the day and asleep at night.
pub fn busy(h: f64) -> f64 {
    let l = light(h);
    let t = outside(h);
    let heat = ((t - 30.0) / 5.0).clamp(0.0, 0.85);
    (l * (1.0 - heat)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_swings_and_comes_round() {
        assert!((outside(6.0) - 1.0).abs() < 1e-9);
        assert!((outside(15.0) - 37.0).abs() < 1e-9);
        assert!(outside(23.0) < outside(20.0));
        assert!(light(12.0) == 1.0 && light(1.0) == 0.0);
        let mut d = Day::new();
        let mut t = 0.0;
        while d.days == 0 {
            d.run(0.05);
            t += 0.05;
        }
        assert!(t > 120.0 && t < 200.0, "{t}");
        assert!(busy(13.5) < busy(9.0));
    }
}
