//! The tracer's bench: a sheet of glass to paint on (`Glass`, each texel the light it lets through), the
//! outlines a tracer finds round the shapes in a photograph (`contours`, marching squares over a grid of
//! labels), and a pen that draws them, a little unsteadily (`Glass::pen`).
//!
//! Muybridge's figures were "traced onto the disc" from his photographs, elongated first; Faber's later
//! ones were outlines, then coloured by hand (SOURCES.md). `disc.rs` does the same with these tools.

/// A sheet of glass: each texel's transmittance (rgb, 1 = clear), row by row.
pub struct Glass {
    pub w: usize,
    pub h: usize,
    pub t: Vec<[f32; 3]>,
}

impl Glass {
    pub fn clear(w: usize, h: usize) -> Glass {
        Glass {
            w,
            h,
            t: vec![[1.0; 3]; w * h],
        }
    }

    /// Lays a transparent colour over a texel: the light through it is filtered by `c` as much as `a`.
    #[inline]
    pub fn lay(&mut self, x: usize, y: usize, c: [f32; 3], a: f32) {
        if x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let a = a.min(1.0);
        let t = &mut self.t[y * self.w + x];
        for k in 0..3 {
            t[k] *= 1.0 - a + a * c[k];
        }
    }

    /// The pen along a line from `a` to `b` (texels), `width` wide, in ink `ink`: anti-aliased by distance.
    pub fn segment(&mut self, a: [f32; 2], b: [f32; 2], width: f32, ink: [f32; 3], strength: f32) {
        let r = width * 0.5;
        let x0 = (a[0].min(b[0]) - r - 1.0).floor().max(0.0) as usize;
        let y0 = (a[1].min(b[1]) - r - 1.0).floor().max(0.0) as usize;
        let x1 = ((a[0].max(b[0]) + r + 1.0).ceil() as usize).min(self.w.saturating_sub(1));
        let y1 = ((a[1].max(b[1]) + r + 1.0).ceil() as usize).min(self.h.saturating_sub(1));
        let d = [b[0] - a[0], b[1] - a[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                let u = ((p[0] * d[0] + p[1] * d[1]) / l2).clamp(0.0, 1.0);
                let q = [p[0] - d[0] * u, p[1] - d[1] * u];
                let dist = (q[0] * q[0] + q[1] * q[1]).sqrt();
                let cover = (r - dist + 0.5).clamp(0.0, 1.0);
                if cover > 0.0 {
                    // where the pen passes twice the ink doesn't double: keep the darker
                    let i = y * self.w + x;
                    let t = self.t[i];
                    let want = [
                        1.0 - cover * strength * (1.0 - ink[0]),
                        1.0 - cover * strength * (1.0 - ink[1]),
                        1.0 - cover * strength * (1.0 - ink[2]),
                    ];
                    self.t[i] = [t[0].min(want[0]), t[1].min(want[1]), t[2].min(want[2])];
                }
            }
        }
    }

    /// A traced line: the polyline drawn with the pen, its width swelling a little with the hand.
    pub fn pen(&mut self, line: &[[f32; 2]], width: f32, ink: [f32; 3], seed: u32) {
        for (i, w) in line.windows(2).enumerate() {
            let swell = 1.0 + 0.18 * smooth_noise(seed, i as f32 * 0.21);
            self.segment(w[0], w[1], width * swell, ink, 0.92);
        }
    }
}

/// A smooth value noise in -1..1 along one axis, seeded.
pub fn smooth_noise(seed: u32, x: f32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let a = hash(seed, i as i32);
    let b = hash(seed, i as i32 + 1);
    let s = f * f * (3.0 - 2.0 * f);
    (a + (b - a) * s) * 2.0 - 1.0
}

/// A hash of an integer to 0..1, seeded.
pub fn hash(seed: u32, i: i32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// A 2D value noise in 0..1, seeded, smooth at scale 1.
pub fn noise2(seed: u32, x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let k = |dx: i32, dy: i32| hash(seed, (ix as i32 + dx).wrapping_mul(7919) ^ (iy as i32 + dy));
    let a = k(0, 0) + (k(1, 0) - k(0, 0)) * sx;
    let b = k(0, 1) + (k(1, 1) - k(0, 1)) * sx;
    a + (b - a) * sy
}

/// Three octaves of `noise2`, in 0..1.
pub fn fbm(seed: u32, x: f32, y: f32) -> f32 {
    (noise2(seed, x, y) * 0.55
        + noise2(seed ^ 0x51, x * 2.03, y * 2.03) * 0.3
        + noise2(seed ^ 0xA7, x * 4.1, y * 4.1) * 0.15)
        .clamp(0.0, 1.0)
}

/// The outlines round every region of `labels` (a grid `w` by `h`) where `inside` holds, as polylines in
/// grid coordinates: marching squares, the segments chained into lines.
pub fn contours(
    labels: &[u8],
    w: usize,
    h: usize,
    inside: impl Fn(u8) -> bool,
) -> Vec<Vec<[f32; 2]>> {
    let at = |x: usize, y: usize| inside(labels[y * w + x]);
    let mut segs: Vec<([f32; 2], [f32; 2])> = Vec::new();
    for y in 0..h.saturating_sub(1) {
        for x in 0..w.saturating_sub(1) {
            let c = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
            let code = c
                .iter()
                .enumerate()
                .fold(0u8, |m, (i, &b)| m | ((b as u8) << i));
            if code == 0 || code == 15 {
                continue;
            }
            // the edge midpoints: top, right, bottom, left
            let (fx, fy) = (x as f32, y as f32);
            let e = [
                [fx + 0.5, fy],
                [fx + 1.0, fy + 0.5],
                [fx + 0.5, fy + 1.0],
                [fx, fy + 0.5],
            ];
            for (a, b) in square_edges(code) {
                segs.push((e[a], e[b]));
            }
        }
    }
    chain(segs)
}

/// Which edges a marching square's case joins (corners: 0 top-left, 1 top-right, 2 bottom-right,
/// 3 bottom-left; edges: 0 top, 1 right, 2 bottom, 3 left).
fn square_edges(code: u8) -> Vec<(usize, usize)> {
    match code {
        1 | 14 => vec![(3, 0)],
        2 | 13 => vec![(0, 1)],
        3 | 12 => vec![(3, 1)],
        4 | 11 => vec![(1, 2)],
        5 => vec![(3, 0), (1, 2)],
        6 | 9 => vec![(0, 2)],
        7 | 8 => vec![(3, 2)],
        10 => vec![(0, 1), (2, 3)],
        _ => vec![],
    }
}

/// Joins segments that share ends into polylines.
fn chain(segs: Vec<([f32; 2], [f32; 2])>) -> Vec<Vec<[f32; 2]>> {
    use std::collections::HashMap;
    let key = |p: [f32; 2]| ((p[0] * 2.0).round() as i32, (p[1] * 2.0).round() as i32);
    let mut ends: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        ends.entry(key(s.0)).or_default().push(i);
        ends.entry(key(s.1)).or_default().push(i);
    }
    let mut used = vec![false; segs.len()];
    let mut lines = Vec::new();
    for start in 0..segs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut line = vec![segs[start].0, segs[start].1];
        // grow forward from the last point, then backward from the first
        for dir in 0..2 {
            loop {
                let tip = if dir == 0 {
                    line[line.len() - 1]
                } else {
                    line[0]
                };
                let next = ends
                    .get(&key(tip))
                    .and_then(|v| v.iter().copied().find(|&j| !used[j]));
                let Some(j) = next else { break };
                used[j] = true;
                let s = segs[j];
                let p = if key(s.0) == key(tip) { s.1 } else { s.0 };
                if dir == 0 {
                    line.push(p);
                } else {
                    line.insert(0, p);
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// Fewer points on a line, none more than `eps` from it (Ramer–Douglas–Peucker).
pub fn simplify(line: &[[f32; 2]], eps: f32) -> Vec<[f32; 2]> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let (a, b) = (line[0], line[line.len() - 1]);
    let d = [b[0] - a[0], b[1] - a[1]];
    if d[0].abs() + d[1].abs() < 1e-3 {
        // a closed loop: its ends are one point, so halve it first
        let mid = line.len() / 2;
        let mut left = simplify(&line[..=mid], eps);
        left.pop();
        left.extend(simplify(&line[mid..], eps));
        return left;
    }
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let (mut far, mut at) = (0.0, 0);
    for (i, p) in line.iter().enumerate().skip(1).take(line.len() - 2) {
        let dist = ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]).abs() / len;
        if dist > far {
            far = dist;
            at = i;
        }
    }
    if far <= eps {
        return vec![a, b];
    }
    let mut left = simplify(&line[..=at], eps);
    let right = simplify(&line[at..], eps);
    left.pop();
    left.extend(right);
    left
}

/// A line with its corners eased (Chaikin, once): a hand doesn't turn at a texel's corner.
pub fn ease(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    if line.len() < 3 {
        return line.to_vec();
    }
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        out.push([a[0] * 0.75 + b[0] * 0.25, a[1] * 0.75 + b[1] * 0.25]);
        out.push([a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75]);
    }
    out.push(line[line.len() - 1]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_has_one_closed_outline() {
        let (w, h) = (10, 10);
        let mut l = vec![0u8; w * h];
        for y in 3..7 {
            for x in 3..7 {
                l[y * w + x] = 1;
            }
        }
        let c = contours(&l, w, h, |v| v == 1);
        assert_eq!(c.len(), 1);
        let line = &c[0];
        let (a, b) = (line[0], line[line.len() - 1]);
        assert!((a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3);
    }

    #[test]
    fn simplify_keeps_corners() {
        let l = vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [2.0, 1.0], [2.0, 2.0]];
        assert_eq!(simplify(&l, 0.1).len(), 3);
    }
}
