//! The insects as a sketcher draws them from life, in a few strokes each, the same drawing over the river
//! and in the evening's row across the top of the page:
//! - a mayfly side on: a slender abdomen curving up into two or three very long tails, the big veined
//!   forewing held upright over the back and a little hindwing at its root, the long forelegs reaching
//!   ahead (the shape a fly-tier's dun copies);
//! - a dragonfly from above: two big eyes, a stout thorax, four long narrow wings spread flat, each with
//!   its dark spot near the tip (the pterostigma), and the long ringed abdomen trailing far behind them;
//! - a damselfly side on: a needle of a body, its wings folded back together over it.
//!
//! Each is drawn in its own frame (x toward the head, y up, one unit about the body's length) placed on
//! the screen at `c`, `s` pixels a unit, turned by `ang` and facing left when `left`.

use crate::ink::{Pen, WHITE};
use crate::web::Sort;
use toy_kit::paint::pm;

/// Where an insect's sketch goes on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// its middle (the thorax), screen pixels
    pub c: [f64; 2],
    /// screen pixels a unit (about the body's length)
    pub s: f64,
    /// its turn, radians (up is positive, as on the page)
    pub ang: f64,
    pub left: bool,
}

impl Place {
    fn at(&self, x: f64, y: f64) -> [f64; 2] {
        let x = if self.left { -x } else { x };
        let a = if self.left { -self.ang } else { self.ang };
        let (sn, cs) = a.sin_cos();
        let (rx, ry) = (x * cs - y * sn, x * sn + y * cs);
        [self.c[0] + rx * self.s, self.c[1] - ry * self.s]
    }
}

/// How an insect is drawn: the nib's weight, how dark, and its wings' beat (-1..1).
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub weight: f64,
    pub dark: f64,
    pub flap: f64,
}

fn path(p: &mut Pen, at: &Place, pts: &[(f64, f64)], weight: f64, dark: f64) {
    for w in pts.windows(2) {
        let (a, b) = (at.at(w[0].0, w[0].1), at.at(w[1].0, w[1].1));
        p.stroke_px(a, b, weight, dark);
    }
}

fn dot(p: &mut Pen, at: &Place, x: f64, y: f64, r: f64, dark: f64) {
    let q = at.at(x, y);
    if q[0] > p.clip {
        return;
    }
    let c = p.colour;
    p.painter.disc(
        [q[0] as f32, q[1] as f32],
        (r * at.s).max(0.7) as f32,
        (0.4 * p.page.ppp.sqrt()) as f32,
        pm([c[0], c[1], c[2], (dark * p.touch).clamp(0.0, 1.0) as f32]),
    );
}

/// A touch of white gouache where the low sun catches a wing.
fn gleam(p: &mut Pen, at: &Place, x: f64, y: f64, r: f64, a: f64) {
    let q = at.at(x, y);
    if q[0] > p.clip {
        return;
    }
    let rr = (r * at.s).max(0.8);
    p.painter.disc(
        [q[0] as f32, q[1] as f32],
        rr as f32,
        (rr * 0.7) as f32,
        [
            WHITE[0],
            WHITE[1],
            WHITE[2],
            (a * p.touch).clamp(0.0, 1.0) as f32,
        ],
    );
}

/// One insect's sketch.
pub fn sketch(p: &mut Pen, sort: Sort, at: Place, h: Hand) {
    match sort {
        Sort::Mayfly => mayfly(p, &at, h),
        Sort::Dragonfly => dragonfly(p, &at, h),
        Sort::Damselfly => damselfly(p, &at, h),
    }
}

fn mayfly(p: &mut Pen, at: &Place, h: Hand) {
    let (w, d) = (h.weight, h.dark);
    // the wing first, so the body's ink lies over its root: upright, swept back, its veins fanning out
    let lift = 0.86 + 0.14 * h.flap;
    let wing: Vec<(f64, f64)> = [
        (0.04, 0.06),
        (0.06, 0.5),
        (-0.06, 0.98),
        (-0.24, 1.3),
        (-0.42, 1.18),
        (-0.58, 0.78),
        (-0.62, 0.36),
        (-0.5, 0.12),
        (-0.24, 0.06),
    ]
    .iter()
    .map(|&(x, y)| (x, 0.06 + (y - 0.06) * lift))
    .collect();
    let mut closed = wing.clone();
    closed.push(wing[0]);
    path(p, at, &closed, w * 0.7, d * 0.85);
    for &(x, y) in &[(-0.22, 1.24), (-0.4, 1.0), (-0.54, 0.62), (-0.55, 0.3)] {
        path(
            p,
            at,
            &[(0.0, 0.08), (x, 0.06 + (y - 0.06) * lift)],
            w * 0.35,
            d * 0.55,
        );
    }
    gleam(
        p,
        at,
        -0.3,
        0.06 + 0.6 * lift,
        0.07,
        0.3 + 0.2 * h.flap.abs(),
    );
    // the hindwing, small, at the forewing's root
    path(
        p,
        at,
        &[(-0.1, 0.07), (-0.22, 0.3), (-0.36, 0.1)],
        w * 0.5,
        d * 0.7,
    );
    // the thorax, stout, and the head with its big eye
    path(p, at, &[(0.17, 0.04), (-0.06, 0.0)], w * 2.4, d);
    dot(p, at, 0.22, 0.05, 0.075, d);
    // the abdomen, thinning and curving up toward the tails, its rings ticked
    let belly = [
        (-0.04, 0.0),
        (-0.3, -0.07),
        (-0.55, -0.05),
        (-0.76, 0.06),
        (-0.9, 0.26),
    ];
    for (k, s) in belly.windows(2).enumerate() {
        path(p, at, s, w * (1.7 - 0.3 * k as f64), d);
    }
    for &(x, y) in &[(-0.3, -0.07), (-0.52, -0.05), (-0.7, 0.03)] {
        path(
            p,
            at,
            &[(x, y - 0.05), (x + 0.02, y + 0.05)],
            w * 0.4,
            d * 0.7,
        );
    }
    // the long tails, far longer than the body, sweeping back and up in a fine spray
    let sway = 0.06 * h.flap;
    for &(lift, len, dk) in &[(0.55, 1.0, 0.85), (0.3, 1.05, 0.75), (0.8, 0.9, 0.7)] {
        let tail: Vec<(f64, f64)> = (0..=4)
            .map(|i| {
                let u = i as f64 / 4.0;
                let x = -0.9 - 1.3 * len * u;
                let y = 0.26 + lift * u * (1.4 - 0.6 * u) + sway * u * u;
                (x, y)
            })
            .collect();
        path(p, at, &tail, w * 0.3, d * dk);
    }
    // the long forelegs held out ahead, the others under her
    path(
        p,
        at,
        &[(0.12, -0.01), (0.36, 0.13), (0.64, 0.2)],
        w * 0.45,
        d * 0.85,
    );
    for &(x0, x1, x2) in &[(0.02, 0.08, 0.16), (-0.06, -0.14, -0.22)] {
        path(
            p,
            at,
            &[(x0, -0.02), (x1, -0.2), (x2, -0.34)],
            w * 0.4,
            d * 0.75,
        );
    }
}

fn dragonfly(p: &mut Pen, at: &Place, h: Hand) {
    let (w, d) = (h.weight, h.dark);
    // four long wings spread flat, foreshortened as they beat; the far pair a little shorter
    let beat = 0.86 + 0.14 * h.flap;
    for &(root, sweep, len, broad) in &[(0.3, 0.1, 0.62, 0.075), (0.18, -0.02, 0.58, 0.11)] {
        for side in [-1.0, 1.0] {
            let span = len * beat * if side > 0.0 { 0.88 } else { 1.0 };
            let o = |u: f64, across: f64| (root + sweep * u + across, side * span * u);
            let edge: Vec<(f64, f64)> = [
                o(0.0, 0.02),
                o(0.35, 0.035),
                o(0.8, 0.03),
                o(1.0, 0.0),
                o(0.92, -broad * 0.7),
                o(0.55, -broad),
                o(0.15, -broad * 1.1),
                o(0.0, -0.02),
            ]
            .to_vec();
            let mut closed = edge.clone();
            closed.push(edge[0]);
            path(p, at, &closed, w * 0.55, d * 0.8);
            // its main vein, and the dark spot near the tip
            path(p, at, &[o(0.0, 0.0), o(0.9, -0.01)], w * 0.3, d * 0.5);
            let (x, y) = o(0.84, 0.012);
            dot(p, at, x, y, 0.022, d);
            let (gx, gy) = o(0.5, -broad * 0.5);
            gleam(p, at, gx, gy, 0.05, 0.45);
        }
    }
    // the thorax and the big eyes
    path(p, at, &[(0.4, 0.0), (0.16, 0.0)], w * 3.2, d);
    dot(p, at, 0.47, 0.045, 0.05, d);
    dot(p, at, 0.47, -0.045, 0.05, d);
    // the long ringed abdomen, trailing far behind the wings, a little bowed
    let tail = [(0.16, 0.0), (-0.1, 0.01), (-0.36, 0.02), (-0.6, 0.0)];
    for (k, s) in tail.windows(2).enumerate() {
        path(p, at, s, w * (1.5 - 0.25 * k as f64), d);
    }
    for k in 0..6 {
        let x = 0.08 - 0.11 * k as f64;
        path(p, at, &[(x, -0.035), (x, 0.035)], w * 0.35, d * 0.7);
    }
    path(p, at, &[(-0.6, 0.0), (-0.67, 0.03)], w * 0.5, d * 0.8);
    path(p, at, &[(-0.6, 0.0), (-0.67, -0.03)], w * 0.5, d * 0.8);
}

fn damselfly(p: &mut Pen, at: &Place, h: Hand) {
    let (w, d) = (h.weight, h.dark);
    // the wings folded back together over the body, two thin leaves, opening a little as it flies
    let open = 0.06 + 0.05 * h.flap.max(0.0);
    for k in 0..2 {
        let up = open * (1.0 + k as f64);
        path(
            p,
            at,
            &[
                (0.05, 0.05),
                (-0.25, 0.1 + up),
                (-0.55, 0.12 + up * 1.2),
                (-0.62, 0.08 + up),
                (-0.3, 0.05),
                (0.05, 0.05),
            ],
            w * 0.5,
            d * 0.75,
        );
    }
    gleam(p, at, -0.35, 0.1 + open, 0.05, 0.4);
    path(p, at, &[(0.12, 0.02), (-0.02, 0.01)], w * 2.0, d);
    dot(p, at, 0.16, 0.035, 0.045, d);
    dot(p, at, 0.15, -0.005, 0.04, d);
    // a needle of a body
    path(
        p,
        at,
        &[(-0.02, 0.01), (-0.5, -0.01), (-0.95, 0.0), (-1.05, -0.03)],
        w * 0.9,
        d,
    );
    for &(x0, x1) in &[(0.08, 0.16), (0.0, 0.04)] {
        path(p, at, &[(x0, 0.0), (x1, -0.16)], w * 0.35, d * 0.7);
    }
}
