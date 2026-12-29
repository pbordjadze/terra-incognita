//! A pen and India ink on a sheet of drawing paper: every mark a stroke of a pointed steel nib, laid with the
//! kit's painter into the sheet's texture (its alpha the ink; the camera's shader puts the paper under it).
//! A newspaper cartoonist's line, as Johannesburg's papers printed it in 1916 from line blocks: black or
//! nothing, no greys but what hatching makes. The nib swells as it is pulled down and thins as it is pushed
//! sideways or up, and every stroke starts and ends on a point. Solid blacks are filled with the brush, its
//! edge a little ragged. Each sheet of the film is a new drawing, traced again from the last by hand, so
//! every line comes out a little differently each time (the drawing "boils").

use crate::rng::Rng;
use toy_kit::paint::{pm, Painter};

/// India ink: dense, a warm black.
const INK: [f32; 3] = [0.05, 0.045, 0.04];

/// The world (metres: x along the shore from the middle, y up from the water) on the sheet (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// pixels a metre, and where the water's surface crosses the middle
    pub s: f64,
    pub origin: [f64; 2],
    /// pixels a point (a line's weight follows the screen's density)
    pub ppp: f64,
    pub size: [f64; 2],
}

impl Sheet {
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.s,
            (self.origin[1] - px[1]) / self.s,
        ]
    }
    /// Half the width of the sheet, in metres.
    pub fn half(&self) -> f64 {
        self.size[0] * 0.5 / self.s
    }
    /// The panel's border, in pixels in from the edge.
    pub fn margin(&self) -> f64 {
        14.0 * self.ppp
    }
    /// Half the width inside the panel's border, in metres.
    pub fn inner(&self) -> f64 {
        (self.size[0] * 0.5 - self.margin() - 6.0 * self.ppp) / self.s
    }
}

/// The hand that draws one sheet.
pub struct Pen<'a> {
    pub painter: &'a mut Painter,
    pub rng: Rng,
    pub sheet: Sheet,
    /// how unsteady the hand is (pixels of wander, a point each)
    pub wobble: f64,
    /// how heavy the nib is today (1 a firm outline)
    pub weight: f64,
    /// how dark the mark is (ink 0.97; a pencil's grey less)
    pub tone: f64,
    /// laying paper, not ink (`paper`)
    white: bool,
}

impl<'a> Pen<'a> {
    pub fn new(painter: &'a mut Painter, sheet: Sheet, seed: u64) -> Pen<'a> {
        Pen {
            painter,
            rng: Rng::new(seed),
            sheet,
            wobble: 1.5,
            weight: 1.0,
            tone: 0.97,
            white: false,
        }
    }

    fn put(&mut self, a: [f64; 2], b: [f64; 2], r: f64, dark: f64) {
        let c = if self.white { [1.0; 3] } else { INK };
        let soft = (0.45 * self.sheet.ppp.sqrt()) as f32;
        self.painter.line(
            [a[0] as f32, a[1] as f32],
            [b[0] as f32, b[1] as f32],
            r.max(0.35) as f32,
            soft,
            pm([c[0], c[1], c[2], dark.clamp(0.0, 1.0) as f32]),
        );
    }

    /// Paper over what is drawn already: the polygon `poly` (world) left clean, as an inker leaves the
    /// background out behind what stands in front of it (the print reads paper where the colour is white).
    pub fn paper(&mut self, poly: &[[f64; 2]]) {
        let (tone, white) = (self.tone, self.white);
        self.tone = 1.0;
        self.white = true;
        self.fill(poly);
        self.tone = tone;
        self.white = white;
    }

    /// A nib stroke through points in pixels, `w` its widest (points): it starts on a point, swells where it
    /// is pulled down, and lifts off on a point.
    pub fn nib_px(&mut self, pts: &[[f64; 2]], w: f64) {
        if pts.len() < 2 {
            return;
        }
        let ppp = self.sheet.ppp;
        let total: f64 = pts
            .windows(2)
            .map(|p| ((p[1][0] - p[0][0]).powi(2) + (p[1][1] - p[0][1]).powi(2)).sqrt())
            .sum();
        if total < 0.3 || !total.is_finite() {
            return;
        }
        let wob = self.wobble * ppp * 0.5;
        let drift = [self.rng.signed() * wob, self.rng.signed() * wob];
        let mut run = 0.0;
        let taper = (total * 0.5).min(5.0 * ppp * w.max(0.6));
        let mut last = [pts[0][0] + drift[0], pts[0][1] + drift[1]];
        for p in pts.windows(2) {
            let d = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if len < 1e-6 {
                continue;
            }
            let pieces = (len / (9.0 * ppp)).ceil().clamp(1.0, 24.0) as usize;
            // a pointed nib: the slit opens on a downstroke (screen y grows), closes across
            let down = (d[1] / len).max(0.0);
            for k in 1..=pieces {
                let u = k as f64 / pieces as f64;
                let at = run + len * u;
                let ends = (at.min(total - at) / taper).clamp(0.0, 1.0);
                let q = [
                    p[0][0] + d[0] * u + drift[0] + self.rng.signed() * wob * 0.25,
                    p[0][1] + d[1] * u + drift[1] + self.rng.signed() * wob * 0.25,
                ];
                let r = 0.5
                    * ppp
                    * w
                    * self.weight
                    * (0.45 + 0.75 * down)
                    * (0.25 + 0.75 * ends.sqrt());
                self.put(last, q, r, self.tone);
                last = q;
            }
            run += len;
        }
    }

    /// A stroke through world points.
    pub fn nib(&mut self, pts: &[[f64; 2]], w: f64) {
        let px: Vec<[f64; 2]> = pts.iter().map(|&p| self.sheet.px(p)).collect();
        self.nib_px(&px, w);
    }

    /// A straight line in the world.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        self.nib(&[a, b], w);
    }

    /// A plain stroke between world points: even in width along its length, blunt at both ends, a hand's
    /// tremor along it (a tally's cut, not a drawn line's swell).
    pub fn plain(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        let (a, b) = (self.sheet.px(a), self.sheet.px(b));
        let ppp = self.sheet.ppp;
        let wob = self.wobble * ppp * 0.5;
        let drift = [self.rng.signed() * wob, self.rng.signed() * wob];
        let r = 0.5 * ppp * w * self.weight;
        let mut last = [a[0] + drift[0], a[1] + drift[1]];
        for k in 1..=4 {
            let u = k as f64 / 4.0;
            let q = [
                a[0] + (b[0] - a[0]) * u + drift[0] + self.rng.signed() * wob * 0.3,
                a[1] + (b[1] - a[1]) * u + drift[1] + self.rng.signed() * wob * 0.3,
            ];
            self.put(last, q, r, self.tone);
            last = q;
        }
    }

    /// A line of even width, as a ruling pen draws (the panel's border, a hair).
    pub fn rule_px(&mut self, a: [f64; 2], b: [f64; 2], w: f64) {
        let r = 0.5 * self.sheet.ppp * w;
        let wob = self.wobble * self.sheet.ppp * 0.3;
        let a = [
            a[0] + self.rng.signed() * wob,
            a[1] + self.rng.signed() * wob,
        ];
        let b = [
            b[0] + self.rng.signed() * wob,
            b[1] + self.rng.signed() * wob,
        ];
        self.put(a, b, r, 0.97);
    }

    /// A brush-filled black: the polygon `poly` (world) filled solid with a few close strokes, its edge a
    /// little ragged where the brush ran over.
    pub fn fill(&mut self, poly: &[[f64; 2]]) {
        if poly.len() < 3 {
            return;
        }
        let px: Vec<[f64; 2]> = poly.iter().map(|&p| self.sheet.px(p)).collect();
        let (mut y0, mut y1) = (f64::MAX, f64::MIN);
        for p in &px {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        let gap = (1.0 * self.sheet.ppp).max(1.0);
        let r = gap * 0.8;
        let mut y = y0 + gap * 0.5;
        let mut xs: Vec<f64> = Vec::with_capacity(8);
        while y < y1 {
            xs.clear();
            for i in 0..px.len() {
                let (a, b) = (px[i], px[(i + 1) % px.len()]);
                if (a[1] <= y) != (b[1] <= y) {
                    xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            xs.sort_by(f64::total_cmp);
            for pair in xs.chunks(2) {
                if let [a, b] = pair {
                    let j = self.rng.signed() * r * 0.25;
                    self.put([a + r * 0.6 + j, y], [b - r * 0.6 - j, y], r, self.tone);
                }
            }
            y += gap;
        }
    }

    /// Hatching over the world region `inside` within the box `lo`..`hi`: parallel nib strokes at `angle`
    /// (radians from the horizontal on the sheet) `gap` points apart, each run of a line inside one stroke.
    pub fn hatch(
        &mut self,
        lo: [f64; 2],
        hi: [f64; 2],
        angle: f64,
        gap: f64,
        w: f64,
        inside: &dyn Fn([f64; 2]) -> bool,
    ) {
        let (a, b) = (self.sheet.px([lo[0], hi[1]]), self.sheet.px([hi[0], lo[1]]));
        let (x0, y0, x1, y1) = (
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[0].max(b[0]),
            a[1].max(b[1]),
        );
        let gap = gap * self.sheet.ppp;
        let dir = [angle.cos(), -angle.sin()];
        let nrm = [-dir[1], dir[0]];
        let c = [(x0 + x1) * 0.5, (y0 + y1) * 0.5];
        let half = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt() * 0.5;
        let step = (3.0 * self.sheet.ppp).max(2.0);
        let lines = ((2.0 * half) / gap).ceil() as i64;
        let start = self.rng.unit() * gap;
        for i in 0..lines {
            let o = -half + start + i as f64 * gap + self.rng.signed() * gap * 0.1;
            let base = [c[0] + nrm[0] * o, c[1] + nrm[1] * o];
            let mut run: Option<[f64; 2]> = None;
            let mut t = -half;
            while t <= half + step {
                let p = [base[0] + dir[0] * t, base[1] + dir[1] * t];
                let in_box = p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1;
                let isin = in_box && t <= half && inside(self.sheet.world(p));
                match (run, isin) {
                    (None, true) => run = Some(p),
                    (Some(s), false) => {
                        self.nib_px(&[s, p], w);
                        run = None;
                    }
                    _ => {}
                }
                t += step;
            }
        }
    }

    /// A freehand ring, centre and radius in the world, `turns` of a full circle from `from` (rad).
    pub fn arc(&mut self, c: [f64; 2], r: [f64; 2], from: f64, turns: f64, w: f64) {
        let n =
            ((r[0].max(r[1]) * self.sheet.s) / (3.0 * self.sheet.ppp)).clamp(20.0, 48.0) as usize;
        let pts: Vec<[f64; 2]> = (0..=n)
            .map(|k| {
                let a = from + k as f64 / n as f64 * std::f64::consts::TAU * turns;
                [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
            })
            .collect();
        self.nib(&pts, w);
    }
}
