//! The seal cutter's tools, on a block of stone (or a shell plaque) held as a map of how deep each point has
//! been cut. In Early Dynastic Ur, before the bow-driven cutting wheel (Sax and Meeks 1994 date its coming to
//! the Old Babylonian period, centuries later), a design was worked with three things, and only these are
//! here:
//!
//! - the **drill**, turned with abrasive sand: a round pit, a bowl in section, its bottom ringed by the
//!   turning grit (a head, an eye, a joint, a paw);
//! - the **graver**, a pointed hard stone or copper tool drawn along: a V-sectioned line, tapering in at
//!   each end (a leg, a mane's lock, a jaw, the frieze's border);
//! - **gouging**, the drill walked about and the hollow smoothed with a graver: a long rounded hollow (a
//!   body, a skirt, a jar).
//!
//! Every cut takes away stone: where two meet the deeper wins (`max`), as a second cut never puts any back.
//! A seal's map wraps round (`wrap`), since it is a cylinder.

/// A block being cut: `depth[y * w + x]`, 0 the polished surface, 1 the deepest cut.
#[derive(Clone, Debug)]
pub struct Stone {
    pub w: usize,
    pub h: usize,
    pub depth: Vec<f32>,
    /// Round the cylinder: a cut past one side comes in at the other.
    pub wrap: bool,
}

impl Stone {
    pub fn new(w: usize, h: usize, wrap: bool) -> Stone {
        Stone {
            w: w.max(1),
            h: h.max(1),
            depth: vec![0.0; w.max(1) * h.max(1)],
            wrap,
        }
    }

    /// Cuts to at least `d` at (x, y), wrapping or clipping.
    fn cut(&mut self, x: i64, y: i64, d: f32) {
        if y < 0 || y >= self.h as i64 || d <= 0.0 {
            return;
        }
        let x = if self.wrap {
            x.rem_euclid(self.w as i64)
        } else if x < 0 || x >= self.w as i64 {
            return;
        } else {
            x
        };
        let i = y as usize * self.w + x as usize;
        if self.depth[i] < d {
            self.depth[i] = d;
        }
    }

    pub fn at(&self, x: usize, y: usize) -> f32 {
        self.depth[(y % self.h) * self.w + (x % self.w)]
    }

    /// The drill: a pit of radius `r` (pixels) and depth `d`, its bottom ringed by the grit.
    pub fn drill(&mut self, c: [f32; 2], r: f32, d: f32) {
        let r = r.max(0.5);
        let (x0, x1) = ((c[0] - r).floor() as i64, (c[0] + r).ceil() as i64);
        let (y0, y1) = ((c[1] - r).floor() as i64, (c[1] + r).ceil() as i64);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let q = ((x as f32 - c[0]).hypot(y as f32 - c[1])) / r;
                if q < 1.0 {
                    let bowl = (1.0 - q * q).sqrt();
                    let rings = 1.0 - 0.06 * (q * 23.0).sin().abs();
                    self.cut(x, y, d * bowl * rings);
                }
            }
        }
    }

    /// Gouging: a rounded hollow, an ellipse of half-axes `a` along `angle` (radians) and `b` across it.
    pub fn gouge(&mut self, c: [f32; 2], a: f32, b: f32, angle: f32, d: f32) {
        let (s, co) = angle.sin_cos();
        let r = a.max(b).max(0.5);
        let (x0, x1) = ((c[0] - r).floor() as i64, (c[0] + r).ceil() as i64);
        let (y0, y1) = ((c[1] - r).floor() as i64, (c[1] + r).ceil() as i64);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 - c[0], y as f32 - c[1]);
                let u = (dx * co + dy * s) / a.max(0.5);
                let v = (-dx * s + dy * co) / b.max(0.5);
                let q = u * u + v * v;
                if q < 1.0 {
                    // the bottom smoothed flat-ish by the graver, the sides rounded
                    let bowl = (1.0 - q).sqrt().min(0.85) / 0.85;
                    self.cut(x, y, d * bowl);
                }
            }
        }
    }

    /// Gouging a shape: a hollow over the polygon `poly` (any simple outline), its bottom flat once `soft`
    /// pixels in from its edge, its sides rounded as the abraded hollow's are.
    pub fn hollow(&mut self, poly: &[[f32; 2]], soft: f32, d: f32) {
        if poly.len() < 3 {
            return;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for q in poly {
            x0 = x0.min(q[0]);
            y0 = y0.min(q[1]);
            x1 = x1.max(q[0]);
            y1 = y1.max(q[1]);
        }
        for y in y0.floor() as i64..=y1.ceil() as i64 {
            for x in x0.floor() as i64..=x1.ceil() as i64 {
                let pt = [x as f32, y as f32];
                if !inside(poly, pt) {
                    continue;
                }
                let edge = poly
                    .iter()
                    .zip(poly.iter().cycle().skip(1))
                    .map(|(a, b)| seg_dist(pt, *a, *b))
                    .fold(f32::MAX, f32::min);
                let k = (edge / soft.max(0.5)).min(1.0);
                self.cut(x, y, d * (k * (2.0 - k)).sqrt());
            }
        }
    }

    /// The graver drawn from `a` to `b`: a V-sectioned line `w` wide (pixels) at its middle and `d` deep,
    /// tapering in over `w` at each end.
    pub fn graver(&mut self, a: [f32; 2], b: [f32; 2], w: f32, d: f32) {
        self.groove(a, b, [w, w], d, [true, true]);
    }

    /// One run of the graver from `a` to `b`, `w` wide at each end, tapering in at the ends asked.
    fn groove(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], d: f32, ends: [bool; 2]) {
        let half = (w[0].max(w[1]) * 0.5).max(0.5);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy).max(1e-3);
        let (x0, x1) = (
            (a[0].min(b[0]) - half).floor() as i64,
            (a[0].max(b[0]) + half).ceil() as i64,
        );
        let (y0, y1) = (
            (a[1].min(b[1]) - half).floor() as i64,
            (a[1].max(b[1]) + half).ceil() as i64,
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 - a[0], y as f32 - a[1]);
                let t = ((px * dx + py * dy) / (len * len)).clamp(0.0, 1.0);
                let (ex, ey) = (px - t * dx, py - t * dy);
                let dist = ex.hypot(ey);
                let ww = w[0] + (w[1] - w[0]) * t;
                // the tool enters and leaves the stone: narrower and shallower at the ends
                let along = t * len;
                let mut taper: f32 = 1.0;
                if ends[0] {
                    taper = taper.min(along / ww.max(1.0));
                }
                if ends[1] {
                    taper = taper.min((len - along) / ww.max(1.0));
                }
                let taper = taper.clamp(0.25, 1.0);
                let hw = (ww * 0.5).max(0.5) * taper;
                if dist < hw {
                    self.cut(x, y, d * taper * (1.0 - dist / hw));
                }
            }
        }
    }

    /// The graver along a line of points, each with its own width, in one run (tapering only at its ends).
    pub fn stroke(&mut self, pts: &[[f32; 3]], d: f32) {
        let n = pts.len();
        for (i, p) in pts.windows(2).enumerate() {
            self.groove(
                [p[0][0], p[0][1]],
                [p[1][0], p[1][1]],
                [p[0][2], p[1][2]],
                d,
                [i == 0, i + 2 == n],
            );
        }
    }

    /// The graver round a circle of radius `r` about `c`, in one unbroken run.
    pub fn ring(&mut self, c: [f32; 2], r: f32, w: f32, d: f32) {
        let half = (w * 0.5).max(0.5);
        let reach = r + half;
        for y in (c[1] - reach).floor() as i64..=(c[1] + reach).ceil() as i64 {
            for x in (c[0] - reach).floor() as i64..=(c[0] + reach).ceil() as i64 {
                let off = ((x as f32 - c[0]).hypot(y as f32 - c[1]) - r).abs();
                if off < half {
                    self.cut(x, y, d * (1.0 - off / half));
                }
            }
        }
    }

    /// A smooth curve through three points (a quadratic), cut with the graver in `n` pieces.
    pub fn curve(&mut self, a: [f32; 2], m: [f32; 2], b: [f32; 2], w: f32, d: f32, n: usize) {
        let n = n.max(2);
        let mut pts = Vec::with_capacity(n + 1);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let s = 1.0 - t;
            let x = s * s * a[0] + 2.0 * s * t * m[0] + t * t * b[0];
            let y = s * s * a[1] + 2.0 * s * t * m[1] + t * t * b[1];
            // a hand-cut line thins toward its end
            pts.push([x, y, w * (1.0 - 0.35 * t)]);
        }
        self.stroke(&pts, d);
    }
}

/// Whether a point is inside a polygon (even-odd).
fn inside(poly: &[[f32; 2]], p: [f32; 2]) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                c = !c;
            }
        }
    }
    c
}

/// How far a point is from a segment.
fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = (dx * dx + dy * dy).max(1e-6);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0);
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drill_pit_is_deepest_in_its_middle() {
        let mut s = Stone::new(32, 32, false);
        s.drill([16.0, 16.0], 6.0, 1.0);
        assert!(s.at(16, 16) > 0.9);
        assert!(s.at(16, 16) > s.at(19, 16));
        assert_eq!(s.at(16, 24), 0.0);
    }

    #[test]
    fn a_second_cut_never_fills_the_first() {
        let mut s = Stone::new(32, 32, false);
        s.drill([16.0, 16.0], 6.0, 1.0);
        let before = s.at(16, 16);
        s.graver([0.0, 16.0], [31.0, 16.0], 3.0, 0.2);
        assert_eq!(s.at(16, 16), before);
        assert!(s.at(4, 16) > 0.0);
    }

    #[test]
    fn a_seal_wraps_round() {
        let mut s = Stone::new(32, 8, true);
        s.graver([28.0, 4.0], [36.0, 4.0], 3.0, 1.0);
        assert!(s.at(2, 4) > 0.0);
        let mut flat = Stone::new(32, 8, false);
        flat.graver([28.0, 4.0], [36.0, 4.0], 3.0, 1.0);
        assert_eq!(flat.at(2, 4), 0.0);
    }
}
