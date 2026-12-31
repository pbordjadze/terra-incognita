//! The sky in pen, as the film's skies are worked over a flat wash: banks of long level strokes on the cel, each
//! bank a few lines laid one under another and broken where the pen lifted, longer and closer together toward the
//! horizon as the clouds go away; a held drawing, inked again each drawing like the rest, so it boils. The same
//! hand draws the chart's sky (`ink.rs`) and the close view's (`closeup.rs`), and the close view's horizon line.

use crate::curve::{self, Nib};
use toy_kit::paint::Painter;

/// Where the clouds go: the sky's left edge and width, and the horizon's height (pixels of the unmoved picture),
/// how many banks, a number to tell one sky's banks from another's, and where a point of the unmoved picture is
/// on screen (the camera trucked in as it is).
pub struct Clouds<'a> {
    pub left: f32,
    pub width: f32,
    pub horizon: f32,
    pub banks: u32,
    pub seed: f32,
    pub lens: &'a dyn Fn([f32; 2]) -> [f32; 2],
}

pub fn hash(a: f32, b: f32) -> f32 {
    ((a * 127.1 + b * 311.7).sin() * 43_758.547).fract().abs()
}

/// The clouds for drawing `d`.
pub fn clouds(pt: &mut Painter, c: &Clouds, d: u32, ppp: f32, work: &mut Vec<[f32; 2]>) {
    let w = c.width;
    let n = c.banks.max(1) as f32;
    for bank in 0..c.banks {
        let b = bank as f32 + c.seed;
        // how far down toward the horizon (0 at the top of the frame)
        let down = (0.08 + 0.92 * (bank as f32 / n) + 0.04 * hash(b, 1.0)).min(0.93);
        let y0 = c.horizon * down;
        let x0 = c.left + w * (hash(b, 2.0) * 1.1 - 0.25);
        let long = w * (0.35 + 0.3 * hash(b, 3.0)) * (0.7 + 0.6 * down);
        let lines = 2 + (hash(b, 4.0) * 3.0) as u32;
        let gap = (5.0 - 3.0 * down) * ppp;
        for j in 0..lines {
            let jf = j as f32;
            let from = x0 + long * 0.12 * (hash(b, 5.0 + jf) + jf * 0.6);
            let to = x0 + long * (1.0 - 0.15 * hash(b, 9.0 + jf));
            let y = y0 + gap * jf;
            let pts: Vec<[f32; 2]> = (0..=8)
                .map(|i| {
                    let x = from + (to - from) * i as f32 / 8.0;
                    (c.lens)([x, y + 1.2 * ppp * (x * 0.013 + b).sin()])
                })
                .collect();
            let nib = Nib {
                weight: ppp * (0.35 + 0.35 * down),
                ink: [0.22, 0.22, 0.22, 0.9],
                soft: 0.6,
                boil: 0.9 * ppp,
            };
            let id = 1200 + bank * 8 + j + (c.seed as u32) * 97;
            // where the pen lifted: one gap in most lines
            let cut = 2 + (hash(b * 3.0 + jf, 13.0) * 5.0) as usize;
            if hash(b, 17.0 + jf) > 0.3 {
                curve::ink(pt, &pts[..cut], nib, f32::MAX, id, d, &[], work);
                curve::ink(pt, &pts[cut + 1..], nib, f32::MAX, id + 600, d, &[], work);
            } else {
                curve::ink(pt, &pts, nib, f32::MAX, id, d, &[], work);
            }
        }
    }
}

/// The horizon drawn with a ruler-guided pen across `left..left + width` at `y`: a few long pulls, each lifted
/// and set down again a little past where the last one ended, so the line runs unbroken over the change from sky
/// to sea but its joins show the hand, a touch heavier where the pen set down; inked again each drawing.
pub fn horizon(pt: &mut Painter, left: f32, width: f32, y: f32, d: u32, ppp: f32) {
    let mut work = Vec::with_capacity(32);
    let mut x = left - 4.0 * ppp;
    let end = left + width + 4.0 * ppp;
    let mut k = 0u32;
    // (at most a dozen pulls, each at least 12 points long, so a narrow or empty view still ends the line)
    while x < end && k < 12 {
        let run = (width * (0.22 + 0.2 * hash(k as f32, 41.0))).max(12.0 * ppp.max(1.0));
        let to = (x + run).min(end);
        let dy = (hash(k as f32, 43.0) - 0.5) * 0.8 * ppp;
        let pts: Vec<[f32; 2]> = (0..=10)
            .map(|i| {
                let px = x + (to - x) * i as f32 / 10.0;
                [px, y + dy + 0.35 * ppp * (px * 0.021 + k as f32).sin()]
            })
            .collect();
        let nib = Nib {
            weight: 0.6 * ppp,
            ink: [0.16, 0.16, 0.16, 0.95],
            soft: 0.6,
            boil: 0.5 * ppp,
        };
        curve::ink(pt, &pts, nib, f32::MAX, 1900 + k, d, &[], &mut work);
        if to >= end {
            break;
        }
        // the next pull set down a little back over this one's lift
        x = (to - (2.0 + 4.0 * hash(k as f32, 47.0)) * ppp).max(x + 0.5 * run);
        k += 1;
    }
}
