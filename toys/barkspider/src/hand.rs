//! The sketcher's hand before and around the ink: the pencil underdrawing the page was laid out with (the
//! waterline ruled across past the drawing, the trunk's guide, loose ovals where the crowns would go),
//! left showing under the washes as a travel sketch leaves it, and the notes written in the margins of a
//! carnet de voyage, in a quick cursive too small and loose to read at a phone's size (no words: only the
//! look of a hand writing).

use crate::go::{Go, NEAR_TALL};
use crate::ink::{Pen, Rng, GRAPHITE, INK};

/// The pencil lines under everything, drawn lightly and a little off the ink that follows them.
pub fn underdrawing(p: &mut Pen, go: &Go) {
    let (colour, touch, wobble) = (p.colour, p.touch, p.wobble);
    p.colour = GRAPHITE;
    p.touch = 0.42 * touch.max(0.2);
    p.wobble = 0.3;
    // the waterline ruled across the whole sheet, a little high, overshooting both banks
    p.line([-5.5, 0.12], [go.w + 9.0, 0.18], 0.45, 0.9);
    p.line([-5.0, -2.6], [go.w + 8.5, -2.5], 0.4, 0.45);
    // the near trunk's guide, and where its crown would sit
    p.line(
        [0.25, -0.5],
        [0.25 + 0.05 * NEAR_TALL, NEAR_TALL + 0.5],
        0.45,
        0.7,
    );
    p.scribble([0.4, NEAR_TALL - 0.4], 3.2, 1.6, 1.0, 0.45, 0.7);
    for t in &go.trees {
        let top = [t.foot[0] + 0.03 * t.tall, t.foot[1] + t.tall];
        p.line(
            [t.foot[0] - 0.3, t.foot[1] - 0.4],
            [top[0] - 0.15, top[1] + 0.6],
            0.4,
            0.65,
        );
        p.scribble(
            [top[0] + 0.3, top[1] - 0.25 * t.crown],
            t.crown * 1.2,
            t.crown * 0.7,
            1.0,
            0.4,
            0.6,
        );
    }
    // a few quick hatchings of shade on the far bank
    for k in 0..7 {
        let x = go.w + 0.4 + 0.9 * k as f64;
        p.line([x, 1.4], [x + 0.6, 2.4], 0.4, 0.5);
    }
    p.colour = colour;
    p.touch = touch;
    p.wobble = wobble;
}

/// A line of cursive from `from` (page pixels), `len` long, letters `h` high: humps and loops along a
/// baseline, a tall stroke or a tail now and then, gaps between the words.
fn cursive(p: &mut Pen, r: &mut Rng, from: [f64; 2], len: f64, h: f64) {
    let page = p.page;
    let mut x = from[0];
    let end = from[0] + len;
    while x < end {
        let letters = 2 + (r.unit() * 6.0) as usize;
        let mut pts: Vec<[f64; 2]> = Vec::with_capacity(letters * 6 + 2);
        for _ in 0..letters {
            let w = h * (0.55 + 0.5 * r.unit());
            let tall = match (r.unit() * 9.0) as u32 {
                0 | 1 => 2.3,
                2 => -1.4,
                _ => 1.0,
            };
            for i in 0..6 {
                let s = i as f64 / 6.0;
                let up = (std::f64::consts::PI * s).sin();
                let y = if tall < 0.0 {
                    // a tail below the line
                    from[1] + h * 1.4 * up
                } else {
                    from[1] - h * tall * up
                };
                pts.push([x + w * s + 0.25 * h * up, y]);
            }
            x += w;
        }
        pts.push([x, from[1]]);
        let world: Vec<[f64; 2]> = pts.iter().map(|&q| page.world(q)).collect();
        p.path(&world, 0.5, 0.75);
        x += h * (1.1 + 0.8 * r.unit());
    }
}

/// The margins' notes: two lines at the head of the page, one under the river.
pub fn notes(p: &mut Pen, seed: u64) {
    let mut r = Rng::new(seed ^ 0x707E5);
    let page = p.page;
    let (w, h) = (page.size[0], page.size[1]);
    let size = 5.0 * page.ppp;
    let colour = p.colour;
    p.colour = INK;
    let touch = p.touch;
    p.touch = 0.75 * touch;
    cursive(p, &mut r, [w * 0.08, h * 0.045], w * 0.34, size);
    cursive(p, &mut r, [w * 0.08, h * 0.068], w * 0.24, size);
    cursive(p, &mut r, [w * 0.52, h * 0.958], w * 0.36, size * 0.9);
    p.colour = colour;
    p.touch = touch;
}
