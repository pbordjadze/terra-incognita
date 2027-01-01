//! The painter's hand. Everything on the sheet is a mark made with the kit's soft shapes (`Painter`): a
//! background is gouache laid in flat horizontal strokes, a tone a stroke, each a shade off the last as a
//! brush reloaded is; a cel is a flat opaque tone with a black inked line round it.
//!
//! The sheet's channels are the camera's three exposures (camera.wgsl): red is the art (how pale the paint
//! is), green the sunlight's matte (where the second exposure lights it), blue the light in the air (the
//! shaft's gauze, the phones' glow). So paint is `[tone, 0, 0, 1]`, laid over; light is `[0, g, b, 0]`, added.

use toy_kit::paint::Painter;

/// A small fixed random sequence (xorshift), so a sheet is the same each time it is painted.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    /// 0..1
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

pub struct Brush<'a> {
    pub p: &'a mut Painter,
    pub rng: Rng,
    /// pixels a point: strokes and lines are sized in points
    pub ppp: f32,
    /// the sheet's size (px): fills stop at its edges
    pub size: [f32; 2],
}

impl Brush<'_> {
    /// Gouache: the polygon filled with flat horizontal strokes `w` points thick, `top` at its top easing to
    /// `bottom` at its bottom (the painter's shading), each stroke a little off in tone.
    pub fn fill(&mut self, poly: &[[f32; 2]], top: f32, bottom: f32, w: f32) {
        if poly.len() < 3 {
            return;
        }
        let w = (w * self.ppp).max(1.0);
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for q in poly {
            y0 = y0.min(q[1]);
            y1 = y1.max(q[1]);
        }
        let (ys, ye) = (y0.max(-w), y1.min(self.size[1] + w));
        if ye <= ys {
            return;
        }
        let step = w * 0.62;
        let mut y = ys + step * 0.5;
        let mut xs = [0f32; 16];
        while y < ye {
            let n = crossings(poly, y, &mut xs);
            let k = ((y - y0) / (y1 - y0).max(1.0)).clamp(0.0, 1.0);
            for pair in xs[..n].as_chunks::<2>().0 {
                let a = pair[0].max(-w);
                let b = pair[1].min(self.size[0] + w);
                if b <= a {
                    continue;
                }
                let tone = top + (bottom - top) * k + self.rng.signed() * 0.018;
                let r = w * 0.5;
                let wob = self.rng.signed() * w * 0.12;
                let (l, rr) = (a + r * 0.6, b - r * 0.6);
                let col = [tone.clamp(0.0, 1.0), 0.0, 0.0, 1.0];
                if rr > l {
                    self.p.line([l, y + wob], [rr, y - wob], r, 0.9, col);
                } else {
                    self.p.disc([(a + b) * 0.5, y], r, 0.9, col);
                }
            }
            y += step;
        }
    }

    /// A painted or inked line, `w` points wide.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, tone: f32) {
        let r = (w * self.ppp * 0.5).max(0.5);
        self.p.line(a, b, r, 0.8, [tone, 0.0, 0.0, 1.0]);
    }

    /// A line through several points.
    pub fn polyline(&mut self, pts: &[[f32; 2]], w: f32, tone: f32) {
        for s in pts.windows(2) {
            self.line(s[0], s[1], w, tone);
        }
    }

    /// A filled dab of paint, `r` px.
    pub fn dot(&mut self, c: [f32; 2], r: f32, tone: f32) {
        self.p.disc(c, r.max(0.5), 0.8, [tone, 0.0, 0.0, 1.0]);
    }

    /// Light added: `g` the sun's matte, `b` the air's glow.
    pub fn light(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, g: f32, air: f32) {
        self.p.glow(a, b, r, soft, [0.0, g, air, 1.0]);
    }
}

/// Where the horizontal line at `y` crosses the polygon's edges, sorted (at most 16).
fn crossings(poly: &[[f32; 2]], y: f32, xs: &mut [f32; 16]) -> usize {
    let mut n = 0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a[1] <= y) != (b[1] <= y) && n < xs.len() {
            let t = (y - a[1]) / (b[1] - a[1]);
            xs[n] = a[0] + t * (b[0] - a[0]);
            n += 1;
        }
    }
    let n = n & !1;
    xs[..n].sort_by(f32::total_cmp);
    n
}
