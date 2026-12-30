//! Pen, wash and scissors on card, on the CPU: each chessman is drawn once, as Peter Firmin drew a
//! figure for Smallfilms, then cut out, and that one card is what is pushed about the table and filmed
//! (`cards.rs` draws them, `stand.rs` films them). A sheet is a square of greys with how much card there
//! is at each pixel: a shape is filled with a tone (a wash), a pen line drawn over it, and the card cut
//! round the drawing a little outside its outline.
//!
//! Shapes are in the figure's own units: x from -0.5 to 0.5 across, y from 0 (its foot) to 1 up.

pub type P = [f32; 2];
/// A colour on the card (display RGB, 0 to 1).
pub type C = [f32; 3];

pub struct Sheet {
    pub n: usize,
    /// the colour drawn at each pixel, rows from the top
    pub tone: Vec<C>,
    /// how much of the figure covers each pixel (0 to 1): the card is cut round it
    pub body: Vec<f32>,
    /// a pen's coverage for the stroke being drawn (reused)
    scratch: Vec<f32>,
}

/// A point on the sheet's pixels from a figure point, through the hand's unsteadiness: a slow, smooth
/// waver (about half a percent of the figure) so no line is ruled.
fn px(n: usize, p: P) -> [f32; 2] {
    let s = n as f32;
    let wx = 0.004 * ((p[1] * 23.0 + p[0] * 7.0).sin() + 0.6 * (p[1] * 51.0 + 1.3).sin());
    let wy = 0.004 * ((p[0] * 19.0 - p[1] * 5.0).sin() + 0.6 * (p[0] * 43.0 + 0.7).sin());
    [(p[0] + wx + 0.5) * s, (1.0 - p[1] - wy) * s]
}

impl Sheet {
    /// A sheet of card of colour `card`.
    pub fn new(n: usize, card: C) -> Sheet {
        Sheet {
            n,
            tone: vec![card; n * n],
            body: vec![0.0; n * n],
            scratch: vec![0.0; n * n],
        }
    }

    /// Lays `cover` (0 to 1 per pixel, in `scratch`) on the sheet in `tone`; `body`: it is part of the
    /// figure the card is cut round.
    fn lay(&mut self, tone: C, body: bool) {
        for i in 0..self.n * self.n {
            let a = self.scratch[i];
            if a > 0.0 {
                for (c, &v) in self.tone[i].iter_mut().zip(&tone) {
                    *c += (v - *c) * a;
                }
                if body {
                    self.body[i] = self.body[i].max(a);
                }
                self.scratch[i] = 0.0;
            }
        }
    }

    /// Fills a closed polygon (even-odd) with `tone`, antialiased: four scanlines a pixel, each span's
    /// ends covered by the fraction of the pixel they reach.
    pub fn fill(&mut self, poly: &[P], tone: C, body: bool) {
        if poly.len() < 3 {
            return;
        }
        let n = self.n;
        let pts: Vec<[f32; 2]> = poly.iter().map(|&p| px(n, p)).collect();
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for p in &pts {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        const SUB: usize = 4;
        let row0 = (y0.floor().max(0.0)) as usize;
        let row1 = (y1.ceil().min(n as f32)) as usize;
        let mut xs: Vec<f32> = Vec::with_capacity(16);
        for row in row0..row1 {
            for k in 0..SUB {
                let y = row as f32 + (k as f32 + 0.5) / SUB as f32;
                xs.clear();
                for i in 0..pts.len() {
                    let a = pts[i];
                    let b = pts[(i + 1) % pts.len()];
                    if (a[1] <= y) != (b[1] <= y) {
                        xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
                xs.sort_by(f32::total_cmp);
                for pair in xs.chunks(2) {
                    if pair.len() < 2 {
                        continue;
                    }
                    self.span(row, pair[0], pair[1], 1.0 / SUB as f32);
                }
            }
        }
        self.lay(tone, body);
    }

    /// Adds `w` of coverage over x from `a` to `b` on pixel row `row`.
    fn span(&mut self, row: usize, a: f32, b: f32, w: f32) {
        let n = self.n;
        let a = a.clamp(0.0, n as f32);
        let b = b.clamp(0.0, n as f32);
        if b <= a {
            return;
        }
        let (ia, ib) = (a.floor() as usize, (b.ceil() as usize).min(n));
        let base = row * n;
        for x in ia..ib {
            let lo = a.max(x as f32);
            let hi = b.min(x as f32 + 1.0);
            let c = &mut self.scratch[base + x];
            *c = (*c + (hi - lo) * w).min(1.0);
        }
    }

    /// A pen line through `pts`, its width (figure units) at each point, in `tone`. A nib's line: round
    /// ends, its weight swelling and thinning as the points say.
    pub fn pen(&mut self, pts: &[P], widths: &[f32], tone: C, body: bool) {
        let n = self.n;
        let s = n as f32;
        for i in 0..pts.len().saturating_sub(1) {
            let a = px(n, pts[i]);
            let b = px(n, pts[i + 1]);
            let wa = widths[i.min(widths.len() - 1)] * s * 0.5;
            let wb = widths[(i + 1).min(widths.len() - 1)] * s * 0.5;
            let r = wa.max(wb) + 1.0;
            let x0 = (a[0].min(b[0]) - r).floor().max(0.0) as usize;
            let x1 = ((a[0].max(b[0]) + r).ceil() as usize).min(n);
            let y0 = (a[1].min(b[1]) - r).floor().max(0.0) as usize;
            let y1 = ((a[1].max(b[1]) + r).ceil() as usize).min(n);
            let ab = [b[0] - a[0], b[1] - a[1]];
            let ll = (ab[0] * ab[0] + ab[1] * ab[1]).max(1e-6);
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                    let h = ((p[0] * ab[0] + p[1] * ab[1]) / ll).clamp(0.0, 1.0);
                    let d = (p[0] - ab[0] * h).hypot(p[1] - ab[1] * h);
                    let w = wa + (wb - wa) * h;
                    let c = (w - d + 0.5).clamp(0.0, 1.0);
                    let at = &mut self.scratch[y * n + x];
                    *at = at.max(c);
                }
            }
        }
        self.lay(tone, body);
    }

    /// A pen line of one width.
    pub fn line(&mut self, pts: &[P], w: f32, tone: C) {
        self.pen(pts, &[w], tone, false);
    }

    /// Hatching over a shape: parallel pen strokes `gap` apart at `angle` (radians), clipped to the
    /// polygon, as a pen shades.
    pub fn hatch(&mut self, poly: &[P], angle: f32, gap: f32, tone: C) {
        let (c, sn) = (angle.cos(), angle.sin());
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for q in poly {
            let d = -q[0] * sn + q[1] * c;
            lo = lo.min(d);
            hi = hi.max(d);
        }
        let mut d = lo + gap * 0.5;
        while d < hi {
            // the line's crossings with the polygon, along it
            let mut ts: Vec<f32> = Vec::new();
            for i in 0..poly.len() {
                let a = poly[i];
                let b = poly[(i + 1) % poly.len()];
                let da = -a[0] * sn + a[1] * c - d;
                let db = -b[0] * sn + b[1] * c - d;
                if (da <= 0.0) != (db <= 0.0) {
                    let t = da / (da - db);
                    let q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                    ts.push(q[0] * c + q[1] * sn);
                }
            }
            ts.sort_by(f32::total_cmp);
            for pair in ts.chunks(2) {
                if pair.len() == 2 && pair[1] - pair[0] > 0.01 {
                    let at = |t: f32| [t * c - d * sn, t * sn + d * c];
                    let (a, b) = (at(pair[0] + 0.004), at(pair[1] - 0.004));
                    self.pen(&[a, b], &[0.004, 0.007], tone, false);
                }
            }
            d += gap;
        }
    }

    /// The figure's outline drawn in pen round a filled shape: the fill, then the line round it.
    pub fn shape(&mut self, poly: &[P], tone: C, ink: C, w: f32) {
        self.fill(poly, tone, true);
        let mut ring: Vec<P> = poly.to_vec();
        ring.push(poly[0]);
        self.pen(&ring, &[w], ink, true);
    }

    /// The card cut out with scissors `margin` pixels outside the drawing: the alpha of each pixel (a
    /// dilation of the figure's coverage, its edge one pixel soft).
    pub fn cut(&self, margin: f32) -> Vec<f32> {
        let n = self.n as i32;
        let m = margin.ceil() as i32;
        let mut out = vec![0.0f32; (n * n) as usize];
        // the distance to the nearest covered pixel, within the margin: a small disc's max
        let mut offs = Vec::new();
        for dy in -m..=m {
            for dx in -m..=m {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d <= margin + 1.0 {
                    offs.push((dx, dy, (margin + 1.0 - d).clamp(0.0, 1.0)));
                }
            }
        }
        for y in 0..n {
            for x in 0..n {
                let mut a = 0.0f32;
                for &(dx, dy, w) in &offs {
                    let (xx, yy) = (x + dx, y + dy);
                    if xx < 0 || yy < 0 || xx >= n || yy >= n {
                        continue;
                    }
                    a = a.max(self.body[(yy * n + xx) as usize] * w);
                    if a >= 1.0 {
                        break;
                    }
                }
                out[(y * n + x) as usize] = a;
            }
        }
        out
    }
}

/// An ellipse's outline, `k` points: centre, half-widths.
pub fn ellipse(c: P, r: [f32; 2], k: usize) -> Vec<P> {
    (0..k)
        .map(|i| {
            let a = i as f32 / k as f32 * std::f32::consts::TAU;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// A quadratic curve's points from `a` through the pull of `c` to `b`.
pub fn curve(a: P, c: P, b: P, k: usize) -> Vec<P> {
    (0..=k)
        .map(|i| {
            let t = i as f32 / k as f32;
            let u = 1.0 - t;
            [
                u * u * a[0] + 2.0 * u * t * c[0] + t * t * b[0],
                u * u * a[1] + 2.0 * u * t * c[1] + t * t * b[1],
            ]
        })
        .collect()
}

/// An arch: a rectangle from `y0` up to `y1` across ±`w`, its top rounded into a half ellipse of height
/// `h` (the throne's back, the pawn's slab).
pub fn arch(w: f32, y0: f32, y1: f32, h: f32, k: usize) -> Vec<P> {
    let mut p = vec![[-w, y0], [w, y0], [w, y1 - h]];
    for i in 1..k {
        let a = i as f32 / k as f32 * std::f32::consts::PI;
        p.push([w * a.cos(), y1 - h + h * a.sin()]);
    }
    p.push([-w, y1 - h]);
    p
}

/// The same shape mirrored across the figure's middle.
pub fn mirror(p: &[P]) -> Vec<P> {
    p.iter().rev().map(|q| [-q[0], q[1]]).collect()
}
