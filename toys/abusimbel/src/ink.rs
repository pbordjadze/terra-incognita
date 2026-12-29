//! The inker's pen. The Frenkels inked their cels with a dip pen, so a line swells where the pen was
//! pressed and thins where it lifted: heavier on the side of a shape away from the light (the lower right),
//! thin on its lit side, and a stroke drawn in one go starts thick and ends thin. Solid black is a mass
//! filled in with ink, not a grey.

use crate::brush::Brush;

/// The ink's tone.
pub const INK: f32 = 0.04;

/// Which way is away from the light (screen px, unit): the lower right, where the pen presses harder.
const HEAVY: [f32; 2] = [0.45, 0.89];

/// The inked line round a closed shape, `w` points at its heaviest, thinning to a third of that on the
/// side toward the light.
pub fn outline(b: &mut Brush, pts: &[[f32; 2]], w: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let c = centroid(pts);
    let rad: Vec<f32> = pts
        .iter()
        .map(|q| {
            let d = [q[0] - c[0], q[1] - c[1]];
            let l = d[0].hypot(d[1]).max(1e-3);
            let f = ((d[0] * HEAVY[0] + d[1] * HEAVY[1]) / l).clamp(-1.0, 1.0);
            (w * b.ppp * 0.5 * (0.62 + 0.38 * f)).max(0.6)
        })
        .collect();
    for i in 0..n {
        let j = (i + 1) % n;
        segment(b, pts[i], pts[j], rad[i], rad[j], INK);
    }
}

/// A stroke through the points, `r0` px at its start to `r1` at its end, swelling `swell` px in its middle.
pub fn taper(b: &mut Brush, pts: &[[f32; 2]], r0: f32, r1: f32, swell: f32, tone: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let mut len = vec![0.0f32; n];
    for i in 1..n {
        len[i] = len[i - 1] + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]);
    }
    let total = len[n - 1].max(1e-3);
    let r = |s: f32| {
        let t = s / total;
        r0 + (r1 - r0) * t + swell * (std::f32::consts::PI * t).sin()
    };
    for i in 0..n - 1 {
        segment(b, pts[i], pts[i + 1], r(len[i]), r(len[i + 1]), tone);
    }
}

/// A shape filled flat in `tone` (gouache, `fall` darker at its foot) and inked round, `w` points.
pub fn shape(b: &mut Brush, pts: &[[f32; 2]], tone: f32, fall: f32, w: f32) {
    b.fill(pts, tone, tone - fall, 2.0);
    outline(b, pts, w);
}

/// A shape filled in solid ink.
pub fn solid(b: &mut Brush, pts: &[[f32; 2]]) {
    b.fill(pts, INK, INK, 2.0);
    outline(b, pts, 2.0);
}

/// An ellipse's outline as points (px), `n` of them, `rx` by `ry` round `c`, turned `rot` radians.
pub fn oval(c: [f32; 2], rx: f32, ry: f32, rot: f32, n: usize) -> Vec<[f32; 2]> {
    let (s, k) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (rx * a.cos(), ry * a.sin());
            [c[0] + x * k - y * s, c[1] + x * s + y * k]
        })
        .collect()
}

/// A quadratic curve from `a` bowed toward `m` to `e`, as `n + 1` points.
pub fn curve(a: [f32; 2], m: [f32; 2], e: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|j| {
            let t = j as f32 / n as f32;
            let u = 1.0 - t;
            [
                u * u * a[0] + 2.0 * u * t * m[0] + t * t * e[0],
                u * u * a[1] + 2.0 * u * t * m[1] + t * t * e[1],
            ]
        })
        .collect()
}

/// A run of the pen from `a` to `b`, its radius easing from `ra` to `rb` (in short steps, so it swells
/// smoothly rather than in stairs).
fn segment(b: &mut Brush, a: [f32; 2], e: [f32; 2], ra: f32, rb: f32, tone: f32) {
    let len = (e[0] - a[0]).hypot(e[1] - a[1]);
    let steps = ((len / (ra.min(rb) * 2.0).max(2.0)).ceil() as usize).clamp(1, 6);
    for s in 0..steps {
        let (t0, t1) = (s as f32 / steps as f32, (s + 1) as f32 / steps as f32);
        let p0 = [a[0] + (e[0] - a[0]) * t0, a[1] + (e[1] - a[1]) * t0];
        let p1 = [a[0] + (e[0] - a[0]) * t1, a[1] + (e[1] - a[1]) * t1];
        let r = ra + (rb - ra) * (t0 + t1) * 0.5;
        b.p.line(p0, p1, r, 0.8, [tone, 0.0, 0.0, 1.0]);
    }
}

fn centroid(pts: &[[f32; 2]]) -> [f32; 2] {
    let mut c = [0.0, 0.0];
    for q in pts {
        c[0] += q[0];
        c[1] += q[1];
    }
    let n = pts.len().max(1) as f32;
    [c[0] / n, c[1] / n]
}
