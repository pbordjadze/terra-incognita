//! The pen on paper: the note's marks inked as a dip pen lays them (`dip.rs`: a Gillott nib in black drawing
//! ink, as McCay drew), and the bottle at the paper's foot drawn by hand (`glass.rs`).

use crate::ink::Card;
use crate::note::Stroke;
use toy_kit::paint::Painter;

/// The ink of the bottle's water strokes at the paper's foot (grey level).
const INK: f32 = 0.07;
/// The note's paper under the ink (as `camera.wgsl` lays it) and the ink's darkest.
const PAPER: f32 = 0.86;
const DARK: f32 = 0.035;

/// The note's marks in ink on the paper, as far as `ink` of their length has been drawn (all of it: f32::MAX);
/// older throws' marks a little faded; each mark laid by the dip pen (`dip.rs`) from its points alone, inked
/// anew for drawing `drawing` (the boil). Returns the length there is to draw.
pub fn note(
    pt: &mut Painter,
    card: &Card,
    strokes: &[Stroke],
    legs: usize,
    ink: f32,
    open: f32,
    drawing: u32,
) -> f32 {
    let mut left = ink;
    let mut all = 0.0;
    let unit = card.square[2] / 255.0;
    let sheet = crate::dip::Sheet {
        origin: [card.square[0], card.square[1]],
        x: [unit, 0.0],
        y: [0.0, unit],
        dark: DARK,
        paper: PAPER,
        alpha: open,
        drawing,
        bold: 1.0,
    };
    let mut pen = crate::dip::Pen::new();
    for (si, s) in strokes
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.points.is_empty())
    {
        let age = legs.saturating_sub(1 + s.leg as usize) as f32;
        let fade = (0.14 * age).min(0.5);
        // how many of its spans the pen has reached
        let mut upto = if left > 0.0 { 1e-3 } else { 0.0 };
        let mut a = card.px(s.points[0]);
        for p in &s.points[1..] {
            let b = card.px(*p);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            all += l;
            if left > 0.0 {
                upto += (left / l.max(1e-3)).min(1.0);
                left -= l;
            }
            a = b;
        }
        pen.stroke(pt, &sheet, &s.points, s.leg, fade, upto, si as u32);
        all += 1.0;
        left -= 1.0;
    }
    all
}

/// The glass's half-width along its length (of the length, base to lip): the body, the shoulder, the neck, the
/// lip.
pub const PROFILE: [(f32, f32); 10] = [
    (-0.50, 0.135),
    (-0.47, 0.150),
    (0.02, 0.150),
    (0.09, 0.135),
    (0.15, 0.095),
    (0.20, 0.060),
    (0.41, 0.055),
    (0.42, 0.072),
    (0.46, 0.072),
    (0.47, 0.052),
];

/// The bottle drawn at the paper's foot (tap it to throw), lying on a few strokes of water, rocking a little.
pub fn cork(pt: &mut Painter, card: &Card, open: f32, t: f64, drawing: u32) {
    let len = card.cork[2] * 1.35;
    let a = 1.22 + 0.07 * (t as f32 * 2.2).sin();
    let p = [card.cork[0], card.cork[1] - len * 0.06];
    let pen = (len * 0.012).max(0.8);
    let ink = [INK, INK, INK, 0.85 * open];
    let mut work = Vec::with_capacity(8);
    // the water under it, three strokes of the pen
    for (k, (dx, dy, w)) in [
        (-0.55f32, 0.16f32, 0.5f32),
        (0.05, 0.19, 0.6),
        (0.5, 0.15, 0.35),
    ]
    .iter()
    .enumerate()
    {
        let x0 = p[0] + dx * len;
        let y0 = p[1] + dy * len;
        let wave: Vec<[f32; 2]> = (0..=5)
            .map(|i| {
                let f = i as f32 / 5.0;
                [
                    x0 + f * w * len,
                    y0 - (f * std::f32::consts::PI * 1.5 + k as f32).sin() * len * 0.025,
                ]
            })
            .collect();
        let nib = crate::curve::Nib {
            weight: pen * 0.9,
            ink,
            soft: 0.6,
            boil: len * 0.004,
        };
        crate::curve::ink(
            pt,
            &wave,
            nib,
            f32::MAX,
            60 + k as u32,
            drawing,
            &[],
            &mut work,
        );
    }
    crate::glass::draw(
        pt,
        &crate::glass::Glass {
            p,
            len,
            angle: a,
            drawing,
            alpha: open,
            ppp: len * 0.006,
            paper: PAPER,
            marks: &[],
            water: None,
        },
    );
}
