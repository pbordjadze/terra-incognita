//! The chart's lettering: what a found bottle's track is labelled with ("30 days", "1,480 km", "ashore"), in
//! the same pen as the marks, as a navigator letters a chart by hand. Each letter is a few strokes in a box a
//! unit high (y down, the baseline at 1, the small letters from 0.45), laid on as curves (`curve.rs`) and
//! written one stroke after another.

use crate::curve;
use toy_kit::paint::Painter;

type Strokes = &'static [&'static [(f32, f32)]];

const BOWL: &[(f32, f32)] = &[
    (0.72, 0.56),
    (0.45, 0.45),
    (0.17, 0.62),
    (0.18, 0.92),
    (0.45, 1.0),
    (0.72, 0.82),
];

/// Each letter: its strokes and its width.
const LETTERS: &[(char, Strokes, f32)] = &[
    (
        '0',
        &[&[
            (0.5, 0.0),
            (0.18, 0.2),
            (0.12, 0.6),
            (0.3, 0.97),
            (0.62, 0.97),
            (0.84, 0.6),
            (0.78, 0.2),
            (0.5, 0.0),
            (0.4, 0.04),
        ]],
        0.9,
    ),
    ('1', &[&[(0.15, 0.22), (0.42, 0.0), (0.42, 1.0)]], 0.6),
    (
        '2',
        &[&[
            (0.12, 0.25),
            (0.32, 0.03),
            (0.64, 0.03),
            (0.82, 0.25),
            (0.72, 0.52),
            (0.1, 1.0),
            (0.88, 0.98),
        ]],
        0.9,
    ),
    (
        '3',
        &[&[
            (0.14, 0.12),
            (0.45, 0.0),
            (0.78, 0.15),
            (0.74, 0.38),
            (0.42, 0.49),
            (0.8, 0.6),
            (0.84, 0.85),
            (0.5, 1.0),
            (0.12, 0.88),
        ]],
        0.9,
    ),
    (
        '4',
        &[&[(0.68, 1.0), (0.66, 0.0), (0.08, 0.7), (0.92, 0.7)]],
        0.9,
    ),
    (
        '5',
        &[&[
            (0.84, 0.0),
            (0.26, 0.02),
            (0.2, 0.45),
            (0.55, 0.38),
            (0.84, 0.6),
            (0.78, 0.9),
            (0.45, 1.0),
            (0.12, 0.9),
        ]],
        0.9,
    ),
    (
        '6',
        &[&[
            (0.76, 0.06),
            (0.42, 0.08),
            (0.16, 0.5),
            (0.2, 0.88),
            (0.46, 1.0),
            (0.78, 0.86),
            (0.8, 0.6),
            (0.5, 0.45),
            (0.18, 0.62),
        ]],
        0.9,
    ),
    (
        '7',
        &[&[(0.1, 0.02), (0.88, 0.0), (0.58, 0.42), (0.42, 1.0)]],
        0.85,
    ),
    (
        '8',
        &[&[
            (0.5, 0.48),
            (0.22, 0.3),
            (0.26, 0.06),
            (0.5, 0.0),
            (0.74, 0.06),
            (0.78, 0.3),
            (0.5, 0.48),
            (0.16, 0.7),
            (0.22, 0.95),
            (0.5, 1.0),
            (0.8, 0.94),
            (0.84, 0.7),
            (0.5, 0.48),
        ]],
        0.9,
    ),
    (
        '9',
        &[&[
            (0.8, 0.38),
            (0.5, 0.55),
            (0.2, 0.4),
            (0.22, 0.1),
            (0.5, 0.0),
            (0.8, 0.12),
            (0.82, 0.42),
            (0.74, 0.76),
            (0.4, 1.0),
            (0.15, 0.92),
        ]],
        0.9,
    ),
    (',', &[&[(0.3, 0.9), (0.32, 1.0), (0.18, 1.18)]], 0.45),
    (
        'a',
        &[BOWL, &[(0.74, 0.46), (0.74, 0.92), (0.86, 1.0)]],
        0.9,
    ),
    ('d', &[BOWL, &[(0.74, 0.0), (0.74, 0.92), (0.86, 1.0)]], 0.9),
    (
        'y',
        &[
            &[(0.14, 0.46), (0.28, 0.9), (0.5, 1.0), (0.74, 0.86)],
            &[(0.8, 0.45), (0.76, 1.15), (0.55, 1.38), (0.22, 1.3)],
        ],
        0.9,
    ),
    (
        's',
        &[&[
            (0.76, 0.5),
            (0.5, 0.45),
            (0.24, 0.55),
            (0.3, 0.7),
            (0.68, 0.78),
            (0.74, 0.93),
            (0.45, 1.0),
            (0.14, 0.93),
        ]],
        0.85,
    ),
    (
        'k',
        &[
            &[(0.2, 0.0), (0.2, 1.0)],
            &[(0.74, 0.45), (0.22, 0.76)],
            &[(0.4, 0.66), (0.8, 1.0)],
        ],
        0.85,
    ),
    (
        'm',
        &[
            &[(0.1, 1.0), (0.1, 0.46)],
            &[(0.1, 0.62), (0.3, 0.46), (0.48, 0.55), (0.48, 1.0)],
            &[(0.48, 0.6), (0.68, 0.46), (0.88, 0.55), (0.88, 1.0)],
        ],
        1.0,
    ),
    (
        'h',
        &[
            &[(0.2, 0.0), (0.2, 1.0)],
            &[(0.2, 0.62), (0.46, 0.46), (0.72, 0.56), (0.74, 1.0)],
        ],
        0.9,
    ),
    (
        'o',
        &[&[
            (0.5, 0.45),
            (0.2, 0.56),
            (0.16, 0.86),
            (0.42, 1.0),
            (0.74, 0.92),
            (0.8, 0.62),
            (0.56, 0.45),
            (0.44, 0.47),
        ]],
        0.9,
    ),
    (
        'r',
        &[
            &[(0.24, 0.46), (0.24, 1.0)],
            &[(0.24, 0.66), (0.44, 0.48), (0.7, 0.48)],
        ],
        0.72,
    ),
    (
        'e',
        &[&[
            (0.2, 0.72),
            (0.78, 0.7),
            (0.7, 0.5),
            (0.45, 0.45),
            (0.2, 0.6),
            (0.2, 0.88),
            (0.5, 1.0),
            (0.8, 0.9),
        ]],
        0.88,
    ),
    (
        'f',
        &[
            &[(0.74, 0.06), (0.52, 0.0), (0.38, 0.14), (0.38, 1.0)],
            &[(0.14, 0.48), (0.66, 0.46)],
        ],
        0.7,
    ),
    (
        't',
        &[
            &[(0.4, 0.12), (0.4, 0.92), (0.54, 1.0), (0.7, 0.94)],
            &[(0.14, 0.46), (0.68, 0.46)],
        ],
        0.72,
    ),
    (' ', &[], 0.45),
];

/// A letter's strokes and its width.
fn glyph(c: char) -> Option<(Strokes, f32)> {
    LETTERS.iter().find(|l| l.0 == c).map(|l| (l.1, l.2))
}

/// How wide a line of lettering is (of the letters' height).
pub fn width(text: &str) -> f32 {
    text.chars().filter_map(glyph).map(|g| g.1).sum()
}

/// How tall a letter is on the pen's paper (its units, the nib's width measured in them; `dip.rs`).
const TALL: f32 = 30.0;
/// How far apart the hand's places come as it letters (paper units): slow and careful.
const PACE: f32 = 2.8;

/// A letter's stroke at the hand's pace: the curve through its points, a place every `PACE`.
fn paced(pts: &[[f32; 2]], out: &mut Vec<[f32; 2]>) {
    out.clear();
    out.push(pts[0]);
    for i in 0..pts.len() - 1 {
        let (a, b) = (pts[i], pts[i + 1]);
        let n = (((b[0] - a[0]).hypot(b[1] - a[1]) / PACE).ceil() as usize).max(1);
        out.extend((1..=n).map(|k| curve::at(pts, i, k as f32 / n as f32)));
    }
}

/// Letters `text` with its top left at `at`, `high` pixels tall, as far as `upto` of its strokes (all:
/// f32::MAX), in drawing `drawing`, with the same dip pen as the marks (`dip.rs`): the down-strokes full and
/// the up-strokes fine, a blot where the nib rested, the load running down and dipped again. Returns how many
/// strokes it has.
pub fn write(
    pt: &mut Painter,
    text: &str,
    at: [f32; 2],
    high: f32,
    ink: [f32; 4],
    upto: f32,
    drawing: u32,
) -> usize {
    let unit = high / TALL;
    let sheet = crate::dip::Sheet {
        origin: at,
        x: [unit, 0.0],
        y: [0.0, unit],
        dark: ink[0],
        paper: PAPER,
        alpha: ink[3],
        drawing,
        bold: 1.0,
    };
    let mut pen = crate::dip::Pen::new();
    let mut x = 0.0;
    let mut n = 0usize;
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(16);
    let mut hand: Vec<[f32; 2]> = Vec::with_capacity(64);
    for (c, g) in text.chars().filter_map(glyph).enumerate() {
        // the hand leans a little forward, and no two letters come out alike: each a touch bigger or smaller,
        // up or down off the line, leaning more or less, its strokes a little off the letter's model
        let c = c as u32;
        let own = |k: u32| curve::wobble(c + 31 * text.len() as u32, k, 17);
        let slant = 0.12 + 0.05 * own(1);
        let size = TALL * (1.0 + 0.06 * own(2));
        let lift = TALL * 0.035 * own(3) + (TALL - size);
        for (si, s) in g.0.iter().enumerate() {
            let left = upto - n as f32;
            pts.clear();
            pts.extend(s.iter().enumerate().map(|(j, &(u, v))| {
                let k = 10 + 8 * si as u32 + 2 * j as u32;
                let (u, v) = (u + 0.025 * own(k), v + 0.025 * own(k + 1));
                [x + (u + (1.0 - v) * slant) * size, lift + v * size]
            }));
            paced(&pts, &mut hand);
            let spans = (hand.len() - 1) as f32;
            let far = if left >= 1.0 { f32::MAX } else { spans * left };
            pen.stroke_at(pt, &sheet, &hand, 0, 0.0, far, n as u32 + 300);
            n += 1;
        }
        x += (g.1 + 0.04 * own(4)) * TALL;
    }
    n
}

/// The chart's paper under the lettering (its sea, as `camera.wgsl` lays it).
const PAPER: f32 = 0.88;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_a_label_needs_is_drawn() {
        for c in "0123456789, daysakmhoreft".chars() {
            assert!(glyph(c).is_some(), "{c}");
        }
        assert!(width("30 days") > 4.0);
    }
}
