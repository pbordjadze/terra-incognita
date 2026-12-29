//! How each fish moves, from moment to moment: the groupers hanging in the current, gathering on a female
//! and going up after her, and a shark at ease along its lane (`pass.rs` decides who does what).

use crate::pass::{dx, Grouper, Shark};

/// A grouper hanging over the reef: head to the current, easing toward its place, which wanders.
pub fn hover(g: &Grouper, u: f64, t: f64) -> ([f64; 2], f64) {
    let s = g.seed as f64;
    let hx = g.home[0] + 0.8 * (t * 0.05 + s).sin();
    let hy = g.home[1] + 0.3 * (t * 0.11 + s * 1.7).sin();
    let to = [dx(g.p[0], hx), hy - g.p[1]];
    let face = if u.abs() > 0.08 {
        -u.signum()
    } else if (t * 0.07 + s).sin() > 0.0 {
        1.0
    } else {
        -1.0
    };
    ([to[0] * 0.5 - 0.15 * u, to[1] * 0.8], face)
}

/// Gathering on the female: the males circle close, nosing in, as she hangs a little above them.
pub fn court(g: &Grouper, f: &Grouper, is_her: bool, t: f64) -> ([f64; 2], f64) {
    if is_her {
        return ([0.0, 0.25 - 0.4 * g.v[1]], g.face);
    }
    let a = t * 2.2 + g.seed as f64 * 0.37;
    let want = [f.p[0] + 0.55 * a.cos(), f.p[1] - 0.25 + 0.4 * a.sin()];
    let to = [dx(g.p[0], want[0]), want[1] - g.p[1]];
    let face = if to[0].abs() > 0.05 {
        to[0].signum()
    } else {
        g.face
    };
    ([to[0] * 6.0, to[1] * 6.0], face)
}

/// Going up: she leads, the males after her in a tightening spiral.
pub fn rise(g: &Grouper, f: &Grouper, is_her: bool) -> ([f64; 2], f64) {
    if is_her {
        return ([0.0, 9.0], g.face);
    }
    let to = [dx(g.p[0], f.p[0]), f.p[1] - 0.3 - g.p[1]];
    let face = if to[0].abs() > 0.05 {
        to[0].signum()
    } else {
        g.face
    };
    ([to[0] * 9.0, 6.0 + to[1] * 4.0], face)
}

/// A shark at ease: along its lane, weaving a little.
pub fn cruise(s: &Shark, t: f64) -> [f64; 2] {
    let want_v = [s.dir * 0.95, 0.25 * (t * 0.4 + s.seed as f64).sin()];
    let back = (s.lane - s.p[1]) * 0.3;
    [
        (want_v[0] - s.v[0]) * 1.2,
        (want_v[1] - s.v[1]) * 1.0 + back,
    ]
}
