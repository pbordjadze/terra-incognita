//! Adrift's numbers (`adrift-core/src/touch/motion.rs`), the same in every globe app: the globe's hand's feel.

/// How far a fingertip may stray (points) before a touch is a drag.
pub const SLOP: f64 = 8.0;
/// A fling's velocity decays by `exp(-FLING_DECAY * dt)` and stops under `FLING_REST` points a second.
pub const FLING_DECAY: f64 = 3.2;
pub const FLING_REST: f64 = 2.0;
/// The samples within this many seconds of the lift make the fling.
pub const FLING_WINDOW: f64 = 0.08;
/// A finger that stopped this long before lifting has no fling.
pub const FLING_STOPPED: f64 = 0.15;
/// Home's flight, eased in and out.
pub const FLIGHT_S: f64 = 0.70;
/// Pinched out so far below the least zoom (a fraction of it) and let go: Home.
pub const OVERPINCH: f64 = 0.75;
/// A three-finger swipe up this far (points): Home.
pub const SWIPE: f64 = 40.0;
/// With `Hand::free_spin`, a fling let go sideways faster than this (points a second) spins the globe on about
/// its poles, as a desk globe turns, north kept up, slowing by `FREE_SPIN_DECAY` (a few turns over a few
/// seconds), never faster than `FREE_SPIN_MAX`.
pub const FREE_SPIN_AT: f64 = 1400.0;
pub const FREE_SPIN_DECAY: f64 = 0.75;
pub const FREE_SPIN_MAX: f64 = 2600.0;

/// A fling's velocity and how fast it slows: a free spin's (its sideways part alone) if it may be one and
/// is fast enough sideways.
pub fn free_spin(v: (f64, f64), may: bool) -> ((f64, f64), f64) {
    if !may || v.0.abs() < FREE_SPIN_AT || v.0.abs() < v.1.abs() {
        return (v, FLING_DECAY);
    }
    (
        (v.0.clamp(-FREE_SPIN_MAX, FREE_SPIN_MAX), 0.0),
        FREE_SPIN_DECAY,
    )
}

/// The fling's velocity, points a second, from a drag's last samples (t, x, y) (Adrift's `velocity`).
pub fn velocity(samples: &std::collections::VecDeque<(f64, f64, f64)>, now: f64) -> (f64, f64) {
    let recent: Vec<_> = samples
        .iter()
        .filter(|s| now - s.0 <= FLING_WINDOW)
        .collect();
    let (first, last) = if recent.len() >= 2 {
        (*recent[0], *recent[recent.len() - 1])
    } else {
        let n = samples.len();
        if n < 2 || now - samples[n - 1].0 > FLING_STOPPED {
            return (0.0, 0.0);
        }
        (samples[n - 2], samples[n - 1])
    };
    let dt = last.0 - first.0;
    if dt < 0.005 {
        return (0.0, 0.0);
    }
    ((last.1 - first.1) / dt, (last.2 - first.2) / dt)
}
