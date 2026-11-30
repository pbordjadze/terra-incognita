//! Hidden lines: out of every line, the parts a nearer face hides. Done with a depth buffer the size of
//! the screen in points, written once from every wall and roof; each line is walked along and kept only
//! where it is no deeper than the faces at its points. What is left is drawn with the same pens.

use crate::site::V2;
use crate::view::{dot3, sub3, View, NEAR, V3};

/// How far behind a face a point may be and still count as on it (m, and a part of its depth): the edges
/// a face's own lines run along.
const ON: (f32, f32) = (0.35, 0.012);

pub struct Depth {
    w: usize,
    h: usize,
    z: Vec<f32>,
}

impl Depth {
    /// An empty buffer for a screen of `size` points: nothing anywhere.
    pub fn new(size: [f32; 2]) -> Depth {
        let (w, h) = (
            size[0].ceil().max(1.0) as usize,
            size[1].ceil().max(1.0) as usize,
        );
        Depth {
            w,
            h,
            z: vec![f32::INFINITY; w * h],
        }
    }

    /// Writes a flat face (a polygon in metres, any shape) into the buffer.
    pub fn face(&mut self, v: &View, poly: &[V3]) {
        let poly = near_clip(v, poly);
        if poly.len() < 3 {
            return;
        }
        // its plane, by Newell's method (fine for any simple polygon)
        let mut n = [0.0f32; 3];
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let k = dot3(n, sub3(poly[0], v.eye));
        let pts: Vec<V2> = poly
            .iter()
            .filter_map(|p| v.project(*p))
            .map(|(s, _)| s)
            .collect();
        if pts.len() < 3 {
            return;
        }
        let y0 = pts.iter().map(|p| p[1]).fold(f32::MAX, f32::min).max(0.0) as usize;
        let y1 = (pts.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil() as usize).min(self.h);
        let mut xs: Vec<f32> = Vec::new();
        for y in y0..y1 {
            let yc = y as f32 + 0.5;
            xs.clear();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a[1] <= yc) != (b[1] <= yc) {
                    xs.push(a[0] + (yc - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            xs.sort_by(f32::total_cmp);
            for pair in xs.as_chunks::<2>().0 {
                let xa = (pair[0] - 0.5).ceil().max(0.0) as usize;
                let xb = ((pair[1] - 0.5).floor() + 1.0).clamp(0.0, self.w as f32) as usize;
                for x in xa..xb {
                    // the depth where this pixel's ray meets the plane
                    let d = dot3(n, v.ray([x as f32 + 0.5, yc]));
                    if d.abs() < 1e-6 {
                        continue;
                    }
                    let z = k / d;
                    let cell = &mut self.z[y * self.w + x];
                    if z > 0.0 && z < *cell {
                        *cell = z;
                    }
                }
            }
        }
    }

    /// The farthest face round a screen point (a pixel either way), so that a face's own edges show.
    fn at(&self, s: V2) -> f32 {
        let (x, y) = (s[0].floor() as i64, s[1].floor() as i64);
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return f32::INFINITY;
        }
        let mut far = 0.0f32;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (xx, yy) = (
                    (x + dx).clamp(0, self.w as i64 - 1),
                    (y + dy).clamp(0, self.h as i64 - 1),
                );
                far = far.max(self.z[yy as usize * self.w + xx as usize]);
            }
        }
        far
    }

    /// Whether a point (metres) shows.
    pub fn sees(&self, v: &View, p: V3) -> bool {
        match v.project(p) {
            Some((s, z)) => z <= self.at(s) * (1.0 + ON.1) + ON.0,
            None => false,
        }
    }

    /// The parts of a line that show, each to `f` as a stroke on the screen.
    pub fn line(&self, v: &View, a: V3, b: V3, mut f: impl FnMut(V2, V2)) {
        let Some((a, b)) = v.clip(a, b) else { return };
        let (Some((sa, _)), Some((sb, _))) = (v.project(a), v.project(b)) else {
            return;
        };
        let n = ((sa[0] - sb[0]).hypot(sa[1] - sb[1]) * 1.5)
            .ceil()
            .clamp(1.0, 4000.0) as usize;
        let mut run: Option<V2> = None;
        let mut last = sa;
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let p = [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ];
            let Some((s, z)) = v.project(p) else { continue };
            let shows = z <= self.at(s) * (1.0 + ON.1) + ON.0;
            match (shows, run) {
                (true, None) => run = Some(s),
                (false, Some(r)) => {
                    f(r, last);
                    run = None;
                }
                _ => {}
            }
            last = s;
        }
        if let Some(r) = run {
            f(r, last);
        }
    }
}

/// The part of a polygon in front of the near plane (Sutherland and Hodgman).
fn near_clip(v: &View, poly: &[V3]) -> Vec<V3> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (za, zb) = (v.depth(a) - NEAR, v.depth(b) - NEAR);
        if za >= 0.0 {
            out.push(a);
        }
        if (za >= 0.0) != (zb >= 0.0) {
            let k = za / (za - zb);
            out.push([
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_hides_what_is_behind_it() {
        let site = crate::site::Site::load(include_bytes!("../data/shibuya.json")).unwrap();
        let v = View::new(&site, [390.0, 844.0]);
        let mut d = Depth::new([390.0, 844.0]);
        let m = site.middle();
        // a wall between the camera and the middle, square to the view
        let toward = [v.eye[0] - m[0], v.eye[1] - m[1]];
        let l = toward[0].hypot(toward[1]);
        let c = [m[0] + toward[0] / l * 10.0, m[1] + toward[1] / l * 10.0];
        let t = [-toward[1] / l * 8.0, toward[0] / l * 8.0];
        d.face(
            &v,
            &[
                [c[0] - t[0], c[1] - t[1], 0.0],
                [c[0] + t[0], c[1] + t[1], 0.0],
                [c[0] + t[0], c[1] + t[1], 30.0],
                [c[0] - t[0], c[1] - t[1], 30.0],
            ],
        );
        assert!(!d.sees(&v, [m[0], m[1], 0.0]));
        assert!(d.sees(&v, [c[0], c[1], 5.0]));
    }
}
