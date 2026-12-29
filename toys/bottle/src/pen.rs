//! The pen on paper: the note's marks inked as a dip pen lays them (a Gillott nib in black drawing ink, as McCay
//! drew), each a curve through the finger's points (`curve.rs`), swelling where the hand slowed and pressed,
//! thinning where it ran, tapering where it set down and lifted, the ink feathering a little into the paper and
//! the line boiling between drawings; and the bottle at the paper's foot drawn by hand (`glass.rs`).

use crate::ink::Card;
use crate::note::Stroke;
use toy_kit::paint::Painter;

/// The ink of the newest marks, and how much an older throw's marks have faded (grey levels).
const INK: f32 = 0.07;
const FADED: f32 = 0.11;

/// The pen's half-width for each segment of a stroke of points (pixels), from how fast the hand went.
fn widths(pts: &[[f32; 2]], base: f32, out: &mut Vec<f32>) {
    out.clear();
    let n = pts.len().saturating_sub(1);
    let mut w = base;
    for i in 0..n {
        let (a, b) = (pts[i], pts[i + 1]);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let speed = (l / (base * 4.0)).clamp(0.3, 3.0);
        let target = base * (1.45 - 0.32 * speed).clamp(0.45, 1.45);
        w = w * 0.55 + target * 0.45;
        out.push(w);
    }
}

/// The note's marks in ink on the paper, as far as `ink` of their length has been drawn (all of it: f32::MAX);
/// older throws' marks a little faded; each mark a curve through the finger's points, inked anew for drawing
/// `drawing` (the boil). Returns the length there is to draw.
#[allow(clippy::too_many_arguments)] // the marks, where, how much, how faded, and which drawing
pub fn note(
    pt: &mut Painter,
    card: &Card,
    strokes: &[Stroke],
    legs: usize,
    ink: f32,
    open: f32,
    ppp: f32,
    drawing: u32,
) -> f32 {
    let mut left = ink;
    let mut all = 0.0;
    let base = 1.7 * ppp;
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(256);
    let mut ws: Vec<f32> = Vec::with_capacity(256);
    let mut work: Vec<[f32; 2]> = Vec::with_capacity(256);
    for (si, s) in strokes
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.points.is_empty())
    {
        let age = legs.saturating_sub(1 + s.leg as usize) as f32;
        let g = (INK + FADED * age).min(0.45);
        let c = [g, g, g, 0.93 * open];
        let feather = [g, g, g, 0.12 * open];
        pts.clear();
        pts.extend(s.points.iter().map(|p| card.px(*p)));
        if pts.len() == 1 && left > 0.0 {
            // a dot: the nib set down, a little blot
            let j = 0.5 * ppp * crate::curve::wobble(si as u32, 0, drawing);
            pt.disc([pts[0][0] + j, pts[0][1] - j], base * 1.5, 0.8, c);
            pt.disc(pts[0], base * 2.1, 1.2, feather);
        }
        widths(&pts, base, &mut ws);
        for w in ws.iter_mut() {
            *w /= base;
        }
        // how many of its spans the pen has reached
        let mut upto = 0.0f32;
        for i in 0..pts.len().saturating_sub(1) {
            let (a, b) = (pts[i], pts[i + 1]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            all += l;
            if left > 0.0 {
                upto += (left / l.max(1e-3)).min(1.0);
                left -= l;
            }
        }
        let nib = |weight: f32, ink: [f32; 4], soft: f32| crate::curve::Nib {
            weight,
            ink,
            soft,
            boil: 0.45 * ppp,
        };
        let id = si as u32;
        crate::curve::ink(
            pt,
            &pts,
            nib(base * 1.5, feather, 1.4),
            upto,
            id,
            drawing,
            &ws,
            &mut work,
        );
        crate::curve::ink(
            pt,
            &pts,
            nib(base, c, 0.7),
            upto,
            id,
            drawing,
            &ws,
            &mut work,
        );
        // where the nib set down, a touch more ink
        if pts.len() > 1 && ink > 0.0 {
            pt.disc(work.first().copied().unwrap_or(pts[0]), base * 0.55, 0.7, c);
        }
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
        },
    );
}
