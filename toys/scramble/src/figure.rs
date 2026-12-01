//! A walker as a plotted figure: a contour drawing of a person seen from the side, as the Computer
//! Technique Group drew their running man, and its stride as theirs was made: one contour turned into
//! another point by point (their "Running Cola is Africa", 1968, turned a running man into a bottle and
//! the bottle into Africa). Two contours here, legs apart and legs passing, with the same number of
//! points, and every frame a figure is the blend of the two its stride has reached. Drawn, not measured.

use crate::site::V2;

/// Points of the contour, round from the neck's front (x forward, y up, the figure's height 1).
pub const N: usize = 19;
const APART: [V2; N] = [
    [0.03, 0.86],
    [0.07, 0.76],
    [0.14, 0.57],
    [0.07, 0.56],
    [0.06, 0.49],
    [0.13, 0.27],
    [0.21, 0.03],
    [0.15, 0.0],
    [0.08, 0.25],
    [0.0, 0.43],
    [-0.08, 0.24],
    [-0.13, 0.0],
    [-0.19, 0.05],
    [-0.12, 0.27],
    [-0.07, 0.50],
    [-0.05, 0.58],
    [-0.13, 0.61],
    [-0.06, 0.78],
    [-0.02, 0.86],
];
const PASSING: [V2; N] = [
    [0.03, 0.86],
    [0.07, 0.76],
    [0.06, 0.57],
    [0.05, 0.56],
    [0.05, 0.49],
    [0.06, 0.27],
    [0.11, 0.02],
    [0.04, 0.0],
    [0.02, 0.25],
    [0.0, 0.43],
    [-0.01, 0.24],
    [-0.02, 0.03],
    [-0.06, 0.05],
    [-0.06, 0.27],
    [-0.07, 0.50],
    [-0.05, 0.58],
    [-0.05, 0.59],
    [-0.06, 0.78],
    [-0.02, 0.86],
];
/// The head: its centre and radius.
pub const HEAD: (V2, f32) = ([0.01, 0.925], 0.062);
/// The paper laid under the contour so a nearer figure hides the farther: capsules (a, b, r).
pub const BODY: [(V2, V2, f32); 2] = [
    ([0.0, 0.5], [0.0, 0.79], 0.07),
    ([0.0, 0.1], [0.0, 0.46], 0.07),
];

/// The contour at a stride's phase (0..1, two steps), a standing figure at `moving` 0.
pub fn contour(gait: f32, moving: f32) -> [V2; N] {
    let k = (gait * std::f32::consts::TAU).sin().abs() * moving.clamp(0.0, 1.0);
    let mut out = [[0.0; 2]; N];
    for i in 0..N {
        out[i] = [
            PASSING[i][0] + (APART[i][0] - PASSING[i][0]) * k,
            PASSING[i][1] + (APART[i][1] - PASSING[i][1]) * k,
        ];
    }
    out
}

/// A contour placed on the screen: its feet at `foot` (points), `h` points tall, facing right or left.
pub fn place(pts: &[V2; N], foot: V2, h: f32, facing: f32) -> [V2; N] {
    let mut out = [[0.0; 2]; N];
    for i in 0..N {
        out[i] = [foot[0] + pts[i][0] * h * facing, foot[1] - pts[i][1] * h];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_standing_figure_is_the_passing_one() {
        assert_eq!(contour(0.25, 0.0), PASSING);
        let c = contour(0.25, 1.0);
        assert!((c[6][0] - APART[6][0]).abs() < 1e-5);
    }
}
