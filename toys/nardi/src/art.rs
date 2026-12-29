//! What is painted, stroke by stroke, the way Pirosmani worked: straight onto the black oilcloth, no ground
//! and no drawing under it, one layer of paint in a few hues (lead white, ochre, an earth brown, vermilion,
//! a green, and the light tones made by mixing white in), wide strokes, the black left bare for the dark
//! of the box, the night and every shadow. The box's wood and its points are painted once; the checkers,
//! the dice, the marks, the cups and the chalked score each frame, each checker always with its own strokes.

use crate::brush::Stroke;
use crate::table::Table;

pub type Rgb = [f32; 3];

pub const WHITE: Rgb = [0.93, 0.9, 0.81];
pub const IVORY: Rgb = [0.9, 0.84, 0.7];
pub const GREYWHITE: Rgb = [0.76, 0.75, 0.7];
pub const ROSE: Rgb = [0.86, 0.68, 0.6];
pub const OCHRE: Rgb = [0.76, 0.56, 0.26];
pub const BROWN: Rgb = [0.42, 0.25, 0.12];
pub const DARKBROWN: Rgb = [0.24, 0.14, 0.07];
pub const RED: Rgb = [0.74, 0.17, 0.09];
pub const WINE: Rgb = [0.48, 0.07, 0.08];
pub const GREEN: Rgb = [0.2, 0.32, 0.17];
pub const BLACK: Rgb = [0.055, 0.05, 0.045];

/// A small hash for the strokes' wobble.
pub fn h(n: u32) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f64 / 65535.0
}

/// A signed wobble, -1 to 1.
pub fn hs(n: u32) -> f64 {
    h(n) * 2.0 - 1.0
}

/// The brush on the table: sheet points in, the screen's pixels out, the box folding shut if it is.
pub struct Canvas<'a> {
    pub out: &'a mut Vec<Stroke>,
    pub t: Table,
    pub ppp: f64,
    /// the left half folded over: 0 open, 1 shut (the lid over the right half)
    pub fold: f64,
}

impl Canvas<'_> {
    /// Where a sheet point goes, folding: None if it is hidden (the inside of the left half once it has
    /// turned past upright).
    fn map(&self, p: [f64; 2], lid: bool) -> Option<[f64; 2]> {
        let hinge = self.t.bar_x;
        let c = (self.fold * std::f64::consts::PI).cos();
        let x = if lid {
            // the lid's outside is drawn over the right half, coming down as the fold passes upright
            if c > 0.0 {
                return None;
            }
            hinge + (p[0] - hinge) * -c
        } else if p[0] < hinge - 0.01 && self.fold > 0.0 {
            if c <= 0.0 {
                return None;
            }
            hinge - (hinge - p[0]) * c
        } else {
            p[0]
        };
        let s = self.t.to_screen([x, p[1]]);
        Some([s[0] * self.ppp, s[1] * self.ppp])
    }

    #[allow(clippy::too_many_arguments)] // a stroke is all of these
    fn put(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        w: [f64; 2],
        c: Rgb,
        alpha: f64,
        load: f64,
        seed: u32,
        lid: bool,
    ) {
        let (Some(pa), Some(pb)) = (self.map(a, lid), self.map(b, lid)) else {
            return;
        };
        let k = self.ppp as f32;
        self.out.push(Stroke {
            a: [pa[0] as f32, pa[1] as f32],
            b: [pb[0] as f32, pb[1] as f32],
            w: [
                w[0] as f32 * k,
                w[1] as f32 * k,
                load as f32,
                (seed % 4093) as f32 + 0.5,
            ],
            color: [c[0], c[1], c[2], alpha as f32],
        });
    }

    /// One stroke from `a` to `b`, half-widths `w0` to `w1` (sheet points).
    #[allow(clippy::too_many_arguments)] // a stroke is all of these
    pub fn stroke(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        w0: f64,
        w1: f64,
        c: Rgb,
        load: f64,
        seed: u32,
    ) {
        self.put(a, b, [w0, w1], c, 1.0, load, seed, false);
    }

    /// A stroke with its own opacity (a used die's dimness, a mark's fading in).
    #[allow(clippy::too_many_arguments)] // a stroke is all of these
    pub fn stroke_a(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        w: f64,
        c: Rgb,
        alpha: f64,
        load: f64,
        seed: u32,
    ) {
        self.put(a, b, [w, w], c, alpha, load, seed, false);
    }

    /// A stroke of the lid's outside (shown only while the box is shut or shutting).
    pub fn lid(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: Rgb, load: f64, seed: u32) {
        self.put(a, b, [w, w], c, 1.0, load, seed, true);
    }

    /// A round dab (a disc of paint) of radius `r`.
    pub fn dab(&mut self, c0: [f64; 2], r: f64, col: Rgb, alpha: f64, seed: u32) {
        // two passes of the brush crossing at an angle, so the bristles' gaps of one are filled by the other
        let turn = h(seed) * std::f64::consts::PI;
        for (k, (da, rr)) in [(0.0, 1.0), (1.9, 0.86)].iter().enumerate() {
            let (s, c) = (turn + da).sin_cos();
            let a = [c0[0] - r * 0.25 * c, c0[1] - r * 0.25 * s];
            let b = [c0[0] + r * 0.25 * c, c0[1] + r * 0.25 * s];
            self.put(
                a,
                b,
                [r * rr, r * rr],
                col,
                alpha,
                1.6,
                seed + k as u32 * 7,
                false,
            );
        }
    }

    /// A ring of `n` short strokes at radius `r`, `w` half-wide.
    #[allow(clippy::too_many_arguments)] // a ring is all of these
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, col: Rgb, alpha: f64, n: u32, seed: u32) {
        let start = h(seed) * std::f64::consts::TAU;
        for k in 0..n {
            let a0 = start + k as f64 / n as f64 * std::f64::consts::TAU;
            let a1 = a0 + std::f64::consts::TAU / n as f64 * 1.05;
            let p = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
            self.put(
                p(a0),
                p(a1),
                [w, w * 0.7],
                col,
                alpha,
                1.1,
                seed + k * 3 + 1,
                false,
            );
        }
    }
}

/// The box, painted once: its wood frame and hinge, and the 24 points, red and white in turn, the black of
/// the cloth left for its floor.
pub fn paint_box(cv: &mut Canvas) {
    let t = cv.t;
    let [x0, y0, x1, y1] = t.frame;
    let rail = t.rail;
    let hinge = t.bar_x;
    // the rails: long strokes along the wood, the halves painted apart at the hinge
    let mut seed = 11u32;
    for (lo, hi) in [(x0, hinge), (hinge, x1)] {
        for (y, inward) in [(y0 + rail * 0.5, 1.0), (y1 - rail * 0.5, -1.0)] {
            for k in 0..3 {
                seed += 7;
                let off = (k as f64 - 1.0) * rail * 0.28 * inward;
                let c = [BROWN, OCHRE, DARKBROWN][k];
                cv.stroke(
                    [lo + rail * 0.2, y + off + hs(seed) * 0.6],
                    [hi - rail * 0.2, y + off + hs(seed + 1) * 0.6],
                    rail * 0.32,
                    rail * 0.28,
                    c,
                    2.2,
                    seed,
                );
            }
        }
    }
    // the outer side rails and the hinge's two edges, down the box
    for (x, k0) in [
        (x0 + rail * 0.5, 0u32),
        (x1 - rail * 0.5, 1),
        (hinge - t.bar_w * 0.22, 2),
        (hinge + t.bar_w * 0.22, 3),
    ] {
        let w = if k0 >= 2 { t.bar_w * 0.22 } else { rail * 0.45 };
        // the wood in one colour down its length, then the light along it and its shaded edge,
        // each a few long overlapping strokes as one brush load runs out
        let n = 3;
        let len = (y1 - y0) / n as f64;
        let layers = [
            (BROWN, 0.0, 1.0),
            (OCHRE, -0.22, 0.38),
            (DARKBROWN, 0.3, 0.25),
        ];
        for (c, dx, fw) in layers {
            for k in 0..n {
                seed += 13;
                let ya = y0 + k as f64 * len - len * 0.04;
                let xo = x + dx * w + hs(seed) * 0.4;
                cv.stroke(
                    [xo, ya],
                    [xo + hs(seed + 2) * 0.5, ya + len * 1.1],
                    w * fw,
                    w * fw * 0.8,
                    c,
                    2.0,
                    seed + k0,
                );
            }
        }
    }
    // the hinge's brass: three dabs on each half's edge
    for k in 0..3 {
        let y = y0 + (y1 - y0) * (0.2 + 0.3 * k as f64);
        cv.dab([hinge, y], t.bar_w * 0.16, OCHRE, 1.0, 300 + k);
        cv.dab(
            [hinge - t.bar_w * 0.05, y - t.bar_w * 0.05],
            t.bar_w * 0.06,
            WHITE,
            0.9,
            310 + k,
        );
    }
    // the points
    for i in 0..24usize {
        paint_point(cv, i);
    }
}

/// One point: a long triangle of three strokes from the base to its tip, red or white.
fn paint_point(cv: &mut Canvas, i: usize) {
    let t = cv.t;
    let (b, dir) = t.base(i);
    let tip = [b[0], b[1] + dir * t.depth * 0.97];
    let (top, col) = crate::table::place(i);
    let red = (col + usize::from(top)) % 2 == 0;
    let (c0, c1) = if red { (RED, ROSE) } else { (GREYWHITE, WHITE) };
    let s = 1000 + i as u32 * 31;
    let hw = t.cw * 0.47;
    // the middle stroke carries the point to its tip; the sides fill the base and thin out
    cv.stroke(
        [b[0], b[1]],
        [tip[0] + hs(s) * 0.8, tip[1]],
        hw * 0.55,
        0.6,
        c0,
        1.25,
        s,
    );
    for (k, sgn) in [(1u32, -1.0), (2, 1.0)] {
        cv.stroke(
            [b[0] + sgn * hw * 0.55, b[1]],
            [tip[0] + sgn * hw * 0.05, tip[1] - dir * t.depth * 0.18],
            hw * 0.42,
            0.5,
            c0,
            0.95,
            s + k,
        );
    }
    // a lighter stroke of the same down one side, as a second loading of the brush
    cv.stroke(
        [b[0] - hw * 0.15, b[1] + dir * t.depth * 0.04],
        [b[0] + hw * 0.02, b[1] + dir * t.depth * 0.6],
        hw * 0.22,
        0.6,
        c1,
        0.7,
        s + 5,
    );
}

/// The lid's outside: wood, a rosette, its rails (drawn over the right half once the box is shutting).
pub fn paint_lid(cv: &mut Canvas) {
    let t = cv.t;
    let [_, y0, x1, y1] = t.frame;
    let hinge = t.bar_x;
    let (w, len) = (x1 - hinge, y1 - y0);
    // the lid's outside hides the board under it: first a coat as dark as the cloth, thick enough to cover
    for k in 0..4 {
        let x = hinge + w * (k as f64 + 0.5) / 4.0;
        let s = 1990 + k;
        cv.lid(
            [x, y0 + 1.0],
            [x, y1 - 1.0],
            w * 0.16,
            [0.03, 0.025, 0.02],
            4.0,
            s,
        );
    }
    // the wood: one brown laid down its length in wide overlapping strokes, the black between them
    let cols = 6;
    for k in 0..cols {
        let x = hinge + w * (k as f64 + 0.5) / cols as f64;
        for (j, (ya, yb)) in [(0.0, 0.55), (0.45, 1.0)].iter().enumerate() {
            let s = 2000 + k * 11 + j as u32 * 5;
            let c = if (k + j as u32) % 3 == 1 {
                DARKBROWN
            } else {
                BROWN
            };
            cv.lid(
                [x + hs(s) * 2.0, y0 + len * ya + 2.0],
                [x + hs(s + 1) * 2.0, y0 + len * yb - 2.0],
                w / cols as f64 * 0.62,
                c,
                1.8,
                s,
            );
        }
    }
    // its grain, a few thin strokes of the lighter wood with a wander in them
    for k in 0..9u32 {
        let s = 2050 + k * 13;
        let x = hinge + w * (0.08 + 0.84 * h(s));
        let ya = y0 + len * 0.6 * h(s + 1);
        let yb = (ya + len * (0.25 + 0.3 * h(s + 2))).min(y1 - 3.0);
        cv.lid(
            [x, ya],
            [x + hs(s + 3) * w * 0.05, yb],
            w * 0.012,
            OCHRE,
            0.9,
            s,
        );
    }
    // the inlaid border: a row of red and white dabs round the edge, as on the board's points
    let inset = w * 0.1;
    let n = 9;
    for k in 0..n {
        let y = y0 + inset + (len - 2.0 * inset) * k as f64 / (n - 1) as f64;
        for (q, x) in [hinge + inset, x1 - inset].iter().enumerate() {
            let c = if (k + q) % 2 == 0 { RED } else { WHITE };
            let s = 2150 + k as u32 * 3 + q as u32;
            cv.lid([*x, y - w * 0.02], [*x, y + w * 0.02], w * 0.03, c, 1.2, s);
        }
    }
    // the rosette: eight petals, red and white, round a brass dab
    let c = [(hinge + x1) * 0.5, (y0 + y1) * 0.5];
    let r = w * 0.2;
    for k in 0..8u32 {
        let a = k as f64 / 8.0 * std::f64::consts::TAU;
        let p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        let m = [c[0] + r * 0.25 * a.cos(), c[1] + r * 0.25 * a.sin()];
        let col = if k % 2 == 0 { RED } else { WHITE };
        cv.lid(m, p, r * 0.13, col, 1.2, 2100 + k);
    }
    cv.lid(
        [c[0] - 1.0, c[1]],
        [c[0] + 1.0, c[1]],
        r * 0.22,
        OCHRE,
        1.6,
        2200,
    );
}

/// One checker, its own strokes for its number. `lift` raises it (a larger shadow, a larger disc). A round
/// dab of paint, a curved stroke of the lighter tone laid round it as the brush turned, a thin rim; the black
/// left between it and its neighbours.
pub fn paint_checker(cv: &mut Canvas, at: [f64; 2], id: u8, lift: f64) {
    let r = cv.t.r * (1.0 + 0.1 * lift);
    let s = 5000 + id as u32 * 41;
    let white = id < 15;
    // its shadow: black paint where it stands over the points
    let sh = r * (0.08 + 0.25 * lift);
    cv.dab([at[0] + sh, at[1] + sh * 1.2], r * 1.0, BLACK, 0.9, s);
    let (body, tone, rim) = if white {
        (IVORY, WHITE, DARKBROWN)
    } else {
        (BLACK, DARKBROWN, OCHRE)
    };
    cv.dab(at, r * 0.9, body, 1.0, s + 1);
    // the lighter tone, swept round the upper left
    let a0 = -2.9 + hs(s + 2) * 0.3;
    let arc = |a: f64, k: f64| [at[0] + r * k * a.cos(), at[1] + r * k * a.sin()];
    for k in 0..3 {
        let (a, b) = (a0 + k as f64 * 0.55, a0 + (k + 1) as f64 * 0.55);
        cv.stroke(
            arc(a, 0.55),
            arc(b, 0.55),
            r * 0.2,
            r * 0.16,
            tone,
            1.0,
            s + 3 + k,
        );
    }
    cv.ring(
        at,
        r * 0.92,
        r * 0.07,
        rim,
        if white { 0.7 } else { 0.95 },
        14,
        s + 7,
    );
    // the centre's turned mark
    cv.dab(
        at,
        r * 0.16,
        if white { GREYWHITE } else { DARKBROWN },
        0.8,
        s + 20,
    );
}

/// The pips of a face, in the die's own frame (-1 to 1).
fn pips(face: u8) -> &'static [[f64; 2]] {
    const C: f64 = 0.52;
    match face {
        1 => &[[0.0, 0.0]],
        2 => &[[-C, -C], [C, C]],
        3 => &[[-C, -C], [0.0, 0.0], [C, C]],
        4 => &[[-C, -C], [C, -C], [-C, C], [C, C]],
        5 => &[[-C, -C], [C, -C], [0.0, 0.0], [-C, C], [C, C]],
        _ => &[[-C, -C], [C, -C], [-C, 0.0], [C, 0.0], [-C, C], [C, C]],
    }
}

/// A die: an ivory cube from above, `size` across, turned `angle`, `z` up in the air, its face's pips in
/// black; a spent one dimmer.
pub fn paint_die(cv: &mut Canvas, d: &crate::dice::Die, size: f64, seed: u32) {
    let lift = 1.0 + d.z / (size * 6.0);
    let half = size * 0.5 * lift;
    let alpha = if d.used { 0.4 } else { 1.0 };
    let (ca, sa) = (d.angle.cos(), d.angle.sin());
    let at = d.at;
    let p = |u: f64, v: f64| {
        [
            at[0] + (ca * u - sa * v) * half,
            at[1] + (sa * u + ca * v) * half,
        ]
    };
    // its shadow on the box's floor, further off the higher it is
    let off = size * 0.1 + d.z * 0.35;
    let sh = |q: [f64; 2]| [q[0] + off, q[1] + off * 1.3];
    cv.stroke_a(
        sh(p(-0.45, 0.0)),
        sh(p(0.45, 0.0)),
        half * 0.95,
        BLACK,
        0.85 * alpha,
        2.0,
        seed,
    );
    // the body: two broad strokes laid side by side, square at their ends
    for k in 0..3 {
        let v = (k as f64 - 1.0) * 0.36;
        let c = [IVORY, WHITE, IVORY][k];
        cv.stroke_a(
            p(-0.55, v),
            p(0.55, v),
            half * 0.5,
            c,
            alpha,
            2.4,
            seed + 1 + k as u32,
        );
    }
    for (k, q) in pips(d.face).iter().enumerate() {
        let c = p(q[0] * 0.95, q[1] * 0.95);
        cv.dab(c, half * 0.13, BLACK, alpha, seed + 10 + k as u32);
    }
}

/// A mark where a lifted checker may go: a stroke of vermilion across the foot of the point.
pub fn paint_mark(cv: &mut Canvas, at: [f64; 2], dir: f64, k: f64, seed: u32) {
    let w = cv.t.cw * 0.42;
    let y = at[1] + dir * cv.t.cw * 0.12;
    cv.stroke_a(
        [at[0] - w, y],
        [at[0] + w, y + dir * cv.t.cw * 0.1],
        cv.t.cw * 0.13,
        RED,
        k,
        1.3,
        seed,
    );
    cv.stroke_a(
        [at[0] - w * 0.4, y + dir * cv.t.cw * 0.02],
        [at[0] + w * 0.5, y + dir * cv.t.cw * 0.08],
        cv.t.cw * 0.05,
        ROSE,
        k * 0.8,
        1.0,
        seed + 1,
    );
}

/// The toy's strength: three cups of wine, as many full as it plays hard.
pub fn paint_cups(cv: &mut Canvas, full: usize) {
    for k in 0..3 {
        let c = cv.t.cup(k);
        let r = cv.t.cw * 0.4;
        let s = 7000 + k as u32 * 13;
        if k < full {
            cv.dab(c, r * 0.8, WINE, 1.0, s);
            cv.dab([c[0] - r * 0.2, c[1] - r * 0.2], r * 0.25, RED, 0.8, s + 1);
        }
        cv.ring(c, r * 0.92, r * 0.11, WHITE, 1.0, 16, s + 2);
    }
}

/// A side's score, chalked up as a tavern keeps a tab: four strokes and the fifth across.
pub fn paint_tally(cv: &mut Canvas, side: u8, points: u32) {
    let t = cv.t;
    let start = [t.col_x(0), t.mid[1] - t.cw * 0.55];
    let len = t.cw * 0.55;
    let gap = t.cw * 0.2;
    for k in 0..points.min(40) {
        let group = (k / 5) as f64;
        let i = k % 5;
        let x = start[0] + group * (gap * 4.0 + t.cw * 0.4) + i as f64 * gap;
        let s = 8000 + side as u32 * 500 + k * 7;
        let (a, b) = if i == 4 {
            (
                [x - gap * 4.3, start[1] - len * 0.15],
                [x + gap * 0.1, start[1] - len * 0.85],
            )
        } else {
            ([x, start[1]], [x + hs(s) * 1.5, start[1] - len])
        };
        let (a, b) = (t.facing(side, a), t.facing(side, b));
        cv.stroke(a, b, t.cw * 0.045, t.cw * 0.03, WHITE, 0.8, s);
    }
}

/// Where a still life lies: a fraction across the box and up or down the strip, as its player sees it.
struct Lay {
    t: Table,
    side: u8,
    x0: f64,
    w: f64,
    y: f64,
    k: f64,
}

impl Lay {
    fn at(&self, fx: f64, dy: f64) -> [f64; 2] {
        self.t
            .facing(self.side, [self.x0 + self.w * fx, self.y + dy * self.k])
    }
}

/// A still life at each end of the table, facing its player, as on Pirosmani's tavern signs and feast
/// tables: a shoti loaf, a fish, a jug of wine and a cup, radishes and herbs, each a few strokes.
pub fn paint_feast(cv: &mut Canvas) {
    let t = cv.t;
    let [x0, y0, x1, y1] = t.frame;
    // the strip between the box's end and the screen's (clear of the top's buttons and the home bar)
    let room = (t.sheet[1] - y1 - t.sheet[1] * 0.045).min(y0 - t.sheet[1] * 0.064);
    if room < t.cw * 1.2 {
        return;
    }
    // the feast lies on the cloth, not in the box: it stays where it is while the box shuts
    let fold = std::mem::replace(&mut cv.fold, 0.0);
    for side in 0..2u8 {
        let l = Lay {
            t,
            side,
            x0,
            w: x1 - x0,
            y: y1 + room * 0.5,
            k: room.min(t.cw * 3.0),
        };
        let s = 12_000 + side as u32 * 1000;
        loaf(cv, &l, s);
        fish(cv, &l, s + 10);
        jug(cv, &l, s + 30);
        greens(cv, &l, s + 50);
    }
    cv.fold = fold;
}

/// The shoti: a long loaf pointed at both ends.
fn loaf(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    let (a, m, b) = (l.at(0.08, 0.05), l.at(0.2, -0.05), l.at(0.32, 0.05));
    cv.stroke(m, a, k * 0.2, k * 0.03, OCHRE, 1.6, s);
    cv.stroke(m, b, k * 0.2, k * 0.03, OCHRE, 1.6, s + 1);
    cv.stroke(
        l.at(0.13, -0.06),
        l.at(0.27, -0.06),
        k * 0.05,
        k * 0.02,
        [0.93, 0.8, 0.52],
        1.0,
        s + 2,
    );
}

/// A fish: its body two tapering strokes from the belly, its tail, its eye.
fn fish(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    let (head, belly, tail) = (l.at(0.37, 0.0), l.at(0.45, 0.02), l.at(0.54, -0.02));
    cv.stroke(belly, head, k * 0.16, k * 0.05, GREYWHITE, 1.5, s);
    cv.stroke(belly, tail, k * 0.16, k * 0.03, GREYWHITE, 1.5, s + 1);
    cv.stroke(
        l.at(0.41, 0.07),
        l.at(0.5, 0.06),
        k * 0.05,
        k * 0.02,
        ROSE,
        1.0,
        s + 2,
    );
    cv.stroke(
        tail,
        l.at(0.58, -0.14),
        k * 0.06,
        k * 0.02,
        GREYWHITE,
        1.0,
        s + 3,
    );
    cv.stroke(
        tail,
        l.at(0.58, 0.1),
        k * 0.06,
        k * 0.02,
        GREYWHITE,
        1.0,
        s + 4,
    );
    cv.dab(l.at(0.385, -0.03), k * 0.025, BLACK, 1.0, s + 5);
}

/// A clay jug of wine, its neck and the light on it, and a cup.
fn jug(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    cv.dab(l.at(0.66, 0.1), k * 0.27, BROWN, 1.0, s);
    cv.dab(l.at(0.66, -0.04), k * 0.18, BROWN, 1.0, s + 9);
    cv.ring(
        l.at(0.715, -0.02),
        k * 0.1,
        k * 0.025,
        DARKBROWN,
        1.0,
        5,
        s + 11,
    );
    cv.stroke(
        l.at(0.66, -0.06),
        l.at(0.66, -0.3),
        k * 0.07,
        k * 0.06,
        BROWN,
        1.6,
        s + 1,
    );
    cv.stroke(
        l.at(0.645, -0.05),
        l.at(0.648, 0.18),
        k * 0.05,
        k * 0.02,
        OCHRE,
        0.9,
        s + 2,
    );
    cv.ring(
        l.at(0.66, -0.31),
        k * 0.07,
        k * 0.02,
        DARKBROWN,
        1.0,
        8,
        s + 3,
    );
    let cup = l.at(0.75, 0.12);
    cv.dab(cup, k * 0.1, WINE, 1.0, s + 4);
    cv.ring(cup, k * 0.11, k * 0.02, WHITE, 1.0, 10, s + 5);
}

/// Radishes with their leaves, and a bunch of herbs.
fn greens(cv: &mut Canvas, l: &Lay, s: u32) {
    let k = l.k;
    for (j, fx) in [0.82, 0.86].iter().enumerate() {
        let r = l.at(*fx, 0.12);
        let q = s + j as u32 * 5;
        cv.dab(r, k * 0.07, RED, 1.0, q);
        cv.stroke(
            r,
            l.at(*fx + 0.005, 0.24),
            k * 0.02,
            k * 0.005,
            WHITE,
            0.9,
            q + 1,
        );
        for (n, dx) in [-0.02, 0.0, 0.02].iter().enumerate() {
            cv.stroke(
                r,
                l.at(*fx + dx, -0.2),
                k * 0.025,
                k * 0.01,
                GREEN,
                0.9,
                q + 2 + n as u32,
            );
        }
    }
    for q in 0..5u32 {
        let base = l.at(0.92, 0.18);
        let tip = l.at(0.9 + q as f64 * 0.012, -0.22 + h(s + 20 + q) * 0.1);
        let c = if q % 2 == 0 {
            GREEN
        } else {
            [0.32, 0.45, 0.22]
        };
        cv.stroke(base, tip, k * 0.03, k * 0.008, c, 0.8, s + 20 + q);
    }
}

/// A ring at the slot a lifted checker would land in.
pub fn paint_slot(cv: &mut Canvas, at: [f64; 2], seed: u32) {
    let r = cv.t.r;
    cv.ring(at, r * 0.78, r * 0.09, RED, 0.9, 12, seed);
}
