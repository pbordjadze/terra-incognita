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
