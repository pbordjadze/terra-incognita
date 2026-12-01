//! A sheet the size of one drawing, and the two things done to it: a shape filled with a grey of cel paint
//! (on the back of the cel, so the ink line stays on top) and an ink line drawn with a pen whose line swells
//! and thins along the stroke. Each pixel keeps its tone (0 black, 1 white) and how much of it is covered.

#[derive(Clone)]
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    /// (tone, cover) a pixel
    pub px: Vec<[f32; 2]>,
    acc: Vec<f32>,
}

impl Sheet {
    pub fn new(w: usize, h: usize) -> Sheet {
        Sheet {
            w,
            h,
            px: vec![[1.0, 0.0]; w * h],
            acc: vec![0.0; w * h],
        }
    }

    /// Lays `tone` over a pixel with coverage `c`.
    fn lay(&mut self, i: usize, tone: f32, c: f32) {
        let [t0, a0] = self.px[i];
        let a = a0 + c * (1.0 - a0);
        if a > 1e-5 {
            self.px[i] = [(tone * c + t0 * a0 * (1.0 - c)) / a, a];
        }
    }

    /// Lays the coverage gathered in `acc` in one tone, and clears it.
    fn flush(&mut self, tone: f32, x0: usize, x1: usize, y0: usize, y1: usize) {
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * self.w + x;
                let c = self.acc[i].min(1.0);
                if c > 0.0 {
                    self.lay(i, tone, c);
                    self.acc[i] = 0.0;
                }
            }
        }
    }

    /// Fills a closed polygon (pixel coordinates; even-odd) with `tone`, four sub-rows a pixel and the
    /// span ends' fractions kept, so the edge is smooth.
    pub fn fill(&mut self, poly: &[[f32; 2]], tone: f32) {
        if poly.len() < 3 {
            return;
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let (mut lx, mut hx) = (f32::MAX, f32::MIN);
        for p in poly {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
            lx = lx.min(p[0]);
            hx = hx.max(p[0]);
        }
        let y0 = lo.floor().max(0.0) as usize;
        let y1 = (hi.ceil().max(0.0) as usize).min(self.h);
        let x0 = lx.floor().max(0.0) as usize;
        let x1 = ((hx.ceil() + 1.0).max(0.0) as usize).min(self.w);
        const SUB: usize = 4;
        let mut xs: Vec<f32> = Vec::with_capacity(16);
        for y in y0..y1 {
            for s in 0..SUB {
                let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
                xs.clear();
                for k in 0..poly.len() {
                    let a = poly[k];
                    let b = poly[(k + 1) % poly.len()];
                    if (a[1] <= sy) != (b[1] <= sy) {
                        xs.push(a[0] + (sy - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
                xs.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
                for pair in xs.chunks(2) {
                    if pair.len() < 2 {
                        break;
                    }
                    self.span(y, pair[0], pair[1], 1.0 / SUB as f32);
                }
            }
        }
        self.flush(tone, x0, x1, y0, y1);
    }

    fn span(&mut self, y: usize, a: f32, b: f32, k: f32) {
        let a = a.max(0.0);
        let b = b.min(self.w as f32);
        if b <= a {
            return;
        }
        let ia = a.floor() as usize;
        let ib = b.floor() as usize;
        let row = y * self.w;
        if ia == ib {
            self.acc[row + ia] += (b - a) * k;
            return;
        }
        self.acc[row + ia] += (ia as f32 + 1.0 - a) * k;
        for x in ia + 1..ib.min(self.w) {
            self.acc[row + x] += k;
        }
        if ib < self.w {
            self.acc[row + ib] += (b - ib as f32) * k;
        }
    }

    /// An ink line along `pts`, `width` px at its fullest; the pen presses in the middle of the stroke and
    /// lifts at its ends (`swell` 0: an even line).
    pub fn stroke(&mut self, pts: &[[f32; 2]], width: f32, swell: f32, closed: bool, tone: f32) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let segs = if closed { n } else { n - 1 };
        let (mut x0, mut x1, mut y0, mut y1) = (self.w, 0, self.h, 0);
        for k in 0..segs {
            let a = pts[k];
            let b = pts[(k + 1) % n];
            let u0 = k as f32 / segs as f32;
            let u1 = (k + 1) as f32 / segs as f32;
            let r0 = 0.5 * width * press(u0, swell, closed);
            let r1 = 0.5 * width * press(u1, swell, closed);
            let r = r0.max(r1) + 1.0;
            let bx0 = ((a[0].min(b[0]) - r).floor().max(0.0)) as usize;
            let bx1 = ((a[0].max(b[0]) + r).ceil().max(0.0) as usize).min(self.w);
            let by0 = ((a[1].min(b[1]) - r).floor().max(0.0)) as usize;
            let by1 = ((a[1].max(b[1]) + r).ceil().max(0.0) as usize).min(self.h);
            x0 = x0.min(bx0);
            x1 = x1.max(bx1);
            y0 = y0.min(by0);
            y1 = y1.max(by1);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
            for y in by0..by1 {
                for x in bx0..bx1 {
                    let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                    let t = ((p[0] * d[0] + p[1] * d[1]) / l2).clamp(0.0, 1.0);
                    let q = [p[0] - d[0] * t, p[1] - d[1] * t];
                    let dist = (q[0] * q[0] + q[1] * q[1]).sqrt();
                    let rr = r0 + (r1 - r0) * t;
                    let c = (rr + 0.5 - dist).clamp(0.0, 1.0);
                    let i = y * self.w + x;
                    if c > self.acc[i] {
                        self.acc[i] = c;
                    }
                }
            }
        }
        if x1 > x0 && y1 > y0 {
            self.flush(tone, x0, x1, y0, y1);
        }
    }
}

/// How hard the pen presses `u` of the way along its stroke.
fn press(u: f32, swell: f32, closed: bool) -> f32 {
    if closed {
        1.0 - swell * 0.5 * (1.0 + (u * std::f32::consts::TAU * 2.0).cos()) * 0.5
    } else {
        1.0 - swell + swell * (u * std::f32::consts::PI).sin().max(0.0).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_fills_its_area() {
        let mut s = Sheet::new(20, 20);
        s.fill(&[[5.0, 5.0], [15.0, 5.0], [15.0, 15.0], [5.0, 15.0]], 0.5);
        let covered: f32 = s.px.iter().map(|p| p[1]).sum();
        assert!((covered - 100.0).abs() < 1.0, "{covered}");
        assert!((s.px[10 * 20 + 10][0] - 0.5).abs() < 1e-4);
    }
}
