//! The summit's weather, day by day: the season from the Met Office's averages for Cairn Gorm's summit
//! (1,245 m, 1991–2020), and each day's own weather drawn from them by its date alone, so a day is the
//! same day for everyone who opens the toy. From it: the snow lying on the summit, the rime the freezing fog
//! builds on the stones' windward sides, the days that freeze and thaw, and the gales.
//!
//! Days are counted from 1 January 1950 (UTC).

use crate::stones::Rng;

/// Seconds from 1970 to 1950-01-01.
pub const EPOCH_1950: f64 = -631_152_000.0;

/// The days since 1950 of a time in seconds since 1970.
pub fn day_of(secs: f64) -> f64 {
    (secs - EPOCH_1950) / 86_400.0
}

/// Cairn Gorm Summit, 1991–2020, by month: mean daily maximum, mean, mean daily minimum (°C), snowfall
/// (cm), rainy days and snowy days (Wikipedia's table, from the Met Office).
pub const MONTHS: [[f64; 6]; 12] = [
    [-0.9, -3.0, -5.1, 57.0, 1.8, 15.6],
    [-0.9, -3.1, -5.4, 62.0, 1.3, 15.5],
    [-0.1, -2.3, -4.6, 49.0, 1.2, 14.7],
    [2.0, -0.3, -2.8, 43.0, 3.4, 13.1],
    [5.2, 2.4, -0.4, 17.0, 8.6, 8.2],
    [7.4, 4.8, 2.2, 3.0, 14.9, 2.6],
    [9.6, 7.1, 4.5, 0.0, 16.6, 0.2],
    [9.4, 6.9, 4.4, 0.0, 16.6, 0.0],
    [7.5, 5.0, 2.6, 0.0, 12.2, 0.8],
    [4.0, 1.8, -0.4, 9.0, 9.8, 4.8],
    [1.3, -0.8, -2.9, 36.0, 4.1, 11.2],
    [-0.2, -2.5, -4.7, 47.0, 2.6, 14.0],
];
const LENGTHS: [f64; 12] = [
    31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0,
];

/// The year's fraction (0 = 1 January) of a day since 1950.
pub fn year_part(day: f64) -> f64 {
    (day / 365.2425).rem_euclid(1.0)
}

/// The month's averages at a point in the year, eased between months' middles.
fn season(part: f64) -> [f64; 6] {
    let m = part * 12.0 - 0.5;
    let i = m.floor();
    let f = m - i;
    let a = (i as i64).rem_euclid(12) as usize;
    let b = (a + 1) % 12;
    let k = 0.5 - 0.5 * (std::f64::consts::PI * f).cos();
    let mut out = [0.0; 6];
    for j in 0..6 {
        // per-day rates for the counts and amounts, so a short month doesn't read as a dry one
        let per = |m: usize| {
            if j >= 3 {
                MONTHS[m][j] / LENGTHS[m]
            } else {
                MONTHS[m][j]
            }
        };
        out[j] = per(a) * (1.0 - k) + per(b) * k;
    }
    out
}

/// A smooth wander from day to day (about -1..1), the same for a day whoever asks: the warm and cold spells.
fn spell(day: i64, salt: u64) -> f64 {
    let at = |d: i64, scale: i64| {
        let d0 = d.div_euclid(scale);
        let f = (d.rem_euclid(scale)) as f64 / scale as f64;
        let v = |k: i64| Rng::new(k as u64 ^ salt ^ (scale as u64) << 40).f() * 2.0 - 1.0;
        let w = f * f * (3.0 - 2.0 * f);
        v(d0) * (1.0 - w) + v(d0 + 1) * w
    };
    0.6 * at(day, 4) + 0.4 * at(day, 11)
}

/// One day on the summit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Day {
    pub tmax: f64,
    pub tmin: f64,
    /// snow that fell (cm)
    pub snow: f64,
    pub rain: bool,
    /// the day's strongest gust (m/s)
    pub gust: f64,
    /// in cloud most of the day
    pub fog: bool,
}

impl Day {
    /// Above and below freezing in the one day: the frost lifts and lets go.
    pub fn freeze_thaw(&self) -> bool {
        self.tmin < -0.5 && self.tmax > 0.5
    }
}

/// The weather of day `d` (whole days since 1950).
pub fn day(d: i64) -> Day {
    let s = season(year_part(d as f64 + 0.5));
    let mut r = Rng::new(d as u64 ^ 0x5EA5_0000_0000);
    let warm = 3.2 * spell(d, 1);
    let spread = (s[0] - s[2]) * r.range(0.6, 1.4);
    let mid = s[1] + warm;
    let (tmax, tmin) = (mid + spread * 0.5, mid - spread * 0.5);
    // the snowy days come more in the cold spells, the wet ones in the mild
    let p_snow = (s[5] * (1.0 - 0.35 * warm / 3.2)).clamp(0.0, 1.0);
    let snowy = r.f() < p_snow && tmin < 0.5;
    let snow = if snowy && s[5] > 0.01 {
        s[3] / s[5] * r.range(0.3, 1.9)
    } else {
        0.0
    };
    let rain = r.f() < s[4] && tmax > 0.5;
    // gales on most days (Ben Nevis, the observatory's years: 261 a year), and now and then a storm
    let u = r.f().max(1e-9);
    let winter = 0.5 + 0.5 * (std::f64::consts::TAU * year_part(d as f64)).cos();
    let gust = 11.0 + (9.0 + 5.0 * winter) * (-u.ln()).powf(0.9);
    // in cloud: nearly always in the dark months, more than half the days in summer
    let fog = r.f() < 0.55 + 0.25 * winter;
    Day {
        tmax,
        tmin,
        snow,
        rain,
        gust,
        fog,
    }
}

/// What lies on the summit at the end of a day: snow (cm) and rime on the windward side (cm).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lying {
    pub snow: f64,
    pub rime: f64,
}

impl Lying {
    /// The next day's weather on what lies.
    pub fn after(self, w: &Day) -> Lying {
        let mut snow = self.snow * 0.985 + w.snow;
        if w.tmax > 0.0 {
            // degree days: a centimetre or so of snow a degree above freezing, more in rain
            snow -= w.tmax * if w.rain { 2.2 } else { 1.2 };
        }
        // the summit's wind takes most of what falls off a cairn: it never lies deep on it
        let snow = snow.clamp(0.0, 45.0);
        let mut rime = self.rime;
        if w.fog && w.tmax < -0.5 {
            rime += 0.6 + 0.04 * w.gust;
        }
        if w.tmax > 0.5 {
            rime *= 0.25;
        }
        Lying {
            snow,
            rime: rime.clamp(0.0, 12.0),
        }
    }
}

/// What lies on the summit at the end of day `d`: the winter run from the last high summer before it.
pub fn lying(d: i64) -> Lying {
    // (August's middle is snow-free on the summit in the averages: start there)
    let part = year_part(d as f64);
    let back = ((part - 0.62).rem_euclid(1.0) * 365.2425).round() as i64;
    let mut l = Lying::default();
    for k in (d - back)..=d {
        l = l.after(&day(k));
    }
    l
}

/// Something the days did to the cairn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a gale's gust from the west (m/s)
    Gale { day: i64, gust: f64 },
    /// a night's frost lifted a stone and let it down again; which stone, from the day
    Frost { day: i64, pick: u64 },
}

/// The gales and frosts between two days (after `from`, up to `to`), at most `most` of them: every storm,
/// then frosts spread through the time.
pub fn events(from: i64, to: i64, most: usize) -> Vec<Event> {
    let mut gales = Vec::new();
    let mut frosts = Vec::new();
    let to = to.min(from + 3660);
    for d in (from + 1)..=to {
        let w = day(d);
        if w.gust > 38.0 {
            gales.push(Event::Gale {
                day: d,
                gust: w.gust,
            });
        }
        if w.freeze_thaw() {
            frosts.push(Event::Frost {
                day: d,
                pick: Rng::new(d as u64 ^ 0xF7057).next(),
            });
        }
    }
    gales.sort_by(|a, b| match (a, b) {
        (Event::Gale { gust: x, .. }, Event::Gale { gust: y, .. }) => y.total_cmp(x),
        _ => std::cmp::Ordering::Equal,
    });
    gales.truncate(most / 2);
    let room = most.saturating_sub(gales.len());
    let step = frosts.len().div_ceil(room.max(1)).max(1);
    let mut out: Vec<Event> = gales;
    out.extend(frosts.into_iter().step_by(step).take(room));
    out.sort_by_key(|e| match e {
        Event::Gale { day, .. } | Event::Frost { day, .. } => *day,
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winter_lies_white_and_summer_bare() {
        // 2027: mid February, mid August
        let feb = day_of(1_802_736_000.0) as i64;
        let aug = day_of(1_818_460_800.0) as i64;
        let snowy = (0..40).filter(|k| lying(feb + 365 * k).snow > 2.0).count();
        let bare = (0..40).filter(|k| lying(aug + 365 * k).snow < 0.5).count();
        assert!(snowy > 30, "{snowy}");
        assert!(bare > 36, "{bare}");
    }

    #[test]
    fn the_year_has_its_averages() {
        let start = day_of(1_798_761_600.0) as i64; // 2027-01-01
        let days: Vec<Day> = (start..start + 3653).map(day).collect();
        let snowy = days.iter().filter(|d| d.snow > 0.0).count() as f64 / 10.0;
        let fall: f64 = days.iter().map(|d| d.snow).sum::<f64>() / 10.0;
        let mean: f64 = days.iter().map(|d| 0.5 * (d.tmax + d.tmin)).sum::<f64>() / 3653.0;
        assert!((70.0..130.0).contains(&snowy), "{snowy}");
        assert!((220.0..420.0).contains(&fall), "{fall}");
        assert!((0.3..2.3).contains(&mean), "{mean}");
    }

    #[test]
    fn events_are_bounded() {
        let e = events(27_000, 30_000, 30);
        assert!(e.len() <= 30 && !e.is_empty());
    }
}

#[cfg(test)]
mod show {
    #[test]
    fn print_the_check_day() {
        let d = super::day_of(toy_kit::gift::CHECK_DAY) as i64;
        for k in [0, 1, 2, 3, 10, 30, 60, 120, 200] {
            println!("+{k}: {:?} {:?}", super::day(d + k), super::lying(d + k));
        }
    }
}
