//! A lesser flamingo, drawn: its pose worked out from what the bird is doing (walking, flagging, feeding,
//! saluting), then drawn in one of three ways, as Larkin drew each walker of *Walking* in its own manner:
//! a calligraphic brush in carmine, a flat pool of pink wash, or a pen line. Everything is in metres on the
//! bird (x forward, y up from its feet), then put on the paper where it stands.

use crate::flock::{Bird, Mode};
use crate::hand::{bezier, Hand, INK};
use std::f32::consts::PI;

/// The pigments (absorbance, red green blue): the bird's rose, its legs' deeper rose, the black of its
/// flight feathers and bill, the carmine of its wing coverts.
const ROSE: [f32; 3] = [0.06, 0.62, 0.42];
const LEG: [f32; 3] = [0.08, 0.95, 0.62];
const BLACK: [f32; 3] = [1.5, 1.45, 1.35];
const COVERT: [f32; 3] = [0.1, 1.5, 0.95];
/// A pen figure's paper (the sheet's warm white) and its rose, laid flat.
const PAPER: [f32; 3] = [0.975, 0.966, 0.942];
const PEN_ROSE: [f32; 3] = [0.95, 0.74, 0.79];
/// The bill's dark tip (absorbance).
const TIP: [f32; 3] = [1.3, 1.3, 1.2];
/// The brush's carmine (a straight colour laid over).
const CARMINE: [f32; 4] = [0.78, 0.22, 0.36, 0.9];

/// The bird in its own metres.
struct Pose {
    feet: [[f32; 2]; 2],
    knees: [[f32; 2]; 2],
    hip: [f32; 2],
    tail: [f32; 2],
    chest: [f32; 2],
    belly: f32,
    neck: [[f32; 2]; 4],
    head: [f32; 2],
    bill: [[f32; 2]; 3],
    /// the wings' spread (0 folded .. 1 saluting)
    wings: f32,
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The leg's middle joint (the ankle, which bends backward) for a hip and a foot, segments `l` long.
fn knee(hip: [f32; 2], foot: [f32; 2], l: f32) -> [f32; 2] {
    let d = [foot[0] - hip[0], foot[1] - hip[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
    let m = lerp(hip, foot, 0.5);
    let off = (l * l - (len * 0.5).powi(2)).max(0.0).sqrt();
    // perpendicular, toward the back (-x)
    let n = [d[1] / len, -d[0] / len];
    let s = if n[0] > 0.0 { -1.0 } else { 1.0 };
    [m[0] + n[0] * off * s, m[1] + n[1] * off * s]
}

fn pose(b: &Bird) -> Pose {
    let up = b.up.clamp(0.0, 1.0);
    let ease = up * up * (3.0 - 2.0 * up);
    let marching = b.mode == Mode::March;
    let amp = if marching { 1.0 } else { 0.45 };
    let hip = [0.0, 0.5];
    let mut feet = [[0.0; 2]; 2];
    let mut knees = [[0.0; 2]; 2];
    for (k, (f, kn)) in feet.iter_mut().zip(knees.iter_mut()).enumerate() {
        let ph = b.step + k as f32 * PI;
        // a marcher lifts its feet high, quickly; the stride swings fore and aft
        let lift = ph.sin().max(0.0).powf(1.5) * 0.13 * amp;
        *f = [0.12 * ph.cos() * amp, lift];
        *kn = knee(hip, *f, 0.275);
    }
    // the body bobs with each footfall
    let bob = 0.012 * amp * (2.0 * b.step).cos();
    let tail = [-0.2, 0.56 + bob + 0.02 * (1.0 - ease)];
    let chest = [0.13, 0.57 + bob - 0.03 * (1.0 - ease)];
    let shoulder = [0.12, 0.6 + bob];
    // the neck: stretched straight up when marching, the head flagging; curved down to the water feeding
    let sway = 0.05 * b.yaw.sin();
    let head_up = [0.09 + sway, 1.0 + bob];
    let head_down = [0.3 + 0.05 * b.sweep.sin(), 0.04];
    let head = lerp(head_down, head_up, ease);
    let c1 = lerp([0.25, 0.75], [0.16, 0.74], ease);
    let c2 = lerp([0.42, 0.5], [0.04, 0.86], ease);
    let neck = [shoulder, lerp(shoulder, c1, 1.0), c2, head];
    // the bill: bent down, turned with the head; feeding, upside down and flat on the water, pointing back
    let fy = b.yaw.cos();
    let bill_up = [
        head,
        [head[0] + 0.05 * fy, head[1] + 0.004],
        [head[0] + 0.075 * fy, head[1] - 0.045],
    ];
    let bill_down = [
        head,
        [head[0] - 0.05, head[1] - 0.02],
        [head[0] - 0.085, head[1] - 0.012],
    ];
    let bill = [
        lerp(bill_down[0], bill_up[0], ease),
        lerp(bill_down[1], bill_up[1], ease),
        lerp(bill_down[2], bill_up[2], ease),
    ];
    let wings = if b.salute > 0.0 {
        (b.salute.min(1.0) * PI).sin().clamp(0.0, 1.0)
    } else {
        0.0
    };
    Pose {
        feet,
        knees,
        hip,
        tail,
        chest,
        belly: 0.085,
        neck,
        head,
        bill,
        wings,
    }
}

/// Where a bird's own point lands on the paper.
#[derive(Clone, Copy)]
struct Place {
    at: [f32; 2],
    k: f32,
    /// its facing across the paper (-1 left .. 1 right, never quite edge-on)
    sx: f32,
}

impl Place {
    fn p(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + q[0] * self.k * self.sx,
            self.at[1] - q[1] * self.k,
        ]
    }
}

/// The wings raised in a salute: the coverts' carmine and the flight feathers' black, both wings.
fn wings(h: &mut Hand, pl: &Place, ps: &Pose, pen: bool) {
    let w = ps.wings;
    if w <= 0.01 {
        return;
    }
    for (k, lean) in [(0, 0.0), (1, 0.12)] {
        let root = [0.02 - 0.04 * k as f32, 0.62];
        let tip = [-0.22 - lean, 0.62 + 0.42 * w];
        let mid = lerp(root, tip, 0.6);
        let a = pl.p(root);
        let m = pl.p(mid);
        let r = 0.04 * pl.k;
        h.pool(&[a, m], r, COVERT);
        // the flight feathers: a fan of black quills past the coverts
        for f in 0..4 {
            let spread = (f as f32 - 1.5) * 0.05;
            let q = [
                tip[0] + spread,
                tip[1] - spread.abs() * 0.6 - 0.03 * f as f32,
            ];
            let t = pl.p(q);
            h.pool(&[m, t], 0.0045 * pl.k, [1.3, 1.25, 1.2]);
        }
        if pen {
            h.pen(&[a, m, pl.p(tip)], 0.004 * pl.k, 0.9);
        }
    }
}

/// The folded wing's black at the tail.
fn folded(h: &mut Hand, pl: &Place, ps: &Pose, wash: bool) {
    let a = pl.p([ps.tail[0] + 0.1, ps.tail[1] + 0.01]);
    let b = pl.p([ps.tail[0] - 0.02, ps.tail[1] - 0.005]);
    if wash {
        h.pool(&[a, b], 0.0065 * pl.k, BLACK);
    } else {
        h.brush(
            &[a, b],
            0.009 * pl.k,
            0.003 * pl.k,
            [INK[0], INK[1], INK[2], 0.75],
        );
    }
}

fn neck_pts(pl: &Place, ps: &Pose) -> Vec<[f32; 2]> {
    bezier(ps.neck, 10).map(|q| pl.p(q)).collect()
}

/// The pen: the outline of the body, the neck's two contours, the legs as single lines, the bill filled.
fn pen(h: &mut Hand, pl: &Place, ps: &Pose, tint: bool) {
    let k = pl.k;
    let r = 0.0032 * k;
    let c = lerp(ps.tail, ps.chest, 0.5);
    let rx = 0.5 * (ps.chest[0] - ps.tail[0]) + 0.03;
    let body: Vec<[f32; 2]> = (0..=16)
        .map(|i| {
            let a = i as f32 / 16.0 * 2.0 * PI + 0.3;
            pl.p([c[0] + rx * a.cos(), c[1] + ps.belly * a.sin()])
        })
        .collect();
    // the figure's own paper, so what stands behind it doesn't show through: bare, or tinted rose
    let paper = if tint { PEN_ROSE } else { PAPER };
    h.fill(
        &[
            pl.p(lerp(ps.tail, ps.chest, 0.15)),
            pl.p(lerp(ps.tail, ps.chest, 0.85)),
        ],
        ps.belly * k * 0.95,
        paper,
    );
    let neck: Vec<[f32; 2]> = neck_pts(pl, ps);
    h.fill(&neck, 0.015 * k, paper);
    h.fill(&[pl.p(ps.head)], 0.016 * k, paper);
    h.pen(&body, r, 0.85);
    let n: Vec<[f32; 2]> = bezier(ps.neck, 10).collect();
    for side in [-1.0f32, 1.0] {
        let line: Vec<[f32; 2]> = n
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let w = 0.016 - 0.006 * i as f32 / 10.0;
                pl.p([q[0] + side * w, q[1]])
            })
            .collect();
        h.pen(&line, r * 0.9, 0.8);
    }
    for i in 0..2 {
        h.pen(
            &[pl.p(ps.hip), pl.p(ps.knees[i]), pl.p(ps.feet[i])],
            r,
            0.85,
        );
    }
    h.pen(
        &[pl.p(ps.bill[0]), pl.p(ps.bill[1]), pl.p(ps.bill[2])],
        r * 1.3,
        0.9,
    );
    h.pen(
        &(0..=8)
            .map(|i| {
                let a = i as f32 / 8.0 * 2.0 * PI;
                pl.p([ps.head[0] + 0.017 * a.cos(), ps.head[1] + 0.015 * a.sin()])
            })
            .collect::<Vec<_>>(),
        r * 0.8,
        0.8,
    );
    // the black flight feathers hatched at the tail
    for j in 0..3 {
        let x = ps.tail[0] + 0.03 + 0.03 * j as f32;
        h.pen(
            &[
                pl.p([x, ps.tail[1] + 0.02]),
                pl.p([x - 0.07, ps.tail[1] - 0.005]),
            ],
            r,
            0.8,
        );
    }
    wings(h, pl, ps, true);
}

/// The wash: the body, neck and head one pool of rose, the legs a deeper rose, black where black.
fn wash(h: &mut Hand, pl: &Place, ps: &Pose) {
    let k = pl.k;
    h.pool(
        &[pl.p(ps.tail), pl.p(lerp(ps.tail, ps.chest, 0.5))],
        ps.belly * k * 0.6,
        ROSE,
    );
    h.pool(
        &[
            pl.p(lerp(ps.tail, ps.chest, 0.4)),
            pl.p(lerp(ps.tail, ps.chest, 0.75)),
        ],
        ps.belly * k * 1.05,
        ROSE,
    );
    let n = neck_pts(pl, ps);
    let mut prev = n[0];
    for (i, q) in n.iter().enumerate().skip(1) {
        let w = (0.024 - 0.008 * i as f32 / 10.0) * k;
        h.pool(&[prev, *q], w, ROSE);
        prev = *q;
    }
    h.pool(&[pl.p(ps.head)], 0.03 * k, ROSE);
    h.pool(&[pl.p(ps.bill[1]), pl.p(ps.bill[2])], 0.0055 * k, TIP);
    h.pool(
        &[pl.p(ps.bill[0]), pl.p(ps.bill[1])],
        0.0075 * k,
        [0.3, 1.6, 1.3],
    );
    for i in 0..2 {
        h.pool(
            &[pl.p(ps.hip), pl.p(ps.knees[i]), pl.p(ps.feet[i])],
            0.0085 * k,
            LEG,
        );
    }
    folded(h, pl, ps, true);
    wings(h, pl, ps, false);
}

/// The brush: carmine strokes, each laid once (the neck one sweep thinning to the head, the back one broad
/// stroke), thin legs with a knot at the joint, the bill in ink; a pale wash flooded under it, off register.
fn brush(h: &mut Hand, pl: &Place, ps: &Pose) {
    let k = pl.k;
    let off = [h.rng.signed() * 0.02, h.rng.signed() * 0.015];
    let sh = |q: [f32; 2]| [q[0] + off[0], q[1] + off[1]];
    h.pool(
        &[pl.p(sh(ps.tail)), pl.p(sh(ps.chest))],
        ps.belly * k * 1.05,
        [0.04, 0.38, 0.26],
    );
    let n = neck_pts(pl, ps);
    h.brush(&n, 0.02 * k, 0.009 * k, CARMINE);
    let back = [
        pl.p([ps.tail[0], ps.tail[1] + 0.01]),
        pl.p(lerp(ps.tail, ps.chest, 0.3)),
        pl.p([ps.chest[0] - 0.03, ps.chest[1] + 0.03]),
        pl.p(ps.chest),
    ];
    h.brush(&back, 0.03 * k, 0.05 * k, CARMINE);
    let belly = [
        pl.p([ps.tail[0] + 0.04, ps.tail[1] - 0.05]),
        pl.p([ps.chest[0] - 0.02, ps.chest[1] - 0.05]),
    ];
    h.brush(
        &belly,
        0.02 * k,
        0.012 * k,
        [CARMINE[0], CARMINE[1], CARMINE[2], 0.55],
    );
    for i in 0..2 {
        let leg = [pl.p(ps.hip), pl.p(ps.knees[i]), pl.p(ps.feet[i])];
        h.brush(&leg, 0.006 * k, 0.0045 * k, [0.72, 0.18, 0.3, 0.95]);
        h.dot(leg[1], 0.008 * k, 0.5);
    }
    h.brush(
        &[pl.p(ps.head), pl.p(ps.bill[0])],
        0.026 * k,
        0.02 * k,
        CARMINE,
    );
    h.brush(
        &[pl.p(ps.bill[0]), pl.p(ps.bill[1]), pl.p(ps.bill[2])],
        0.006 * k,
        0.0025 * k,
        [INK[0], INK[1], INK[2], 0.85],
    );
    folded(h, pl, ps, false);
    wings(h, pl, ps, false);
}

/// The bird's reflection on the water: its legs and a smear of its rose, pale and broken.
fn reflection(h: &mut Hand, pl: &Place, ps: &Pose) {
    let k = pl.k;
    // broken by the ripples into a few short dashes, each a little aside
    for i in 0..2 {
        let f = ps.feet[i];
        for j in 0..3 {
            let y0 = -0.06 - 0.12 * j as f32;
            let s = h.rng.signed() * 0.02;
            let a = pl.p([f[0] + s, y0]);
            let b = pl.p([f[0] + s, y0 - 0.06]);
            h.pool(&[a, b], 0.005 * k, [0.03, 0.28, 0.19]);
        }
    }
    for j in 0..3 {
        let y = -0.36 - 0.05 * j as f32;
        let s = h.rng.signed() * 0.05;
        let w = 0.06 + 0.05 * h.rng.unit();
        let a = pl.p([ps.tail[0] + 0.1 + s - w, y]);
        let b = pl.p([ps.tail[0] + 0.1 + s + w, y]);
        h.pool(&[a, b], 0.008 * k, [0.02, 0.18, 0.12]);
    }
}

/// Draws one bird standing at `at` (px) with `k` px a metre.
pub fn draw(h: &mut Hand, b: &Bird, at: [f32; 2], k: f32, heading_x: f32) {
    let k = k * b.size;
    if k < 3.0 {
        // too far for a figure: a dab of rose and a stroke of leg
        h.pool(
            &[
                [at[0], at[1] - 0.55 * k],
                [at[0] + 0.15 * k, at[1] - 0.6 * k],
            ],
            0.12 * k,
            ROSE,
        );
        h.pool(
            &[[at[0], at[1]], [at[0], at[1] - 0.5 * k]],
            0.02 * k + 0.3,
            LEG,
        );
        return;
    }
    let ps = pose(b);
    let sx = if heading_x >= 0.0 { 1.0 } else { -1.0 } * heading_x.abs().max(0.3);
    let pl = Place { at, k, sx };
    if b.kind != 2 {
        reflection(h, &pl, &ps);
    }
    match b.kind {
        0 => brush(h, &pl, &ps),
        1 => wash(h, &pl, &ps),
        _ => pen(h, &pl, &ps, b.seed.is_multiple_of(2)),
    }
}
