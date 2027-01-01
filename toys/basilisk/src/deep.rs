//! What lives under the run, seen through the set's glass front: the creek is not empty. A school of
//! small fish of silver card flicking against the current, and on the bed an American crocodile, the
//! predator it runs from: the park's rivers hold them (Wikipedia, Corcovado National Park: "American
//! crocodiles are also present within the river"). It lies low and keeps pace under the lizard; when the
//! lizard goes under, it rises behind it and snaps its jaws shut on the water the tail has just left. The fish and the
//! crocodile's pace and pose are ours.

use crate::puppet::Pose;
use crate::set::{card, shade, Hand, FLOOR};
use std::f64::consts::TAU;

const CROC: [f32; 3] = [0.3, 0.36, 0.2];
const CROC_BELLY: [f32; 3] = [0.62, 0.62, 0.42];
const FISH: [f32; 3] = [0.74, 0.8, 0.84];
const FISH_BACK: [f32; 3] = [0.4, 0.5, 0.58];
const EYE: [f32; 3] = [0.98, 0.86, 0.3];
const DARK: [f32; 3] = [0.06, 0.05, 0.04];

/// The fish and the crocodile, drawn after the water and before the stakes.
pub fn life(h: &mut Hand, p: &Pose) {
    fish(h, p.t);
    croc(h, p);
}

/// A school of small fish in the middle water, each a spindle of card with a tail, flicking along.
fn fish(h: &mut Hand, t: f64) {
    let left = h.v.world([0.0, 0.0])[0];
    let width = h.v.size[0] / h.v.s;
    // the school drifts slowly upstream past the camera, wrapping round the picture
    let span = width * 1.6;
    for i in 0..7 {
        let hk = |k: f64| {
            ((i as f64 * 17.13 + k * 3.71).sin() * 43758.5453)
                .fract()
                .abs()
        };
        let home = hk(1.0) * span - 0.025 * t * (0.8 + 0.4 * hk(2.0));
        let x = left - 0.2 * width + home.rem_euclid(span);
        let y =
            FLOOR * (0.35 + 0.3 * hk(3.0)) + 0.008 * (t * (1.5 + hk(4.0)) + 6.0 * hk(5.0)).sin();
        let len = 0.016 + 0.008 * hk(6.0);
        // a flick now and then: the body bends, the tail kicks
        let kick = (t * (5.0 + 3.0 * hk(7.0)) + TAU * hk(8.0)).sin();
        let head = [x - len, y];
        let tail = [x + len, y + 0.002 * kick];
        let mid = [x - len * 0.25, y];
        h.piece(head, mid, len * 0.36, FISH);
        h.piece(mid, tail, len * 0.2, FISH);
        h.piece(
            [x - len * 0.6, y + len * 0.2],
            [x + len * 0.3, y + len * 0.1],
            len * 0.1,
            FISH_BACK,
        );
        let fin = [tail[0] + len * 0.35, tail[1] + 0.004 * kick];
        h.piece(tail, [fin[0], fin[1] + len * 0.3], len * 0.1, FISH_BACK);
        h.piece(tail, [fin[0], fin[1] - len * 0.3], len * 0.1, FISH_BACK);
        h.disc([x - len * 0.7, y + len * 0.05], len * 0.07, DARK);
    }
}

/// The crocodile on the bed: a long body of olive card in segments, a row of scutes, a tapering tail
/// that sways, a long snout and a yellow eye. It keeps pace behind and below the lizard; when the lizard
/// goes under, it rises behind it, jaws open, snaps them shut on nothing, and sinks back.
fn croc(h: &mut Hand, p: &Pose) {
    let k = 0.75 * p.k().sqrt();
    // where it lies: under and a little behind the run, slower to start
    let lag = 0.16 + 0.04 * (p.t * 0.31).sin();
    let mut x = p.x - lag;
    let (mut rise, mut gape) = (0.0, 0.0);
    if p.stage == 2 {
        // the lizard goes under: it rises behind it, jaws open, and snaps them shut on the water its
        // tail has just left, then sinks back as the lizard swims on
        let f = (p.since / 0.7).min(1.0);
        rise = 0.05 * f * (1.0 - ((p.since - 1.8) / 1.4).clamp(0.0, 1.0));
        gape = if p.since < 1.1 { 0.55 * f } else { 0.0 };
        x -= 0.04 * f;
    }
    if p.stage == 0 || p.stage == 3 {
        return;
    }
    let y = FLOOR + 0.035 + rise;
    let tilt = rise * 1.2;
    let sway = (p.t * 1.7).sin();
    // the tail, behind it, tapering, swaying
    let mut last = [x - 0.08 * k, y];
    for i in 1..8 {
        let f = i as f64 / 7.0;
        let s = [
            x - (0.08 + 0.3 * f) * k,
            y - tilt * 0.3 * f + 0.012 * k * f * (sway + 2.0 * f).sin(),
        ];
        h.piece(last, s, (0.017 - 0.013 * f) * k, CROC);
        if i % 2 == 1 {
            h.disc(s, (0.006 - 0.004 * f) * k, shade(CROC, 0.75));
        }
        last = s;
    }
    // the body, its belly and its scutes
    let neck = [x + 0.11 * k, y + tilt * 0.3];
    h.piece([x - 0.09 * k, y - 0.006 * k], neck, 0.024 * k, CROC_BELLY);
    h.piece([x - 0.09 * k, y], neck, 0.022 * k, CROC);
    for j in 0..7 {
        let f = j as f64 / 6.0;
        let s = [x - 0.08 * k + 0.18 * k * f, y + 0.02 * k + tilt * 0.3 * f];
        h.disc(s, 0.005 * k, shade(CROC, 0.72));
    }
    // the legs, splayed on the bed
    for (dx, back) in [(-0.06, 1.0), (0.07, -1.0)] {
        let hip = [x + dx * k, y - 0.012 * k];
        h.piece(
            hip,
            [
                hip[0] + back * 0.02 * k,
                (FLOOR + 0.008).max(hip[1] - 0.03 * k),
            ],
            0.006 * k,
            shade(CROC, 0.85),
        );
    }
    // the head: the jaws, opening on a gape, the eye up on top
    let up = 0.25 + gape;
    let lower = 0.05 - gape * 0.6;
    let jaw = 0.12 * k;
    let tip_up = [neck[0] + jaw * up.cos(), neck[1] + jaw * up.sin() * 0.5];
    let tip_lo = [
        neck[0] + jaw * lower.cos(),
        neck[1] + jaw * lower.sin() * 0.5 - 0.008 * k,
    ];
    let mid_up = [(neck[0] + tip_up[0]) * 0.5, (neck[1] + tip_up[1]) * 0.5];
    if gape > 0.05 {
        // the mouth, pale inside
        h.piece(
            neck,
            [(tip_up[0] + tip_lo[0]) * 0.5, (tip_up[1] + tip_lo[1]) * 0.5],
            0.011 * k,
            [0.86, 0.66, 0.56],
        );
    }
    // the teeth along the upper jaw, shown even with it shut, as a crocodile's are
    for j in 1..6 {
        let f = j as f64 / 6.0;
        let a = [
            neck[0] + (tip_up[0] - neck[0]) * f,
            neck[1] + (tip_up[1] - neck[1]) * f - (0.011 - 0.005 * f) * k,
        ];
        h.piece(a, [a[0], a[1] - 0.006 * k], 0.0016 * k, card::FOAM);
    }
    h.piece(
        [neck[0], neck[1] - 0.008 * k],
        tip_lo,
        0.008 * k,
        CROC_BELLY,
    );
    h.piece(neck, mid_up, 0.012 * k, CROC);
    h.piece(mid_up, tip_up, 0.0075 * k, CROC);
    h.disc(
        [tip_up[0] - 0.004 * k, tip_up[1] + 0.006 * k],
        0.004 * k,
        CROC,
    );
    let eye = [neck[0] + 0.01 * k, neck[1] + 0.016 * k];
    h.disc(eye, 0.008 * k, CROC);
    h.disc(eye, 0.005 * k, EYE);
    h.piece(
        [eye[0], eye[1] - 0.0035 * k],
        [eye[0], eye[1] + 0.0035 * k],
        0.0012 * k,
        DARK,
    );
}
