//! The close-up: when a word is changed, the camera's second plate. A roundel of paper is laid on the
//! page over the scene with the runner's fist and the quipu drawn large in it, and the changed cord is
//! twisted into its tangle a few drawings at a time, as a cut-out cord is pushed into a loop between
//! frames under the stand. It holds a few seconds and is lifted off.

use crate::figure::{self, nudge};
use crate::ink::{Cut, Ink, Pen, INK, PAPER};
use crate::page::Scene;
use crate::relay::CORDS;

/// How long the close-up lies on the page (s).
pub const KNOT_S: f32 = 3.4;

/// A word changed, being shown: how long ago, which cords are new to the tangle, and whether it was lost
/// on the road (out of breath) or in the giving.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub age: f32,
    pub fresh: [bool; CORDS],
    pub running: bool,
}

/// Lays the close-up, if a word is being shown changing.
pub fn closeup(ink: &mut Ink, sc: &Scene) {
    let Some(k) = sc.knot else {
        return;
    };
    let f = sc.frame;
    let fw = f.r - f.l;
    // laid on in two drawings, lifted off in two
    let on = (k.age / 0.12)
        .clamp(0.0, 1.0)
        .min(((KNOT_S - k.age) / 0.12).clamp(0.0, 1.0));
    if on <= 0.0 {
        return;
    }
    let d = (sc.t * 24.0).floor();
    let r = fw * 0.25 * (0.85 + 0.15 * on);
    let c = [
        f.r - fw * 0.29 + nudge(d, 41.0) * 1.2,
        f.t + (f.b - f.t) * 0.19 + nudge(d, 42.0) * 1.2,
    ];
    // the cords twist from the moment it is laid until a second and a half on
    let twist = ((k.age - 0.35) / 1.5).clamp(0.0, 1.0);
    let mut tangle = [0.0; CORDS];
    for (i, t) in tangle.iter_mut().enumerate() {
        if k.fresh[i] {
            // pushed a little further each drawing, with a hand's unevenness
            let step = (twist * 10.0).floor() / 10.0;
            *t = (step + nudge(d, i as f32) * 0.03).clamp(0.0, 1.0);
        } else if sc.relay.changed[i] {
            *t = 1.0;
        }
    }
    let pen = Pen::hand(13.0);
    let cut = Cut {
        margin: 0.0,
        shadow: [r * 0.05, r * 0.04],
        seed: 7.0,
    };
    ink.cut(cut, |ink| {
        ink.dot(c, r, PAPER);
        ink.circle(c, r, f.pen * 1.8, INK, pen);
        ink.circle(c, r * 0.93, f.pen * 0.8, INK, pen);
    });
    // the fist that holds it, coming in from the left of the roundel
    let fist = [c[0] - r * 0.4, c[1] - r * 0.42];
    let arm = [
        [c[0] - r * 0.95, c[1] - r * 0.1],
        [c[0] - r * 0.7, c[1] - r * 0.3],
        fist,
    ];
    ink.line(&arm, r * 0.2, INK, pen);
    ink.line(&arm, r * 0.2 - f.pen * 2.4, PAPER, Pen::steady());
    ink.dot(fist, r * 0.13, INK);
    ink.dot(fist, r * 0.13 - f.pen * 1.3, PAPER);
    let shake = if k.running {
        nudge(d, 43.0) * r * 0.02
    } else {
        0.0
    };
    figure::quipu_tangling(
        ink,
        [fist[0] + r * 0.06, fist[1] + shake],
        r * 4.0,
        &sc.relay.knots,
        &tangle,
        0.0,
        5.0,
    );
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
