//! The label's lettering: block capitals and figures as a sign-writer of the labels' period cut them for a
//! brand line, each stroke a fat round-ended bar with its corners struck off (chamfered), drawn as plates
//! draw everything (`plate.rs`): a drop shadow in one ink, a black key line round the whole word, the
//! letters' fill, and an inline of paper down each stroke (the "inline" of display type). The seven has a
//! bar across its stem and a figure can be underlined, so a number read upside down across the table is never
//! another (a seven upside down was an L).
//!
//! A glyph is polylines on a grid four units wide (five for M and W) and six tall, y up.

use crate::plate::{Ink, On, Plates};

type Glyph = &'static [&'static [(f32, f32)]];

const O: &[(f32, f32)] = &[
    (1.0, 0.0),
    (0.0, 1.0),
    (0.0, 5.0),
    (1.0, 6.0),
    (3.0, 6.0),
    (4.0, 5.0),
    (4.0, 1.0),
    (3.0, 0.0),
    (1.0, 0.0),
];
const P: &[(f32, f32)] = &[
    (0.0, 0.0),
    (0.0, 6.0),
    (3.0, 6.0),
    (4.0, 5.0),
    (4.0, 3.8),
    (3.0, 2.8),
    (0.0, 2.8),
];

/// The alphabet: each character, its strokes and its width in units.
#[rustfmt::skip] // a table, laid out as one
const GLYPHS: &[(char, Glyph, f32)] = &[
    ('A', &[
                &[
                    (0.0, 0.0),
                    (0.0, 4.5),
                    (1.5, 6.0),
                    (2.5, 6.0),
                    (4.0, 4.5),
                    (4.0, 0.0),
                ],
                &[(0.0, 2.8), (4.0, 2.8)],
            ],
            4.0),
    ('B', &[
                &[
                    (0.0, 0.0),
                    (0.0, 6.0),
                    (3.0, 6.0),
                    (4.0, 5.0),
                    (4.0, 4.0),
                    (3.0, 3.1),
                    (0.0, 3.1),
                ],
                &[(3.0, 3.1), (4.0, 2.1), (4.0, 1.0), (3.0, 0.0), (0.0, 0.0)],
            ],
            4.0),
    ('C', &[&[
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
            ]],
            4.0),
    ('D', &[&[
                (0.0, 0.0),
                (0.0, 6.0),
                (2.5, 6.0),
                (4.0, 4.5),
                (4.0, 1.5),
                (2.5, 0.0),
                (0.0, 0.0),
            ]],
            4.0),
    ('E', &[
                &[(4.0, 6.0), (0.0, 6.0), (0.0, 0.0), (4.0, 0.0)],
                &[(0.0, 3.0), (3.0, 3.0)],
            ],
            4.0),
    ('F', &[
                &[(4.0, 6.0), (0.0, 6.0), (0.0, 0.0)],
                &[(0.0, 3.0), (3.0, 3.0)],
            ],
            4.0),
    ('G', &[&[
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 2.7),
                (2.2, 2.7),
            ]],
            4.0),
    ('H', &[
                &[(0.0, 0.0), (0.0, 6.0)],
                &[(4.0, 0.0), (4.0, 6.0)],
                &[(0.0, 3.0), (4.0, 3.0)],
            ],
            4.0),
    ('I', &[&[(0.0, 0.0), (0.0, 6.0)]], 0.0),
    ('J', &[&[
                (4.0, 6.0),
                (4.0, 1.0),
                (3.0, 0.0),
                (1.0, 0.0),
                (0.0, 1.0),
                (0.0, 2.0),
            ]],
            4.0),
    ('K', &[
                &[(0.0, 0.0), (0.0, 6.0)],
                &[(4.0, 6.0), (0.0, 2.4)],
                &[(1.4, 3.6), (4.0, 0.0)],
            ],
            4.0),
    ('L', &[&[(0.0, 6.0), (0.0, 0.0), (4.0, 0.0)]], 4.0),
    ('M', &[&[(0.0, 0.0), (0.0, 6.0), (2.5, 2.6), (5.0, 6.0), (5.0, 0.0)]],
            5.0),
    ('N', &[&[(0.0, 0.0), (0.0, 6.0), (4.0, 0.0), (4.0, 6.0)]], 4.0),
    ('O', &[O], 4.0),
    ('0', &[O], 4.0),
    ('P', &[P], 4.0),
    ('Q', &[O, &[(2.4, 1.6), (4.3, -0.5)]], 4.0),
    ('R', &[P, &[(2.0, 2.8), (4.0, 0.0)]], 4.0),
    ('S', &[&[
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 4.0),
                (1.0, 3.0),
                (3.0, 3.0),
                (4.0, 2.0),
                (4.0, 1.0),
                (3.0, 0.0),
                (1.0, 0.0),
                (0.0, 1.0),
            ]],
            4.0),
    ('T', &[&[(0.0, 6.0), (4.0, 6.0)], &[(2.0, 6.0), (2.0, 0.0)]], 4.0),
    ('U', &[&[
                (0.0, 6.0),
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 6.0),
            ]],
            4.0),
    ('V', &[&[(0.0, 6.0), (2.0, 0.0), (4.0, 6.0)]], 4.0),
    ('W', &[&[(0.0, 6.0), (1.2, 0.0), (2.5, 4.0), (3.8, 0.0), (5.0, 6.0)]],
            5.0),
    ('X', &[&[(0.0, 6.0), (4.0, 0.0)], &[(0.0, 0.0), (4.0, 6.0)]], 4.0),
    ('Y', &[
                &[(0.0, 6.0), (2.0, 3.0), (4.0, 6.0)],
                &[(2.0, 3.0), (2.0, 0.0)],
            ],
            4.0),
    ('Z', &[&[(0.0, 6.0), (4.0, 6.0), (0.0, 0.0), (4.0, 0.0)]], 4.0),
    ('1', &[
                &[(0.6, 4.6), (2.0, 6.0), (2.0, 0.0)],
                &[(0.4, 0.0), (3.6, 0.0)],
            ],
            4.0),
    ('2', &[&[
                (0.0, 5.0),
                (1.0, 6.0),
                (3.0, 6.0),
                (4.0, 5.0),
                (4.0, 3.9),
                (0.0, 0.0),
                (4.0, 0.0),
            ]],
            4.0),
    ('3', &[
                &[
                    (0.0, 5.0),
                    (1.0, 6.0),
                    (3.0, 6.0),
                    (4.0, 5.0),
                    (4.0, 4.0),
                    (3.0, 3.1),
                    (1.4, 3.1),
                ],
                &[
                    (3.0, 3.1),
                    (4.0, 2.1),
                    (4.0, 1.0),
                    (3.0, 0.0),
                    (1.0, 0.0),
                    (0.0, 1.0),
                ],
            ],
            4.0),
    ('4', &[&[(3.0, 0.0), (3.0, 6.0), (0.0, 2.0), (4.2, 2.0)]], 4.0),
    ('5', &[&[
                (4.0, 6.0),
                (0.4, 6.0),
                (0.0, 3.4),
                (3.0, 3.4),
                (4.0, 2.4),
                (4.0, 1.0),
                (3.0, 0.0),
                (1.0, 0.0),
                (0.0, 1.0),
            ]],
            4.0),
    ('6', &[&[
                (3.8, 5.3),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 2.4),
                (3.0, 3.4),
                (0.0, 3.4),
            ]],
            4.0),
    ('7', &[
                &[(0.0, 6.0), (4.0, 6.0), (1.4, 0.0)],
                &[(1.0, 3.0), (3.8, 3.0)],
            ],
            4.0),
    ('8', &[&[
                (1.0, 3.1),
                (0.0, 4.0),
                (0.0, 5.0),
                (1.0, 6.0),
                (3.0, 6.0),
                (4.0, 5.0),
                (4.0, 4.0),
                (3.0, 3.1),
                (1.0, 3.1),
                (0.0, 2.1),
                (0.0, 1.0),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 2.1),
                (3.0, 3.1),
            ]],
            4.0),
    ('9', &[&[
                (0.2, 0.7),
                (1.0, 0.0),
                (3.0, 0.0),
                (4.0, 1.0),
                (4.0, 5.0),
                (3.0, 6.0),
                (1.0, 6.0),
                (0.0, 5.0),
                (0.0, 3.6),
                (1.0, 2.6),
                (4.0, 2.6),
            ]],
            4.0),
];

/// The glyph of `c` and its width in units (None: a space).
fn glyph(c: char) -> Option<(Glyph, f32)> {
    GLYPHS.iter().find(|g| g.0 == c).map(|g| (g.1, g.2))
}

/// A stroke's radius, in units.
const STROKE: f64 = 0.62;
/// The space between letters, and a word space, in units.
const GAP: f64 = 1.7;
const SPACE: f64 = 2.6;

/// How a word is printed.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub fill: Ink,
    /// The drop shadow's ink and its offset (in units, the reader's right and down), if any.
    pub shadow: Option<(Ink, f64)>,
    /// A black key line round the letters.
    pub key: bool,
    /// An inline of paper down each stroke.
    pub inline: bool,
}

/// The width of `s` set `h` tall (its own units: points, as `at` takes them).
pub fn width(s: &str, h: f64) -> f64 {
    let u = h / 6.0;
    let mut w = 0.0;
    let mut first = true;
    for c in s.chars() {
        match glyph(c) {
            Some((_, gw)) => {
                if !first {
                    w += GAP;
                }
                w += gw as f64;
                first = false;
            }
            None => {
                w += SPACE;
            }
        }
    }
    (w + STROKE * 2.0) * u
}

/// Sets `s` from `origin` (its left and its baseline, in the reader's frame), `h` tall, through `at`, the map
/// from the reader's frame to the screen.
pub fn set(
    pl: &mut Plates,
    at: &dyn Fn(f64, f64) -> [f64; 2],
    origin: [f64; 2],
    h: f64,
    s: &str,
    face: Face,
) {
    let u = h / 6.0;
    let r = STROKE * u;
    let mut strokes: [([f64; 2], [f64; 2]); 96] = [([0.0; 2], [0.0; 2]); 96];
    let mut n = 0;
    let mut x = origin[0] + r;
    let mut first = true;
    for c in s.chars() {
        let Some((g, gw)) = glyph(c) else {
            x += SPACE * u;
            continue;
        };
        if !first {
            x += GAP * u;
        }
        first = false;
        for line in g.iter() {
            for seg in line.windows(2) {
                if n < strokes.len() {
                    let a = [x + seg[0].0 as f64 * u, origin[1] + seg[0].1 as f64 * u];
                    let b = [x + seg[1].0 as f64 * u, origin[1] + seg[1].1 as f64 * u];
                    strokes[n] = (a, b);
                    n += 1;
                }
            }
        }
        x += gw as f64 * u;
    }
    let strokes = &strokes[..n];
    let draw = |pl: &mut Plates, off: [f64; 2], rad: f64, on: On, ink: Ink| {
        for &(a, b) in strokes {
            pl.line(
                at(a[0] + off[0], a[1] + off[1]),
                at(b[0] + off[0], b[1] + off[1]),
                rad,
                on,
                ink,
            );
        }
    };
    let key = (u * 0.32).max(0.7);
    if let Some((ink, d)) = face.shadow {
        let o = [d * u, -d * u];
        if face.key {
            draw(pl, o, r + key, On::Key, Ink::k(1.0));
        }
        draw(pl, o, r, On::All, ink);
    }
    if face.key {
        draw(pl, [0.0, 0.0], r + key, On::Key, Ink::k(1.0));
    }
    draw(pl, [0.0, 0.0], r, On::All, face.fill);
    if face.inline {
        draw(pl, [0.0, 0.0], (r * 0.22).max(0.45), On::All, Ink::PAPER);
    }
}

/// A five-pointed star `r` across its points, at `c` on the screen, turned by `turn`.
pub fn star(pl: &mut Plates, c: [f64; 2], r: f64, turn: f64, ink: Ink) {
    for k in 0..5 {
        let a = k as f64 * std::f64::consts::TAU / 5.0 - std::f64::consts::FRAC_PI_2 + turn;
        let tip = [c[0] + a.cos() * r, c[1] + a.sin() * r];
        pl.tri(tip, c, r * 0.38, On::All, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_and_figure_of_the_labels_has_a_glyph() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars() {
            assert!(glyph(c).is_some(), "{c}");
        }
        assert!(glyph(' ').is_none());
    }

    #[test]
    fn a_word_is_as_wide_as_its_letters() {
        assert!(width("QUEEN BRAND", 12.0) > width("QUEEN", 12.0));
        assert!((width("I", 6.0) - STROKE * 2.0).abs() < 1e-9);
    }

    #[test]
    fn seven_turned_over_is_not_an_l() {
        // the seven has its bar across the stem; an L has none
        let (seven, _) = glyph('7').unwrap();
        let (l, _) = glyph('L').unwrap();
        assert_eq!(seven.len(), 2);
        assert_eq!(l.len(), 1);
    }
}
