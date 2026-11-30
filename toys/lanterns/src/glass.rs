//! A glass slide (a *tane-ita*'s little pane) as the painter worked it: thin glass, the figure painted in
//! transparent dyes, the ground round it blacked out with sumi so no light passes but the figure's
//! (SOURCES.md). The pane is kept as its transmission (how much of the lamp's red, green and blue gets
//! through each point), which is what the furo's lens throws on the screen.
//!
//! The dyes are laid the way a brush lays them on glass: a wash that pools darker at its edge as it dries,
//! streaked along the stroke, uneven; lines in sumi, thick and thin with the brush's pressure, dry at the tail.

use crate::rng::{fbm, hash2, noise};

/// What the blacked ground lets through (a little: the sumi is thin in places).
pub const GROUND: [f32; 3] = [0.0022, 0.0018, 0.0014];

/// A dye by how strongly it takes out red, green and blue (absorbance a unit of density).
pub type Dye = [f32; 3];

pub const BENI: Dye = [0.10, 1.70, 1.45]; // safflower red
pub const KIHADA: Dye = [0.02, 0.14, 1.70]; // amur-cork / gamboge yellow
pub const TAIDAI: Dye = [0.04, 0.70, 2.10]; // orange (red over yellow)
pub const AI: Dye = [1.90, 0.95, 0.30]; // indigo
pub const ROKUSHO: Dye = [1.50, 0.22, 1.10]; // verdigris green
pub const SHU: Dye = [0.05, 1.20, 1.80]; // vermilion
pub const SUMI: Dye = [2.4, 2.4, 2.4]; // ink
pub const TAN: Dye = [0.35, 0.80, 1.60]; // bamboo, a warm brown
pub const HADA: Dye = [0.05, 0.35, 0.70]; // skin, lamp-lit
pub const MOON: Dye = [0.02, 0.06, 0.40]; // the moon's pale wash
/// the hills at night: indigo over a little yellow, a dark blue-green
pub const NIGHT: Dye = [2.4, 1.45, 1.15];
pub const GOFUN: Dye = [0.20, 0.24, 0.34]; // the plain paper's faint warm tint

/// How a brush lays its load: ink over what is there, or the paint scraped back and a thin wash laid instead.
#[derive(Clone, Copy)]
enum Lay {
    Ink(f32),
    Over(f32),
}

pub struct Glass {
    pub w: usize,
    pub h: usize,
    pub t: Vec<[f32; 3]>,
    pub seed: u32,
}

/// How a wash lies: its density, how much darker it pools at the edge (and how wide, px), how much it
/// streaks along `dir`, and how blotchy.
#[derive(Clone, Copy)]
pub struct Wash {
    pub density: f32,
    pub pool: f32,
    pub pool_px: f32,
    pub streak: f32,
    pub dir: f32,
    pub blotch: f32,
}

impl Wash {
    pub fn new(density: f32) -> Wash {
        Wash {
            density,
            pool: 0.8,
            pool_px: 5.0,
            streak: 0.25,
            dir: std::f32::consts::FRAC_PI_2,
            blotch: 0.2,
        }
    }
    pub fn streak(mut self, s: f32, dir: f32) -> Wash {
        self.streak = s;
        self.dir = dir;
        self
    }
    pub fn pool(mut self, p: f32, px: f32) -> Wash {
        self.pool = p;
        self.pool_px = px;
        self
    }
    pub fn blotch(mut self, b: f32) -> Wash {
        self.blotch = b;
        self
    }
}

fn mul(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}
fn absorb(d: Dye, density: f32) -> [f32; 3] {
    [
        (-d[0] * density).exp(),
        (-d[1] * density).exp(),
        (-d[2] * density).exp(),
    ]
}

/// Distance from `p` to the segment `a`–`b`, and how far along it (0..1).
pub fn seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let (bx, by) = (b[0] - a[0], b[1] - a[1]);
    let (px, py) = (p[0] - a[0], p[1] - a[1]);
    let l2 = (bx * bx + by * by).max(1e-6);
    let u = ((px * bx + py * by) / l2).clamp(0.0, 1.0);
    let (dx, dy) = (px - bx * u, py - by * u);
    ((dx * dx + dy * dy).sqrt(), u)
}

/// Signed distance to a closed polygon (negative inside), in the polygon's units.
pub fn poly_sdf(p: [f32; 2], pts: &[[f32; 2]]) -> f32 {
    let mut d = f32::MAX;
    let mut inside = false;
    let n = pts.len();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        d = d.min(seg(p, a, b).0);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
    }
    if inside {
        -d
    } else {
        d
    }
}

/// The bounding box of points, padded (px).
fn bbox(pts: &[[f32; 2]], pad: f32, w: usize, h: usize) -> (usize, usize, usize, usize) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in pts {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    let c = |v: f32, m: usize| (v.max(0.0) as usize).min(m);
    (
        c(x0 - pad, w),
        c(y0 - pad, h),
        c(x1 + pad + 1.0, w),
        c(y1 + pad + 1.0, h),
    )
}

impl Glass {
    pub fn new(w: usize, h: usize, seed: u32) -> Glass {
        let mut g = Glass {
            w,
            h,
            t: vec![GROUND; w * h],
            seed,
        };
        // the sumi ground is brushed on: thinner in streaks, with the odd scratch where light gets through
        for y in 0..h {
            for x in 0..w {
                let n = fbm(x as f32 * 0.05, y as f32 * 0.012, seed ^ 0x51, 3);
                let k = 0.6 + 1.1 * n;
                let v = &mut g.t[y * w + x];
                *v = [v[0] * k, v[1] * k, v[2] * k];
            }
        }
        g
    }

    /// The wash's density at a pixel `d` px inside the shape's edge.
    fn wash_density(&self, x: usize, y: usize, d: f32, wash: &Wash) -> f32 {
        let (fx, fy) = (x as f32, y as f32);
        let (c, s) = (wash.dir.cos(), wash.dir.sin());
        // along the stroke the dye streaks; across it, it doesn't
        let along = fx * c + fy * s;
        let across = -fx * s + fy * c;
        let streak = noise(across * 0.35, along * 0.02, self.seed ^ 0x77) - 0.5;
        let blotch = fbm(fx * 0.04, fy * 0.04, self.seed ^ 0x99, 3) - 0.5;
        let pool = wash.pool * (-(-d).max(0.0) / wash.pool_px).exp();
        (wash.density * (1.0 + pool + wash.streak * 2.0 * streak + wash.blotch * 2.0 * blotch))
            .max(0.0)
    }

    /// Paints a shape in a dye on clear glass (the ground scraped back where the figure goes): `sdf` gives the
    /// signed distance in px (negative inside) and `extra` scales the density at a point (a painter's
    /// lighter or deeper passages), inside the box `pts`.
    pub fn fill(
        &mut self,
        pts: &[[f32; 2]],
        sdf: &dyn Fn([f32; 2]) -> f32,
        dye: Dye,
        wash: Wash,
        extra: &dyn Fn([f32; 2]) -> f32,
    ) {
        let (x0, y0, x1, y1) = bbox(pts, 4.0, self.w, self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let d = sdf(p);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let dens = self.wash_density(x, y, d, &wash) * extra(p);
                let new = absorb(dye, dens);
                let i = y * self.w + x;
                self.t[i] = mix(self.t[i], new, cover);
            }
        }
    }

    /// Lays another dye over what is there (a glaze: the transmissions multiply).
    pub fn glaze(
        &mut self,
        pts: &[[f32; 2]],
        sdf: &dyn Fn([f32; 2]) -> f32,
        dye: Dye,
        wash: Wash,
        extra: &dyn Fn([f32; 2]) -> f32,
    ) {
        let (x0, y0, x1, y1) = bbox(pts, 4.0, self.w, self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let d = sdf(p);
                let cover = (0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let dens = self.wash_density(x, y, d, &wash) * extra(p) * cover;
                let i = y * self.w + x;
                self.t[i] = mul(self.t[i], absorb(dye, dens));
            }
        }
    }

    /// A brush stroke along `pts`: `width(u)` px at each point along it (0..1, the brush's pressure), `ink`
    /// its density at full load; it runs dry toward the tail (kasure) by `dry`.
    pub fn stroke(
        &mut self,
        pts: &[[f32; 2]],
        width: &dyn Fn(f32) -> f32,
        dye: Dye,
        ink: f32,
        dry: f32,
    ) {
        self.brush(pts, width, dye, Lay::Ink(ink), dry);
    }

    /// A stroke that scrapes the paint back and lays a thin wash of `dye` at `density` instead (a highlight).
    pub fn scrape(&mut self, pts: &[[f32; 2]], width: &dyn Fn(f32) -> f32, dye: Dye, density: f32) {
        self.brush(pts, width, dye, Lay::Over(density), 0.0);
    }

    fn brush(
        &mut self,
        pts: &[[f32; 2]],
        width: &dyn Fn(f32) -> f32,
        dye: Dye,
        lay: Lay,
        dry: f32,
    ) {
        if pts.len() < 2 {
            return;
        }
        let lens: Vec<f32> = pts
            .windows(2)
            .map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt())
            .collect();
        let total: f32 = lens.iter().sum::<f32>().max(1e-3);
        let wmax = (0..=8)
            .map(|i| width(i as f32 / 8.0))
            .fold(0.0f32, f32::max);
        let pad = wmax + 2.0;
        let (x0, y0, x1, y1) = bbox(pts, pad, self.w, self.h);
        let bw = x1 - x0;
        // the nearest point of the stroke for each pixel near it, segment by segment
        let mut best = vec![(f32::MAX, 0.0f32); bw * (y1 - y0)];
        let mut run = 0.0;
        for (k, w) in pts.windows(2).enumerate() {
            let (sx0, sy0, sx1, sy1) = bbox(w, pad, self.w, self.h);
            for y in sy0..sy1 {
                for x in sx0..sx1 {
                    let (d, u) = seg([x as f32 + 0.5, y as f32 + 0.5], w[0], w[1]);
                    let b = &mut best[(y - y0) * bw + (x - x0)];
                    if d < b.0 {
                        *b = (d, (run + u * lens[k]) / total);
                    }
                }
            }
            run += lens[k];
        }
        let seed = self.seed;
        for y in y0..y1 {
            for x in x0..x1 {
                let (d, at) = best[(y - y0) * bw + (x - x0)];
                if d == f32::MAX {
                    continue;
                }
                let half = width(at) * 0.5;
                let cover = (half + 0.5 - d).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                // the dry brush: hairs leave gaps along the stroke as the ink runs out
                let hairs = noise(d * 1.3 + (x as f32) * 0.05, at * 40.0, seed ^ 0x3131);
                let load = 1.0 - dry * at * at * (hairs * 1.6).min(1.0);
                let i = y * self.w + x;
                self.t[i] = match lay {
                    Lay::Ink(ink) => mul(self.t[i], absorb(dye, ink * load.max(0.0) * cover)),
                    Lay::Over(dens) => mix(self.t[i], absorb(dye, dens), cover * load.max(0.0)),
                };
            }
        }
    }

    /// Blacks a shape out again (the ground painted over).
    pub fn black(&mut self, pts: &[[f32; 2]], sdf: &dyn Fn([f32; 2]) -> f32) {
        let (x0, y0, x1, y1) = bbox(pts, 2.0, self.w, self.h);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let cover = (0.5 - sdf(p)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let i = y * self.w + x;
                    let g = GROUND;
                    self.t[i] = mix(self.t[i], g, cover);
                }
            }
        }
    }

    /// A few tiny scratches in the ground, where the old sumi has flaked (light leaks as hairlines).
    pub fn scratches(&mut self, n: usize) {
        for k in 0..n {
            let s = self.seed.wrapping_add(k as u32 * 7919);
            let x = hash2(k as i32, 1, s) * self.w as f32;
            let y = hash2(k as i32, 2, s) * self.h as f32;
            let a = hash2(k as i32, 3, s) * std::f32::consts::TAU;
            let l = 3.0 + hash2(k as i32, 4, s) * 10.0;
            let pts = [[x, y], [x + a.cos() * l, y + a.sin() * l]];
            let (x0, y0, x1, y1) = bbox(&pts, 2.0, self.w, self.h);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let d = seg([xx as f32 + 0.5, yy as f32 + 0.5], pts[0], pts[1]).0;
                    let c = (0.7 - d).clamp(0.0, 1.0) * 0.08;
                    let i = yy * self.w + xx;
                    self.t[i] = mix(self.t[i], [0.9, 0.85, 0.7], c);
                }
            }
        }
    }

    /// The pane as RGBA8 (sRGB-encoded transmission, so the darks keep their steps).
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for v in &self.t {
            for c in v {
                out.push((srgb(c.clamp(0.0, 1.0)) * 255.0 + 0.5) as u8);
            }
            out.push(255);
        }
        out
    }
}

pub fn srgb(x: f32) -> f32 {
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}
