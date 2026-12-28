//! The board and the water, drawn as the 1928 film drew its North: a black ground cut with white lines,
//! the way an engraver cuts bone and the cut is rubbed dark (here the other way about, the cut white on
//! black, as the film's own frames have it). The board (sky, sun, the far ridge with its larches, the
//! slope's tussocks, the near bank) is drawn once; the water's lines are drawn again for every drawing,
//! by hand, so they never sit quite still.

use crate::cel::{INK, WHITE};
use crate::view::{elevation, View, FAR_EDGE, NEAR_EDGE, RIDGE, RIDGE_E, Z_BOTTOM};
use toy_kit::paint::Painter;

/// A small hash: the same strokes every time the board is drawn.
fn h(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// A cut that swells and tapers: a curve from `a` bending by `bend` to `b`, widest `w` (px) a third of
/// the way along, in `n` pieces.
fn cut(p: &mut Painter, a: [f32; 2], b: [f32; 2], bend: f32, w: f32, n: usize, c: [f32; 4]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let nrm = [-dy, dx];
    let at = |t: f32| {
        let s = 4.0 * t * (1.0 - t) * bend;
        [a[0] + dx * t + nrm[0] * s, a[1] + dy * t + nrm[1] * s]
    };
    for i in 0..n {
        let t0 = i as f32 / n as f32;
        let t1 = (i + 1) as f32 / n as f32;
        let tm = (t0 + t1) * 0.5;
        let swell = if tm < 0.33 {
            0.35 + 0.65 * tm / 0.33
        } else {
            1.0 - 0.85 * (tm - 0.33) / 0.67
        };
        p.line(at(t0), at(t1), (w * swell).max(0.35), 0.7, c);
    }
}

/// The ridge's height at `x` (m): the far skyline, a little broken.
pub fn ridge_e(x: f32) -> f32 {
    RIDGE_E + (x * 0.031).sin() * 3.0 + (x * 0.083 + 1.3).sin() * 1.4 + (x * 0.19).sin() * 0.5
}

/// The sun's point (px) and radius: low over the far ridge, as at the ends of an autumn day.
pub fn sun(v: &View) -> ([f32; 2], f32) {
    ([v.w * 0.7, v.yh - v.h * 0.085], v.w.min(v.h) * 0.05)
}

/// The whole board: cleared black by the painter's render, then these.
pub fn board(p: &mut Painter, v: &View) {
    sky(p, v);
    far_slope(p, v);
    ridge_line(p, v);
    near_bank(p, v);
    shores(p, v);
}

fn sky(p: &mut Painter, v: &View) {
    let k = v.ppp;
    let (c, r) = sun(v);
    // the sun: a white disc cut across with black lines, a ring round it
    p.disc(c, r, 0.8, WHITE);
    let mut y = c[1] - r * 0.6;
    let mut i = 0;
    while y < c[1] + r {
        let half = (r * r - (y - c[1]) * (y - c[1])).max(0.0).sqrt();
        if i > 0 {
            p.line(
                [c[0] - half, y],
                [c[0] + half, y],
                0.5 * k + i as f32 * 0.18 * k,
                0.6,
                INK,
            );
        }
        y += r * 0.22;
        i += 1;
    }
    p.ring(c, r * 1.45, 1.0 * k, 0.7, WHITE);
    // the evening's streaks: long cuts lying along the sky, more and finer toward the horizon
    for i in 0..70u32 {
        let t = h(i, 1);
        // (all above the ridge's lowest point, so none runs across the slope)
        let top = v.px(0.0, RIDGE, RIDGE_E - 4.0)[1];
        let y = top * (0.12 + 0.86 * t.powf(0.6));
        let len = v.w * (0.12 + 0.3 * h(i, 2)) * (0.5 + t);
        let x = -0.1 * v.w + h(i, 3) * v.w * 1.2;
        let w = (0.6 + 1.4 * (1.0 - t)) * k;
        if (x + len * 0.5 - c[0]).abs() < r * 1.7 && (y - c[1]).abs() < r * 1.7 {
            continue;
        }
        cut(
            p,
            [x, y],
            [x + len, y + (h(i, 4) - 0.5) * 10.0 * k],
            0.06 * (h(i, 5) - 0.5),
            w,
            10,
            WHITE,
        );
    }
}

/// The far slope between the water and the ridge: tussocks cut as small flames, in perspective.
fn far_slope(p: &mut Painter, v: &View) {
    let k = v.ppp;
    for i in 0..900u32 {
        let z = FAR_EDGE + 2.0 + (RIDGE - FAR_EDGE - 4.0) * h(i, 11).powf(0.8);
        let hw = v.half_width(z) * 1.05;
        let x = (h(i, 12) * 2.0 - 1.0) * hw;
        let e = elevation(z);
        let b = v.px(x, z, e);
        let s = v.scale(z) * 0.7;
        let tall = (0.35 + 0.5 * h(i, 13)) * s;
        let lean = (h(i, 14) - 0.5) * 0.6 * s;
        cut(
            p,
            b,
            [b[0] + lean, b[1] - tall],
            0.12,
            (0.06 * s).max(0.45 * k),
            4,
            WHITE,
        );
    }
}

/// The ridge against the sky: its line, and larches standing on it (the forest-tundra's last trees).
fn ridge_line(p: &mut Painter, v: &View) {
    let k = v.ppp;
    let hw = v.half_width(RIDGE) * 1.2;
    let n = 80;
    let pt = |x: f32| v.px(x, RIDGE, ridge_e(x));
    // the black of the hill above the slope's drawing, so the skyline is clean
    for i in 0..n {
        let x0 = -hw + 2.0 * hw * i as f32 / n as f32;
        let x1 = -hw + 2.0 * hw * (i + 1) as f32 / n as f32;
        let (a, b) = (pt(x0), pt(x1));
        let low = v.px(x0, RIDGE - 22.0, elevation(RIDGE - 22.0));
        let depth = (low[1] - a[1]).max(2.0 * k);
        p.line(
            [a[0], a[1] + depth * 0.5],
            [b[0], b[1] + depth * 0.5],
            depth * 0.5,
            0.5,
            INK,
        );
        p.line(a, b, 1.1 * k, 0.7, WHITE);
    }
    // the larches: a stem and short branches cut down it
    for i in 0..26u32 {
        let x = (h(i, 21) * 2.0 - 1.0) * hw;
        let base = pt(x);
        let s = v.scale(RIDGE);
        let tall = (5.0 + 6.0 * h(i, 22)) * s * 0.55;
        let top = [base[0] + (h(i, 23) - 0.5) * 3.0 * k, base[1] - tall];
        p.line(base, top, 0.9 * k, 0.6, WHITE);
        let rows = 7 + (h(i, 24) * 5.0) as u32;
        for j in 1..rows {
            let t = j as f32 / rows as f32;
            let y = base[1] - tall * t;
            let x0 = base[0] + (top[0] - base[0]) * t;
            let reach = (1.0 - t) * tall * 0.28 + 1.0 * k;
            let droop = reach * 0.35;
            p.line([x0, y], [x0 - reach, y + droop], 0.55 * k, 0.6, WHITE);
            p.line([x0, y], [x0 + reach, y + droop], 0.55 * k, 0.6, WHITE);
        }
    }
}

/// The near bank under the camera: shingle at the water, sedge tussocks and willow scrub up the bank.
fn near_bank(p: &mut Painter, v: &View) {
    shingle(p, v);
    let k = v.ppp;
    for i in 0..170u32 {
        let z = Z_BOTTOM - 1.0 + (NEAR_EDGE - 4.0 - Z_BOTTOM) * h(i, 31).powf(1.4);
        let hw = v.half_width(z) * 1.1;
        let x = (h(i, 32) * 2.0 - 1.0) * hw;
        let b = v.px(x, z, elevation(z));
        let s = v.scale(z);
        let blades = 3 + (h(i, 33) * 4.0) as u32;
        for j in 0..blades {
            let a = (j as f32 / blades as f32 - 0.5) * 1.3 + (h(i * 7 + j, 34) - 0.5) * 0.3;
            let tall = (0.25 + 0.35 * h(i * 7 + j, 35)) * s;
            let tip = [b[0] + a.sin() * tall, b[1] - a.cos() * tall];
            cut(
                p,
                b,
                tip,
                0.18 * a.signum(),
                (0.022 * s).max(0.6 * k),
                5,
                WHITE,
            );
        }
    }
    for i in 0..14u32 {
        willow(p, v, i);
    }
}

/// The shingle the river leaves along its edge, engraved as the slope's tussocks are: no stone drawn
/// round, each known by the cuts across its lit top, curved to its roundness and broken, and by the black
/// gap under it; the stones lie each at its own tilt and size, crowded at the water and thinning up the bank.
fn shingle(p: &mut Painter, v: &View) {
    let k = v.ppp;
    let depth = |i: u32| NEAR_EDGE - 0.2 - 5.5 * h(i, 61).powf(1.6);
    // far to near, so a nearer stone lies over the one behind it
    let mut stones: Vec<u32> = (0..360).collect();
    stones.sort_by(|a, b| depth(*b).total_cmp(&depth(*a)));
    for i in stones {
        let z = depth(i);
        let hw = v.half_width(z) * 1.1;
        let x = (h(i, 62) * 2.0 - 1.0) * hw;
        let s = v.scale(z);
        let c = v.px(x, z, elevation(z));
        let r = (0.06 + 0.13 * h(i, 63) * h(i, 63)) * s;
        if r < 0.8 * k {
            continue;
        }
        let long = r * (0.5 + 1.1 * h(i, 64));
        let tilt = (h(i, 65) - 0.5) * 0.5;
        let (ct, st) = (tilt.cos(), tilt.sin());
        let at = |u: f32, w: f32| [c[0] + u * ct - w * st, c[1] + u * st + w * ct];
        // the stone's body, black, a little lumpy: two strokes, so it hides the stones behind it
        p.line(at(-long, 0.0), at(long * 0.6, -0.1 * r), r, 0.6, INK);
        p.line(
            at(-long * 0.3, 0.05 * r),
            at(long, 0.15 * r),
            r * 0.85,
            0.6,
            INK,
        );
        let w = (0.014 * s).clamp(0.5 * k, 1.5 * k);
        // the cuts across its lit top: two to four, shorter toward the crown, each broken in places
        let n = 2 + (h(i, 66) * 2.99) as u32;
        for j in 0..n {
            let f = j as f32 / n as f32;
            let y = -r * (0.75 - 0.55 * f);
            let half = long * (0.55 + 0.4 * f) * (0.8 + 0.3 * h(i * 5 + j, 67));
            let lean = (h(i * 5 + j, 68) - 0.5) * 0.3 * long;
            let a = at(-half + lean, y);
            let b = at(half + lean, y + 0.1 * r);
            if h(i * 5 + j, 69) < 0.3 {
                // a break in the cut
                let m = 0.35 + 0.3 * h(i * 5 + j, 70);
                let ma = [a[0] + (b[0] - a[0]) * m, a[1] + (b[1] - a[1]) * m];
                let mb = [
                    a[0] + (b[0] - a[0]) * (m + 0.12),
                    a[1] + (b[1] - a[1]) * (m + 0.12),
                ];
                cut(p, a, ma, -0.08, w, 3, WHITE);
                cut(p, mb, b, -0.08, w, 3, WHITE);
            } else {
                cut(p, a, b, -0.1, w, 4, WHITE);
            }
        }
    }
}

/// A clump of willow scrub off to the side of the herd's way: stems leaning out, twigs, and leaves cut
/// as short ticks.
fn willow(p: &mut Painter, v: &View, i: u32) {
    let k = v.ppp;
    let z = Z_BOTTOM + (NEAR_EDGE - 3.0 - Z_BOTTOM) * h(i, 71);
    let hw = v.half_width(z);
    let side = if h(i, 72) < 0.5 { -1.0 } else { 1.0 };
    let x = side * hw * (0.45 + 0.6 * h(i, 73));
    let s = v.scale(z);
    let base = v.px(x, z, elevation(z));
    let stems = 4 + (h(i, 74) * 4.0) as u32;
    let w = (0.02 * s).max(0.6 * k);
    for j in 0..stems {
        let u = j * 13 + i * 101;
        let a = (j as f32 / stems as f32 - 0.5) * 1.1 + (h(u, 75) - 0.5) * 0.3;
        let tall = (0.8 + 1.0 * h(u, 76)) * s;
        let tip = [base[0] + a.sin() * tall, base[1] - a.cos() * tall];
        cut(p, base, tip, 0.08 * a.signum(), w, 6, WHITE);
        for t in 1..4u32 {
            let f = 0.3 + 0.2 * t as f32 + 0.08 * h(u + t, 77);
            let o = [
                base[0] + (tip[0] - base[0]) * f,
                base[1] + (tip[1] - base[1]) * f,
            ];
            let b = a + if (t + j) % 2 == 0 { 0.6 } else { -0.6 };
            let len = (0.18 + 0.2 * h(u + t, 78)) * s;
            let end = [o[0] + b.sin() * len, o[1] - b.cos() * len];
            p.line(o, end, w * 0.6, 0.6, WHITE);
            // leaves: narrow ticks along the twig
            for q in 0..3u32 {
                let g = (q as f32 + 0.5) / 3.0;
                let l0 = [o[0] + (end[0] - o[0]) * g, o[1] + (end[1] - o[1]) * g];
                let la = b + if q % 2 == 0 { 0.7 } else { -0.7 };
                let ll = 0.09 * s;
                p.line(
                    l0,
                    [l0[0] + la.sin() * ll, l0[1] - la.cos() * ll],
                    w * 0.5,
                    0.6,
                    WHITE,
                );
            }
        }
    }
}

/// The water's two edges, cut as lines.
fn shores(p: &mut Painter, v: &View) {
    let k = v.ppp;
    for (z, w) in [(NEAR_EDGE, 1.6 * k), (FAR_EDGE, 1.0 * k)] {
        let hw = v.half_width(z) * 1.1;
        let n = 60;
        for i in 0..n {
            let x0 = -hw + 2.0 * hw * i as f32 / n as f32;
            let x1 = -hw + 2.0 * hw * (i + 1) as f32 / n as f32;
            let wob = |x: f32| (x * 0.7).sin() * 0.4 + (x * 1.9).sin() * 0.2;
            let a = v.px(x0, z + wob(x0), 0.0);
            let b = v.px(x1, z + wob(x1), 0.0);
            p.line(a, b, w, 0.7, WHITE);
        }
    }
}

/// The water's lines for drawing `d`: each line at its own place in the river, carried down by the
/// current `drift(z)` (m since the start), its ends redrawn a little differently each drawing; and the
/// sun's broken path on the water.
pub fn water(p: &mut Painter, v: &View, d: i64, drift: impl Fn(f32) -> f32) {
    let k = v.ppp;
    let dd = (d.rem_euclid(9973)) as u32;
    for i in 0..340u32 {
        let t = h(i, 51);
        let z = NEAR_EDGE + 2.0 + (FAR_EDGE - NEAR_EDGE - 3.0) * t.powf(0.75);
        let hw = v.half_width(z) * 1.15;
        let span = 2.0 * hw;
        let x0 = (h(i, 52) * 2.0 - 1.0) * hw + drift(z);
        let x = (x0 + hw).rem_euclid(span) - hw;
        let s = v.scale(z);
        let len = (1.2 + 3.5 * h(i, 53)) * s;
        let jit = (h(i, dd + 900) - 0.5) * 0.25 * len;
        let c = v.px(x, z, 0.0);
        let w = (0.018 * s).clamp(0.45 * k, 1.5 * k);
        cut(
            p,
            [c[0] - len * 0.5 + jit, c[1]],
            [
                c[0] + len * 0.5 + jit,
                c[1] + (h(i, dd + 77) - 0.5) * 0.6 * k,
            ],
            (h(i, 55) - 0.5) * 0.08,
            w,
            4,
            WHITE,
        );
    }
    // the sun's path: short dashes under it, broken differently each drawing
    let (sc, _) = sun(v);
    for i in 0..70u32 {
        let t = h(i, 61);
        let z = NEAR_EDGE + 4.0 + (FAR_EDGE - NEAR_EDGE - 6.0) * t;
        let c = v.px(0.0, z, 0.0);
        if h(i, dd + 300) < 0.35 {
            continue;
        }
        let s = v.scale(z);
        let x = sc[0] + (h(i, dd + 400) - 0.5) * s * 3.0 * (1.0 + (1.0 - t));
        let len = (0.8 + 1.6 * h(i, dd + 500)) * s;
        p.line(
            [x - len * 0.5, c[1]],
            [x + len * 0.5, c[1]],
            (0.03 * s).clamp(0.6 * k, 2.2 * k),
            0.7,
            WHITE,
        );
    }
}
