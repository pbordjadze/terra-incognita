//! The inker's and the painter's tools for a cel, on the kit's painter (which draws only round-capped
//! strokes): a closed shape is painted flat by filling it row by row, as a painter's brush fills inside an
//! ink line, with its shadow side painted in a second, darker tone (a cel's two tones: the light comes from
//! the upper left, so each row's right part is in shade); then the inker's line goes round it with a pen
//! that swells where the line turns away from the light and thins where it faces it.
//!
//! Shapes are lists of points (px). `smooth` rounds a few control points into a curve; `tube` makes a
//! limb's outline from its spine and its widths.

use toy_kit::paint::{pm, Painter};

pub const INK: [f32; 3] = [0.17, 0.11, 0.09];

/// Where the shade falls (the light comes from the upper left), as a unit direction on the screen.
const SHADE: [f32; 2] = [0.6, 0.8];

/// A part's paint: its colour, the share of each row on the shadow side, and patches of another colour
/// (centre, radius, colour), painted inside the part only.
#[derive(Clone, Copy, Debug)]
pub struct Paint<'a> {
    pub base: [f32; 3],
    pub shade: f32,
    pub patches: &'a [([f32; 2], f32, [f32; 3])],
}

impl Paint<'_> {
    pub fn flat(base: [f32; 3]) -> Paint<'static> {
        Paint {
            base,
            shade: 0.3,
            patches: &[],
        }
    }
}

/// A colour in its shade: darker and a little cooler, as a cel's shadow paint is mixed.
pub fn shaded(c: [f32; 3]) -> [f32; 3] {
    [c[0] * 0.66, c[1] * 0.66, c[2] * 0.72 + 0.02]
}

/// Catmull-Rom through `pts`, `per` points a span (closed: back round to the first).
pub fn smooth(pts: &[[f32; 2]], per: usize, closed: bool) -> Vec<[f32; 2]> {
    let n = pts.len();
    if n < 3 || per < 2 {
        return pts.to_vec();
    }
    let at = |i: isize| -> [f32; 2] {
        if closed {
            pts[i.rem_euclid(n as isize) as usize]
        } else {
            pts[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(spans * per + 1);
    for s in 0..spans as isize {
        let (p0, p1, p2, p3) = (at(s - 1), at(s), at(s + 1), at(s + 2));
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    if !closed {
        out.push(pts[n - 1]);
    }
    out
}

/// A limb's outline: down one side of its spine and back up the other, round at both ends; `w` is its
/// width at each spine point (the spine is smoothed first).
pub fn tube(spine: &[[f32; 2]], w: &[f32]) -> Vec<[f32; 2]> {
    let n = spine.len().min(w.len());
    if n < 2 {
        return Vec::new();
    }
    let per = 4;
    let s = if n >= 3 {
        smooth(&spine[..n], per, false)
    } else {
        spine[..n].to_vec()
    };
    let m = s.len();
    let width = |i: usize| {
        let u = i as f32 / (m - 1) as f32 * (n - 1) as f32;
        let k = (u.floor() as usize).min(n - 2);
        let f = u - k as f32;
        (w[k] + (w[k + 1] - w[k]) * f) * 0.5
    };
    let nrm = |i: usize| {
        let a = s[i.saturating_sub(1)];
        let b = s[(i + 1).min(m - 1)];
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
        [-d[1] / l, d[0] / l]
    };
    let mut left = Vec::with_capacity(m);
    let mut right = Vec::with_capacity(m);
    for i in 0..m {
        let (q, r) = (nrm(i), width(i));
        left.push([s[i][0] + q[0] * r, s[i][1] + q[1] * r]);
        right.push([s[i][0] - q[0] * r, s[i][1] - q[1] * r]);
    }
    let mut out = left;
    // the end's round cap, from the left side round to the right
    let cap = |out: &mut Vec<[f32; 2]>, c: [f32; 2], from: [f32; 2], r: f32| {
        let a0 = (from[1] - c[1]).atan2(from[0] - c[0]);
        for k in 1..6 {
            let a = a0 - std::f32::consts::PI * k as f32 / 6.0;
            out.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
        }
    };
    let last = out[m - 1];
    cap(&mut out, s[m - 1], last, width(m - 1));
    out.extend(right.iter().rev());
    let back = right[0];
    cap(&mut out, s[0], back, width(0));
    out
}

/// A closed shape painted flat inside, row by row, `alpha` its opacity.
pub fn fill(p: &mut Painter, poly: &[[f32; 2]], paint: Paint, step: f32, alpha: f32) {
    let n = poly.len();
    if n < 3 || alpha <= 0.0 {
        return;
    }
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for q in poly {
        y0 = y0.min(q[1]);
        y1 = y1.max(q[1]);
    }
    if !(y0.is_finite() && y1.is_finite()) || y1 - y0 > 4096.0 {
        return;
    }
    let step = step.max(0.5);
    let r = step * 0.56;
    let mut xs: Vec<f32> = Vec::with_capacity(8);
    let mut cuts: Vec<f32> = Vec::with_capacity(12);
    let mut y = y0 + step * 0.5;
    while y < y1 {
        xs.clear();
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            if (a[1] <= y) != (b[1] <= y) {
                xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
            }
        }
        xs.sort_by(f32::total_cmp);
        for pair in xs.as_chunks::<2>().0 {
            span(p, (pair[0], pair[1]), y, r, &paint, alpha, &mut cuts);
        }
        y += step;
    }
}

/// One row of a fill, from `x0` to `x1`, cut where its colour changes.
fn span(
    p: &mut Painter,
    (x0, x1): (f32, f32),
    y: f32,
    r: f32,
    paint: &Paint,
    alpha: f32,
    cuts: &mut Vec<f32>,
) {
    if x1 - x0 < 0.2 {
        return;
    }
    let xs = x1 - (x1 - x0) * paint.shade;
    cuts.clear();
    cuts.extend([x0, x1, xs]);
    for (c, pr, _) in paint.patches {
        let dy = y - c[1];
        if dy.abs() < *pr {
            let dx = (pr * pr - dy * dy).sqrt();
            cuts.extend([c[0] - dx, c[0] + dx]);
        }
    }
    cuts.retain(|x| *x >= x0 && *x <= x1);
    cuts.sort_by(f32::total_cmp);
    let colour = |x: f32| {
        let mut c = paint.base;
        for (pc, pr, col) in paint.patches {
            let (dx, dy) = (x - pc[0], y - pc[1]);
            if dx * dx + dy * dy < pr * pr {
                c = *col;
            }
        }
        if x > xs {
            shaded(c)
        } else {
            c
        }
    };
    let mut k = 0;
    while k + 1 < cuts.len() {
        let a = cuts[k];
        let col = colour((a + cuts[k + 1]) * 0.5);
        // runs of one colour drawn as one stroke
        let mut j = k + 1;
        while j + 1 < cuts.len() && colour((cuts[j] + cuts[j + 1]) * 0.5) == col {
            j += 1;
        }
        let b = cuts[j];
        let c = pm([col[0], col[1], col[2], alpha]);
        if b - a > 2.0 * r {
            p.line([a + r, y], [b - r, y], r, 0.6, c);
        } else if b > a {
            p.line([a, y], [b, y], r * 0.5, 0.6, c);
        }
        k = j;
    }
}

/// A number in -1..1 from a drawing's seed and a place on its line, the same each time it is asked.
fn hash(seed: u32, i: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ i.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 32_767.5 - 1.0
}

/// The hand's wander at point `i` of a line traced for drawing `seed`: smooth along the line (a new value
/// every few points, eased between), new with every drawing.
fn wander(seed: u32, i: usize, salt: u32) -> f32 {
    let u = i as f32 / 5.0;
    let k = u.floor();
    let f = u - k;
    let f = f * f * (3.0 - 2.0 * f);
    let a = hash(seed ^ salt, k as u32);
    let b = hash(seed ^ salt, k as u32 + 1);
    a + (b - a) * f
}

/// The inker's line round a closed shape: `w` its widest (px). It swells where the edge turns from the
/// light and thins almost to nothing where it faces it, and it is traced again for every drawing, so it
/// never sits quite where it did (the "boil" of a hand-inked cel): the pen's `boil` says which drawing.
pub fn outline(p: &mut Painter, poly: &[[f32; 2]], pen: Pen) {
    let n = poly.len();
    let (w, alpha) = (pen.ink, pen.alpha);
    if n < 3 || alpha <= 0.0 {
        return;
    }
    // which way is out: the shape's winding
    let mut area = 0.0;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        area += a[0] * b[1] - b[0] * a[1];
    }
    let out = if area > 0.0 { -1.0 } else { 1.0 };
    let ink = pm([INK[0], INK[1], INK[2], alpha]);
    let seed = pen.boil.wrapping_add(n as u32 * 7919);
    let traced = |i: usize| -> [f32; 2] {
        let q = poly[i % n];
        if pen.boil == 0 {
            return q;
        }
        let r = w * 0.42;
        [
            q[0] + wander(seed, i % n, 0x51) * r,
            q[1] + wander(seed, i % n, 0xB0) * r,
        ]
    };
    for i in 0..n {
        let (a, b) = (traced(i), traced(i + 1));
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < 1e-3 {
            continue;
        }
        let nr = [d[1] / l * out, -d[0] / l * out];
        let face = (nr[0] * SHADE[0] + nr[1] * SHADE[1]).clamp(-1.0, 1.0);
        let press = 1.0 + 0.22 * wander(seed, i, 0x77);
        let r = w * 0.5 * (0.42 + 0.58 * face) * press;
        p.line(a, b, r.max(0.3), 0.7, ink);
    }
}

/// An open pen stroke along `pts`, from `w0` wide to `w1` (px), for a fold, a hair, a beard.
pub fn stroke(p: &mut Painter, pts: &[[f32; 2]], w0: f32, w1: f32, col: [f32; 3], alpha: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let c = pm([col[0], col[1], col[2], alpha]);
    for i in 0..n - 1 {
        let u = (i as f32 + 0.5) / (n - 1) as f32;
        p.line(pts[i], pts[i + 1], (w0 + (w1 - w0) * u) * 0.5, 0.7, c);
    }
}

/// A part of a cel: painted, then inked round.
pub fn part(p: &mut Painter, poly: &[[f32; 2]], paint: Paint, pen: Pen) {
    fill(p, poly, paint, pen.step, pen.alpha);
    outline(p, poly, pen);
}

/// The cel's pen: its line's widest (px), the painter's row (px), the cel's opacity, and which drawing it
/// inks (each traced anew; 0 a line that holds still).
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    pub ink: f32,
    pub step: f32,
    pub alpha: f32,
    pub boil: u32,
}

impl Pen {
    /// The same pen inking drawing `n`.
    pub fn drawing(self, n: u32) -> Pen {
        Pen { boil: n, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tube_goes_round_its_spine() {
        let t = tube(&[[0.0, 0.0], [0.0, 50.0], [0.0, 100.0]], &[10.0, 8.0, 6.0]);
        assert!(t.len() > 20);
        let (x0, x1) = t
            .iter()
            .fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q[0]), a.1.max(q[0])));
        assert!(x0 < -4.0 && x1 > 4.0 && x1 < 6.0, "{x0} {x1}");
    }

    #[test]
    fn smoothing_passes_through_its_points() {
        let pts = [[0.0, 0.0], [10.0, 5.0], [20.0, 0.0], [30.0, 5.0]];
        let s = smooth(&pts, 6, false);
        assert_eq!(s.len(), 3 * 6 + 1);
        assert!((s[6][0] - 10.0).abs() < 1e-4 && (s[6][1] - 5.0).abs() < 1e-4);
    }
}
