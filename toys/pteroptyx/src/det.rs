//! Arithmetic every phone does to the last bit alike. The river runs on each phone at once and must stay
//! the same on all of them (`sim.rs`), but `sin`, `cos`, `atan2` and `exp` come from each platform's own
//! maths library, which may round the last bit differently on an iPhone, an Android phone and a browser;
//! the fireflies' clocks would then part, a hair at first and then a flash. So whatever the river's
//! state passes through is made of + − × ÷, `floor` and `sqrt` alone, which IEEE 754 rounds the same
//! everywhere (Rust never fuses a multiply and an add by itself). Drawing and sound may use the library's.

use std::f32::consts::TAU;

/// sin(2πx), to about 4e-6, for any finite x.
pub fn sin_tau(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    // into -0.5..0.5 of a turn, then folded into the quarter turn either side of 0
    let mut u = x - (x + 0.5).floor();
    if u > 0.25 {
        u = 0.5 - u;
    } else if u < -0.25 {
        u = -0.5 - u;
    }
    let a = u * TAU;
    let a2 = a * a;
    // Taylor to the ninth power: |a| ≤ π/2 leaves an error under 4e-6
    a * (1.0
        + a2 * (-1.0 / 6.0 + a2 * (1.0 / 120.0 + a2 * (-1.0 / 5040.0 + a2 * (1.0 / 362_880.0)))))
}

/// cos(2πx).
pub fn cos_tau(x: f32) -> f32 {
    sin_tau(x + 0.25)
}

/// The angle of (x, y) in turns, 0..1 (atan2 / 2π, wrapped), to about 2e-6 of a turn.
pub fn turns(y: f32, x: f32) -> f32 {
    if !(x.is_finite() && y.is_finite()) || (x == 0.0 && y == 0.0) {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let (lo, hi) = if ax > ay { (ay, ax) } else { (ax, ay) };
    let a = lo / hi;
    let s = a * a;
    // atan on 0..1 (a minimax polynomial, error about 1e-5 rad)
    let mut r =
        ((((0.020_835_1 * s - 0.085_133) * s + 0.180_141) * s - 0.330_299_5) * s + 0.999_866) * a;
    if ay > ax {
        r = std::f32::consts::FRAC_PI_2 - r;
    }
    if x < 0.0 {
        r = std::f32::consts::PI - r;
    }
    if y < 0.0 {
        r = -r;
    }
    let t = r / TAU;
    let w = t - t.floor();
    if w < 1.0 {
        w
    } else {
        0.0
    }
}

/// e^x for x in -8..0 (the far bank's easing), to about 1e-5 relative.
pub fn exp_neg(x: f32) -> f32 {
    if !x.is_finite() || x <= -8.0 {
        return 0.0;
    }
    let x = x.min(0.0);
    // e^x = (e^(x/32))^32: x/32 is small enough for seven Taylor terms
    let y = x / 32.0;
    let mut e = 1.0
        + y * (1.0
            + y * (0.5 + y * (1.0 / 6.0 + y * (1.0 / 24.0 + y * (1.0 / 120.0 + y / 720.0)))));
    for _ in 0..5 {
        e *= e;
    }
    e
}

/// The distance from the origin to (x, y).
pub fn len(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_keep_close_to_the_library() {
        for i in -2000i32..2000 {
            let x = i as f32 / 997.0;
            assert!((sin_tau(x) - (TAU * x).sin()).abs() < 1e-5, "sin {x}");
            assert!((cos_tau(x) - (TAU * x).cos()).abs() < 1e-5, "cos {x}");
            let (y, z) = ((x * 3.1).sin(), (x * 1.7).cos());
            let lib = (y.atan2(z) / TAU).rem_euclid(1.0);
            let d = (turns(y, z) - lib).abs();
            assert!(d < 1e-5 || d > 1.0 - 1e-5, "turns {y} {z}");
            let e = -(i.abs() as f32) / 300.0;
            assert!((exp_neg(e) - e.exp()).abs() < 1e-5 * e.exp(), "exp {e}");
        }
    }

    #[test]
    fn nothing_odd_comes_out() {
        for x in [f32::NAN, f32::INFINITY, -f32::INFINITY, 1e30, -1e30] {
            assert!(sin_tau(x).is_finite());
            assert!(turns(x, 1.0).is_finite() && turns(1.0, x).is_finite());
            assert!(exp_neg(x).is_finite());
        }
        assert_eq!(turns(0.0, 0.0), 0.0);
    }
}
