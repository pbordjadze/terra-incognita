//! What stays in the screen's corner while the stand moves under the camera: the rain cloud sketched in
//! chalk on the board as the rain comes, and the tally of nests built. (The nest's plan on a dark slate
//! is gone: from a sofa it read as a black inset, and the woven seam's own stitches say the same.)

use crate::chalk;
use crate::dye::Dye;
use crate::scene::{Layout, View};
use crate::sim::{Stage, RAIN_AT};
use crate::stand::Stand;

/// What stays in the corner while the stand moves: the rain cloud, drawn as the rain comes, and the rain;
/// the tally of nests built.
pub fn corner(st: &mut Stand, dye: &mut Dye, l: &Layout, v: &View, work: &mut Vec<[f32; 2]>) {
    let [w, h] = l.size;
    let nest = v.nest;
    let upto = match nest.stage {
        Stage::Rain(_) | Stage::Done(_) => 1.0,
        _ => ((nest.clock - (RAIN_AT - 60.0)) / 60.0).clamp(0.0, 1.0),
    };
    let box_ = [
        0.015 * w,
        0.02 * h,
        0.14 * w.min(h * 1.6),
        0.09 * w.min(h * 1.6),
    ];
    let at = |p: [f32; 2]| [box_[0] + p[0] * box_[2], box_[1] + p[1] * box_[3]];
    if upto > 0.0 {
        chalk::sketch(st, work, v.cloud, at, 2.4 * l.ppp, 0.85, upto, 70.0);
    }
    let r = nest.rain();
    if matches!(nest.stage, Stage::Rain(_)) {
        chalk::rain(st, dye, l.size, v.frame, r, l.ppp);
    } else if upto >= 1.0 {
        chalk::rain(st, dye, [box_[2], box_[3] * 2.0], v.frame, 0.1, l.ppp);
    }
    let th = 0.05 * h.min(w);
    chalk::tally(
        st,
        nest.built,
        [box_[0] + 0.1 * box_[2], box_[1] + box_[3] * 1.35],
        th,
        9.0,
    );
}
