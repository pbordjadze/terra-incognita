//! What doesn't move on the field, drawn from above in pen and ink: the grass, the dry stone walls round it
//! and the two wings that run in from them to each pen, a five-barred gate in each side wall, the rough
//! ground beyond the wings, and the pens' hurdles. A held drawing in a cartoon still boils if it is traced
//! again for every sheet; this one is traced on a few sheets (`lib.rs` keeps them) and they come round in
//! turn, so the walls are never still and never cost a new tracing.
//!
//! A dry stone wall is built "course by course", its two faces of stones packed between with hearting, and
//! topped with coping stones set on edge across it (`SOURCES.md`). From above that is what shows: the row of
//! copes across the top, alternately taller and shorter, and either side of it the courses of the battered
//! face stepping out, each stone its own lump of outline, the joints between them dark.

use crate::field::{Field, GATE, PEN_W};
use crate::flock::Rng;
use crate::ink::{at, Pen};

/// Half a wall's width at its foot (m).
const FOOT: f64 = crate::field::WALL;
/// The copes' half-length across the wall (m).
const COPE: f64 = 0.24;

/// Where the field gates hang: a stretch of side wall (x sign, y from, y to) each, one on each side, turned
/// half round from each other so both players see one.
fn field_gates() -> [(f64, f64, f64); 2] {
    [(-1.0, 1.4, 4.6), (1.0, -4.6, -1.4)]
}

/// Everything still: grass, walls and gates, the rough and the hurdles.
pub fn ground(pen: &mut Pen, f: Field) {
    grass(pen, f);
    rough(pen, f);
    let mut rng = Rng::new(1873);
    let (hw, hl) = (f.hw - 0.1, f.hl - 0.1);
    for (sx, y0, y1) in field_gates() {
        // the side wall in two lengths, the gate between
        wall(pen, &mut rng, [sx * hw, -hl], [sx * hw, y0], false);
        wall(pen, &mut rng, [sx * hw, y1], [sx * hw, hl], false);
        gate(pen, [sx * hw, y0], [sx * hw, y1]);
    }
    wall(pen, &mut rng, [-hw, -hl], [hw, -hl], false);
    wall(pen, &mut rng, [-hw, hl], [hw, hl], false);
    for k in 0..2 {
        for w in f.wings(k) {
            wall(pen, &mut rng, [w[0], w[1]], [w[2], w[3]], true);
        }
        for h in f.hurdles(k) {
            // the pen's back and sides; its front either side of the gate (the gate is drawn each sheet)
            hurdle(pen, [h[0], h[1]], [h[2], h[3]]);
        }
    }
}

/// Tufts of three short strokes over the field, where each is fixed; none beyond the wings or in a pen.
fn grass(pen: &mut Pen, f: Field) {
    let mut place = Rng::new(1925);
    let gap = 3.0;
    let nx = (f.hw * 2.0 / gap).ceil() as i64;
    let ny = (f.hl * 2.0 / gap).ceil() as i64;
    for j in 0..=ny {
        for i in 0..=nx {
            let p = [
                -f.hw + (i as f64 + place.unit()) * gap,
                -f.hl + (j as f64 + place.unit()) * gap,
            ];
            let size = 0.25 + 0.2 * place.unit();
            let off = p[0].abs() > f.hw - 1.0 || p[1].abs() > f.hl - 1.0;
            let beyond = f.onto(p, 0.6) != p || f.inside(0, p, -0.6) || f.inside(1, p, -0.6);
            if off || beyond || place.unit() < 0.25 {
                continue;
            }
            for a in [-0.5f64, 0.0, 0.5] {
                let d = [a.sin() * size, a.cos() * size];
                pen.faint(p, [p[0] + d[0] * 0.6, p[1] + d[1]], 0.8, 0.6);
            }
        }
    }
}

/// The rough beyond each wing, no one's ground: rushes in short close strokes, thinning toward the end.
fn rough(pen: &mut Pen, f: Field) {
    let mut place = Rng::new(1966);
    for k in 0..2 {
        let (_, face) = f.front(k);
        let end = -face * (f.hl - 0.7);
        for sx in [-1.0, 1.0] {
            let mut x = PEN_W * 0.5 + 0.6;
            while x < f.hw - 0.6 {
                if let Some(y) = f.wing_y(k, x) {
                    let mut v = y - face * (FOOT + 0.35);
                    while (v - end) * face > 0.0 {
                        let p = [sx * (x + place.signed() * 0.15), v];
                        let lean = place.signed() * 0.12;
                        pen.faint(p, [p[0] + lean, p[1] + 0.32 * face], 0.7, 0.45);
                        pen.faint(p, [p[0] + lean + 0.1, p[1] + 0.26 * face], 0.7, 0.45);
                        v -= face * (0.55 + 0.3 * place.unit());
                    }
                }
                x += 0.5 + 0.2 * place.unit();
            }
        }
    }
}

/// A dry stone wall from `a` to `b` (its middle line), drawn stone by stone: the dark of the wall's gaps
/// brushed in first along its length, then every stone over it left the paper's white inside its outline,
/// so the joints between them stay black. The field's own walls round its edge (`near` false) are drawn
/// lighter, as a cartoonist keeps the background's line thin so the figures carry: no dark between the
/// stones but a hairline under the copes, the stones' outlines finer, so the field breathes; the wings,
/// which the sheep are worked against, keep the full dark.
fn wall(pen: &mut Pen, rng: &mut Rng, a: [f64; 2], b: [f64; 2], near: bool) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    if !(l > 0.2 && l.is_finite()) {
        return;
    }
    let t = [d[0] / l, d[1] / l];
    // the gaps' dark, the width of the wall's foot
    let n = (l / 2.0).ceil() as usize;
    let (s0, s1) = (FOOT * 0.9, (l - FOOT * 0.9).max(FOOT * 0.9));
    let (dark, ink) = if near {
        (FOOT * 0.9, 0.8)
    } else {
        (COPE * 0.45, 0.5)
    };
    for i in 0..n {
        let u0 = s0 + (s1 - s0) * i as f64 / n as f64;
        let u1 = s0 + (s1 - s0) * (i + 1) as f64 / n as f64;
        pen.brush(at(a, t, u0, 0.0), at(a, t, u1, 0.0), dark);
    }
    // the faces: two courses each side, the outer stepping out (the batter), their joints staggered
    for side in [1.0, -1.0] {
        for (inner, outer) in [(COPE + 0.03, FOOT)] {
            let mut u = rng.unit() * 0.3;
            while u < l - 0.12 {
                let len = (0.32 + 0.4 * rng.unit()).min(l - u);
                stone(
                    pen,
                    rng,
                    a,
                    t,
                    u + 0.025,
                    u + len - 0.025,
                    side * (inner + 0.02),
                    side * (outer - 0.015),
                    ink,
                );
                u += len;
            }
        }
    }
    // the copes: slabs on edge across the top, cock and hen (every third stands taller)
    let mut u = 0.06;
    let mut i = 0;
    while u < l - 0.08 {
        let h = COPE
            * if i % 3 == 0 {
                1.15
            } else {
                0.85 + 0.15 * rng.unit()
            };
        let w = 0.08 + 0.05 * rng.unit();
        stone(pen, rng, a, t, u, u + w * 2.0, -h, h, ink);
        u += w * 2.0 + 0.04 + 0.04 * rng.unit();
        i += 1;
    }
}

/// One stone of a wall: an irregular five-sided lump between `u0` and `u1` along the wall (from `a`, along
/// `t`) and `v0` to `v1` across it, its inside the paper's white, its outline in pen.
#[allow(clippy::too_many_arguments)] // a stone is where it lies along and across its wall, as a hand lays it
fn stone(
    pen: &mut Pen,
    rng: &mut Rng,
    a: [f64; 2],
    t: [f64; 2],
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
    ink: f64,
) {
    let (lu, lv) = (u1 - u0, v1 - v0);
    let j = |r: &mut Rng, k: f64| r.signed() * k;
    let corners = [
        [u0 + j(rng, 0.12) * lu.abs(), v0 + j(rng, 0.1) * lv.abs()],
        [u0 + (0.4 + j(rng, 0.15)) * lu, v0 + j(rng, 0.12) * lv.abs()],
        [u1 + j(rng, 0.1) * lu.abs(), v0 + (0.2 + j(rng, 0.1)) * lv],
        [u1 + j(rng, 0.12) * lu.abs(), v1 + j(rng, 0.1) * lv.abs()],
        [u0 + (0.55 + j(rng, 0.2)) * lu, v1 + j(rng, 0.08) * lv.abs()],
    ];
    let mut pts = [[0.0; 2]; 6];
    for (q, c) in pts.iter_mut().zip(corners.iter().cycle()) {
        *q = at(a, t, c[0], c[1]);
    }
    // white inside: a dab of paper the stone's length, as thick as it is narrow
    let (mu, mv) = ((u0 + u1) * 0.5, (v0 + v1) * 0.5);
    let r = (lu.abs().min(lv.abs()) * 0.42).max(0.02);
    let along = lu.abs() >= lv.abs();
    let (p, q) = if along {
        (at(a, t, u0 + r, mv), at(a, t, u1 - r, mv))
    } else {
        (
            at(a, t, mu, v0 + r * lv.signum()),
            at(a, t, mu, v1 - r * lv.signum()),
        )
    };
    pen.dab(p, q, r, 1.0);
    pen.path(&pts, ink);
}

/// A five-barred field gate hung between two stone gateposts, shut, seen from above: its top rail and the
/// posts.
fn gate(pen: &mut Pen, a: [f64; 2], b: [f64; 2]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let t = [d[0] / l, d[1] / l];
    for (c, dir) in [(a, 1.0), (b, -1.0)] {
        // a gatepost: a big squared stone, its top hatched
        let m = at(c, t, dir * 0.22, 0.0);
        pen.outline(m, t, 0.24, 0.3, 1.4, 0, 0.0);
        for h in [-0.1, 0.0, 0.1] {
            pen.faint(
                at(m, t, h - 0.08, -0.18),
                at(m, t, h + 0.08, 0.18),
                0.9,
                0.9,
            );
        }
    }
    let (s, e) = (at(a, t, 0.5, 0.0), at(b, t, -0.5, 0.0));
    let n = [-t[1] * 0.07, t[0] * 0.07];
    pen.line([s[0] + n[0], s[1] + n[1]], [e[0] + n[0], e[1] + n[1]], 1.4);
    pen.line([s[0] - n[0], s[1] - n[1]], [e[0] - n[0], e[1] - n[1]], 1.4);
    // the hinge irons and the latch
    pen.dot(at(s, t, 0.06, 0.0), 0.07, 0.0);
    pen.dot(at(e, t, -0.06, 0.0), 0.07, 0.0);
}

/// A hurdle: two rails and the bars across them, from `a` to `b` (a gate is one hurdle hung on a post).
pub fn hurdle(pen: &mut Pen, a: [f64; 2], b: [f64; 2]) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-6);
    let n = [-d[1] / l * 0.09, d[0] / l * 0.09];
    pen.line([a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], 1.3);
    pen.line([a[0] - n[0], a[1] - n[1]], [b[0] - n[0], b[1] - n[1]], 1.3);
    let bars = (l / 0.6).ceil() as usize;
    for i in 0..=bars {
        let u = i as f64 / bars as f64;
        let c = [a[0] + d[0] * u, a[1] + d[1] * u];
        pen.line(
            [c[0] + n[0] * 1.8, c[1] + n[1] * 1.8],
            [c[0] - n[0] * 1.8, c[1] - n[1] * 1.8],
            1.0,
        );
    }
    pen.dot(a, 0.09, 0.0);
    pen.dot(b, 0.09, 0.0);
}

/// Seat k's pen gate: a hurdle hung on the post at the player's left, open toward the field (or shut).
pub fn pen_gate(pen: &mut Pen, f: Field, k: usize, shut: bool) {
    let (front, face) = f.front(k);
    let side = crate::field::left(k);
    let hinge = [side * GATE * 0.5, front];
    let tip = if shut {
        [-side * GATE * 0.5, front]
    } else {
        [hinge[0] + side * 0.35, front + face * GATE * 0.95]
    };
    hurdle(pen, hinge, tip);
}
