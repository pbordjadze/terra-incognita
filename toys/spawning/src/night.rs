//! One spawning night on the reef, from sunset: the twilight going, the dark, and the moon rising later on
//! each night after the full moon (about 48 minutes a night), which is what the corals wait out. A round is a
//! night; at its end comes the dawn, the night's larvae counted, and next year's night begins.

use crate::rng::{mix, Rng};

/// Minutes of the real night a second on screen.
pub const MIN_PER_S: f32 = 9.0;
/// Sunset to dark (seconds on screen): about an hour of twilight.
pub const DUSK_S: f32 = 7.0;
/// Moonrise to the moon well up and bright (seconds).
pub const MOON_UP_S: f32 = 5.0;
/// The dawn between nights (seconds), and when in it the night's larvae are counted (most have settled).
pub const DAWN_S: f32 = 11.0;
pub const COUNT_AT: f32 = 3.5;
/// How long the bundles' night goes on after the last colony spawned: the rise, the slick, fertilising.
pub const AFTER_S: f32 = 22.0;
/// The longest night (seconds), however late the moon.
pub const LONGEST_S: f32 = 52.0;
/// Where the first night opens (seconds after sunset): the twilight nearly gone, the reef about to set.
pub const OPENING_S: f32 = 2.5;
/// Moonrise after sunset (minutes) a night after the full moon.
pub const MOON_LATER_MIN: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Night {
    /// Which night this is since the toy opened (rounds), and its seed.
    pub round: u32,
    pub seed: u32,
    /// Nights after the November full moon (Heron Island's corals spawn about five to seven nights after).
    pub after_full: u32,
    /// Seconds since sunset (screen).
    pub t: f32,
    /// When the reef's colonies spawn, on average (seconds after sunset), and how widely.
    pub spawn_at: f32,
}

impl Night {
    pub fn new(round: u32, seed: u32) -> Night {
        let mut r = Rng::new(seed as u64);
        // (the toy's first night is the reef's surest: five nights after)
        let after_full = if round == 0 { 5 } else { 4 + r.below(4) as u32 };
        // (the first night's reef sets soon after the toy opens)
        let spawn_at = if round == 0 { 8.0 } else { r.range(11.5, 14.0) };
        Night {
            round,
            seed,
            after_full,
            t: if round == 0 { OPENING_S } else { 0.0 },
            spawn_at,
        }
    }

    /// The night after this one.
    pub fn next(&self) -> Night {
        Night::new(
            self.round.wrapping_add(1),
            mix(self.seed.wrapping_add(self.round)),
        )
    }

    /// Moonrise, seconds after sunset.
    pub fn moonrise(&self) -> f32 {
        self.after_full as f32 * MOON_LATER_MIN / MIN_PER_S
    }

    /// The twilight left (1 at sunset, 0 in the dark).
    pub fn sun(&self) -> f32 {
        let x = (self.t / DUSK_S).clamp(0.0, 1.0);
        1.0 - x * x * (3.0 - 2.0 * x)
    }

    /// How far the moon is up (0 below the horizon, 1 well up).
    pub fn moon(&self) -> f32 {
        let x = ((self.t - self.moonrise()) / MOON_UP_S).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// The light a fish hunts by (0 dark .. 1 day).
    pub fn light(&self) -> f32 {
        self.sun().max(self.moon() * 0.6)
    }

    /// Whether it is dark now: the twilight gone and the moon not yet up.
    pub fn dark(&self) -> bool {
        self.sun() < 0.05 && self.moon() < 0.05
    }

    /// The night's local time as minutes after sunset (for the sound and the moon's track).
    pub fn minutes(&self) -> f32 {
        self.t * MIN_PER_S
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moon_rises_later_each_night_and_after_the_reef() {
        for seed in 0..200u32 {
            let n = Night::new(1, seed);
            assert!((4..=7).contains(&n.after_full));
            assert!(n.moonrise() > n.spawn_at + 4.0, "{n:?}");
        }
        let five = Night {
            after_full: 5,
            ..Night::new(0, 1)
        };
        let six = Night {
            after_full: 6,
            ..five
        };
        assert!((six.moonrise() - five.moonrise() - MOON_LATER_MIN / MIN_PER_S).abs() < 1e-4);
    }

    #[test]
    fn twilight_then_dark_then_moon() {
        let mut n = Night::new(0, 3);
        n.t = 0.0;
        assert!(n.sun() > 0.99 && !n.dark());
        n.t = DUSK_S + 0.5;
        assert!(n.dark());
        n.t = n.moonrise() + MOON_UP_S;
        assert!(n.moon() > 0.99 && !n.dark());
    }
}
