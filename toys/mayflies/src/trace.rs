//! Cohl's light box: each drawing traced from the one before. A thing drawn in the last drawing is drawn
//! again from where its line was there (its old tracing error carried over, most of it) plus a fresh error
//! of the hand, while the drawing aims at where the thing is now; so the line wanders and boils from
//! drawing to drawing but never drifts off its form. A thing new to the drawing is drawn fresh. All in
//! points, with a single-weight pen (`Pen` turns a glyph's own coordinates into the page's).

use crate::evening::Rng;
use std::collections::HashMap;

/// How much of the last drawing's error a tracing keeps (the rest is the hand aiming at the form).
const KEEP: f64 = 0.72;
/// How smooth the hand's error is along a line (0 every point its own, toward 1 one long sway).
const ALONG: f64 = 0.62;
/// How often a line is gone over twice.
const DOUBLE: f64 = 0.14;

pub struct Tracer {
    prev: HashMap<u64, (u32, u32)>,
    prev_err: Vec<[f32; 2]>,
    next: HashMap<u64, (u32, u32)>,
    next_err: Vec<[f32; 2]>,
    /// The drawing: polylines in points, laid out end to end, and where each ends.
    pub pts: Vec<[f32; 2]>,
    pub ends: Vec<u32>,
    rng: Rng,
    key: u64,
    stroke: u64,
    wobble: f64,
}

impl Tracer {
    pub fn new() -> Tracer {
        Tracer {
            prev: HashMap::new(),
            prev_err: Vec::new(),
            next: HashMap::new(),
            next_err: Vec::new(),
            pts: Vec::new(),
            ends: Vec::new(),
            rng: Rng::new(1908),
            key: 0,
            stroke: 0,
            wobble: 0.5,
        }
    }

    /// A new sheet on the light box, over the last drawing.
    pub fn sheet(&mut self, seed: u64) {
        std::mem::swap(&mut self.prev, &mut self.next);
        std::mem::swap(&mut self.prev_err, &mut self.next_err);
        self.next.clear();
        self.next_err.clear();
        self.pts.clear();
        self.ends.clear();
        self.rng = Rng::new(seed);
    }

    /// The next thing drawn: its key (the same for the same thing in every drawing) and how far the hand
    /// strays tracing it (points).
    pub fn thing(&mut self, key: u64, wobble: f64) {
        self.key = key;
        self.stroke = 0;
        self.wobble = wobble;
    }

    /// One pen line through these points (on the page, points).
    pub fn line(&mut self, pts: &[[f64; 2]]) {
        let n = pts.len();
        if n < 2 || pts.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
            self.stroke += 1;
            return;
        }
        let key = self.key.wrapping_mul(64).wrapping_add(self.stroke);
        self.stroke += 1;
        let old = self
            .prev
            .get(&key)
            .filter(|(_, len)| *len as usize == n)
            .map(|(at, _)| *at as usize);
        let at = self.next_err.len();
        let w = self.wobble;
        let mut sway = [self.rng.gauss() * w, self.rng.gauss() * w];
        for (k, p) in pts.iter().enumerate() {
            let fresh = [self.rng.gauss() * w, self.rng.gauss() * w];
            sway = [
                sway[0] * ALONG + fresh[0] * (1.0 - ALONG),
                sway[1] * ALONG + fresh[1] * (1.0 - ALONG),
            ];
            let e = match old {
                Some(o) => {
                    let pe = self.prev_err[o + k];
                    [
                        pe[0] as f64 * KEEP + sway[0] * 0.75,
                        pe[1] as f64 * KEEP + sway[1] * 0.75,
                    ]
                }
                // drawn fresh: the first try at a form strays further
                None => [sway[0] * 1.6, sway[1] * 1.6],
            };
            self.next_err.push([e[0] as f32, e[1] as f32]);
            self.pts.push([(p[0] + e[0]) as f32, (p[1] + e[1]) as f32]);
        }
        // the pen runs on a little past where it meant to stop
        let over = self.rng.f() * 0.8 * w;
        let m = self.pts.len();
        let (a, b) = (self.pts[m - 2], self.pts[m - 1]);
        let d = [(b[0] - a[0]) as f64, (b[1] - a[1]) as f64];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l > 1e-3 {
            self.pts[m - 1] = [
                b[0] + (d[0] / l * over) as f32,
                b[1] + (d[1] / l * over) as f32,
            ];
        }
        self.next.insert(key, (at as u32, n as u32));
        self.ends.push(self.pts.len() as u32);
        // now and then the hand goes over a line twice, the second pass a little off the first: the
        // light box's doubled line, fresh in every drawing
        if n >= 3 && self.rng.f() < DOUBLE {
            let from = self.pts.len() - n;
            let off = [self.rng.gauss() * w * 1.4, self.rng.gauss() * w * 1.4];
            let (a, b) = (from + n / 5, from + n - n / 5);
            for k in a..b {
                let p = self.pts[k];
                let d = [self.rng.gauss() * w * 0.3, self.rng.gauss() * w * 0.3];
                self.pts
                    .push([p[0] + (off[0] + d[0]) as f32, p[1] + (off[1] + d[1]) as f32]);
            }
            if b - a >= 2 {
                self.ends.push(self.pts.len() as u32);
            } else {
                self.pts.truncate(self.pts.len() - (b - a));
            }
        }
    }

    /// Segments drawn on this sheet so far.
    pub fn segments(&self) -> usize {
        self.pts.len().saturating_sub(self.ends.len())
    }
}

impl Default for Tracer {
    fn default() -> Self {
        Tracer::new()
    }
}

/// Where a glyph's own coordinates go on the page: `at` + `d` * x + `n` * y, in points.
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub at: [f64; 2],
    pub d: [f64; 2],
    pub n: [f64; 2],
}

impl Xf {
    /// Facing along `dir` on the page (a unit vector), `s` points a unit, its up the page's up as near as
    /// it can be.
    pub fn facing(at: [f64; 2], dir: [f64; 2], s: f64) -> Xf {
        let up = if dir[0] >= 0.0 {
            [dir[1], -dir[0]]
        } else {
            [-dir[1], dir[0]]
        };
        Xf {
            at,
            d: [dir[0] * s, dir[1] * s],
            n: [up[0] * s, up[1] * s],
        }
    }

    pub fn apply(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.at[0] + self.d[0] * p[0] + self.n[0] * p[1],
            self.at[1] + self.d[1] * p[0] + self.n[1] * p[1],
        ]
    }
}

/// A glyph's pen: lines in the glyph's coordinates, onto the tracer's page.
pub struct Pen<'a> {
    pub t: &'a mut Tracer,
    pub xf: Xf,
}

impl Pen<'_> {
    pub fn line(&mut self, local: &[[f64; 2]]) {
        let mut buf = [[0.0; 2]; 24];
        let n = local.len().min(buf.len());
        for k in 0..n {
            buf[k] = self.xf.apply(local[k]);
        }
        self.t.line(&buf[..n]);
    }

    /// A closed loop through these points.
    pub fn ring(&mut self, local: &[[f64; 2]]) {
        let mut buf = [[0.0; 2]; 25];
        let n = local.len().min(24);
        for k in 0..n {
            buf[k] = self.xf.apply(local[k]);
        }
        buf[n] = buf[0];
        self.t.line(&buf[..=n]);
    }
}
