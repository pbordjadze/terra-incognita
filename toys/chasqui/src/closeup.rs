//! The close-up: when a word is changed, the camera's second plate. A roundel of paper is laid on the
//! page over the scene with the runner's fist and the quipu drawn large in it, and the changed cord is
//! twisted into its tangle a few drawings at a time, as a cut-out cord is pushed into a loop between
//! frames under the stand. It holds a few seconds and is lifted off. It is laid where it hides no one's
//! name, no runner and no hut: high on the right if that is clear, else the nearest clear ground, and
//! smaller only if the page has no room for it whole.

use crate::figure::{self, nudge};
use crate::ink::{Cut, Ink, Pen, INK, PAPER};
use crate::page::Scene;
use crate::relay::CORDS;
use crate::scenery::Frame;

/// How long the close-up lies on the page (s).
pub const KNOT_S: f32 = 3.4;

/// A word changed, being shown: how long ago, which cords are new to the tangle, and whether it was lost
/// on the road (out of breath) or in the giving.
#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub age: f32,
    pub fresh: [bool; CORDS],
    pub running: bool,
    /// Where it was laid (centre and radius, in frame widths from the frame's top left), once it is.
    pub at: Option<[f32; 3]>,
}

/// The roundel's radii tried, largest first (frame widths), and where it would rather lie.
const RADII: [f32; 4] = [0.3, 0.27, 0.24, 0.21];
const LIKED: [f32; 2] = [0.7, 0.4];

/// Whether a roundel at `c` of radius `r` (pixels) is inside the frame and clear of every kept box.
fn clear(f: &Frame, keep: &[[f32; 4]], c: [f32; 2], r: f32) -> bool {
    let m = f.pen * 6.0;
    if c[0] - r < f.l + m || c[0] + r > f.r - m || c[1] - r < f.t + m || c[1] + r > f.b - m {
        return false;
    }
    let pad = r * 0.08 + f.pen * 3.0;
    keep.iter().all(|b| {
        let dx = (b[0] - c[0]).max(c[0] - b[2]).max(0.0);
        let dy = (b[1] - c[1]).max(c[1] - b[3]).max(0.0);
        dx * dx + dy * dy > (r + pad) * (r + pad)
    })
}

/// Where the close-up lies (as `Knot::at`): where it was, while that stays clear, else the clear place
/// nearest the one it likes, at the largest size that has one.
pub fn place(f: &Frame, keep: &[[f32; 4]], was: Option<[f32; 3]>) -> [f32; 3] {
    let fw = f.r - f.l;
    let px = |a: [f32; 3]| ([f.l + a[0] * fw, f.t + a[1] * fw], a[2] * fw);
    if let Some(a) = was {
        let (c, r) = px(a);
        if clear(f, keep, c, r) {
            return a;
        }
    }
    let rows = ((f.b - f.t) / fw * 8.0).ceil() as usize;
    for r in RADII {
        let mut best: Option<([f32; 3], f32)> = None;
        for i in 0..=8 {
            for j in 0..=rows {
                let a = [i as f32 / 8.0, j as f32 / 8.0, r];
                let (c, rp) = px(a);
                if !clear(f, keep, c, rp) {
                    continue;
                }
                let d = (a[0] - LIKED[0]).powi(2) + (a[1] - LIKED[1]).powi(2);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((a, d));
                }
            }
        }
        if let Some((a, _)) = best {
            return a;
        }
    }
    was.unwrap_or([LIKED[0], LIKED[1], RADII[RADII.len() - 1]])
}

/// Lays the close-up, if a word is being shown changing, clear of what the page asked to keep in sight;
/// returns where it lies.
pub fn closeup(ink: &mut Ink, sc: &Scene) -> Option<[f32; 3]> {
    let k = sc.knot?;
    let f = sc.frame;
    let fw = f.r - f.l;
    // laid on in two drawings, lifted off in two
    let on = (k.age / 0.12)
        .clamp(0.0, 1.0)
        .min(((KNOT_S - k.age) / 0.12).clamp(0.0, 1.0));
    let at = place(&f, &ink.keep, k.at);
    if on <= 0.0 {
        return Some(at);
    }
    let d = (sc.t * 24.0).floor();
    let r = fw * at[2] * (0.85 + 0.15 * on);
    let c = [
        f.l + fw * at[0] + nudge(d, 41.0) * 1.2,
        f.t + fw * at[1] + nudge(d, 42.0) * 1.2,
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
    Some(at)
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
