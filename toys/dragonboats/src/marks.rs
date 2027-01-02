//! Each phone's own dye and sign, so a player finds their own paddler on the big screen from across the
//! room: the room's paddlers wear coats and headscarves of the phone's dye and carry a back flag (the
//! pennants a Peking stage general wears on his back) with the phone's sign cut through it. The phone
//! shows the same flag, large. Eight dyes and six signs: no two phones in a room of fifteen share both.

use crate::hide::{Shape, Shapes};
use std::f32::consts::{PI, TAU};

/// How many marks there are to give (one a phone: the screen and up to fifteen phones).
pub const MARKS: usize = 15;

/// The dyes, as light through oiled hide: none is the boats' red or green, nor the village's blue.
const DYES: [[f32; 3]; 8] = [
    [0.99, 0.82, 0.2],
    [0.35, 0.72, 0.98],
    [0.95, 0.4, 0.75],
    [1.0, 0.56, 0.16],
    [0.68, 0.5, 0.95],
    [0.99, 0.97, 0.9],
    [0.7, 0.93, 0.3],
    [0.25, 0.85, 0.78],
];

/// A mark's dye.
pub fn dye(mark: u8) -> [f32; 3] {
    DYES[mark as usize % DYES.len()]
}

/// A mark's sign (0..6).
pub fn sign(mark: u8) -> usize {
    mark as usize % 6
}

/// The six back flags, each with its sign cut through.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flags {
    pub flag: [Shape; 6],
}

fn ring(c: [f32; 2], r: [f32; 2], n: usize, from: f32, to: f32) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|k| {
            let a = from + (to - from) * k as f32 / n as f32;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// A sign's outline, centred on `c`, about `r` across (m).
fn sign_shape(k: usize, c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let at = |p: [f32; 2]| [c[0] + p[0] * r, c[1] + p[1] * r];
    match k {
        // a disc
        0 => ring(c, [r, r], 14, 0.0, TAU),
        // a diamond
        1 => [[0.0, -1.1], [0.85, 0.0], [0.0, 1.1], [-0.85, 0.0]]
            .iter()
            .map(|p| at(*p))
            .collect(),
        // a triangle, point up
        2 => [[-1.0, -0.8], [1.0, -0.8], [0.0, 1.05]]
            .iter()
            .map(|p| at(*p))
            .collect(),
        // a five-pointed star
        3 => (0..10)
            .map(|i| {
                let a = PI / 2.0 + i as f32 * PI / 5.0;
                let l = if i % 2 == 0 { 1.15 } else { 0.48 };
                at([l * a.cos(), l * a.sin()])
            })
            .collect(),
        // a crescent, opening to the right
        4 => {
            let mut p = ring([0.0, 0.0], [1.0, 1.0], 12, 0.35 * PI, 1.65 * PI);
            p.extend(ring([0.45, 0.0], [0.72, 0.8], 10, 1.45 * PI, 0.55 * PI));
            p.iter().map(|q| at(*q)).collect()
        }
        // a cross
        _ => [
            [-0.3, -1.0],
            [0.3, -1.0],
            [0.3, -0.3],
            [1.0, -0.3],
            [1.0, 0.3],
            [0.3, 0.3],
            [0.3, 1.0],
            [-0.3, 1.0],
            [-0.3, 0.3],
            [-1.0, 0.3],
            [-1.0, -0.3],
            [-0.3, -0.3],
        ]
        .iter()
        .map(|p| at(*p))
        .collect(),
    }
}

/// A back flag: its staff from the wearer's back (0, 0) up 1.25 m, a square banner trailing toward the
/// stern (-x) from its top, swallow-tailed, the sign cut through it (by a keyhole, as `figures` cuts holes).
fn flag(k: usize) -> Vec<[f32; 2]> {
    let outer = vec![
        [0.025, 0.0],
        [0.025, 1.3],
        [-0.025, 1.3],
        [-0.025, 1.25],
        [-0.62, 1.25],
        [-0.5, 1.02],
        [-0.62, 0.78],
        [-0.025, 0.78],
        [-0.025, 0.0],
    ];
    let hole = sign_shape(k, [-0.3, 1.015], 0.15);
    crate::figures::with_hole(&outer, &hole)
}

impl Flags {
    pub fn cut(s: &mut Shapes) -> Flags {
        let mut f = Flags::default();
        for (k, shape) in f.flag.iter_mut().enumerate() {
            *shape = s.add(&flag(k));
        }
        f
    }
    /// The flag for a mark.
    pub fn of(&self, mark: u8) -> Shape {
        self.flag[sign(mark)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fifteen_marks_never_repeat() {
        let all: Vec<(usize, usize)> = (0..MARKS as u8)
            .map(|m| (m as usize % DYES.len(), sign(m)))
            .collect();
        for (i, a) in all.iter().enumerate() {
            assert!(!all[i + 1..].contains(a));
        }
    }
}
