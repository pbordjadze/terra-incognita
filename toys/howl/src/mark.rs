//! A player's mark: a thick round daub of their wolf's pigment with its number scraped through it to the
//! ground, the way the film cuts lines into its wax. The same mark stands over the wolf on the big screen
//! and on that player's phone, so a player finds their own from across the room.

use crate::scene::{dab, mix3, stroke};
use crate::wax::Strokes;

/// The figures 0..9 as the handle of a brush scrapes them: polylines in a box 0.6 wide and 1 tall.
const FIGURES: [&[[f32; 2]]; 10] = [
    &[
        [0.30, 0.0],
        [0.55, 0.18],
        [0.57, 0.80],
        [0.30, 1.0],
        [0.04, 0.80],
        [0.05, 0.20],
        [0.30, 0.0],
    ],
    &[[0.12, 0.22], [0.36, 0.0], [0.36, 1.0]],
    &[
        [0.05, 0.22],
        [0.30, 0.0],
        [0.56, 0.20],
        [0.50, 0.45],
        [0.04, 1.0],
        [0.60, 1.0],
    ],
    &[
        [0.05, 0.12],
        [0.32, 0.0],
        [0.56, 0.20],
        [0.30, 0.47],
        [0.58, 0.72],
        [0.32, 1.0],
        [0.03, 0.88],
    ],
    &[[0.46, 1.0], [0.46, 0.0], [0.02, 0.68], [0.60, 0.68]],
    &[
        [0.56, 0.0],
        [0.10, 0.0],
        [0.06, 0.45],
        [0.34, 0.38],
        [0.58, 0.62],
        [0.40, 0.98],
        [0.04, 0.90],
    ],
    &[
        [0.50, 0.04],
        [0.20, 0.30],
        [0.05, 0.70],
        [0.30, 1.0],
        [0.56, 0.76],
        [0.32, 0.50],
        [0.06, 0.68],
    ],
    &[[0.02, 0.0], [0.60, 0.0], [0.24, 1.0]],
    &[
        [0.30, 0.47],
        [0.08, 0.24],
        [0.30, 0.0],
        [0.52, 0.24],
        [0.30, 0.47],
        [0.04, 0.74],
        [0.30, 1.0],
        [0.56, 0.74],
        [0.30, 0.47],
    ],
    &[
        [0.54, 0.32],
        [0.30, 0.50],
        [0.06, 0.30],
        [0.30, 0.0],
        [0.55, 0.26],
        [0.50, 0.66],
        [0.20, 1.0],
    ],
];

/// The mark of wolf `number` centred on `at`, `r` across its daub (px), in `pigment`.
pub fn mark(
    s: &mut Strokes,
    at: [f32; 2],
    r: f32,
    pigment: [f32; 3],
    number: u8,
    alpha: f32,
    seed: f32,
) {
    if number == 0 || alpha <= 0.02 || !(at[0].is_finite() && at[1].is_finite()) {
        return;
    }
    // the daub: three short loaded strokes over each other, its edge piled
    let dark = mix3(pigment, [0.0; 3], 0.18);
    for (i, (dx, dy)) in [(-0.35, 0.10), (0.30, -0.12), (0.0, 0.25)]
        .iter()
        .enumerate()
    {
        dab(
            &mut s.paint,
            [at[0] + dx * r, at[1] + dy * r],
            [at[0] - dx * r, at[1] - dy * r * 0.5],
            r * 0.72,
            if i == 2 { pigment } else { dark },
            1.3 * alpha,
            seed + i as f32 * 0.37,
            0.35,
            0.8,
        );
    }
    // the number scraped through it, one figure or two side by side
    let digits: Vec<usize> = if number >= 10 {
        vec![(number / 10) as usize % 10, (number % 10) as usize]
    } else {
        vec![number as usize]
    };
    let tall = r * if digits.len() == 2 { 0.95 } else { 1.05 };
    let gap = tall * 0.12;
    let wide = digits.len() as f32 * 0.6 * tall + (digits.len() as f32 - 1.0) * gap;
    let mut x0 = at[0] - wide * 0.5;
    for d in digits {
        let pts = FIGURES[d];
        for (j, w) in pts.windows(2).enumerate() {
            let p = |q: [f32; 2]| [x0 + q[0] * tall, at[1] - 0.5 * tall + q[1] * tall];
            stroke(
                &mut s.scrape,
                p(w[0]),
                p(w[1]),
                (tall * 0.085).max(1.0),
                [-1.0; 3],
                alpha,
                seed + 3.0 + j as f32 * 0.1,
                0.2,
            );
        }
        x0 += 0.6 * tall + gap;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_number_is_scraped() {
        for n in 1..=15u8 {
            let mut s = super::Strokes::new();
            super::mark(&mut s, [100.0, 100.0], 30.0, [1.0, 0.5, 0.2], n, 1.0, 1.0);
            assert_eq!(s.paint.len(), 3);
            assert!(s.scrape.len() >= 2, "{n}");
        }
    }
}
