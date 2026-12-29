//! The few characters cut into the page, as the 1815 book's steps carry their numbers and words beside the
//! figures: the kuchi shōga a drummer sings (ドン for the head's centre, カ for the rim) and the numbers of
//! the steps (一 to 八), each a handful of brush strokes in a unit box (x right, y up), cut by the knife.

use crate::print::{Block, Cut};

type Stroke = &'static [[f64; 2]];

const KA: &[Stroke] = &[
    &[[0.1, 0.7], [0.84, 0.7], [0.8, 0.12], [0.62, 0.2]],
    &[[0.5, 0.97], [0.44, 0.5], [0.16, 0.04]],
];
const DO: &[Stroke] = &[
    &[[0.34, 0.97], [0.34, 0.03]],
    &[[0.37, 0.62], [0.72, 0.42]],
    &[[0.7, 0.97], [0.78, 0.82]],
    &[[0.86, 1.0], [0.94, 0.86]],
];
const N: &[Stroke] = &[
    &[[0.16, 0.84], [0.32, 0.7]],
    &[[0.12, 0.1], [0.48, 0.28], [0.9, 0.8]],
];
const NUMBERS: [&[Stroke]; 8] = [
    &[&[[0.08, 0.5], [0.92, 0.52]]],
    &[&[[0.2, 0.74], [0.8, 0.75]], &[[0.06, 0.24], [0.94, 0.26]]],
    &[
        &[[0.18, 0.86], [0.82, 0.87]],
        &[[0.26, 0.52], [0.74, 0.53]],
        &[[0.06, 0.12], [0.94, 0.14]],
    ],
    &[
        &[[0.1, 0.1], [0.1, 0.86], [0.9, 0.86], [0.9, 0.1]],
        &[[0.1, 0.12], [0.9, 0.12]],
        &[[0.4, 0.86], [0.36, 0.42], [0.24, 0.34]],
        &[[0.6, 0.86], [0.6, 0.46], [0.76, 0.46]],
    ],
    &[
        &[[0.14, 0.88], [0.86, 0.89]],
        &[[0.46, 0.88], [0.36, 0.12]],
        &[[0.2, 0.52], [0.74, 0.53], [0.7, 0.12]],
        &[[0.04, 0.1], [0.96, 0.12]],
    ],
    &[
        &[[0.48, 0.99], [0.54, 0.84]],
        &[[0.08, 0.7], [0.92, 0.71]],
        &[[0.36, 0.5], [0.12, 0.08]],
        &[[0.62, 0.5], [0.88, 0.1]],
    ],
    &[
        &[[0.06, 0.58], [0.94, 0.7]],
        &[[0.38, 0.96], [0.38, 0.22], [0.58, 0.08], [0.92, 0.12]],
    ],
    &[&[[0.42, 0.86], [0.1, 0.08]], &[[0.58, 0.86], [0.92, 0.08]]],
];

/// A word of kuchi shōga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Don,
    Ka,
}

fn glyph(
    c: &mut Cut,
    b: Block,
    strokes: &[Stroke],
    at: [f64; 2],
    size: f64,
    weight: f64,
    ink: f32,
) {
    let p = |q: [f64; 2]| [at[0] + (q[0] - 0.5) * size, at[1] + (q[1] - 0.5) * size];
    for s in strokes {
        for w in s.windows(2) {
            c.line(b, p(w[0]), p(w[1]), weight, ink);
        }
    }
}

/// A word written down the page (as the book's are), its first character at the top, centred at `at`.
pub fn word(c: &mut Cut, b: Block, w: Word, at: [f64; 2], size: f64, ink: f32) {
    let weight = (size * 0.13).max(0.8);
    match w {
        Word::Ka => glyph(c, b, KA, at, size, weight, ink),
        Word::Don => {
            glyph(c, b, DO, [at[0], at[1] + size * 0.55], size, weight, ink);
            glyph(c, b, N, [at[0], at[1] - size * 0.55], size, weight, ink);
        }
    }
}

/// The step's number, 1 to 8.
pub fn number(c: &mut Cut, b: Block, n: usize, at: [f64; 2], size: f64, ink: f32) {
    if let Some(s) = NUMBERS.get(n.wrapping_sub(1)) {
        glyph(c, b, s, at, size, (size * 0.12).max(0.7), ink);
    }
}
