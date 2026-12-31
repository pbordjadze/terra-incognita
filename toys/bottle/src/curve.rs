//! A hand's line through points: the points a finger left (or a drawing's own) joined by a curve, not straight
//! segments (centripetal Catmull-Rom, which keeps a quick turn from looping), laid with a pen whose weight
//! changes along the line (the pressure of the hand, a taper where it set down and lifted) and drawn again each
//! drawing a little differently, the "boil" of lines inked anew on every cel.

use toy_kit::paint::Painter;

/// A small number in -1..1 for a stroke, a point and a drawing: the hand's wobble, the same each time it is
/// asked for the same three.
pub fn wobble(stroke: u32, point: u32, drawing: u32) -> f32 {
    let mut h = stroke
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(point.wrapping_mul(0x85EB_CA77))
        .wrapping_add(drawing.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 32_767.5 - 1.0
}

fn lerp(a: [f32; 2], b: [f32; 2], t0: f32, t1: f32, t: f32) -> [f32; 2] {
    let d = (t1 - t0).max(1e-6);
    let (u, v) = ((t1 - t) / d, (t - t0) / d);
    [a[0] * u + b[0] * v, a[1] * u + b[1] * v]
}

/// The point at `u` (0..1) between `p[1]` and `p[2]` on the centripetal Catmull-Rom curve through all four.
fn between(p: [[f32; 2]; 4], u: f32) -> [f32; 2] {
    let knot = |a: [f32; 2], b: [f32; 2]| ((b[0] - a[0]).hypot(b[1] - a[1])).sqrt().max(1e-3);
    let t0 = 0.0;
    let t1 = t0 + knot(p[0], p[1]);
    let t2 = t1 + knot(p[1], p[2]);
    let t3 = t2 + knot(p[2], p[3]);
    let t = t1 + (t2 - t1) * u;
    let a1 = lerp(p[0], p[1], t0, t1, t);
    let a2 = lerp(p[1], p[2], t1, t2, t);
    let a3 = lerp(p[2], p[3], t2, t3, t);
    let b1 = lerp(a1, a2, t0, t2, t);
    let b2 = lerp(a2, a3, t1, t3, t);
    lerp(b1, b2, t1, t2, t)
}

/// The curve's point `u` (0..1) of the way along the `i`th span (from point i to i+1), the ends carried on
/// straight.
pub fn at(pts: &[[f32; 2]], i: usize, u: f32) -> [f32; 2] {
    let n = pts.len();
    if n < 2 {
        return pts.first().copied().unwrap_or([0.0, 0.0]);
    }
    let i = i.min(n - 2);
    let p1 = pts[i];
    let p2 = pts[i + 1];
    let p0 = if i > 0 {
        pts[i - 1]
    } else {
        [2.0 * p1[0] - p2[0], 2.0 * p1[1] - p2[1]]
    };
    let p3 = if i + 2 < n {
        pts[i + 2]
    } else {
        [2.0 * p2[0] - p1[0], 2.0 * p2[1] - p1[1]]
    };
    between([p0, p1, p2, p3], u)
}

/// A pen: its weight (half-width, pixels), its ink, how soft its edge, and how far the hand wobbles between
/// drawings (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Nib {
    pub weight: f32,
    pub ink: [f32; 4],
    pub soft: f32,
    pub boil: f32,
}

/// The line through `pts` inked with `nib`, as far as `upto` of its spans (all: `f32::MAX`), for drawing
/// `drawing` of stroke `id`: smoothed into a curve, its weight from `press` (one a span, or empty for the pen's
/// own pressure), tapered where it set down and lifted. `work` is scratch room the caller keeps.
#[allow(clippy::too_many_arguments)] // a stroke's points, its pen, how much, which, its pressure and the scratch room
pub fn ink(
    pt: &mut Painter,
    pts: &[[f32; 2]],
    nib: Nib,
    upto: f32,
    id: u32,
    drawing: u32,
    press: &[f32],
    work: &mut Vec<[f32; 2]>,
) {
    if pts.len() < 2 || upto <= 0.0 {
        return;
    }
    work.clear();
    work.extend(pts.iter().enumerate().map(|(j, p)| {
        [
            p[0] + nib.boil * wobble(id, 2 * j as u32, drawing),
            p[1] + nib.boil * wobble(id, 2 * j as u32 + 1, drawing),
        ]
    }));
    let spans = work.len() - 1;
    let mut last = work[0];
    let mut along = 0.0f32;
    let whole = spans as f32;
    for i in 0..spans {
        let left = upto - i as f32;
        if left <= 0.0 {
            break;
        }
        let (a, b) = (work[i], work[i + 1]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = ((l / (2.5 * nib.weight.max(0.5))).ceil() as usize).clamp(1, 12);
        let p0 = press.get(i).copied().unwrap_or(1.0);
        let p1 = press.get(i + 1).copied().unwrap_or(p0);
        for k in 1..=n {
            let u = k as f32 / n as f32;
            if u > left + 1e-4 {
                break;
            }
            let q = at(work, i, u);
            let s = (along + u) / whole;
            // the hand's own pressure: a slow swell along the line, and a taper at both ends
            let own = 0.8 + 0.3 * (s * 5.3 + id as f32 * 1.7).sin() * (s * 2.1 + id as f32).cos();
            let taper = (s * whole.min(6.0) * 1.6).min((1.0 - s) * whole.min(6.0) * 2.2 + 0.25);
            let w = nib.weight * (p0 + (p1 - p0) * u) * own * taper.clamp(0.3, 1.0);
            pt.line(last, q, w, nib.soft, nib.ink);
            last = q;
        }
        along += 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_passes_through_its_points_and_rounds_a_corner() {
        let p = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        for i in 0..3 {
            let a = at(&p, i, 0.0);
            let b = at(&p, i, 1.0);
            assert!((a[0] - p[i][0]).abs() < 1e-3 && (a[1] - p[i][1]).abs() < 1e-3);
            assert!((b[0] - p[i + 1][0]).abs() < 1e-3 && (b[1] - p[i + 1][1]).abs() < 1e-3);
        }
        // the middle of the corner's span bulges outward of the straight chord
        let m = at(&p, 1, 0.5);
        assert!(m[0] > 10.0, "{m:?}");
        let w = wobble(3, 4, 5);
        assert!((-1.0..=1.0).contains(&w) && w == wobble(3, 4, 5) && w != wobble(3, 4, 6));
    }
}
