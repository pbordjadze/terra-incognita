//! Ships on the lanes past Bermuda: New York to the Caribbean and to Europe, the coast to Gibraltar, the
//! Florida Strait to the Channel. Each goes at 20 knots (37 km an hour), which on the toy's clock (two
//! minutes a second) is 1.2 km a second, so in a winter's search they barely move. Their places come
//! from the clock alone, so every phone in a room has the same ships. Their propellers' low drone is the
//! noise that hides far calls (rising ocean noise may have hampered fin whales' calling: Wikipedia, Fin whale).

use crate::world::dist;

/// The lanes' ends (km on the chart).
const LANES: [([f64; 2], [f64; 2]); 4] = [
    ([-820.0, 930.0], [-125.0, -1565.0]),
    ([-820.0, 930.0], [2350.0, 1250.0]),
    ([-1050.0, 300.0], [2350.0, -60.0]),
    ([-1350.0, -820.0], [2350.0, 560.0]),
];
/// Ships a lane, spread along it.
const EACH: usize = 3;
pub const SHIPS: usize = LANES.len() * EACH;
const SPEED_KM_S: f64 = 1.2;

/// Ship `i`'s place and heading (radians clockwise from north) at `now`.
pub fn ship(i: usize, now: f64) -> ([f64; 2], f64) {
    let (a, b) = LANES[(i / EACH) % LANES.len()];
    let len = dist(a, b).max(1.0);
    let k = i % EACH;
    // alternate ships go each way along the lane
    let s = (now * SPEED_KM_S / len + k as f64 / EACH as f64 + 0.17 * (i / EACH) as f64)
        .rem_euclid(1.0);
    let (a, b) = if k.is_multiple_of(2) { (a, b) } else { (b, a) };
    let p = [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s];
    (p, (b[0] - a[0]).atan2(b[1] - a[1]))
}

/// The nearest ship to `p` (km).
pub fn near(now: f64, p: [f64; 2]) -> f64 {
    (0..SHIPS)
        .map(|i| dist(ship(i, now).0, p))
        .fold(f64::MAX, f64::min)
}
