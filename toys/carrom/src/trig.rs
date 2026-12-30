//! Sine and cosine from `+ - * /` alone, so a shot's direction comes out bit for bit the same on every
//! machine (a platform's own `sin` may differ in its last bit, and a replayed game would drift).

use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// (sin x, cos x), to about 1e-15.
pub fn sin_cos(x: f64) -> (f64, f64) {
    if !x.is_finite() {
        return (0.0, 1.0);
    }
    // into [-π, π], then a quarter turn at a time into [-π/4, π/4]
    let mut a = x - TAU * (x / TAU).round();
    if a > PI {
        a -= TAU;
    }
    let q = (a / FRAC_PI_2).round();
    let r = a - q * FRAC_PI_2;
    let (s, c) = (sin_small(r), cos_small(r));
    match (q as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

fn sin_small(x: f64) -> f64 {
    let x2 = x * x;
    // Taylor to x^15: within 1e-16 for |x| <= π/4
    let mut t = 1.0 / 1_307_674_368_000.0;
    for k in [
        6_227_020_800.0,
        39_916_800.0,
        362_880.0,
        5_040.0,
        120.0,
        6.0,
    ] {
        t = 1.0 / k - x2 * t;
    }
    x * (1.0 - x2 * t)
}

fn cos_small(x: f64) -> f64 {
    let x2 = x * x;
    let mut t = 1.0 / 20_922_789_888_000.0;
    for k in [
        87_178_291_200.0,
        479_001_600.0,
        3_628_800.0,
        40_320.0,
        720.0,
        24.0,
        2.0,
    ] {
        t = 1.0 / k - x2 * t;
    }
    1.0 - x2 * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_library() {
        let mut x = -20.0;
        while x < 20.0 {
            let (s, c) = sin_cos(x);
            assert!((s - x.sin()).abs() < 1e-14, "sin {x}");
            assert!((c - x.cos()).abs() < 1e-14, "cos {x}");
            x += 0.0137;
        }
    }
}
