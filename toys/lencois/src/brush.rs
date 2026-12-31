//! The hand's tools, laid with the kit's painter into the sheet: a dip pen's ink line (thicker on the down
//! strokes, thinning at the ends, wandering a little off true, a new line on every drawing, as a cel inker's
//! does), a flat body of opaque paint on the back of a cel (laid in close strokes that cover, so its edge is
//! the brush's), and the background painter's brush (short loaded strokes of gouache on paper, each a
//! little lighter or darker than the last, so a large area shows the hand that painted it).
//!
//! Colours are given straight (the kit's painter premultiplies them). Colours are the drawings' own: the film never saw them (`camera.wgsl` photographs them on black-and-white
//! stock), but it is the paint's colour that sets each grey it records.

use crate::sim::Rng;
use crate::stage::Stage;
use toy_kit::paint::Painter;

/// India ink: never quite black.
pub const INK: [f32; 3] = [0.07, 0.06, 0.07];

pub struct Brush<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub st: Stage,
    /// how unsteady the hand is (1 a careful inker)
    pub wobble: f64,
}

impl<'a> Brush<'a> {
    pub fn new(painter: &'a mut Painter, st: Stage, seed: u64) -> Brush<'a> {
        Brush {
            painter,
            rng: Rng::new(seed),
            st,
            wobble: 1.0,
        }
    }

    fn pxw(&self, w: f64) -> f32 {
        (w * self.st.ppp).max(0.6) as f32
    }

    /// An ink line through world points: `weight` in points at its fullest, swelling in its middle and
    /// thinning to its ends as a pen's line does.
    pub fn ink(&mut self, pts: &[[f64; 2]], weight: f64) {
        self.ink_col(pts, weight, INK, 1.0);
    }

    /// An ink line of another colour (a coloured line, as Disney's ink and paint used for soft edges). A
    /// long line is inked as a cel inker inks one, in several strokes of the pen that overlap a little,
    /// each pressed harder in its middle and lifted at its ends; each drawing's strokes fall a little
    /// differently (the line boils), and each its own weight.
    pub fn ink_col(&mut self, pts: &[[f64; 2]], weight: f64, col: [f32; 3], alpha: f32) {
        if pts.len() < 2 {
            return;
        }
        let mut acc = Vec::with_capacity(pts.len());
        acc.push(0.0);
        for w in pts.windows(2) {
            let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            acc.push(acc[acc.len() - 1] + d);
        }
        let total = acc[acc.len() - 1];
        if total <= 1e-9 {
            return;
        }
        let mut from = 0.0;
        loop {
            let len = 1.3 + 1.9 * self.rng.unit();
            let to = if total - (from + len) < 0.7 {
                total
            } else {
                from + len
            };
            self.stroke(pts, &acc, from, to, weight, col, alpha);
            if to >= total {
                break;
            }
            from = to - 0.06 - 0.06 * self.rng.unit();
        }
    }

    /// One stroke of the pen along `pts` from arc length `from` to `to` (world).
    #[allow(clippy::too_many_arguments)] // the line, where along it, and the ink
    fn stroke(
        &mut self,
        pts: &[[f64; 2]],
        acc: &[f64],
        from: f64,
        to: f64,
        weight: f64,
        col: [f32; 3],
        alpha: f32,
    ) {
        let at = |s: f64| -> [f64; 2] {
            let i = acc.partition_point(|&a| a < s).clamp(1, acc.len() - 1);
            let (a, b) = (acc[i - 1], acc[i]);
            let t = if b > a { (s - a) / (b - a) } else { 0.0 };
            let (p, q) = (pts[i - 1], pts[i]);
            [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
        };
        let len = to - from;
        // pieces small enough for the pen's pressure to show, never fewer than six
        let n = ((len / 0.1).ceil() as usize).clamp(6, 64);
        // the hand's unsteadiness, in pixels: a stroke bows a little to one side, its own way each drawing
        let w = self.wobble * 0.95 * self.st.ppp;
        let bow = self.rng.signed() * w;
        let press = 0.78 + 0.45 * self.rng.unit();
        let phase = self.rng.unit() * std::f64::consts::TAU;
        let waves = 0.6 + 1.2 * self.rng.unit();
        let mut last = self.st.px(at(from));
        for k in 1..=n {
            let u = k as f64 / n as f64;
            let q = self.st.px(at(from + len * u));
            let off = bow * (std::f64::consts::PI * u).sin() + self.rng.signed() * w * 0.22;
            let q = [q[0] + off, q[1] - off * 0.5];
            let um = (k as f64 - 0.5) / n as f64;
            // the pen set down, pressed, and lifted off a little quicker than it went down
            let taper = (um / 0.2)
                .min(1.0)
                .sqrt()
                .min(((1.0 - um) / 0.28).min(1.0))
                .max(0.18);
            let swell = 1.0 + 0.22 * (um * waves * std::f64::consts::TAU + phase).sin();
            let r = self.pxw(weight * 0.5 * press * taper * swell);
            self.painter.line(
                [last[0] as f32, last[1] as f32],
                [q[0] as f32, q[1] as f32],
                r,
                0.6,
                [col[0], col[1], col[2], alpha],
            );
            last = q;
        }
    }

    /// A closed ink outline.
    pub fn ink_loop(&mut self, pts: &[[f64; 2]], weight: f64) {
        let mut v = pts.to_vec();
        if let Some(&f) = pts.first() {
            v.push(f);
        }
        self.ink(&v, weight);
    }

    /// Flat opaque paint inside a polygon (world points), laid as close horizontal strokes that cover.
    pub fn fill(&mut self, poly: &[[f64; 2]], col: [f32; 3]) {
        let px: Vec<[f64; 2]> = poly.iter().map(|p| self.st.px(*p)).collect();
        fill_px(self.painter, &px, col, self.st.ppp);
    }

    /// Paint laid with a brush across a shape: a flat body first, then rows of loaded strokes over it, each
    /// a little lighter or darker (`col` gives the paint at a place and a stroke's own nudge, -1..1). The
    /// strokes are fixed in the world (`row` apart, `seed`ed), so the same paint stays where it was laid
    /// while the shape's edge moves over it.
    pub fn wash(
        &mut self,
        poly: &[[f64; 2]],
        col: impl Fn([f64; 2], f64) -> [f32; 3],
        row: f64,
        seed: u64,
    ) {
        if poly.len() < 3 {
            return;
        }
        let (mut y0, mut y1, mut cx, mut cy) = (f64::MAX, f64::MIN, 0.0, 0.0);
        for p in poly {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
            cx += p[0];
            cy += p[1];
        }
        let n = poly.len() as f64;
        self.fill(poly, col([cx / n, cy / n], 0.0));
        self.strokes(poly, (y0, y1), &col, (row, 1.3), seed, 0.12);
    }

    /// A glaze: a wash with no flat body under it and soft-ended strokes, so where its paint fades to the
    /// paper's (`col` choosing it) it shows no edge.
    pub fn glaze(
        &mut self,
        poly: &[[f64; 2]],
        col: impl Fn([f64; 2], f64) -> [f32; 3],
        row: f64,
        seed: u64,
    ) {
        if poly.len() < 3 {
            return;
        }
        let (mut y0, mut y1) = (f64::MAX, f64::MIN);
        for p in poly {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        // short strokes, so the paint's fading shows no stroke's length
        self.strokes(poly, (y0, y1), &col, (row, row * 4.0), seed, 0.6);
    }

    /// A wash's or a glaze's rows of strokes across `poly`, between heights `ys`, `row` apart and about `seg` long.
    fn strokes(
        &mut self,
        poly: &[[f64; 2]],
        ys: (f64, f64),
        col: &dyn Fn([f64; 2], f64) -> [f32; 3],
        (row, seg): (f64, f64),
        seed: u64,
        softness: f32,
    ) {
        let (y0, y1) = ys;
        let r = (row * 0.72 * self.st.s) as f32;
        let soft = (softness * r).max(1.0);
        let inset = row * 0.45;
        // a stroke is as thick as its brush: it keeps inside the shape across its whole width, so it never
        // overhangs a nearly level edge, and the flat body's edge is the shape's
        let half = row * 0.72;
        let mut spans: Vec<(f64, f64)> = Vec::with_capacity(8);
        let mut j = (y0 / row).floor() as i64;
        while (j as f64) * row < y1 {
            let jitter = hash(seed, j, 0) * 0.12 * row;
            let y = j as f64 * row + jitter;
            j += 1;
            if y <= y0 || y >= y1 {
                continue;
            }
            let (mid, lo, hi) = (runs(poly, y), runs(poly, y - half), runs(poly, y + half));
            spans.clear();
            spans.extend(meet(&meet(&mid, &lo), &hi));
            for &(a, b) in &spans {
                let (a, b) = (a + inset, b - inset);
                if b <= a {
                    continue;
                }
                // the strokes along this row, each from where the last ended, of its own length
                let mut k = (a / seg).floor() as i64;
                while (k as f64) * seg < b {
                    let s0 = (k as f64 + 0.45 * hash(seed, j, k)) * seg;
                    let s1 = ((k + 1) as f64 + 0.45 * hash(seed, j, k + 1)) * seg + 0.12;
                    let nudge = hash(seed ^ 0x5A, j, k);
                    k += 1;
                    let (s0, s1) = (s0.max(a), s1.min(b));
                    if s1 <= s0 {
                        continue;
                    }
                    let tilt = hash(seed ^ 0x77, j, k) * 0.15 * row;
                    let c = col([(s0 + s1) * 0.5, y], nudge);
                    let (p, q) = (self.st.px([s0, y - tilt]), self.st.px([s1, y + tilt]));
                    self.painter.line(
                        [p[0] as f32, p[1] as f32],
                        [q[0] as f32, q[1] as f32],
                        r,
                        soft,
                        [c[0], c[1], c[2], 0.9],
                    );
                }
            }
        }
    }

    /// The background painter's brush: a loaded stroke of gouache from `a` to `b` (world), `width` in
    /// points, its colour nudged lighter or darker by `vary`.
    pub fn daub(&mut self, a: [f64; 2], b: [f64; 2], width: f64, col: [f32; 3], vary: f64) {
        let k = 1.0 + self.rng.signed() * vary;
        let c = [
            (col[0] as f64 * k).min(1.0) as f32,
            (col[1] as f64 * k).min(1.0) as f32,
            (col[2] as f64 * k).min(1.0) as f32,
        ];
        let (pa, pb) = (self.st.px(a), self.st.px(b));
        let r = self.pxw(width * 0.5);
        self.painter.line(
            [pa[0] as f32, pa[1] as f32],
            [pb[0] as f32, pb[1] as f32],
            r,
            (0.35 * r).max(0.8),
            [c[0], c[1], c[2], 0.92],
        );
    }

    /// A round dab of paint (an egg, an eye, a drop), radius in points.
    pub fn dot(&mut self, c: [f64; 2], r: f64, col: [f32; 3], alpha: f32) {
        let p = self.st.px(c);
        self.painter.disc(
            [p[0] as f32, p[1] as f32],
            self.pxw(r),
            0.7,
            [col[0], col[1], col[2], alpha],
        );
    }
}

/// Where two sets of runs along a row overlap.
fn meet(p: &[(f64, f64)], q: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(p.len());
    for &(a, b) in p {
        for &(c, d) in q {
            let (l, r) = (a.max(c), b.min(d));
            if r > l {
                out.push((l, r));
            }
        }
    }
    out
}

/// Where a polygon crosses the level `y`: the runs inside it, left to right.
fn runs(poly: &[[f64; 2]], y: f64) -> Vec<(f64, f64)> {
    let mut xs: Vec<f64> = Vec::with_capacity(16);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] <= y) != (b[1] <= y) {
            let t = (y - a[1]) / (b[1] - a[1]);
            xs.push(a[0] + t * (b[0] - a[0]));
        }
    }
    xs.sort_by(|a, b| a.total_cmp(b));
    xs.chunks(2)
        .filter_map(|p| if let [a, b] = p { Some((*a, *b)) } else { None })
        .collect()
}

/// Fills a polygon in pixels with flat colour: close horizontal strokes, each the polygon's runs on its row.
pub fn fill_px(painter: &mut Painter, px: &[[f64; 2]], col: [f32; 3], ppp: f64) {
    if px.len() < 3 {
        return;
    }
    let (mut y0, mut y1) = (f64::MAX, f64::MIN);
    for p in px {
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    if !(y0.is_finite() && y1.is_finite()) {
        return;
    }
    let step = ppp.max(1.5);
    let r = (step * 0.62) as f32;
    let colour = [col[0], col[1], col[2], 1.0];
    let mut xs: Vec<f64> = Vec::with_capacity(16);
    let mut y = y0 + step * 0.5;
    while y < y1 {
        xs.clear();
        for i in 0..px.len() {
            let (a, b) = (px[i], px[(i + 1) % px.len()]);
            if (a[1] <= y) != (b[1] <= y) {
                let t = (y - a[1]) / (b[1] - a[1]);
                xs.push(a[0] + t * (b[0] - a[0]));
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.chunks(2) {
            if let [a, b] = pair {
                painter.line([*a as f32, y as f32], [*b as f32, y as f32], r, 0.5, colour);
            }
        }
        y += step;
    }
    // its edge traced round in the same paint, so a sloping edge is the brush's, not the rows' steps
    for i in 0..px.len() {
        let (a, b) = (px[i], px[(i + 1) % px.len()]);
        painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            (step * 0.5) as f32,
            0.8,
            colour,
        );
    }
}

/// A fixed number in -1..1 for a seed and two indices (where a stroke of a wash lies, and its paint).
pub fn hash(seed: u64, a: i64, b: i64) -> f64 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((a as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add((b as u64).wrapping_mul(0x1656_67B1_9E37_79F9));
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}
