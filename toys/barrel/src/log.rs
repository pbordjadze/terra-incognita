//! The barrel's days, from the date alone, the same for everyone who opens the toy: which ships call at
//! Post Office Bay and when, which are homeward bound, how long each is on its passage home, and what is
//! seen from the shore or a ship's deck each day. A card left in the barrel waits there until a ship calls
//! that is bound its way (FitzRoy, 1835: "homeward-bound ships examined the directions"), then is aboard
//! for her passage, then comes in with the pilot schooner and is carried on by hand. The calls and the
//! passages are the toy's own (SOURCES.md): about one ship in five days, two in five of them homeward,
//! three to five months home round the Horn.

use crate::designs::Kind;
use crate::noise::hash3;

pub const DAY: f64 = 86_400.0;
/// The Galápagos keep UTC-6: a day here is a day at the bay.
const LOCAL: f64 = -6.0 * 3600.0;
/// 2026-01-01, before which no card was left.
pub const EPOCH: f64 = 1_767_225_600.0;

/// The bay's day number for a time (seconds since 1970).
pub fn day_of(t: f64) -> i64 {
    ((t + LOCAL) / DAY).floor() as i64
}

/// The hour of the bay's day for a time.
pub fn hour_of(t: f64) -> f64 {
    ((t + LOCAL) / DAY).rem_euclid(1.0) * 24.0
}

fn h(day: i64, salt: u32) -> u32 {
    hash3(day as i32, (day >> 31) as i32, salt)
}

/// A ship calling at the bay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub day: i64,
    /// the hour she comes in
    pub hour: f64,
    pub homeward: bool,
    /// days from the bay to her home port
    pub passage: i64,
}

/// The ship calling on a day, if one does.
pub fn call(day: i64) -> Option<Call> {
    let a = h(day, 0xCA11);
    if a % 100 >= 20 {
        return None;
    }
    let homeward = (a >> 8) % 100 < 40;
    let b = h(day, 0x5EA5);
    let passage = if homeward {
        // round the Horn to New England, three to five months
        95 + (b % 50) as i64
    } else {
        // outward bound to the grounds: home only when her voyage is done, a year or two on
        380 + (b % 420) as i64
    };
    Some(Call {
        day,
        hour: 7.0 + ((a >> 16) % 900) as f64 / 100.0,
        homeward,
        passage,
    })
}

/// The ship lying in the bay now, if one is: she stays about a day, watering and trading letters.
pub fn at_anchor(now: f64) -> Option<Call> {
    let today = day_of(now);
    let hours = (now + LOCAL) / 3600.0;
    [today, today - 1].into_iter().find_map(|d| {
        call(d).filter(|c| (0.0..26.0).contains(&(hours - (d as f64 * 24.0 + c.hour))))
    })
}

/// Days since a ship that takes the barrel's letters last called (at most a year looked back).
pub fn since_taken(now: f64, homeward_only: bool) -> i64 {
    let today = day_of(now);
    let hour = hour_of(now);
    (0..366)
        .find(|&k| {
            call(today - k).is_some_and(|c| takes(&c, homeward_only) && (k > 0 || c.hour <= hour))
        })
        .unwrap_or(366)
}

/// Whether a ship's call is one that takes the barrel's letters.
pub fn takes(c: &Call, homeward_only: bool) -> bool {
    c.homeward || !homeward_only
}

/// What is seen on a day, from the shore (`ship` None) or from a ship's deck at sea (her call's day): at
/// most four stamps' worth, each with the hour it was seen.
pub fn seen(day: i64, ship: Option<i64>) -> ([Option<(Kind, f64)>; 4], usize) {
    let salt = ship.map_or(0x5110, |s| 0x5EA0 ^ (s as u32).wrapping_mul(0x9E37));
    let a = h(day, salt);
    let at_sea = ship.is_some();
    let mut out = [None; 4];
    let mut n = 0;
    let mut push = |k: Kind, hour: f64| {
        if n < 4 {
            out[n] = Some((k, hour));
            n += 1;
        }
    };
    let hour = |s: u32| 6.0 + (s % 1200) as f64 / 100.0;
    // whales: a day in three from the shore, a day in two at sea; one to three
    if a % 100 < if at_sea { 55 } else { 42 } {
        let count = 1 + (a >> 7) % 3;
        for i in 0..count {
            push(Kind::Flukes, hour(h(day, salt + 1 + i)));
        }
    }
    if (a >> 12) % 100 < 24 {
        push(Kind::Porpoise, hour(h(day, salt + 7)));
    }
    if (a >> 19) % 100 < 12 {
        push(Kind::Sunfish, hour(h(day, salt + 9)));
    }
    // a homeward ship still takes a whale that comes her way, now and then
    if at_sea && (a >> 26) % 100 < 6 {
        push(Kind::Whale, hour(h(day, salt + 11)));
    }
    (out, n)
}

/// Where a card is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    /// in the barrel, for so many days
    Waiting { days: i64 },
    /// aboard a ship, having waited so many days, aboard so many, and so many still to go
    Aboard {
        waited: i64,
        aboard: i64,
        to_go: i64,
        homeward: bool,
    },
    /// brought in and carried on by hand, so many days after it was left
    Home { after: i64 },
}

/// A card's way from the barrel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Journey {
    pub left: f64,
    pub left_day: i64,
    /// the call that took it (within the first two years)
    pub taken: Option<Call>,
}

impl Journey {
    pub fn of(left: f64, homeward_only: bool) -> Journey {
        let left_day = day_of(left);
        let lh = hour_of(left);
        let taken = (left_day..left_day + 730).find_map(|d| {
            call(d).filter(|c| (d > left_day || c.hour > lh) && takes(c, homeward_only))
        });
        Journey {
            left,
            left_day,
            taken,
        }
    }

    /// The day she comes in with it, and the day it is carried home.
    pub fn arrives(&self) -> Option<(i64, i64)> {
        self.taken.map(|c| {
            let a = c.day + c.passage;
            (a, a + 2 + (h(a, 0x4A2D) % 8) as i64)
        })
    }

    pub fn at(&self, now: f64) -> Where {
        let today = day_of(now);
        let days = (today - self.left_day).max(0);
        let Some(c) = self
            .taken
            .filter(|c| c.day < today || (c.day == today && c.hour <= hour_of(now)))
        else {
            return Where::Waiting { days };
        };
        let (arrive, home) = self.arrives().unwrap_or((i64::MAX, i64::MAX));
        if today >= home {
            return Where::Home {
                after: home - self.left_day,
            };
        }
        Where::Aboard {
            waited: c.day - self.left_day,
            aboard: today - c.day,
            to_go: (arrive - today).max(0),
            homeward: c.homeward,
        }
    }
}

/// A row of the log: a day, where the card was (the left-hand column), and what the day saw.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub day: i64,
    pub place: Kind,
    pub remarks: Vec<Kind>,
    /// days were skipped before this one
    pub gap: bool,
}

pub const ROWS: usize = 8;

/// The barrel's own log: its last days to today, what called and what was seen, up to `now`.
pub fn barrel_rows(now: f64) -> Vec<Row> {
    let today = day_of(now);
    let hour = hour_of(now);
    (today - ROWS as i64 + 1..=today)
        .map(|d| {
            let before = |hr: f64| d < today || hr <= hour;
            let mut remarks = Vec::new();
            if call(d).is_some_and(|c| before(c.hour)) {
                remarks.push(Kind::Bark);
            }
            let (s, n) = seen(d, None);
            remarks.extend(
                s[..n]
                    .iter()
                    .flatten()
                    .filter(|(_, hr)| before(*hr))
                    .map(|(k, _)| *k),
            );
            Row {
                day: d,
                place: Kind::Barrel,
                remarks,
                gap: false,
            }
        })
        .collect()
}

/// A card's log: the day it was left, the ships that called while it waited, the day it went aboard, days
/// at sea, the day it came in, and the day it was handed over (the hand pressed in its row); at most
/// `ROWS`, the latest kept when there are more.
pub fn card_rows(j: &Journey, now: f64) -> Vec<Row> {
    let today = day_of(now).max(j.left_day);
    let hour = hour_of(now);
    let taken = j
        .taken
        .filter(|c| c.day < today || (c.day == today && c.hour <= hour));
    let arrive = taken
        .and_then(|_| j.arrives())
        .map(|a| a.0)
        .filter(|&a| a <= today);
    let end = arrive.unwrap_or(today);
    // the day it was carried the last of its way and handed over
    let home = taken
        .and_then(|_| j.arrives())
        .map(|a| a.1)
        .filter(|&h| h <= today);
    let row = |d: i64| -> Row {
        let aboard = taken.filter(|c| d >= c.day);
        let place = match (aboard, arrive) {
            _ if Some(d) == home => Kind::Hand,
            (_, Some(a)) if d >= a => Kind::Schooner,
            (Some(_), _) => Kind::Bark,
            _ => Kind::Barrel,
        };
        let before = |hr: f64| d < today || hr <= hour;
        let mut remarks = Vec::new();
        let here = place == Kind::Barrel || aboard.is_some_and(|c| c.day == d);
        if here
            && call(d)
                .is_some_and(|c| before(c.hour) && (d > j.left_day || c.hour > hour_of(j.left)))
        {
            remarks.push(Kind::Bark);
        }
        if Some(d) == home {
            remarks.push(Kind::Hand);
        }
        if place != Kind::Schooner && place != Kind::Hand {
            let (s, n) = seen(d, aboard.map(|c| c.day));
            remarks.extend(
                s[..n]
                    .iter()
                    .flatten()
                    .filter(|(_, hr)| before(*hr))
                    .map(|(k, _)| *k),
            );
        }
        Row {
            day: d,
            place,
            remarks,
            gap: false,
        }
    };
    let mut days = choose(j, taken.map(|c| c.day), end, home, &row);
    days.sort_unstable();
    days.dedup();
    let mut rows: Vec<Row> = days.iter().map(|&d| row(d)).collect();
    for i in 1..rows.len() {
        rows[i].gap = rows[i].day > rows[i - 1].day + 1;
    }
    rows
}

/// The days a card's log shows: the day it was left, the day it went aboard, the last day at sea and the day
/// it was handed over; then ships that called and passed it by while it waited (two at most); then the
/// latest days something was seen.
fn choose(
    j: &Journey,
    taken: Option<i64>,
    end: i64,
    home: Option<i64>,
    row: &dyn Fn(i64) -> Row,
) -> Vec<i64> {
    let mut days = vec![j.left_day];
    days.extend(taken);
    days.push(end);
    days.extend(home);
    let wait_end = taken.unwrap_or(end);
    let passed: Vec<i64> = (j.left_day + 1..wait_end)
        .filter(|&d| row(d).remarks.contains(&Kind::Bark))
        .collect();
    for &d in passed.iter().rev().take(2) {
        days.push(d);
    }
    let mut d = end;
    let mut looked = 0;
    while d > j.left_day && days.len() < ROWS && looked < 1500 {
        if !days.contains(&d) && !row(d).remarks.is_empty() {
            days.push(d);
        }
        d -= 1;
        looked += 1;
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: f64 = 1_798_459_200.0;

    #[test]
    fn ships_call_about_one_day_in_five() {
        let n = (0..1000).filter(|d| call(20_000 + d).is_some()).count();
        assert!((150..250).contains(&n), "{n}");
        let home = (0..1000)
            .filter_map(|d| call(20_000 + d))
            .filter(|c| c.homeward)
            .count();
        assert!(home * 100 > n * 30 && home * 100 < n * 50, "{home} of {n}");
    }

    #[test]
    fn a_card_waits_then_sails_then_comes_home() {
        let j = Journey::of(NOON, true);
        let c = j.taken.expect("a homeward ship within two years");
        assert!(c.homeward);
        assert!(matches!(j.at(NOON), Where::Waiting { days: 0 }));
        let (arrive, home) = j.arrives().unwrap();
        let t = |d: i64| (d as f64 + 0.9) * DAY - LOCAL;
        assert!(matches!(j.at(t(c.day + 1)), Where::Aboard { .. }));
        assert!(matches!(j.at(t(arrive - 1)), Where::Aboard { .. }));
        assert!(matches!(j.at(t(home)), Where::Home { .. }));
        let last = card_rows(&j, t(home + 40));
        assert_eq!(
            last.last().map(|r| r.remarks.clone()),
            Some(vec![Kind::Hand])
        );
        for now in [NOON, t(c.day + 3), t(home + 40)] {
            let rows = card_rows(&j, now);
            assert!(!rows.is_empty() && rows.len() <= ROWS);
            assert_eq!(rows[0].place, Kind::Barrel);
            assert!(rows.windows(2).all(|w| w[0].day < w[1].day));
        }
        // any ship: never later than waiting for a homeward one
        let k = Journey::of(NOON, false);
        assert!(k.taken.unwrap().day <= c.day);
    }

    #[test]
    fn the_barrels_log_ends_today() {
        let rows = barrel_rows(NOON);
        assert_eq!(rows.len(), ROWS);
        assert_eq!(rows.last().unwrap().day, day_of(NOON));
    }
}
