//! The day and the mist, both pure functions of the line's one clock (and the world's seed), so every phone
//! that has the keeper's clock sees the same light and the same mist without being sent either.
//!
//! The service ran from sunrise to sunset and stopped for night and mist (SOURCES.md); a day here is one
//! minute, so the Diorama's whole turn from day to night is seen every minute: dawn, the day, a long dusk as
//! the light goes round behind the cloth, a short night.

/// A day's length and its turns (seconds of the line's clock).
pub const DAY: f64 = 60.0;
const DAWN: f64 = 5.0;
const DUSK_AT: f64 = 36.0;
const DUSK: f64 = 14.0;
/// Below this much light a stationnaire can no longer read the next tower's arms.
pub const READABLE: f32 = 0.4;
/// Mist this thick between two towers hides one from the other.
pub const BLIND: f32 = 0.5;
/// The gaps between towers: gap g lies between tower g and tower g + 1.
pub const GAPS: usize = crate::line::TOWERS - 1;

/// Which day it is, and how far into it (seconds).
pub fn day_of(clock: f64) -> (u32, f64) {
    let c = clock.max(0.0);
    ((c / DAY).floor() as u32, c.rem_euclid(DAY))
}

/// How much daylight (0 night to 1 day).
pub fn light(clock: f64) -> f32 {
    let (_, t) = day_of(clock);
    let x = if t < DAWN {
        t / DAWN
    } else if t < DUSK_AT {
        1.0
    } else if t < DUSK_AT + DUSK {
        1.0 - (t - DUSK_AT) / DUSK
    } else {
        0.0
    };
    smooth(x as f32)
}

/// When the line rests (seconds into the line's day; past `DAY`, into the next morning): the last signal
/// read at dusk, the stationnaire of the station before the reader's goes home down his hill, and comes
/// back up to it at sunrise, for the service ran only "du lever au coucher du soleil".
const REST_FROM: f64 = 44.0;
const OUT: f64 = 46.0;
const HOME: f64 = 56.0;
const BACK: f64 = 57.0;
const IN: f64 = 70.0;
const REST_TO: f64 = 71.0;

/// The line's day, run on past its midnight into the next morning (where the night's rest ends).
fn rest_time(clock: f64) -> f64 {
    let (_, t) = day_of(clock);
    if t < REST_TO - DAY {
        t + DAY
    } else {
        t
    }
}

/// How far into the line's night rest it is (0 working, 1 resting), easing in and out over two seconds.
pub fn resting(clock: f64) -> f32 {
    let t = rest_time(clock);
    let a = ((t - REST_FROM) / 2.0).clamp(0.0, 1.0);
    let b = ((REST_TO - t) / 2.0).clamp(0.0, 1.0);
    a.min(b) as f32
}

/// The stationnaire's way: how far along it he is (0 at his station's door, 1 gone below the brow), and
/// how much of him is out (0 when he is not); his lantern is lit by whatever night is left.
pub fn lantern(clock: f64) -> (f32, f32) {
    let t = rest_time(clock);
    let (along, since, until) = if (OUT..HOME).contains(&t) {
        ((t - OUT) / (HOME - OUT), t - OUT, HOME - t)
    } else if (BACK..IN).contains(&t) {
        (1.0 - (t - BACK) / (IN - BACK), t - BACK, IN - t)
    } else {
        return (0.0, 0.0);
    };
    let out = (since / 0.6).min(until / 0.6).min(1.0);
    (along as f32, out as f32)
}

/// Seconds of working light left today (0 once dusk has come).
pub fn left_today(clock: f64) -> f64 {
    let (_, t) = day_of(clock);
    (DUSK_AT - t).max(0.0)
}

/// Where the sun is in the sky (0 at dawn, 1 at dusk), for the colour of the light.
pub fn sun(clock: f64) -> f32 {
    let (_, t) = day_of(clock);
    ((t / (DUSK_AT + DUSK)) as f32).clamp(0.0, 1.0)
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x85EB_CA6B) ^ b.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

fn unit(a: u32, b: u32) -> f64 {
    (hash(a, b) % 10_000) as f64 / 10_000.0
}

/// A bank of mist on a day: when it comes in (seconds into the day), which way it drifts along the line
/// (+1 from Lille towards Paris) and how thick it gets.
#[derive(Clone, Copy, Debug)]
pub struct Bank {
    pub start: f64,
    pub dir: f64,
    pub thick: f32,
}

/// A day's bank, if it has one. The world's first two days are clear, so a reader who opens the toy sees the
/// line work, the day turn to night and a dispatch come in; the third has one in its morning; after that,
/// about one day in two.
pub fn bank(seed: u32, day: u32) -> Option<Bank> {
    if day < 2 || (day > 2 && unit(seed, day * 3) < 0.5) {
        return None;
    }
    let start = if day == 2 {
        6.0
    } else {
        4.0 + 14.0 * unit(seed, day * 3 + 1)
    };
    let dir = if unit(seed, day * 3 + 2) < 0.6 {
        1.0
    } else {
        -1.0
    };
    Some(Bank {
        start,
        dir,
        thick: 0.85 + 0.3 * unit(seed, day * 7 + 5) as f32,
    })
}

/// How fast a bank drifts (gaps a second) and how wide it is (gaps).
const DRIFT: f64 = 0.28;
const WIDTH: f64 = 1.5;

/// How thick the mist is over gap `g` (0 clear, about 1 thick).
pub fn mist(seed: u32, clock: f64, g: usize) -> f32 {
    let (day, t) = day_of(clock);
    let Some(b) = bank(seed, day) else {
        return 0.0;
    };
    let run = t - b.start;
    if run < 0.0 {
        return 0.0;
    }
    let span = GAPS as f64 + 2.0 * WIDTH;
    let travelled = run * DRIFT - WIDTH;
    if travelled > span {
        return 0.0;
    }
    let x = if b.dir > 0.0 {
        travelled
    } else {
        GAPS as f64 - travelled
    };
    let d = ((g as f64 + 0.5) - x) / WIDTH;
    let bump = (1.0 - d * d).max(0.0);
    (bump * bump) as f32 * b.thick
}

/// Whether tower `t` can read tower `t - 1` now (light enough, no mist between, if mist is on).
pub fn sees(seed: u32, clock: f64, t: usize, mist_on: bool) -> bool {
    if t == 0 || light(clock) < READABLE {
        return false;
    }
    !mist_on || mist(seed, clock, t - 1) < BLIND
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_turns() {
        assert!(light(0.0) < 0.01);
        assert!((light(20.0) - 1.0).abs() < 1e-6);
        assert!(light(55.0) < 0.01);
        assert!(light(DAY + 20.0) > 0.99);
    }

    #[test]
    fn the_third_days_mist_comes_and_goes() {
        let seed = 7;
        assert_eq!(mist(seed, 30.0, 3), 0.0);
        let most = (0..600)
            .map(|i| mist(seed, 2.0 * DAY + i as f64 * 0.1, 3))
            .fold(0.0f32, f32::max);
        assert!(
            most > BLIND,
            "the bank should blind gap 3 at some point: {most}"
        );
        assert_eq!(mist(seed, 3.0 * DAY - 1.0, 3), 0.0);
        assert_eq!(mist(seed, DAY + 20.0, 3), 0.0);
    }
}
