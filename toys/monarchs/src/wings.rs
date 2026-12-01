//! The flying monarchs in pencil. A far one is its two pairs of wings, their spread its beat. One near
//! the eye is drawn as a monarch's own shape: each forewing and hindwing an outline filled with orange
//! hatching, black veins fanning from the body to the black border along its outer edge, the border's white
//! dots, and the black body.

use crate::figures::{orange, put};
use crate::mark::{Mark, Pencil};
use crate::swarm::Monarch;

const EDGE: Pencil = Pencil::new([0.12, 0.09, 0.08], [0.16, 0.10, 0.06], 0.9, 0.3);
const VEIN: Pencil = Pencil::new([0.10, 0.08, 0.07], [0.14, 0.09, 0.06], 0.8, 0.15);
const DOT: Pencil = Pencil::new([0.94, 0.93, 0.88], [1.0, 0.99, 0.94], 1.0, 0.15);

/// The right forewing and hindwing (left mirrored), in wing lengths: out from the body (x) and forward (y),
/// each convex, its points in order round it.
const FORE: [[f32; 2]; 6] = [
    [0.05, 0.02],
    [0.50, 0.30],
    [1.00, 0.42],
    [0.93, 0.18],
    [0.62, -0.06],
    [0.28, -0.07],
];
const HIND: [[f32; 2]; 7] = [
    [0.05, -0.04],
    [0.45, -0.08],
    [0.66, -0.25],
    [0.62, -0.52],
    [0.40, -0.66],
    [0.18, -0.55],
    [0.04, -0.25],
];
/// The edges of each that carry the black border (from point k to k + 1), and where its veins end.
const FORE_BORDER: [usize; 3] = [1, 2, 3];
const HIND_BORDER: [usize; 4] = [1, 2, 3, 4];
const FORE_VEINS: [[f32; 2]; 3] = [[0.92, 0.33], [0.84, 0.14], [0.58, -0.03]];
const HIND_VEINS: [[f32; 2]; 3] = [[0.58, -0.27], [0.50, -0.52], [0.26, -0.52]];

/// One flying, far: on each side a forewing and a hindwing about its body, their spread its beat; the
/// forewing's tip dark.
pub fn far(v: &mut Vec<Mark>, m: &Monarch) {
    let (p, z, s) = (m.p, m.z, m.seed);
    let open = 0.2 + 0.8 * m.phase.sin().abs();
    let span = 4.4 * z * open + 0.7 * z;
    let pen = orange(s);
    let side = [-m.head.sin(), m.head.cos()];
    let fwd = [m.head.cos(), m.head.sin()];
    let mut i = 0u32;
    for k in [-1.0f32, 1.0] {
        for (lean, len, w) in [(0.5f32, 0.55f32, 1.5f32), (-0.6, 0.42, 1.35)] {
            let d = [side[0] * k + fwd[0] * lean, side[1] * k + fwd[1] * lean];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let d = [d[0] / l, d[1] / l];
            let a = d[1].atan2(d[0]);
            let c = [p[0] + d[0] * span * len, p[1] + d[1] * span * len];
            let seed = s ^ i << 7;
            put(
                v,
                pen,
                c,
                a,
                [span * len, w * z * (0.55 + 0.45 * open)],
                seed,
            );
            if lean > 0.0 && z > 0.7 {
                let e = [p[0] + d[0] * span * 1.0, p[1] + d[1] * span * 1.0];
                put(v, &EDGE, e, a, [0.5 * z, 0.32 * z], seed ^ 0x77);
            }
            i += 1;
        }
    }
}

/// A wing's frame: where the body is, its side (out) and forward, the wing's length and how open it is.
struct Frame {
    p: [f32; 2],
    out: [f32; 2],
    fwd: [f32; 2],
    len: f32,
}

impl Frame {
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        let (x, y) = (q[0] * self.len, q[1] * self.len);
        [
            self.p[0] + self.out[0] * x + self.fwd[0] * y,
            self.p[1] + self.out[1] * x + self.fwd[1] * y,
        ]
    }
    /// A mark from `a` to `b` (wing lengths), `w` wide (half, points).
    fn stroke(&self, v: &mut Vec<Mark>, pen: &Pencil, a: [f32; 2], b: [f32; 2], w: f32, seed: u32) {
        let (pa, pb) = (self.at(a), self.at(b));
        let d = [pb[0] - pa[0], pb[1] - pa[1]];
        let half = (d[0] * d[0] + d[1] * d[1]).sqrt() * 0.5;
        if half < 0.05 {
            return;
        }
        let mid = [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5];
        put(v, pen, mid, d[1].atan2(d[0]), [half, w], seed);
    }
}

/// The part of the line `o + t·d` inside the convex polygon `poly`, as its two ends, if any.
fn clip(poly: &[[f32; 2]], o: [f32; 2], d: [f32; 2]) -> Option<([f32; 2], [f32; 2])> {
    let n = poly.len() as f32;
    let c = poly
        .iter()
        .fold([0.0, 0.0], |s, q| [s[0] + q[0] / n, s[1] + q[1] / n]);
    let cross = |e: [f32; 2], q: [f32; 2]| e[0] * q[1] - e[1] * q[0];
    let (mut lo, mut hi) = (-10.0f32, 10.0f32);
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let inside = cross(e, [c[0] - a[0], c[1] - a[1]]).signum();
        // inside where (f0 + t·f1)·inside >= 0
        let f0 = cross(e, [o[0] - a[0], o[1] - a[1]]) * inside;
        let f1 = cross(e, d) * inside;
        if f1.abs() < 1e-6 {
            if f0 < 0.0 {
                return None;
            }
        } else if f1 > 0.0 {
            lo = lo.max(-f0 / f1);
        } else {
            hi = hi.min(-f0 / f1);
        }
    }
    (hi > lo).then(|| {
        (
            [o[0] + d[0] * lo, o[1] + d[1] * lo],
            [o[0] + d[0] * hi, o[1] + d[1] * hi],
        )
    })
}

/// One wing: hatched orange inside its outline, the veins, the border and its dots.
fn wing(
    v: &mut Vec<Mark>,
    f: &Frame,
    poly: &[[f32; 2]],
    border: &[usize],
    veins: &[[f32; 2]],
    s: u32,
) {
    let pen = orange(s);
    // the hatching, slanting out along the wing
    let d = [0.94f32, 0.34];
    let n = [-d[1], d[0]];
    let step = 0.045;
    let w = f.len * step * 0.62;
    let mut k = 0u32;
    let mut o = -0.9f32;
    while o < 0.9 {
        if let Some((a, b)) = clip(poly, [n[0] * o, n[1] * o], d) {
            f.stroke(v, pen, a, b, w, s ^ k << 4);
        }
        o += step;
        k += 1;
    }
    let base = poly[0];
    for (j, &e) in veins.iter().enumerate() {
        f.stroke(v, &VEIN, base, e, f.len * 0.012, s ^ 0x200 ^ j as u32);
    }
    for (j, &k) in border.iter().enumerate() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        f.stroke(v, &EDGE, a, b, f.len * 0.045, s ^ 0x300 ^ j as u32);
        // two white dots in the border, a little inside it
        let c = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        for (t, q) in [a, b].into_iter().enumerate() {
            let m = [c[0] + (q[0] - c[0]) * 0.5, c[1] + (q[1] - c[1]) * 0.5];
            let at = f.at(m);
            let r = f.len * 0.018;
            put(
                v,
                &DOT,
                at,
                0.0,
                [r, r * 0.9],
                s ^ 0x400 ^ (j * 2 + t) as u32,
            );
        }
    }
}

/// One flying near the eye, `scale` times its size, drawn as a monarch.
pub fn near(v: &mut Vec<Mark>, m: &Monarch, scale: f32) {
    let z = m.z * scale;
    let len = 3.6 * z;
    let open = 0.3 + 0.7 * m.phase.sin().abs();
    let right = [-m.head.sin(), m.head.cos()];
    let fwd = [m.head.cos(), m.head.sin()];
    for k in [-1.0f32, 1.0] {
        let f = Frame {
            p: m.p,
            out: [right[0] * k * open, right[1] * k * open],
            fwd,
            len,
        };
        let s = m.seed ^ (k > 0.0) as u32;
        wing(v, &f, &HIND, &HIND_BORDER, &HIND_VEINS, s ^ 0x5000);
        wing(v, &f, &FORE, &FORE_BORDER, &FORE_VEINS, s);
    }
    let body = Frame {
        p: m.p,
        out: right,
        fwd,
        len,
    };
    body.stroke(
        v,
        &EDGE,
        [0.0, 0.22],
        [0.0, -0.42],
        len * 0.05,
        m.seed ^ 0x99,
    );
}
