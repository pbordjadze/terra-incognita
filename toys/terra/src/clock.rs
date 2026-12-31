//! The clock's month, for the Earth's ground and ice.

/// The month now (0 = January), from the clock (a fixed month without one).
pub fn this_month() -> u32 {
    let secs = toy_kit::wall_clock() as u64;
    // civil from days (Howard Hinnant's algorithm)
    let z = (secs / 86_400) as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (m - 1) as u32
}

/// The land pictures Terra's Earth reads as it starts today (`toy_kit::wall_clock`): the two months its date
/// blends (`Globe::new`). The web fetches these with the globe before Terra starts, and the other months after.
pub fn first_land() -> [String; 2] {
    let month = this_month();
    let (a, b, _) = toy_kit::Clock::still(month as f64 * 30.44 + 15.0).months();
    [a, b].map(|m| format!("land-{:02}.jpg", m + 1))
}
