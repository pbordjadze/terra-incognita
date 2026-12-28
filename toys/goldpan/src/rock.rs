//! The near bank: boulders at the creek's edge and the flat-topped one where the gold scale stands, with the
//! pokes of the rounds played, each with the brass weights it balanced beside it. A round's gold flies from
//! the pan to the scale, the weights go on one by one until the beam lies level, and it is poured into a
//! new poke, branded with its round's tally.

use crate::pan::Rng;
use crate::round::{Mark, Stage};
use crate::scene::{grey, ink, Look, Place};
use toy_kit::paint::Painter;

/// A rounded stone lit from the upper left: its shadow, its body, its lit top, lichen on it.
fn boulder(pt: &mut Painter, c: [f32; 2], r: f32, v: f32, seed: u64) {
    pt.disc(
        [c[0] + r * 0.12, c[1] + r * 0.16],
        r * 1.04,
        r * 0.18,
        grey(0.06, 0.7),
    );
    pt.disc(c, r, r * 0.06, ink(v * 0.62, 0.45, 0.0, 1.0));
    pt.disc(
        [c[0] - r * 0.18, c[1] - r * 0.2],
        r * 0.78,
        r * 0.35,
        ink(v, 0.45, 0.0, 0.85),
    );
    pt.disc(
        [c[0] - r * 0.35, c[1] - r * 0.4],
        r * 0.3,
        r * 0.35,
        ink(v + 0.15, 0.3, 0.05, 0.5),
    );
    let mut q = Rng::new(seed);
    for _ in 0..6 {
        let a = q.unit() * std::f32::consts::TAU;
        let d = r * 0.7 * q.unit().sqrt();
        let s = r * (0.05 + 0.12 * q.unit());
        pt.disc(
            [c[0] + d * a.cos(), c[1] + d * a.sin()],
            s,
            s * 0.6,
            ink(v * (0.8 + 0.5 * q.unit()), 0.9, 0.0, 0.35),
        );
    }
}

/// The bank: wet stones at the water's edge, and the broad flat rock in front.
pub fn slab(pt: &mut Painter, at: Place) {
    let [w, h] = at.size;
    let top = at.rock_top();
    let mut r = Rng::new(51);
    // the water's edge: a dark wet line, then stones half out of the water
    pt.line(
        [-0.1 * w, top + h * 0.01],
        [1.1 * w, top],
        h * 0.02,
        h * 0.012,
        ink(0.1, 0.3, 0.3, 0.9),
    );
    for i in 0..9 {
        let x = (i as f32 + 0.3 * r.signed()) / 8.0 * w;
        let s = (0.05 + 0.04 * r.unit()) * w;
        boulder(
            pt,
            [x, top + h * 0.03 + r.unit() * h * 0.02],
            s,
            0.42 + 0.15 * r.unit(),
            i as u64,
        );
    }
    // the flat rock: a broad slab whose top catches the sky
    let y = top + h * 0.17;
    pt.line(
        [-0.1 * w, y],
        [1.1 * w, y + h * 0.01],
        h * 0.13,
        h * 0.03,
        ink(0.32, 0.4, 0.0, 1.0),
    );
    pt.line(
        [-0.1 * w, y - h * 0.02],
        [1.1 * w, y - h * 0.01],
        h * 0.1,
        h * 0.04,
        ink(0.56, 0.4, 0.0, 1.0),
    );
    pt.line(
        [-0.1 * w, y - h * 0.09],
        [1.1 * w, y - h * 0.085],
        h * 0.008,
        h * 0.006,
        ink(0.75, 0.2, 0.1, 0.6),
    );
    for _ in 0..40 {
        let p = [r.unit() * w, y + h * (-0.08 + 0.15 * r.unit())];
        let s = (0.008 + 0.03 * r.unit()) * w;
        pt.disc(p, s, s * 0.8, ink(0.45 + 0.25 * r.unit(), 0.8, 0.0, 0.3));
    }
}

/// The scale, the gold in flight to it, and the pokes.
pub fn things(pt: &mut Painter, at: Place, pan: Place, look: &Look) {
    let mut beam = 0.0;
    let mut dust = 0.0;
    let mut on = 0;
    if let Stage::Weigh { .. } = look.stage {
        let s = look.t as f32;
        let fly = (s / 0.8).clamp(0.0, 1.0);
        if fly < 1.0 {
            let to = scale_pan(at, -1.0, 0.0);
            for g in look.grains.iter().filter(|g| g.here() && g.kind.gold()) {
                let from = pan.px(g.p);
                let k = fly * fly * (3.0 - 2.0 * fly);
                let lift = (k * std::f32::consts::PI).sin() * at.size[1] * 0.06;
                let p = [
                    from[0] + (to[0] - from[0]) * k,
                    from[1] + (to[1] - from[1]) * k - lift,
                ];
                pt.disc(
                    p,
                    g.size * at.r * 1.4 + 0.5 * at.ppp,
                    0.6 * at.ppp,
                    ink(0.88, 0.0, 0.9, 1.0),
                );
                pt.glow(p, p, 2.5 * at.ppp, 2.5 * at.ppp, grey(1.0, 0.25));
            }
        }
        dust = fly * (look.weighing.gold / 60.0).sqrt().min(1.6);
        on = look.weights_on;
        let w = look.weighing.weights.max(1) as f32;
        if look.weighing.gold > 0.0 {
            beam = -0.22 * (1.0 - on as f32 / w);
        }
        if s > 3.6 {
            dust *= 1.0 - ((s - 3.6) / 0.5).clamp(0.0, 1.0);
        }
    }
    balance(pt, at, beam, dust, on);
    let n = look.marks.len();
    for (i, m) in look.marks.iter().enumerate() {
        let fresh = i + 1 == n && matches!(look.stage, Stage::Fill { .. });
        let grow = if fresh {
            (look.t / 0.5).clamp(0.0, 1.0) as f32
        } else {
            1.0
        };
        poke(pt, at.poke(i), m, grow, at.u());
    }
}

/// The scale's pivot and the half-length of its beam.
fn pivot(at: Place) -> ([f32; 2], f32) {
    let u = at.u();
    let f = at.scale();
    ([f[0], f[1] - u * 24.0], u * 14.0)
}

/// Where the scale's pan hangs: `side` -1 the gold's, 1 the weights'.
fn scale_pan(at: Place, side: f32, beam: f32) -> [f32; 2] {
    let u = at.u();
    let (p, arm) = pivot(at);
    [
        p[0] + side * arm * beam.cos(),
        p[1] + side * arm * beam.sin() + u * 12.0,
    ]
}

/// The gold scale: a brass column on a wooden box, a beam with its pointer, a shallow pan hung by chains
/// at either end; the weights go on one by one until the beam lies level.
fn balance(pt: &mut Painter, at: Place, beam: f32, dust: f32, weights: u32) {
    let u = at.u();
    let f = at.scale();
    let (pv, arm) = pivot(at);
    let brass = |v: f32, a: f32| ink(v, 0.0, 0.45, a);
    let wood = |v: f32, a: f32| ink(v, 0.35, 0.0, a);
    // the box, its shadow on the rock
    pt.line(
        [f[0] - u * 5.0, f[1] + u * 2.5],
        [f[0] + u * 14.0, f[1] + u * 3.5],
        u * 3.5,
        u * 2.0,
        grey(0.08, 0.55),
    );
    pt.line(
        [f[0] - u * 9.0, f[1]],
        [f[0] + u * 9.0, f[1]],
        u * 2.6,
        u * 0.4,
        wood(0.22, 1.0),
    );
    pt.line(
        [f[0] - u * 8.8, f[1] - u * 1.9],
        [f[0] + u * 8.8, f[1] - u * 1.9],
        u * 0.6,
        u * 0.3,
        wood(0.42, 1.0),
    );
    // the column
    pt.line(
        [f[0], f[1] - u * 2.0],
        pv,
        u * 0.9,
        u * 0.3,
        brass(0.42, 1.0),
    );
    pt.line(
        [f[0] - u * 0.35, f[1] - u * 2.0],
        [pv[0] - u * 0.35, pv[1]],
        u * 0.25,
        u * 0.25,
        brass(0.9, 0.8),
    );
    pt.disc([f[0], f[1] - u * 2.2], u * 1.8, u * 0.4, brass(0.48, 1.0));
    // the beam and its pointer
    let (c, s) = (beam.cos(), beam.sin());
    let ends = [-1.0f32, 1.0].map(|k| [pv[0] + k * arm * c, pv[1] + k * arm * s]);
    pt.line(ends[0], ends[1], u * 0.6, u * 0.25, brass(0.5, 1.0));
    pt.line(
        [ends[0][0], ends[0][1] - u * 0.35],
        [ends[1][0], ends[1][1] - u * 0.35],
        u * 0.18,
        u * 0.18,
        brass(0.95, 0.7),
    );
    let tip = [pv[0] + s * u * 7.0, pv[1] - c * u * 7.0];
    pt.line(pv, tip, u * 0.2, u * 0.15, brass(0.7, 1.0));
    pt.disc(pv, u * 1.2, u * 0.3, brass(0.62, 1.0));
    pt.disc(
        [pv[0] - u * 0.35, pv[1] - u * 0.35],
        u * 0.45,
        u * 0.3,
        brass(0.95, 0.8),
    );
    hung(pt, at, &ends, beam, dust, weights);
}

/// The scale's two pans hung from the beam's ends by their chains, the gold on one, the weights on the
/// other.
fn hung(pt: &mut Painter, at: Place, ends: &[[f32; 2]; 2], beam: f32, dust: f32, weights: u32) {
    let u = at.u();
    let brass = |v: f32, a: f32| ink(v, 0.0, 0.45, a);
    for (k, e) in ends.iter().enumerate() {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let p = scale_pan(at, side, beam);
        pt.disc(*e, u * 0.5, u * 0.2, brass(0.6, 1.0));
        for dx in [-4.0, 0.0, 4.0] {
            pt.line(
                *e,
                [p[0] + u * dx, p[1] - u * 0.4],
                u * 0.1,
                u * 0.12,
                grey(0.45, 0.9),
            );
        }
        // the pan: a shallow brass dish, seen nearly edge on
        pt.line(
            [p[0] - u * 4.6, p[1]],
            [p[0] + u * 4.6, p[1]],
            u * 1.0,
            u * 0.35,
            brass(0.4, 1.0),
        );
        pt.line(
            [p[0] - u * 4.0, p[1] - u * 0.6],
            [p[0] + u * 3.4, p[1] - u * 0.6],
            u * 0.3,
            u * 0.2,
            brass(0.95, 0.75),
        );
    }
    let gp = scale_pan(at, -1.0, beam);
    if dust > 0.01 {
        // the gold, a small heap of dust and flakes
        let c = [gp[0], gp[1] - u * 1.1];
        pt.disc(c, u * (0.6 + 1.5 * dust), u * 0.4, ink(0.8, 0.4, 1.0, 1.0));
        pt.disc(
            [c[0] - u * 0.4, c[1] - u * 0.4],
            u * (0.3 + 0.7 * dust),
            u * 0.3,
            ink(0.97, 0.0, 1.0, 1.0),
        );
    }
    let wp = scale_pan(at, 1.0, beam);
    for i in 0..weights {
        let p = [
            wp[0] + ((i % 3) as f32 - 1.0) * u * 2.3,
            wp[1] - u * 1.3 - (i / 3) as f32 * u * 1.2,
        ];
        weight(pt, p, u);
    }
}

/// One brass weight, a small stamped cylinder seen from the side.
fn weight(pt: &mut Painter, p: [f32; 2], u: f32) {
    pt.line(
        [p[0] - u * 0.9, p[1]],
        [p[0] + u * 0.9, p[1]],
        u * 0.55,
        u * 0.15,
        ink(0.36, 0.0, 0.3, 1.0),
    );
    pt.line(
        [p[0] - u * 0.8, p[1] - u * 0.35],
        [p[0] + u * 0.6, p[1] - u * 0.35],
        u * 0.15,
        u * 0.1,
        ink(0.9, 0.0, 0.7, 0.8),
    );
}

/// A buckskin poke: a drawstring bag, plumper the more gold in it, slumped on the rock, gathered at the
/// neck by a thong with the hide's frill above it, its round's tally burnt into it (one stroke to four),
/// and the weights it balanced stacked beside it.
fn poke(pt: &mut Painter, p: [f32; 2], m: &Mark, grow: f32, u: f32) {
    let full = (m.gold / 60.0).sqrt().clamp(0.2, 1.6);
    let r = u * (2.4 + 1.6 * full) * (0.4 + 0.6 * grow);
    let hide = |v: f32, a: f32| ink(v, 0.55, 0.0, a);
    // slumped: wider at the foot, narrowing to the neck
    let foot = [p[0], p[1] - r * 0.75];
    let waist = [p[0] - r * 0.05, p[1] - r * 1.5];
    let neck = [p[0] - r * 0.1, p[1] - r * 2.15];
    pt.line(
        [p[0] - r, p[1] + u * 0.2],
        [p[0] + r * 1.6, p[1] + u * 0.4],
        r * 0.35,
        u * 1.5,
        grey(0.08, 0.5),
    );
    pt.disc(foot, r * 0.95, u * 0.4, hide(0.4, 1.0));
    pt.line(foot, waist, r * 0.7, u * 0.4, hide(0.4, 1.0));
    pt.line(waist, neck, r * 0.32, u * 0.3, hide(0.42, 1.0));
    // the sky on its shoulder
    pt.disc(
        [foot[0] - r * 0.35, foot[1] - r * 0.4],
        r * 0.45,
        r * 0.4,
        hide(0.6, 0.7),
    );
    pt.line(
        [waist[0] - r * 0.3, waist[1]],
        [foot[0] - r * 0.5, foot[1] - r * 0.2],
        r * 0.15,
        r * 0.2,
        hide(0.58, 0.5),
    );
    // creases gathered up to the neck
    for k in [-0.5f32, 0.0, 0.5] {
        let a = [neck[0] + k * r * 0.15, neck[1] + r * 0.2];
        let b = [foot[0] + k * r * 0.7, foot[1] - r * 0.1];
        pt.line(a, b, u * 0.12, u * 0.3, hide(0.26, 0.45));
    }
    // the frill above the tie, and the thong hanging from it
    for k in [-1.0f32, 0.0, 1.0] {
        let tip = [
            neck[0] + k * r * 0.3,
            neck[1] - r * 0.45 - (1.0 - k.abs()) * r * 0.1,
        ];
        pt.line(neck, tip, r * 0.12, u * 0.25, hide(0.5 - 0.05 * k, 1.0));
    }
    pt.line(
        [neck[0] - r * 0.36, neck[1]],
        [neck[0] + r * 0.36, neck[1]],
        u * 0.3,
        u * 0.15,
        grey(0.15, 1.0),
    );
    pt.line(
        [neck[0] + r * 0.33, neck[1]],
        [neck[0] + r * 0.55, neck[1] + r * 0.9],
        u * 0.18,
        u * 0.12,
        grey(0.15, 1.0),
    );
    pt.line(
        [neck[0] + r * 0.3, neck[1]],
        [neck[0] + r * 0.8, neck[1] + r * 0.6],
        u * 0.16,
        u * 0.12,
        grey(0.17, 1.0),
    );
    let body = [foot[0], foot[1] - r * 0.1];
    // the tally, burnt into the hide
    let n = m.brand as usize + 1;
    for k in 0..n {
        let x = body[0] + (k as f32 - (n as f32 - 1.0) * 0.5) * u * 1.1;
        pt.line(
            [x, body[1] - u * 1.1],
            [x, body[1] + u * 1.1],
            u * 0.28,
            u * 0.12,
            grey(0.12, grow),
        );
    }
    for i in 0..m.weights.min(16) {
        let col = (i / 8) as f32;
        let q = [
            p[0] + r + u * (2.0 + col * 2.0),
            p[1] - u * 0.4 - (i % 8) as f32 * u * 1.0,
        ];
        weight(pt, q, u * 0.85);
    }
}
