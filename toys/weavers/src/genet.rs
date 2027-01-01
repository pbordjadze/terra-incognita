//! The small-spotted genet in ink, drawn again for every exposure: its outline first, then its wash,
//! then its spots and rings, as a drawtoonist inks (split from `ink.rs`).

use crate::ink::{jig, pen, View, INKS};
use crate::nest;
use toy_kit::paint::Painter;

/// The small-spotted genet, a raider of the nest: a long grey body spotted in ink, a ringed tail, a
/// pointed face with big ears, up the trunk and along under the nest; at a door it reaches in (`reach`).
/// Inked as a drawtoonist inks: every outline first, then the wash inside, then the spots.
pub fn genet(
    p: &mut Painter,
    v: &View,
    way: &dyn Fn(f64) -> [f64; 2],
    s: f64,
    (t, boil): (f64, u32),
    reach: f64,
    a: f32,
) {
    const N: usize = 18;
    const TAIL: usize = 9;
    // drawn larger than life, to be seen and tapped
    const G: f64 = 1.9;
    let soft = (0.6 * v.ppp) as f32;
    let k = INKS[0];
    let inkc = [k[0], k[1], k[2], a];
    let grey = [0.72, 0.68, 0.6, a];
    // the spine from the tail's tip to the nose
    let mut pts = [[0.0f64; 2]; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let f = i as f64 / (N - 1) as f64;
        let u = s - 0.34 * (1.0 - f) + 0.03 * reach * f;
        let base = way(u);
        let next = way(u + 0.01);
        let (dx, dy) = (next[0] - base[0], next[1] - base[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-9);
        // the tail hangs and sways; the body ripples as it climbs, a stride on twos
        let sway = if i < TAIL {
            (0.014 + 0.01 * (t * 2.3).sin()) * (1.0 - f * 1.9).max(0.0)
        } else {
            0.004 * ((t * 6.0).floor() * 1.7 + i as f64).sin()
        };
        // drawn again each drawing: the spine falls a little differently each time
        let j = jig(boil, i as f64 * 0.1, 7.0);
        *q = [
            base[0] - dy / l * sway + j[0] * 0.004,
            base[1] + dx / l * sway + j[1] * 0.004,
        ];
    }
    let across = |i: usize| {
        let j = i.min(N - 2);
        let d = [pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
        ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l])
    };
    let width = |i: usize| -> f64 {
        if i < TAIL {
            (0.0025 + 0.003 * i as f64 / TAIL as f64) * G
        } else {
            let f = (i - TAIL) as f64 / (N - 1 - TAIL) as f64;
            (0.006 + 0.004 * (std::f64::consts::PI * f.min(0.85) / 0.85).sin()) * G
        }
    };
    genet_legs(p, v, &pts, TAIL, t, a);
    // every outline, then every wash, so the body reads as one shape
    let neck = pts[N - 2];
    let (ud, un) = across(N - 2);
    let head = [neck[0] + ud[0] * 0.004 * G, neck[1] + ud[1] * 0.004 * G];
    let tip = [head[0] + ud[0] * 0.019 * G, head[1] + ud[1] * 0.019 * G];
    let ears = [-1.0, 1.0].map(|side| {
        let b = [
            head[0] + un[0] * 0.004 * G * side,
            head[1] + un[1] * 0.004 * G * side,
        ];
        let e = [
            b[0] - ud[0] * 0.0035 * G + un[0] * 0.0055 * G * side,
            b[1] - ud[1] * 0.0035 * G + un[1] * 0.0055 * G * side,
        ];
        (b, e)
    });
    let edge = 0.0016 * G;
    for (pass, col) in [(0, inkc), (1, grey)] {
        let shrink = if pass == 0 { 0.0 } else { edge };
        for i in 1..N - 1 {
            let w = ((width(i) - shrink) * v.s).max(0.3) as f32;
            p.line(v.px(pts[i - 1]), v.px(pts[i]), w, soft, col);
        }
        let hw = ((0.0075 * G - shrink) * v.s) as f32;
        p.disc(v.px(head), hw, soft, col);
        p.line(
            v.px(head),
            v.px(tip),
            ((0.0045 * G - shrink * 0.6) * v.s) as f32,
            soft,
            col,
        );
        for &(b, e) in &ears {
            p.line(
                v.px(b),
                v.px(e),
                ((0.0034 * G - shrink * 0.8) * v.s) as f32,
                soft,
                if pass == 0 { inkc } else { grey },
            );
        }
    }
    let ws: [f64; N] = std::array::from_fn(width);
    genet_marks(p, v, &pts, &ws, TAIL, a);
    genet_face(p, v, head, tip, (ud, un), soft, a);
}

/// The genet's legs gripping the bark, two pairs, stepping on twos (under the body).
fn genet_legs(p: &mut Painter, v: &View, pts: &[[f64; 2]], tail: usize, t: f64, a: f32) {
    const G: f64 = 1.9;
    let k = INKS[0];
    let n_pts = pts.len();
    let across = |i: usize| {
        let j = i.min(n_pts - 2);
        let d = [pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
        ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l])
    };
    let step = ((t * 6.0).floor() % 2.0) * 2.0 - 1.0;
    for (j, &i) in [tail + 2, n_pts - 4].iter().enumerate() {
        let (d, n) = across(i);
        for side in [-1.0, 1.0] {
            let lift = 0.006 * G * step * side * if j == 0 { 1.0 } else { -1.0 };
            let knee = [
                pts[i][0] + n[0] * 0.017 * G * side + d[0] * (0.004 * G + lift),
                pts[i][1] + n[1] * 0.017 * G * side + d[1] * (0.004 * G + lift),
            ];
            let foot = [knee[0] + d[0] * 0.006 * G, knee[1] + d[1] * 0.006 * G];
            pen(p, v, &[pts[i], knee, foot], 0.0045 * G, k, a, 1.0);
        }
    }
}

/// The genet's tail rings, dark and pale, and its spots in broken rows along the flanks.
fn genet_marks(p: &mut Painter, v: &View, pts: &[[f64; 2]], ws: &[f64], tail: usize, a: f32) {
    const G: f64 = 1.9;
    let soft = (0.6 * v.ppp) as f32;
    let k = INKS[0];
    let inkc = [k[0], k[1], k[2], a];
    let pale = [0.9, 0.86, 0.78, a];
    let edge = 0.0016 * G;
    let n_pts = pts.len();
    let across = |i: usize| {
        let j = i.min(n_pts - 2);
        let d = [pts[j + 1][0] - pts[j][0], pts[j + 1][1] - pts[j][1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
        ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l])
    };
    // the tail's rings, dark and pale, and its pale tip
    for i in 1..tail {
        let col = if i % 2 == 0 { inkc } else { pale };
        let w = ((ws[i] - edge) * v.s).max(0.3) as f32;
        p.line(v.px(pts[i - 1]), v.px(pts[i]), w, soft, col);
    }
    // the spots, in broken rows along the flanks, and the dark line down the spine
    for i in tail + 1..pts.len() - 2 {
        let (_, n) = across(i);
        for (r, side) in [(0.55, -1.0), (0.0, 1.0), (0.55, 1.0)] {
            if nest::unit((i * 7 + (side as i32 + 1) as usize * 3) as u32 ^ 0x6E7) < 0.25 {
                continue;
            }
            let o = ws[i] * r * side;
            let q = [pts[i][0] + n[0] * o, pts[i][1] + n[1] * o];
            let rr = if r == 0.0 { 0.0018 } else { 0.0015 } * G;
            p.disc(v.px(q), (rr * v.s) as f32, soft, inkc);
        }
    }
}

/// The genet's face: the dark mask, a pale patch under each eye, the eye, the nose.
fn genet_face(
    p: &mut Painter,
    v: &View,
    head: [f64; 2],
    tip: [f64; 2],
    (ud, un): ([f64; 2], [f64; 2]),
    soft: f32,
    a: f32,
) {
    const G: f64 = 1.9;
    let k = INKS[0];
    let inkc = [k[0], k[1], k[2], a];
    let pale = [0.9, 0.86, 0.78, a];
    // the face: the dark mask, a pale patch under each eye, the eye, the nose
    for side in [-1.0, 1.0] {
        let e = [
            head[0] + ud[0] * 0.005 * G + un[0] * 0.0032 * G * side,
            head[1] + ud[1] * 0.005 * G + un[1] * 0.0032 * G * side,
        ];
        let patch = [e[0] + ud[0] * 0.004 * G, e[1] + ud[1] * 0.004 * G];
        p.disc(v.px(patch), (0.0022 * G * v.s) as f32, soft, pale);
        p.disc(
            v.px(e),
            (0.0017 * G * v.s).max(0.6 * v.ppp) as f32,
            soft,
            inkc,
        );
    }
    p.disc(v.px(tip), (0.002 * G * v.s) as f32, soft, inkc);
}
