//! What stays in the screen's corners while the stand moves under the camera: the rain cloud sketched in
//! chalk as the rain comes, the tally of nests built, and the nest's plan on a little slate, its seams
//! stitched by the artist's hand as the room weaves them.

use crate::dye::Dye;
use crate::scene::{Layout, View};
use crate::sim::{Nest, Stage, RAIN_AT, SEAMS};
use crate::stand::{Kind, Stand};
use crate::{chalk, hand};

/// What stays in the corners while the stand moves: the rain cloud, drawn as the rain comes, and the rain;
/// the nest's chalk plan, its seams stitched as the room weaves them; the tally of nests built.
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
    plan(st, dye, l, nest, v);
}

/// The nest's plan in chalk, top right: three leaves drawn round into a ball and its three seams between
/// them, each stitched across as it is woven; the seam being pulled drawn as far as it has closed.
fn plan(st: &mut Stand, dye: &mut Dye, l: &Layout, nest: &Nest, v: &View) {
    let [w, h] = l.size;
    let r = 0.075 * h.min(w * 0.6);
    let c = [w - 1.6 * r, 1.45 * r];
    let lw = 2.6 * l.ppp;
    // drawn on a little slate laid on the stand, so it reads over the leaf
    let slate = [
        [c[0] - 1.35 * r, c[1] - 1.3 * r],
        [c[0] + 1.35 * r, c[1] - 1.25 * r],
        [c[0] + 1.3 * r, c[1] + 1.32 * r],
        [c[0] - 1.32 * r, c[1] + 1.3 * r],
    ];
    st.piece(
        &slate,
        c,
        0.02,
        [0.13, Kind::Paper as u32 as f32, 0.0, 111.0],
    );
    dye.wash(&slate, [1.0, 1.0, 1.0], 1.0, 0.02 * r, 111.0);
    for k in 0..SEAMS {
        let a0 = k as f32 / SEAMS as f32 * std::f32::consts::TAU - 1.2;
        let lobe: Vec<[f32; 2]> = (0..=12)
            .map(|j| {
                let a = a0 + j as f32 / 12.0 * std::f32::consts::TAU / SEAMS as f32;
                let rr = r * (0.92 + 0.12 * (std::f32::consts::PI * j as f32 / 12.0).sin());
                [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
            })
            .collect();
        st.chalk(&lobe, lw, 0.8, 120.0 + k as f32, Kind::Chalk, 1.0);
    }
    for k in 0..SEAMS {
        let a = k as f32 / SEAMS as f32 * std::f32::consts::TAU - 1.2;
        let (ca, sa) = (a.cos(), a.sin());
        let line = [c, [c[0] + r * ca, c[1] + r * sa]];
        let done = k < nest.seam
            || (k == nest.seam && matches!(nest.stage, Stage::Shift(_) | Stage::Done(_)))
            || matches!(nest.stage, Stage::Done(_));
        let part = if done {
            1.0
        } else if k == nest.seam {
            nest.progress()
        } else {
            0.0
        };
        st.chalk(&line, lw, 0.85, 130.0 + k as f32, Kind::Chalk, 1.0);
        if part > 0.0 {
            // the stitches across it, as many as it has closed
            let n = 6;
            let mut tip = None;
            for j in 0..n {
                let u0 = j as f32 / n as f32;
                if u0 >= part {
                    break;
                }
                let u = (u0 + 0.5 / n as f32) * r;
                let m = [c[0] + u * ca, c[1] + u * sa];
                let s = 0.22 * r;
                let a1 = [m[0] - s * sa, m[1] + s * ca];
                let b1 = [m[0] + s * sa, m[1] - s * ca];
                let fresh = matches!(nest.stage, Stage::Shift(t) if t < 1.2) && k == nest.seam;
                let draw = if fresh {
                    let t = match nest.stage {
                        Stage::Shift(t) => t,
                        _ => 1.2,
                    };
                    ((t / 1.0) * n as f32 - j as f32).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if draw > 0.0 {
                    st.chalk(
                        &[a1, b1],
                        1.4 * lw,
                        0.95,
                        140.0 + j as f32,
                        Kind::Silk,
                        draw,
                    );
                    if fresh && draw < 1.0 {
                        tip = Some([
                            a1[0] + (b1[0] - a1[0]) * draw,
                            a1[1] + (b1[1] - a1[1]) * draw,
                        ]);
                    }
                }
            }
            // the artist's hand stitches a woven seam into the plan
            if let (Some(p), false) = (tip, v.steady) {
                hand::hand(st, dye, p, 1.7 * r, -0.6, false, 8.0);
            }
        }
    }
}
