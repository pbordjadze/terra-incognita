//! Night, as a pen draws it: the sky hatched across in close strokes round the moon and the tree, a few
//! stars left as bare paper. Ink can't be taken back, so the night stays on the sheet until morning, when
//! the drawing is made again on a clean one (`Play::sheet`).

use crate::ink::{Rng, Stroke};
use crate::nest::{self, CELLS};
use crate::play::Play;
use crate::scene;

/// The moon's place and size (m from the top of the screen's world, and across).
pub fn moon(top: f64) -> ([f64; 2], f64) {
    ([-2.1, top - 1.7], 0.32)
}

/// The sun's place for `u` (0 sunrise .. 1 sunset), under the top of the screen.
pub fn sun(u: f64, top: f64) -> [f64; 2] {
    let x = -3.4 + 6.8 * u;
    let lo = scene::horizon(x) + 0.1;
    let hi = (top - 0.9).max(lo + 1.0);
    // up quickly off the dunes, then high over the crown
    [
        x,
        lo + (hi - lo) * (std::f64::consts::PI * u.clamp(0.0, 1.0)).sin().powf(0.35),
    ]
}

/// The night's hatching, top to bottom, leaving the moon, the stars, the nest and the crown.
pub fn hatching(play: &Play, bottom: f64) -> Vec<Stroke> {
    let _ = bottom;
    let top = play.top;
    let view = play.world.view();
    let solid = |p: [f64; 2]| -> bool {
        for c in 0..CELLS {
            if play.colony_now[c] + view[c] > 0 {
                let q = nest::centre(c);
                if (q[0] - p[0]).abs() < 0.2 && (q[1] - p[1]).abs() < 0.2 {
                    return true;
                }
            }
        }
        for k in scene::crown() {
            if ((p[0] - k[0]) / (k[2] + 0.1)).powi(2) + ((p[1] - k[1]) / (k[2] * 0.5 + 0.1)).powi(2)
                < 1.0
            {
                return true;
            }
        }
        // the trunk, up to the fork
        let u = (p[1] / 2.9).clamp(0.0, 1.0);
        let mid = 0.3 + 0.2 * u - 0.25 * (std::f64::consts::PI * u).sin() * 0.6;
        p[1] < 3.0 && (p[0] - mid).abs() < 0.5 - 0.1 * u
    };
    let (mc, mr) = moon(top);
    let mut r = Rng::new(808);
    let stars: Vec<[f64; 2]> = (0..26)
        .map(|_| [-3.6 + 7.2 * r.unit(), 2.0 + (top - 2.0) * r.unit()])
        .collect();
    let mut out = Vec::new();
    let mut y = top;
    let mut seed = 70_000;
    while y > 1.0 {
        let mut x = -3.9;
        let mut run: Vec<[f64; 2]> = Vec::new();
        while x < 3.9 {
            let p = [x, y + 0.012 * (x * 2.0 + y).sin()];
            let blank = solid(p)
                || p[1] < scene::horizon(p[0]) + 0.03
                || ((p[0] - mc[0]).powi(2) + (p[1] - mc[1]).powi(2)).sqrt() < mr + 0.12
                || stars
                    .iter()
                    .any(|s| (s[0] - p[0]).abs() < 0.06 && (s[1] - p[1]).abs() < 0.05)
                || r.unit() < 0.015;
            if blank || run.len() > 14 {
                if run.len() > 1 {
                    seed += 1;
                    out.push(Stroke::new(std::mem::take(&mut run), 0.6, 0.85, seed));
                } else {
                    run.clear();
                }
                if !blank {
                    run.push(p);
                }
            } else {
                run.push(p);
            }
            x += 0.06;
        }
        if run.len() > 1 {
            seed += 1;
            out.push(Stroke::new(run, 0.6, 0.85, seed));
        }
        y -= 0.075;
    }
    out
}
