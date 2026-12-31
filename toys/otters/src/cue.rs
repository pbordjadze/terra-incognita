//! The cartoon's white glove, showing each player what to do with their half: tapping the otter's stone in
//! time (before the match, through the count-in, on a half no one has played yet, and on a player's half
//! gone quiet), and, until a player has done it once, sweeping across to the other otter's opened shell
//! while it is being eaten. A ComiColor character's hands are white four-fingered gloves with a rolled
//! cuff; the glove here is one of those, inked and painted as the otters are, with no words.

use crate::cel::{ellipse, Cels, Rgb, INK};
use crate::otter::Pen;

const GLOVE: Rgb = [0.98, 0.97, 0.93];

/// A glove pointing, its fingertip at `tip` (pixels), its wrist the way `dir` (a unit, pixels) goes, `size`
/// pixels from fingertip to cuff, pressed (0..1: squashed toward the tip as it taps).
pub fn glove(c: &mut Cels, tip: [f32; 2], dir: [f32; 2], size: f32, press: f32) {
    let side = [-dir[1], dir[0]];
    let s = size * (1.0 - 0.12 * press);
    let at = |a: f32, b: f32| {
        [
            tip[0] + dir[0] * a * s + side[0] * b * s,
            tip[1] + dir[1] * a * s + side[1] * b * s,
        ]
    };
    let turn = dir[1].atan2(dir[0]);
    // its shadow on the water, a little off, lifting away as it rises
    let lift = 0.06 + 0.06 * (1.0 - press);
    let sh = ellipse(
        [at(0.5, 0.0)[0] + lift * s, at(0.5, 0.0)[1] + lift * s],
        [0.36 * s, 0.24 * s],
        18,
        turn,
    );
    c.paint(&sh, [0.05, 0.12, 0.28], 0.35);
    // the cuff, rolled
    let cuff = [
        at(0.66, -0.22),
        at(0.66, 0.22),
        at(0.84, 0.25),
        at(0.84, -0.25),
    ];
    c.shape(&cuff, GLOVE);
    for k in 1..3 {
        let a = 0.66 + 0.06 * k as f32;
        c.ink(&[at(a, -0.21), at(a, 0.21)], false, 1.0);
    }
    // the palm and the curled fingers' knuckles
    let palm = ellipse(at(0.48, 0.0), [0.2 * s, 0.22 * s], 18, turn);
    c.shape(&palm, GLOVE);
    for k in 0..3 {
        let q = at(0.33, -0.04 - 0.085 * k as f32);
        c.shape(&ellipse(q, [0.07 * s, 0.055 * s], 10, turn), GLOVE);
    }
    // the thumb along the far side
    c.shape(
        &ellipse(at(0.42, 0.19), [0.13 * s, 0.06 * s], 12, turn + 0.5),
        GLOVE,
    );
    // the pointing finger
    let finger = [
        at(0.02, -0.06),
        at(0.36, -0.07),
        at(0.36, 0.07),
        at(0.02, 0.06),
        at(-0.03, 0.0),
    ];
    c.shape(&finger, GLOVE);
    // the three stitched lines on the back of the hand
    for k in [-0.07f32, 0.0, 0.07] {
        c.ink(&[at(0.44, k), at(0.58, k * 1.3)], false, 0.9);
    }
    if press > 0.6 {
        // the tap's little strokes out from the fingertip
        for k in 0..5 {
            let a = turn + std::f32::consts::PI + (k as f32 / 4.0 - 0.5) * 2.2;
            let (x, y) = (a.cos(), a.sin());
            let r0 = 0.1 * s;
            let r1 = 0.24 * s;
            let a0 = [tip[0] + x * r0, tip[1] + y * r0];
            let b = [tip[0] + x * r1, tip[1] + y * r1];
            c.line(&[a0, b], false, 2.2, INK, 0.9);
        }
    }
}

/// The glove knocking on an otter's stone, two taps a second at `t`.
pub fn knock(c: &mut Cels, pen: Pen, t: f32) {
    let beat = (t * 2.0).fract();
    // down on the beat, up through it
    let press = (1.0 - beat / 0.25).max(0.0);
    let rise = 0.18 * (1.0 - press);
    let tip = pen.p(0.12 + rise, 1.52 - rise);
    let wrist = pen.p(0.9, 0.95);
    let d = [wrist[0] - tip[0], wrist[1] - tip[1]];
    let n = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    glove(c, tip, [d[0] / n, d[1] / n], pen.px(0.95), press);
}

/// The glove sweeping from an otter (`from`'s pen) across to the other's shell (`to`'s), on a loop: a
/// dashed trail behind it, so the gesture reads as a swipe toward the middle.
pub fn reach(c: &mut Cels, from: Pen, to: Pen, t: f32) {
    let u = (t / 1.1).fract();
    let a = from.p(0.55, 1.6);
    let b = to.p(0.1, 2.3);
    // most of the way across, then lifted off and back
    let go = (u / 0.7).min(1.0);
    let ease = go * go * (3.0 - 2.0 * go);
    let reachm = 0.75;
    let tip = [
        a[0] + (b[0] - a[0]) * ease * reachm,
        a[1] + (b[1] - a[1]) * ease * reachm,
    ];
    let d = [a[0] - b[0], a[1] - b[1]];
    let n = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let dir = [d[0] / n, d[1] / n];
    let fade = if u > 0.7 { 1.0 - (u - 0.7) / 0.3 } else { 1.0 };
    // the trail: dashes from where it started to the fingertip
    let dashes = (6.0 * ease) as usize;
    for k in 0..dashes {
        let v0 = k as f32 / 6.0 * reachm;
        let v1 = v0 + 0.06;
        let p0 = [a[0] + (b[0] - a[0]) * v0, a[1] + (b[1] - a[1]) * v0];
        let p1 = [a[0] + (b[0] - a[0]) * v1, a[1] + (b[1] - a[1]) * v1];
        c.line(&[p0, p1], false, 4.2, INK, 0.7 * fade);
        c.line(&[p0, p1], false, 2.4, GLOVE, 0.9 * fade);
    }
    if fade > 0.05 {
        glove(c, tip, dir, from.px(0.95), 0.0);
    }
}
