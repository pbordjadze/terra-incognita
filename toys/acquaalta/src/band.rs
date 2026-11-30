//! One square of Reynaud's band, painted the way he painted them: on a clear gelatine square (shellacked
//! against the damp, so faintly amber), the figures' outlines drawn in India ink on one side and coloured
//! with aniline inks on the other, then everything outside the figures painted out in black, by hand (in
//! 1892 his wife did this), so that only the figures let the lantern through. The square here is the
//! gelatine's transmission (RGB) and how much of it is figure (left clear of the black).
//!
//! The marks: `wash` lays a transparent aniline colour into a polygon (pooled darker at its sides where the
//! ink dried first, streaked along the brush), `ink` draws a pen line of varying weight, `black` paints the
//! ground out at the end, missing a hair here and there by the outlines and leaving pinholes.

/// Squares a side (the gelatine's resolution).
pub const N: usize = 512;

/// The gelatine under its shellac: what clear film passes.
const SHELLAC: [f32; 3] = [0.97, 0.93, 0.80];

pub struct Square {
    /// transmission per texel
    pub t: Vec<[f32; 3]>,
    /// how much of each texel is figure (0: painted out at the end)
    pub cov: Vec<f32>,
    streak: Vec<f32>,
    /// painting a reflection: 0 no; else how strongly washes go in (they only tint what is already
    /// figure, the water, and nothing is scraped or inked)
    pub ghost: f32,
    /// the texels that are open water (a reflection goes only there)
    pub wet: Vec<bool>,
    /// only the rows between these are drawn (a wader above its waterline, its reflection below it)
    pub clip: [f32; 2],
    /// the scan-converter's scratch (one row's coverage, a sub-row's crossings), kept between polygons
    row: Vec<f32>,
    xs: Vec<f32>,
}

/// A small hash to 0..1.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// A seeded generator for the hand's small variations.
#[derive(Clone)]
pub struct Hand(u32);

impl Hand {
    pub fn new(seed: u32) -> Hand {
        Hand(seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453) | 1)
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// How a wash is laid.
#[derive(Clone, Copy)]
pub struct Ink {
    /// the aniline's transmission at full strength
    pub color: [f32; 3],
    /// how much of it (an exponent on `color`)
    pub strength: f32,
    /// darker toward the span's sides (0 none)
    pub pool: f32,
    /// the brush's streaks along its stroke (0 none)
    pub streak: f32,
    /// the stroke's direction (radians) and the brush's seed
    pub angle: f32,
    pub seed: u32,
}

impl Ink {
    pub fn new(color: [f32; 3], strength: f32, seed: u32) -> Ink {
        Ink {
            color,
            strength,
            pool: 0.6,
            streak: 0.35,
            angle: 1.2,
            seed,
        }
    }
    pub fn flat(mut self) -> Ink {
        self.pool = 0.0;
        self.streak = 0.1;
        self
    }
}

/// An ink made ready for laying texel by texel: its logarithms, its stroke's direction and offsets worked
/// out once a polygon instead of once a texel.
struct Laid {
    ln: [f32; 3],
    strength: f32,
    pool: f32,
    streak: f32,
    dir: [f32; 2],
    off: [f32; 2],
}

impl Laid {
    fn of(ink: &Ink) -> Laid {
        Laid {
            ln: ink.color.map(|c| c.max(0.001).ln()),
            strength: ink.strength,
            pool: ink.pool,
            streak: ink.streak,
            dir: [ink.angle.cos(), ink.angle.sin()],
            off: [(ink.seed % 97) as f32 * 3.1, (ink.seed % 89) as f32 * 7.7],
        }
    }
}

impl Default for Square {
    fn default() -> Self {
        Square::new()
    }
}

impl Square {
    pub fn new() -> Square {
        // the brush's streak texture: value noise stretched along x, 128 x 128, tiling
        let mut streak = vec![0.0; 128 * 128];
        let g = 16;
        for y in 0..128 {
            for x in 0..128 {
                let fx = x as f32 / 128.0 * 4.0;
                let fy = y as f32 / 128.0 * g as f32;
                let (ix, iy) = (fx.floor() as u32, fy.floor() as u32);
                let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
                let v = |a: u32, b: u32| hash(a % 4, b % g);
                let a = v(ix, iy) + (v(ix + 1, iy) - v(ix, iy)) * tx;
                let b = v(ix, iy + 1) + (v(ix + 1, iy + 1) - v(ix, iy + 1)) * tx;
                let s = ty * ty * (3.0 - 2.0 * ty);
                streak[y * 128 + x] = a + (b - a) * s;
            }
        }
        Square {
            t: vec![SHELLAC; N * N],
            cov: vec![0.0; N * N],
            streak,
            ghost: 0.0,
            wet: vec![false; N * N],
            clip: [f32::MIN, f32::MAX],
            row: vec![0.0; N],
            xs: Vec::with_capacity(16),
        }
    }

    pub fn clear(&mut self) {
        self.t.fill(SHELLAC);
        self.cov.fill(0.0);
        self.wet.fill(false);
    }

    fn streak_at(&self, x: f32, y: f32, ink: &Laid) -> f32 {
        let [c, s] = ink.dir;
        let u = (x * c + y * s) * 0.5 + ink.off[0];
        let v = (-x * s + y * c) * 2.2 + ink.off[1];
        let (iu, iv) = (u.rem_euclid(128.0) as usize, v.rem_euclid(128.0) as usize);
        self.streak[iv * 128 + iu]
    }

    /// Lays `ink` into texel `i` with coverage `a` and the pooling factor `edge` (0 inside, 1 at the side).
    fn lay(&mut self, i: usize, a: f32, edge: f32, x: f32, y: f32, ink: &Laid) {
        if a <= 0.002 {
            return;
        }
        let st = 1.0 - ink.streak + 2.0 * ink.streak * self.streak_at(x, y, ink);
        let mut k = (ink.strength * st * (1.0 + ink.pool * edge)).clamp(0.0, 3.0) * a;
        if self.ghost > 0.0 {
            if !self.wet[i] {
                return;
            }
            k *= self.ghost * self.cov[i];
            let t = &mut self.t[i];
            for c in 0..3 {
                t[c] *= (ink.ln[c] * k).exp();
            }
            return;
        }
        let t = &mut self.t[i];
        for c in 0..3 {
            t[c] *= (ink.ln[c] * k).exp();
        }
        self.cov[i] = self.cov[i].max(a);
    }

    /// A transparent wash into a polygon (texel coordinates), anti-aliased, pooled at its sides.
    pub fn wash(&mut self, pts: &[[f32; 2]], ink: &Ink) {
        let ink = Laid::of(ink);
        self.fill(pts, |sq, i, a, edge, x, y| sq.lay(i, a, edge, x, y, &ink));
    }

    /// Scrapes a polygon clear of earlier washes (the gelatine as it was), keeping it figure.
    pub fn clear_poly(&mut self, pts: &[[f32; 2]], amount: f32) {
        if self.ghost > 0.0 {
            return;
        }
        self.fill(pts, |sq, i, a, _, _, _| {
            let k = (a * amount).clamp(0.0, 1.0);
            let t = &mut sq.t[i];
            for c in 0..3 {
                t[c] += (SHELLAC[c] - t[c]) * k;
            }
            sq.wet[i] = false;
            sq.cov[i] = sq.cov[i].max(a);
        });
    }

    /// Scan-converts a polygon: four sub-rows a texel, the span's ends fractional; `f(texel, coverage,
    /// edge, x, y)` for each covered texel.
    fn fill(
        &mut self,
        pts: &[[f32; 2]],
        mut f: impl FnMut(&mut Square, usize, f32, f32, f32, f32),
    ) {
        if pts.len() < 3 {
            return;
        }
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for p in pts {
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
        let (ya, yb) = self.rows(y0, y1);
        let mut row = std::mem::take(&mut self.row);
        let mut xs = std::mem::take(&mut self.xs);
        row.resize(N, 0.0);
        for y in ya..yb {
            let (mut lo, mut hi) = (N, 0usize);
            let mut span_l = f32::MAX;
            let mut span_r = f32::MIN;
            for sub in 0..4 {
                let sy = y as f32 + (sub as f32 + 0.5) / 4.0;
                xs.clear();
                for k in 0..pts.len() {
                    let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
                    if (a[1] <= sy) != (b[1] <= sy) {
                        xs.push(a[0] + (sy - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
                xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                for pair in xs.chunks(2) {
                    if pair.len() < 2 {
                        continue;
                    }
                    let (l, r) = (pair[0].max(0.0), pair[1].min(N as f32));
                    if r <= l {
                        continue;
                    }
                    span_l = span_l.min(l);
                    span_r = span_r.max(r);
                    let (il, ir) = (l.floor() as usize, (r.ceil() as usize).min(N));
                    lo = lo.min(il);
                    hi = hi.max(ir);
                    for x in il..ir {
                        let c = ((x + 1) as f32).min(r) - (x as f32).max(l);
                        row[x] += c.max(0.0) * 0.25;
                    }
                }
            }
            let half = ((span_r - span_l) * 0.5).max(1.0);
            let top = ((y as f32 - y0) / 6.0)
                .min((y1 - y as f32) / 6.0)
                .clamp(0.0, 1.0);
            for x in lo..hi.min(N) {
                let a = row[x].min(1.0);
                row[x] = 0.0;
                let xf = x as f32 + 0.5;
                let side = ((xf - span_l).min(span_r - xf) / half.min(10.0)).clamp(0.0, 1.0);
                let edge = (1.0 - side.min(top)).powi(3);
                f(self, y * N + x, a, edge, xf, y as f32 + 0.5);
            }
        }
        self.row = row;
        self.xs = xs;
    }

    /// A pen line through `pts` in India ink, `w` texels wide, swelling and thinning by the hand.
    pub fn ink(&mut self, pts: &[[f32; 2]], w: f32, hand: &mut Hand) {
        for s in pts.windows(2) {
            let w0 = w * (0.75 + 0.5 * hand.f());
            self.segment(s[0], s[1], w0, 0.93);
        }
    }

    /// A closed outline.
    pub fn outline(&mut self, pts: &[[f32; 2]], w: f32, hand: &mut Hand) {
        if pts.len() < 2 {
            return;
        }
        let mut p = pts.to_vec();
        p.push(pts[0]);
        self.ink(&p, w, hand);
    }

    /// One straight stroke of ink (a capsule), `alpha` its opacity.
    pub fn segment(&mut self, a: [f32; 2], b: [f32; 2], w: f32, alpha: f32) {
        if self.ghost > 0.0 {
            return;
        }
        let r = w * 0.5;
        let x0 = (a[0].min(b[0]) - r - 1.0).floor().max(0.0) as usize;
        let x1 = (a[0].max(b[0]) + r + 1.0).ceil().clamp(0.0, N as f32) as usize;
        let (y0, y1) = self.rows(a[1].min(b[1]) - r - 1.0, a[1].max(b[1]) + r + 1.0);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                let t = ((p[0] * d[0] + p[1] * d[1]) / len2).clamp(0.0, 1.0);
                let q = [p[0] - d[0] * t, p[1] - d[1] * t];
                let dist = (q[0] * q[0] + q[1] * q[1]).sqrt();
                let cov = (r + 0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let i = y * N + x;
                    let k = 1.0 - alpha * cov;
                    for c in 0..3 {
                        self.t[i][c] *= k;
                    }
                    self.cov[i] = self.cov[i].max(cov);
                }
            }
        }
    }

    /// The rows from `y0` to `y1` that lie on the square and inside the clip.
    fn rows(&self, y0: f32, y1: f32) -> (usize, usize) {
        let a = y0.max(self.clip[0]).floor().clamp(0.0, N as f32) as usize;
        let b = y1.min(self.clip[1]).ceil().clamp(0.0, N as f32) as usize;
        (a, b.max(a))
    }

    /// A soft round dab of colour (a drop of ink, a light's glint), coverage falling off to its edge.
    pub fn dab(&mut self, c: [f32; 2], r: f32, ink: &Ink) {
        let ink = &Laid::of(ink);
        let x0 = (c[0] - r - 1.0).floor().max(0.0) as usize;
        let x1 = (c[0] + r + 1.0).ceil().clamp(0.0, N as f32) as usize;
        let (y0, y1) = self.rows(c[1] - r - 1.0, c[1] + r + 1.0);
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - c[0];
                let dy = y as f32 + 0.5 - c[1];
                let d = (dx * dx + dy * dy).sqrt();
                let a = (r + 0.5 - d).clamp(0.0, 1.0);
                if a > 0.0 {
                    let edge = (d / r.max(0.5)).powi(4).min(1.0);
                    self.lay(y * N + x, a, edge, x as f32, y as f32, ink);
                }
            }
        }
    }

    /// Paints the ground out in black, by hand, and writes the square as RGBA8 (RGB the transmission; A
    /// what is figure, for the projector's leak): black covers what is not figure, but the brush stops a
    /// hair short of an outline here and there, leaves streaks thin enough to glow faintly, and pinholes.
    pub fn finish(&self, frame: u32, out: &mut [u8]) {
        let leak = |x: usize, y: usize| -> f32 {
            let s = self.streak[(y / 3 % 128) * 128 + (x * 2 + y / 5) % 128];
            0.006 + 0.014 * s * s
        };
        // which 4×4 blocks of this row the brush stopped a hair short in (one draw a block)
        let mut short = [false; N / 4];
        for y in 0..N {
            if y % 4 == 0 {
                for (bx, s) in short.iter_mut().enumerate() {
                    *s = hash(frame.wrapping_mul(31) ^ bx as u32, y as u32 >> 2) > 0.93;
                }
            }
            for x in 0..N {
                let i = y * N + x;
                let mut c = self.cov[i];
                // the black's edge: up to the outline, sometimes a hair short of it
                if c < 0.98 && short[x / 4] {
                    let mut near: f32 = 0.0;
                    for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                        if xx >= 0 && yy >= 0 && (xx as usize) < N && (yy as usize) < N {
                            near = near.max(self.cov[yy as usize * N + xx as usize]);
                        }
                    }
                    c = c.max(near * 0.8);
                }
                let black = 1.0 - c;
                let open = 1.0 - black * (1.0 - leak(x, y));
                let o = &mut out[i * 4..i * 4 + 4];
                for k in 0..3 {
                    o[k] = (self.t[i][k] * open * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                }
                o[3] = (c * 255.0) as u8;
            }
        }
        // a few pinholes in the black, new in every drawing
        for k in 0..18u32 {
            let i = ((hash(frame, k) * (N * N) as f32) as usize).min(N * N - 1);
            let black = 0.2 * (1.0 - self.cov[i]);
            let open = 1.0 - black * (1.0 - leak(i % N, i / N));
            for c in 0..3 {
                out[i * 4 + c] = (self.t[i][c] * open * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
}
