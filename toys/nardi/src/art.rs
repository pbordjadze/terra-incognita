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
/// The dark checkers: a walnut brown, dark but standing off the black of the box, and its light.
pub const WALNUT: Rgb = [0.25, 0.14, 0.075];
pub const WALNUT_LIGHT: Rgb = [0.5, 0.31, 0.16];
/// The fields' floor boards: a honey wood lighter than the rails, so the dice and the walnut checkers both
/// stand off it.
pub const FLOOR: Rgb = [0.55, 0.37, 0.18];
pub const FLOOR_LIGHT: Rgb = [0.62, 0.43, 0.22];
pub const FLOOR_DARK: Rgb = [0.46, 0.3, 0.14];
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
    // the rails, laid as the points are: a wide brush dragged along the wood in long runs, each
    // run fraying where its load gives out and the next laid over its end, the light and the dark wood in
    // runs of their own beside it, the black of the cloth left in the gaps
    let mut seed = 11u32;
    for (lo, hi) in [(x0, hinge - t.bar_w * 0.5), (hinge + t.bar_w * 0.5, x1)] {
        for y in [y0 + rail * 0.5, y1 - rail * 0.5] {
            seed += 97;
            rail_run(cv, [lo, y], [hi, y], rail * 0.5, seed);
        }
    }
    // the outer side rails and the hinge's two edges, down the box
    for (x, k0) in [
        (x0 + rail * 0.5, 0u32),
        (x1 - rail * 0.5, 1),
        (hinge - t.bar_w * 0.24, 2),
        (hinge + t.bar_w * 0.24, 3),
    ] {
        let w = if k0 >= 2 { t.bar_w * 0.24 } else { rail * 0.5 };
        seed += 131;
        rail_run(cv, [x, y0], [x, y1], w, seed + k0);
    }
    // each player's field, floored in boards of a lighter wood: the dice are thrown on its left half, its
    // borne-off checkers laid on its right
    for side in 0..2u8 {
        let f = t.field(side);
        for (lo, hi) in [(f[0], hinge - t.bar_w * 0.5), (hinge + t.bar_w * 0.5, f[2])] {
            seed += 211;
            paint_floor(cv, [lo, f[1], hi, f[3]], seed);
        }
    }
    // each player's dice tray, a low frame of the same wood in its half of the middle, toward its left
    for side in 0..2u8 {
        let [l, tp, r, bt] = t.dice_rect(side);
        let e = t.r * 0.15;
        let (l, tp, r, bt) = (l - e, tp - e, r + e, bt + e);
        let w = rail * 0.2;
        for (k, (a, b)) in [
            ([l, tp], [r, tp]),
            ([r, tp], [r, bt]),
            ([r, bt], [l, bt]),
            ([l, bt], [l, tp]),
        ]
        .into_iter()
        .enumerate()
        {
            seed += 41;
            rail_run(cv, a, b, w, seed + k as u32);
        }
    }
    // the fields: a strip of the same wood across the middle, parting the near player's from the far's
    let c = t.centre()[1];
    for (lo, hi) in [
        (x0 + rail, hinge - t.bar_w * 0.5),
        (hinge + t.bar_w * 0.5, x1 - rail),
    ] {
        seed += 53;
        rail_run(cv, [lo, c], [hi, c], rail * 0.32, seed);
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

/// A floor of boards across `rect` (left, top, right, bottom): each board a row of long brush runs laid
/// side to side in the floor's honey wood, a second loading lighter or darker here and there, the black
/// left in thin seams between the boards, and a few dark streaks of grain dragged along them.
fn paint_floor(cv: &mut Canvas, rect: [f64; 4], seed: u32) {
    let [l, tp, r, bt] = rect;
    let cw = cv.t.cw;
    let board = cw * 0.85;
    let rows = ((bt - tp) / board).ceil().max(1.0) as u32;
    let bh = (bt - tp) / rows as f64;
    for row in 0..rows {
        let y = tp + bh * (row as f64 + 0.5);
        let s0 = seed + row * 53;
        let mut u = l - cw * 0.3 * h(s0);
        let mut k = 0u32;
        while u < r {
            let s = s0 + k * 11;
            let len = cw * (2.2 + 2.0 * h(s));
            let end = (u + len).min(r);
            let c = match (s / 3) % 6 {
                0 => FLOOR_LIGHT,
                1 => FLOOR_DARK,
                _ => FLOOR,
            };
            let w = bh * 0.56;
            cv.stroke(
                [u.max(l + w * 0.4), y + hs(s + 1) * bh * 0.04],
                [end - w * 0.3, y + hs(s + 2) * bh * 0.05],
                w,
                w * (0.85 + 0.1 * h(s + 3)),
                c,
                1.5 + 0.2 * hs(s + 4),
                s,
            );
            // its grain: a thin dark streak along the board, and now and then a light one
            let (gc, gw) = if h(s + 5) < 0.7 {
                (FLOOR_DARK, 0.07)
            } else {
                (OCHRE, 0.05)
            };
            let gy = y + hs(s + 6) * bh * 0.25;
            cv.stroke(
                [u + len * 0.1, gy],
                [end - len * 0.15, gy + hs(s + 7) * bh * 0.08],
                bh * gw,
                bh * gw * 0.5,
                gc,
                0.75,
                s + 8,
            );
            u += len * 0.7;
            k += 1;
        }
    }
}

/// A run of wood from `a` to `b`, `w` half-wide: the brown laid in long overlapping strokes, as the points
/// are, each narrowing a little and fraying as its load runs out, then a run of the light along one edge and of the dark
/// along the other, the strokes shorter and thinner, gaps of black left between them.
fn rail_run(cv: &mut Canvas, a: [f64; 2], b: [f64; 2], w: f64, seed: u32) {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3);
    let d = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
    let n = [-d[1], d[0]];
    let cw = cv.t.cw;
    let at = |u: f64, v: f64| [a[0] + d[0] * u + n[0] * v, a[1] + d[1] * u + n[1] * v];
    for (c, off, fw, load, step) in [
        (BROWN, 0.0, 1.0, 1.2, 4.2),
        (OCHRE, -0.4, 0.26, 0.75, 3.0),
        (DARKBROWN, 0.5, 0.28, 0.85, 3.6),
    ] {
        let mut u = -cw * 0.2 * h(seed);
        let mut k = 0u32;
        while u < len {
            let s = seed + k * 7 + (off * 10.0) as u32;
            let l = cw * step * (0.75 + 0.5 * h(s));
            let v0 = off * w + hs(s + 1) * w * 0.06;
            let v1 = v0 + hs(s + 2) * w * 0.08;
            let end = (u + l).min(len + cw * 0.1);
            cv.stroke(
                at(u.max(-cw * 0.05), v0),
                at(end, v1),
                w * fw,
                w * fw * (0.8 + 0.12 * h(s + 3)),
                c,
                load + 0.2 * hs(s + 4),
                s,
            );
            // the next run is laid over this one's frayed end
            u += l * (0.8 + 0.1 * h(s + 5));
            k += 1;
        }
    }
}

/// One point: a long triangle laid as Pirosmani laid a sign's letters, in several long strokes of a flat
/// brush side by side from the base to the tip, each from its own loading (one runs dry early and leaves
/// the black in a streak, one carries a second, lighter or darker mix of the colour), so the bristles' marks
/// run down its length and its tip frays.
fn paint_point(cv: &mut Canvas, i: usize) {
    let t = cv.t;
    let (b, dir) = t.base(i);
    let len = t.depth * 0.97;
    let (top, col) = crate::table::place(i);
    let red = (col + usize::from(top)) % 2 == 0;
    let (c0, light, dark) = if red {
        (RED, ROSE, [0.55, 0.11, 0.06])
    } else {
        (GREYWHITE, WHITE, [0.6, 0.58, 0.53])
    };
    let s = 1000 + i as u32 * 31;
    let hw = t.cw * 0.47;
    // the strokes, from one edge of the base to the other, each running to the tip's side of the middle
    let n = 6u32;
    for k in 0..n {
        let f = (k as f64 + 0.5) / n as f64 * 2.0 - 1.0;
        let sk = s + k * 5;
        // how far down this stroke reaches before it gives out: the middle ones to the tip
        let reach = len * (1.0 - 0.55 * f.abs() - 0.08 * h(sk));
        let x0 = b[0] + f * hw * 0.86;
        let x1 = b[0] + f * hw * (1.0 - reach / len) * 0.86 + hs(sk + 1) * 0.6;
        let c = if h(sk + 2) < 0.22 { dark } else { c0 };
        cv.stroke(
            [x0, b[1]],
            [x1, b[1] + dir * reach],
            hw / n as f64 * 1.45,
            0.45,
            c,
            0.85 + 0.45 * h(sk + 3),
            sk,
        );
    }
    // the tip: one thin stroke carried to the point
    cv.stroke(
        [b[0], b[1] + dir * len * 0.4],
        [b[0] + hs(s) * 0.8, b[1] + dir * len],
        hw * 0.14,
        0.35,
        c0,
        1.3,
        s + 40,
    );
    // a second loading of the lighter mix dragged down one side, and a thin dark one down the other
    cv.stroke(
        [b[0] - hw * 0.35, b[1] + dir * len * 0.02],
        [b[0] - hw * 0.05, b[1] + dir * len * 0.62],
        hw * 0.13,
        0.4,
        light,
        0.65 + 0.2 * h(s + 41),
        s + 42,
    );
    cv.stroke(
        [b[0] + hw * 0.5, b[1] + dir * len * 0.03],
        [b[0] + hw * 0.12, b[1] + dir * len * 0.5],
        hw * 0.07,
        0.3,
        dark,
        0.6,
        s + 43,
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
        (WALNUT, WALNUT_LIGHT, OCHRE)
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
        if white { GREYWHITE } else { BLACK },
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
    let off = size * 0.06 + d.z * 0.22;
    let sh = |q: [f64; 2]| [q[0] + off, q[1] + off * 1.2];
    cv.stroke_a(
        sh(p(-0.4, 0.0)),
        sh(p(0.4, 0.0)),
        half * 0.85,
        BLACK,
        0.45 * alpha,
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

/// A side's score, chalked up as a tavern keeps a tab: four strokes and the fifth across.
pub fn paint_tally(cv: &mut Canvas, side: u8, points: u32) {
    let t = cv.t;
    let start = t.tally(0);
    let len = t.cw * 0.75;
    let gap = t.cw * 0.24;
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
        cv.stroke(a, b, t.cw * 0.07, t.cw * 0.045, WHITE, 0.9, s);
    }
}

/// A game's count, chalked big across the winner's tray as it is won, the way the tab is chalked on a
/// tavern's board: a long stroke a point (two for a mars) drawn down in turn as `u` goes 0 to 1, then a line
/// struck under them. The chalk is laid over a smear of the tray's dark, so it stands on the boards.
pub fn paint_count(cv: &mut Canvas, winner: u8, points: u8, u: f64) {
    let t = cv.t;
    let f = t.dice_rect(0);
    let n = points.clamp(1, 3) as usize;
    let tall = (f[3] - f[1]) * 0.9;
    let mid = [(f[0] + f[2]) * 0.5, (f[1] + f[3]) * 0.5 - tall * 0.04];
    let gap = (f[2] - f[0]) * 0.3;
    // the strokes take the first three quarters, the line under them the rest
    let parts = n as f64 + 1.0;
    let chalk = |cv: &mut Canvas, a: [f64; 2], e: [f64; 2], w: f64, s: u32| {
        let (a, e) = (t.facing(winner, a), t.facing(winner, e));
        cv.stroke(a, e, w * 1.25, w, DARKBROWN, 1.1, s + 1);
        cv.stroke(a, e, w, w * 0.7, WHITE, 0.85, s);
        cv.stroke(a, e, w * 0.35, w * 0.2, GREYWHITE, 0.6, s + 3);
    };
    for k in 0..n {
        let v = ((u * parts - k as f64) * 1.2).clamp(0.0, 1.0);
        if v <= 0.0 {
            return;
        }
        let s = 8700 + winner as u32 * 50 + k as u32 * 7;
        let x = mid[0] + (k as f64 - (n as f64 - 1.0) * 0.5) * gap;
        let a = [x + tall * 0.1, mid[1] - tall * 0.5];
        let b = [x - tall * 0.1, mid[1] + tall * 0.42];
        let e = [a[0] + (b[0] - a[0]) * v, a[1] + (b[1] - a[1]) * v];
        chalk(cv, a, e, t.cw * 0.34, s);
    }
    let v = ((u * parts - n as f64) * 1.2).clamp(0.0, 1.0);
    if v > 0.0 {
        let half = gap * (n as f64 * 0.5 + 0.35);
        let y = mid[1] + tall * 0.5;
        let a = [mid[0] - half, y + tall * 0.02];
        let e = [a[0] + 2.0 * half * v, y - tall * 0.03 * v];
        chalk(cv, a, e, t.cw * 0.2, 8790 + winner as u32);
    }
}

/// A ring at the slot a lifted checker would land in.
pub fn paint_slot(cv: &mut Canvas, at: [f64; 2], seed: u32) {
    let r = cv.t.r;
    cv.ring(at, r * 0.78, r * 0.09, RED, 0.9, 12, seed);
}
