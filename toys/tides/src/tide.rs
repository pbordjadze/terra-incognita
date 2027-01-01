//! The moon and the tide it sets. The bay's tides come twice a lunar day, 12 h 25 min apart; the biggest
//! (springs) at the new and the full moon, the smallest (neaps) at the quarters, seven days on. A round is one
//! flood, from a little after low water to high water; each round moves the moon on by one tide.

/// The lunar month (days) and one tide (days: 12 h 25 min).
pub const MONTH: f64 = 29.530_588_853;
pub const TIDE_DAYS: f64 = 12.0 / 24.0 + 25.0 / 1440.0;
/// The flood, low water to high (seconds of play: six hours and twelve minutes at the bay's `SCALE`).
pub const FLOOD_S: f32 = 6.2 * 3600.0 / crate::bay::SCALE;
/// Where a round starts in the flood (0 low water, 1 high water): the walkers set out on the turning tide.
pub const START: f32 = 0.38;
/// Where the plate opens, a little before: the first two seconds run the flood on fast up to `START`, the
/// channels deepening as the walkers set out.
pub const OPENING: f32 = 0.26;
/// How much faster than the tide's own pace the opening runs.
pub const OPENING_RUSH: f32 = 5.0;
/// The range (m): the moon's tide, and the sun's, which adds to it at springs and takes from it at neaps.
const RANGE_MEAN: f32 = 10.0;
const RANGE_MOON: f32 = 4.2;
/// The mean level the tide swings about (m).
const MEAN: f32 = 0.5;

/// The moon's age (days since new) at a time (seconds since 1970), from a known new moon (6 January 2000,
/// 18:14 UTC) and the mean month.
pub fn moon_age(unix: f64) -> f64 {
    if !unix.is_finite() {
        return 0.0;
    }
    let jd = unix / 86400.0 + 2_440_587.5;
    (jd - 2_451_550.26).rem_euclid(MONTH)
}

/// How spring a tide is at this moon age: 1 at new and full, -1 at the quarters.
pub fn spring(age: f64) -> f32 {
    (age / MONTH * std::f64::consts::TAU * 2.0).cos() as f32
}

/// The tide's range (m) at this moon age. The springs are the moon's tide and the sun's together, the neaps
/// the moon's less the sun's (whose pull on the tide is about half the moon's); with the moon's rule off,
/// only the sun's is left.
pub fn range(age: f64, moon_rules: bool) -> f32 {
    if moon_rules {
        RANGE_MEAN + RANGE_MOON * spring(age)
    } else {
        RANGE_MOON
    }
}

/// The sea's level (m) a share `tau` of the way through the flood, for a tide of `range`.
pub fn level(tau: f32, range: f32) -> f32 {
    let t = tau.clamp(0.0, 1.0);
    MEAN - 0.5 * range * (std::f32::consts::PI * t).cos()
}

/// The round's part: the flood (walking), the Mount an island at high water, the ebb painted over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Flood,
    High,
    Ebb,
}

/// How long the high water and the ebb last on screen (seconds).
pub const HIGH_S: f32 = 4.0;
pub const EBB_S: f32 = 3.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn springs_at_new_moon() {
        // 9 December 2026 was a new moon (the mean month is within a day of the real one)
        let a = moon_age(1_796_817_600.0);
        assert!(!(1.5..28.0).contains(&a), "{a}");
        assert!(range(0.0, true) > 14.0 && range(MONTH / 4.0, true) < 6.0);
    }
}
