//! The players' plates along the foot of the frame, one place for each colour (each gel a player): a
//! player's round, cleared, lifts off the floor as its rosette on a small plate in their place: a spoke for
//! every end of a swing that felled a peg, and for every miss a notch cut through the rim, the same stroke
//! as the tally scratched under it, in fives. Fewer strokes is the better round; the best plate glows with
//! a second rim, the others dimmed beside it. While a round is played its plate fills in its place as the
//! pegs go down, and the place of the player whose turn is next waits lit, its rim breathing.

use crate::scene::{gel, Look, GELS};
use crate::swing::{misses, Pass, Phase, Swing, MARKS, MOST_MISSES, PEGS};
use std::f32::consts::TAU;
use toy_kit::paint::Painter;

/// Where colour `c`'s plate sits (px) and its radius.
pub fn slot(c: usize, size: [f32; 2], ppp: f32) -> ([f32; 2], f32) {
    let r = 27.0 * ppp;
    let gap = r * 3.0;
    let x0 = size[0] * 0.5 - gap * (MARKS as f32 - 1.0) * 0.5;
    ([x0 + gap * (c % MARKS) as f32, size[1] - 178.0 * ppp], r)
}

/// The stroke a miss is scratched with, on the plate's rim and in the tally (px).
fn stroke(ppp: f32) -> f32 {
    1.5 * ppp
}

/// A tally of `n` strokes under a plate at `c` of radius `r`: fives, two to a row (a full tally, two rows).
/// The open five's strokes still to come are scored faintly, so a lone stroke reads as one of five.
fn tally(p: &mut Painter, c: [f32; 2], r: f32, n: usize, col: [f32; 3], k: f32, ppp: f32) {
    let gw = 40.0 * ppp;
    let sh = 26.0 * ppp;
    let x0 = c[0] - gw + 5.0 * ppp;
    let y0 = c[1] + r + 18.0 * ppp;
    let n = n.min(MOST_MISSES);
    let open = n.div_ceil(5) * 5;
    for i in 0..open {
        let (g, j) = (i / 5, i % 5);
        let (row, gc) = (g / 2, g % 2);
        let gx = x0 + gc as f32 * gw;
        let gy = y0 + row as f32 * (sh + 8.0 * ppp);
        let (w, a) = if i < n {
            (stroke(ppp) * 1.4, 0.8 * k)
        } else {
            (stroke(ppp) * 0.7, 0.12 * k)
        };
        if j < 4 {
            // a stroke, a little off true, as a hand scratches it
            let x = gx + j as f32 * 6.5 * ppp;
            let lean = (((i * 7) % 5) as f32 - 2.0) * 0.45 * ppp;
            p.glow([x + lean, gy], [x - lean, gy + sh], w, w, gel(col, a));
        } else {
            p.glow(
                [gx - 4.0 * ppp, gy + sh * 0.8],
                [gx + 23.5 * ppp, gy + sh * 0.15],
                w,
                w,
                gel(col, a),
            );
        }
    }
}

/// A plate: its rim, a spoke and a felled peg for every hit, a notch through the rim for every miss.
fn plate(p: &mut Painter, c: [f32; 2], r: f32, passes: &[Pass], col: [f32; 3], k: f32, ppp: f32) {
    p.glow_ring(c, r, 0.9 * ppp, 1.0 * ppp, gel(col, 0.4 * k));
    let dir = |a: f32| {
        let (sn, cs) = a.sin_cos();
        [cs, -sn]
    };
    for pass in passes {
        let d = dir(pass.a);
        let at = |f: f32| [c[0] + d[0] * r * f, c[1] + d[1] * r * f];
        if pass.hit {
            // the stylus's line out to that end, and the peg it felled lying at the rim
            p.glow(c, at(0.86), 0.7 * ppp, 0.8 * ppp, gel(col, 0.55 * k));
            p.glow(at(1.0), at(1.0), 1.5 * ppp, 1.0 * ppp, gel(col, 0.8 * k));
        } else {
            // a miss: the notch cut through the rim, the tally's own stroke
            let w = stroke(ppp);
            p.glow(at(0.78), at(1.32), w, w, gel(col, 0.75 * k));
        }
    }
}

/// An empty place waiting for its player: the rim breathing, the ring's pegs standing round it.
fn waiting(p: &mut Painter, c: [f32; 2], r: f32, col: [f32; 3], breath: f32, ppp: f32) {
    p.glow(c, c, r * 0.4, r * 1.1, gel(col, 0.05 + 0.05 * breath));
    p.glow_ring(c, r, 1.1 * ppp, 1.6 * ppp, gel(col, 0.3 + 0.3 * breath));
    for j in 0..PEGS {
        let a = j as f32 * TAU / PEGS as f32;
        let q = [c[0] + a.cos() * r * 1.0, c[1] - a.sin() * r * 1.0];
        p.glow(q, q, 1.3 * ppp, 0.8 * ppp, gel(col, 0.25 + 0.2 * breath));
    }
}

/// The best plate: fewest misses, then the quickest.
fn best(s: &Swing) -> Option<usize> {
    if s.marks.len() < 2 {
        return None;
    }
    (0..s.marks.len()).min_by(|&a, &b| {
        let (x, y) = (&s.marks[a], &s.marks[b]);
        (x.misses(), x.seconds)
            .partial_cmp(&(y.misses(), y.seconds))
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

pub fn marks(p: &mut Painter, s: &Swing, l: &Look) {
    let ppp = l.ppp;
    let best = best(s);
    // (a ring lying down is nobody's round: its player's colour has moved on)
    let playing = s.started.is_some() && s.phase == Phase::Playing;
    let lifting = s.lifted.is_some_and(|(_, at)| s.t - at < 1.4);
    for (i, m) in s.marks.iter().enumerate() {
        let (mut c, mut r) = slot(m.colour, l.size, ppp);
        let mut k = 1.0;
        let mut rising = false;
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
                rising = true;
            }
        }
        // the plate of the player now playing steps back while their new round is made over it
        let mine = playing && m.colour == s.colour;
        if mine {
            k *= 0.15;
        }
        // the winning plate glows in its place; the others dim beside it
        let winner = best == Some(i) && !rising && !mine;
        if best.is_some() && !winner && !rising {
            k *= 0.45;
        }
        let col = GELS[m.colour % GELS.len()];
        if winner {
            let breath = 0.5 + 0.5 * (l.t as f32 * TAU / 3.2).sin();
            p.glow(c, c, r * 0.6, r * 1.5, gel(col, 0.1 + 0.05 * breath));
        }
        plate(p, c, r, &m.passes, col, k, ppp);
        if !rising && !mine {
            tally(p, c, r, m.misses(), col, k, ppp);
            if winner {
                p.glow_ring(c, r * 1.42, 0.9 * ppp, 1.0 * ppp, gel(col, 0.55 * k));
            }
        }
    }
    if lifting {
        return;
    }
    // the place whose turn it is: lit and waiting; once its round is under way, the plate filling in it
    let (c, r) = slot(s.colour, l.size, ppp);
    let col = GELS[s.colour % GELS.len()];
    let breath = 0.5 + 0.5 * (l.t as f32 * TAU / 2.4).sin();
    if playing {
        p.glow_ring(
            c,
            r * 1.1,
            0.9 * ppp,
            1.2 * ppp,
            gel(col, 0.2 + 0.15 * breath),
        );
        plate(p, c, r, &s.trace, col, 0.85, ppp);
        tally(p, c, r, misses(&s.trace), col, 1.0, ppp);
    } else if !s.marks.iter().any(|m| m.colour == s.colour) {
        waiting(p, c, r, col, breath, ppp);
    } else {
        p.glow_ring(
            c,
            r * 1.1,
            1.0 * ppp,
            1.4 * ppp,
            gel(col, 0.25 + 0.3 * breath),
        );
    }
}
