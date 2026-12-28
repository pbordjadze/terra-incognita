//! The players' plates along the foot of the frame, one place for each colour (each gel a player): a
//! player's round, cleared, lifts off the floor as its rosette (a line for each swing it took) on a small
//! plate in their place, with a tally scratched under it, a stroke a swing, in fives. Fewer strokes is the
//! quicker round; the quickest plate has a second rim. The place of the player whose turn it is waits, its
//! rim breathing, and their tally grows under it while they play.

use crate::scene::{gel, Look, GELS};
use crate::swing::{Swing, MARKS, PEGS};
use std::f32::consts::TAU;
use toy_kit::paint::Painter;

/// Where colour `c`'s plate sits (px) and its radius.
pub fn slot(c: usize, size: [f32; 2], ppp: f32) -> ([f32; 2], f32) {
    let r = 27.0 * ppp;
    let gap = r * 3.0;
    let x0 = size[0] * 0.5 - gap * (MARKS as f32 - 1.0) * 0.5;
    ([x0 + gap * (c % MARKS) as f32, size[1] - 150.0 * ppp], r)
}

/// A tally of `n` strokes under a plate at `c` of radius `r`: fives, three to a row.
fn tally(p: &mut Painter, c: [f32; 2], r: f32, n: usize, col: [f32; 3], k: f32, ppp: f32) {
    let gw = 19.0 * ppp;
    let sh = 14.0 * ppp;
    let x0 = c[0] - gw * 1.5 + 3.0 * ppp;
    let y0 = c[1] + r + 18.0 * ppp;
    let w = 1.0 * ppp;
    for i in 0..n.min(60) {
        let (g, j) = (i / 5, i % 5);
        let (row, gc) = (g / 3, g % 3);
        let gx = x0 + gc as f32 * gw;
        let gy = y0 + row as f32 * (sh + 6.0 * ppp);
        if j < 4 {
            // a stroke, a little off true, as a hand scratches it
            let x = gx + j as f32 * 3.4 * ppp;
            let lean = (((i * 7) % 5) as f32 - 2.0) * 0.25 * ppp;
            p.glow([x + lean, gy], [x - lean, gy + sh], w, w, gel(col, 0.6 * k));
        } else {
            p.glow(
                [gx - 2.0 * ppp, gy + sh * 0.8],
                [gx + 12.5 * ppp, gy + sh * 0.15],
                w,
                w,
                gel(col, 0.6 * k),
            );
        }
    }
}

fn plate(p: &mut Painter, c: [f32; 2], r: f32, swings: &[f32], col: [f32; 3], k: f32, ppp: f32) {
    p.glow_ring(c, r, 0.9 * ppp, 1.0 * ppp, gel(col, 0.4 * k));
    // a line through it for every swing the round took: the stylus's rosette
    for &a in swings {
        let (sn, cs) = a.sin_cos();
        let d = [cs * r * 0.86, -sn * r * 0.86];
        p.glow(
            [c[0] - d[0], c[1] - d[1]],
            [c[0] + d[0], c[1] + d[1]],
            0.7 * ppp,
            0.8 * ppp,
            gel(col, 0.5 * k),
        );
    }
    // its pegs, lying round it
    for j in 0..PEGS {
        let a = j as f32 * TAU / PEGS as f32;
        let q = [c[0] + a.cos() * r * 1.12, c[1] - a.sin() * r * 1.12];
        p.glow(q, q, 0.9 * ppp, 0.7 * ppp, gel(col, 0.4 * k));
    }
}

pub fn marks(p: &mut Painter, s: &Swing, l: &Look) {
    let ppp = l.ppp;
    let quickest = if s.marks.len() > 1 {
        s.marks.iter().map(|m| m.swings.len()).min()
    } else {
        None
    };
    let playing = s.started.is_some();
    for (i, m) in s.marks.iter().enumerate() {
        let (mut c, mut r) = slot(m.colour, l.size, ppp);
        let mut k = 1.0;
        let mut lifting = false;
        if let Some((j, at)) = s.lifted {
            // a mark just made lifts from the floor's ring into its place
            let u = ((s.t - at) / 1.4).clamp(0.0, 1.0) as f32;
            if j == i && u < 1.0 {
                let e = u * u * (3.0 - 2.0 * u);
                let o = l.cam.project([0.0, 0.0, 0.0]);
                let ring = (l.cam.project([crate::swing::AMP, 0.0, 0.0])[0] - o[0]).abs();
                c = [o[0] + (c[0] - o[0]) * e, o[1] + (c[1] - o[1]) * e];
                r = ring + (r - ring) * e;
                k = 0.6 + 0.4 * e;
                lifting = true;
            }
        }
        // the plate of the player now playing steps back while their new round is made
        if playing && m.colour == s.colour {
            k *= 0.3;
        }
        let col = GELS[m.colour % GELS.len()];
        plate(p, c, r, &m.swings, col, k, ppp);
        if !lifting {
            if !(playing && m.colour == s.colour) {
                tally(p, c, r, m.swings.len(), col, k, ppp);
            }
            if quickest == Some(m.swings.len()) {
                p.glow_ring(c, r * 1.34, 0.8 * ppp, 1.0 * ppp, gel(col, 0.35 * k));
            }
        }
    }
    // the place whose turn it is: its rim breathing, its tally growing as the round goes
    let lifting = s.lifted.is_some_and(|(_, at)| s.t - at < 1.4);
    if !lifting {
        let (c, r) = slot(s.colour, l.size, ppp);
        let col = GELS[s.colour % GELS.len()];
        let breath = 0.5 + 0.5 * (l.t as f32 * TAU / 3.2).sin();
        p.glow_ring(
            c,
            r * 1.08,
            0.9 * ppp,
            1.2 * ppp,
            gel(col, 0.12 + 0.14 * breath),
        );
        if playing {
            tally(p, c, r, s.trace.len(), col, 1.0, ppp);
        }
    }
}
