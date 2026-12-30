//! The place, as the painter lays it: from the hill on the near side, across the Mara to the high far bank
//! where the herd stands; the sky over the plain, the plain, the cut of the far bank with its worn slide,
//! the brown river, the near bank's trampled ramp and the grass at our feet.
//!
//! `View` is the camera (a pinhole `EYE` metres over the water). `surface` says what the canvas shows at a
//! point when nothing stands there, and `ground` its paint: it is how a moved animal is painted out.

use crate::brush::Stroke;
use crate::herd::{Rng, GULLY, GULLY_W, H_FAR, H_NEAR, RAMP, RAMP_W, Z_FOOT, Z_LIP, Z_NEAR, Z_TOP};

/// The camera's height over the water (m): up on the hill.
pub const EYE: f64 = 15.0;
/// The near bank's cut: from its foot at the water back to its top (m).
const Z_CUT: f64 = Z_NEAR - 0.9;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
    /// focal length and the horizon's row (pixels)
    pub f: f64,
    pub hz: f64,
    pub ppp: f64,
}

impl View {
    pub fn new(size: [u32; 2], ppp: f64) -> View {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        let f = (w * 1.9).min(h * 0.95);
        // the far bank's lip a little above the middle
        let hz = 0.34 * h - f * (EYE - H_FAR) / Z_LIP;
        View { w, h, f, hz, ppp }
    }

    /// A point of the world on the canvas (pixels).
    pub fn px(&self, x: f64, z: f64, y: f64) -> [f32; 2] {
        let z = z.max(0.5);
        [
            (self.w * 0.5 + self.f * x / z) as f32,
            (self.hz + self.f * (EYE - y) / z) as f32,
        ]
    }

    /// Pixels a metre at `z`.
    pub fn scale(&self, z: f64) -> f64 {
        self.f / z.max(0.5)
    }

    /// Where a canvas point's ray meets the plane at height `y` (its z, or None above the horizon).
    fn plane(&self, sy: f64, y: f64) -> Option<f64> {
        let d = sy - self.hz;
        (d > 0.5).then(|| self.f * (EYE - y) / d)
    }

    pub fn x_at(&self, sx: f64, z: f64) -> f64 {
        (sx - self.w * 0.5) * z / self.f
    }
}

/// What the canvas shows at a point, with nothing standing there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    Sky,
    /// the far plain at (x, z)
    Far(f64, f64),
    /// the far bank's cut, its height up it (0 at the water, 1 at the lip) and x
    Cut(f64, f64),
    Water(f64, f64),
    /// the near bank's cut and ramp
    Bank(f64, f64),
    Near(f64, f64),
}

pub fn surface(v: &View, sx: f64, sy: f64) -> Surface {
    if let Some(z) = v.plane(sy, H_FAR) {
        if z >= Z_LIP {
            return if z > 2500.0 {
                Surface::Sky
            } else {
                Surface::Far(v.x_at(sx, z), z)
            };
        }
    } else {
        return Surface::Sky;
    }
    // the far bank's face, sloping from its foot at the water up to the lip
    let k = (sy - v.hz) / v.f;
    let slope = H_FAR / (Z_LIP - Z_FOOT);
    let z = (EYE + slope * Z_FOOT) / (slope + k);
    if (Z_FOOT..=Z_LIP).contains(&z) {
        return Surface::Cut((z - Z_FOOT) / (Z_LIP - Z_FOOT), v.x_at(sx, z));
    }
    let Some(zw) = v.plane(sy, 0.0) else {
        return Surface::Sky;
    };
    if zw >= Z_NEAR {
        return Surface::Water(v.x_at(sx, zw), zw);
    }
    let zn = v.plane(sy, H_NEAR).unwrap_or(0.0);
    if zn >= Z_CUT - 0.01 || (v.x_at(sx, zw) - RAMP).abs() < RAMP_W && zn > Z_TOP {
        return Surface::Bank(v.x_at(sx, zw), zw);
    }
    Surface::Near(v.x_at(sx, zn), zn)
}

/// A smooth noise over the ground (0..1), for patches of colour.
pub fn noise(x: f64, z: f64) -> f64 {
    let h = |i: f64, j: f64| {
        let s = (i * 127.1 + j * 311.7).sin() * 43_758.545_3;
        s - s.floor()
    };
    let (i, j) = (x.floor(), z.floor());
    let (fx, fz) = (x - i, z - j);
    let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = h(i, j) + (h(i + 1.0, j) - h(i, j)) * sx;
    let b = h(i, j + 1.0) + (h(i + 1.0, j + 1.0) - h(i, j + 1.0)) * sx;
    a + (b - a) * sz
}

fn mix(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The palette: acrylics straight from the tube, mixed a little on the brush.
pub mod paint {
    /// the canvas's toned ground, showing where the paint is thin
    pub const TONED: [f32; 3] = [0.70, 0.58, 0.44];
    pub const SKY_TOP: [f32; 3] = [0.47, 0.66, 0.80];
    pub const SKY_LOW: [f32; 3] = [0.93, 0.84, 0.66];
    pub const CLOUD: [f32; 3] = [0.98, 0.96, 0.90];
    pub const CLOUD_BELLY: [f32; 3] = [0.70, 0.68, 0.74];
    pub const HILLS: [f32; 3] = [0.52, 0.56, 0.62];
    pub const GRASS: [f32; 3] = [0.82, 0.66, 0.34];
    pub const GRASS_DRY: [f32; 3] = [0.90, 0.78, 0.50];
    /// a cloud's shadow on the dry grass, and the dust the wind lifts off it
    pub const SHADE: [f32; 3] = [0.62, 0.52, 0.33];
    pub const HAZE: [f32; 3] = [0.93, 0.86, 0.70];
    pub const GRASS_GREEN: [f32; 3] = [0.55, 0.56, 0.26];
    pub const BUSH: [f32; 3] = [0.20, 0.31, 0.16];
    pub const CUT: [f32; 3] = [0.60, 0.40, 0.26];
    pub const CUT_DARK: [f32; 3] = [0.33, 0.21, 0.15];
    pub const CUT_PALE: [f32; 3] = [0.80, 0.58, 0.40];
    pub const MUD: [f32; 3] = [0.47, 0.33, 0.22];
    pub const WATER: [f32; 3] = [0.52, 0.44, 0.30];
    pub const WATER_DEEP: [f32; 3] = [0.36, 0.31, 0.22];
    pub const WATER_GLINT: [f32; 3] = [0.84, 0.80, 0.68];
    pub const NEAR: [f32; 3] = [0.74, 0.62, 0.30];
    pub const NEAR_GREEN: [f32; 3] = [0.45, 0.52, 0.22];
}

/// The paint of the ground at a surface, with a little variety (`r` 0..1).
pub fn ground(s: Surface, v: &View, sy: f64, r: f64) -> [f32; 3] {
    use paint::*;
    match s {
        Surface::Sky => {
            let u = (sy / (v.hz + 40.0).max(1.0)).clamp(0.0, 1.0);
            mix(SKY_TOP, SKY_LOW, u * u + 0.06 * (r - 0.5))
        }
        Surface::Far(x, z) => {
            let n = noise(x * 0.12, z * 0.05);
            let g = mix(GRASS, GRASS_DRY, n + 0.3 * (r - 0.5));
            // trampled and darker where the herd stands near the lip
            let worn = (1.0 - (z - Z_LIP) / 18.0).clamp(0.0, 1.0) * 0.45;
            let g = mix(g, MUD, worn * (0.6 + 0.4 * r));
            mix(g, HILLS, ((z - 160.0) / 900.0).clamp(0.0, 0.7))
        }
        Surface::Cut(u, x) => {
            let gully = (1.0 - ((x - GULLY).abs() / GULLY_W)).clamp(0.0, 1.0);
            let strata = (noise(x * 0.15, u * 7.0) - 0.5) * 0.35;
            let c = mix(
                CUT_DARK,
                CUT,
                0.15 + 1.1 * u * u + strata + 0.12 * (r - 0.5),
            );
            mix(c, CUT_PALE, gully * 0.7)
        }
        Surface::Water(x, z) => {
            let n = noise(x * 0.25, z * 0.6);
            let c = mix(WATER_DEEP, WATER, 0.5 + 0.6 * (n - 0.5) + 0.3 * (r - 0.5));
            let glint = ((n - 0.78) * 4.0).clamp(0.0, 1.0) * (0.4 + 0.6 * r);
            mix(c, WATER_GLINT, glint * 0.6)
        }
        Surface::Bank(x, _) => {
            let ramp = (1.0 - ((x - RAMP).abs() / RAMP_W)).clamp(0.0, 1.0);
            mix(CUT_DARK, MUD, 0.45 + 0.4 * ramp + 0.3 * (r - 0.5))
        }
        Surface::Near(x, z) => {
            let n = noise(x * 0.3, z * 0.2);
            mix(NEAR, NEAR_GREEN, n * 0.8 + 0.3 * (r - 0.5))
        }
    }
}

/// The hand that lays strokes: where they go, and a little wobble of its own.
pub struct Pen<'a> {
    pub out: &'a mut Vec<Stroke>,
    pub rng: Rng,
    pub ppp: f32,
    /// how dry the dabs run (0: loaded to the end)
    pub dry: f32,
}

impl Pen<'_> {
    /// A stroke along a..c, bent toward b; `w` its half width (px), `dry` how soon it runs out.
    pub fn curve(&mut self, [a, b, c]: [[f32; 2]; 3], w: f32, col: [f32; 3], alpha: f32, dry: f32) {
        if w < 0.2 || alpha <= 0.0 {
            return;
        }
        self.out.push(Stroke {
            a,
            b,
            c,
            w,
            seed: (self.rng.bits() % 10_000) as f32 * 0.37,
            dry,
            bristle: 1.1,
            color: [col[0], col[1], col[2], alpha.min(1.0)],
        });
    }

    pub fn line(&mut self, a: [f32; 2], c: [f32; 2], w: f32, col: [f32; 3], alpha: f32, dry: f32) {
        let b = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
        self.curve([a, b, c], w, col, alpha, dry);
    }

    /// A short dab at `p`, laid at angle `ang` (radians), `len` long.
    pub fn dab(&mut self, p: [f32; 2], ang: f32, len: f32, w: f32, col: [f32; 3], alpha: f32) {
        let (dx, dy) = (ang.cos() * len * 0.5, ang.sin() * len * 0.5);
        let bend = self.rng.s() as f32 * 0.2 * len;
        let b = [
            p[0] - dy / len.max(1.0) * bend,
            p[1] + dx / len.max(1.0) * bend,
        ];
        self.curve(
            [[p[0] - dx, p[1] - dy], b, [p[0] + dx, p[1] + dy]],
            w,
            col,
            alpha,
            self.dry,
        );
    }

    pub fn r(&mut self) -> f64 {
        self.rng.f()
    }
}

/// The way strokes lie on a surface: along the river, flat on the plain, down the cut.
fn lie(s: Surface) -> (f32, f32) {
    match s {
        Surface::Sky => (0.0, 3.2),
        Surface::Far(..) | Surface::Near(..) => (0.0, 2.6),
        Surface::Water(..) => (0.0, 4.5),
        Surface::Cut(..) => (1.5, 3.6),
        Surface::Bank(..) => (0.25, 2.0),
    }
}

/// Paints the ground back over a rectangle of the canvas (pixels): every stroke the colour of what lies there,
/// `alpha` so a little of what was there shows through. `flow` drifts the river's strokes downstream.
pub fn cover(pen: &mut Pen, v: &View, rect: [f32; 4], alpha: f32, flow: f64) {
    let [x0, y0, x1, y1] = rect;
    let (x0, x1) = (x0.max(0.0), x1.min(v.w as f32));
    let (y0, y1) = (y0.max(0.0), y1.min(v.h as f32));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let base = (5.0 * pen.ppp).max(3.0);
    let mut y = y0;
    while y < y1 {
        let s = surface(v, (x0 + x1) as f64 * 0.5, y as f64);
        let size = match s {
            Surface::Sky => base * 3.0,
            Surface::Far(_, z)
            | Surface::Water(_, z)
            | Surface::Near(_, z)
            | Surface::Bank(_, z) => {
                (base * 1.3 * (40.0 / z.max(5.0)) as f32).clamp(base * 0.7, base * 4.0)
            }
            Surface::Cut(..) => base * 1.1,
        };
        let (ang, stretch) = lie(s);
        // the long way of a dab lies along its stroke: across for the river and plain, down the cut
        let upright = ang.abs() > 0.8;
        let (step_x, step_y) = if upright {
            (size * 0.8, size * stretch * 0.6)
        } else {
            (size * stretch * 0.8, size * 0.9)
        };
        let len = step_x.max(step_y) * 1.25;
        let off = (pen.r() as f32) * step_x;
        let mut x = x0 - off;
        while x < x1 + step_x * 0.5 {
            let jx = x + (pen.r() as f32 - 0.5) * step_x * 0.5;
            let jy = y + (pen.r() as f32 - 0.5) * step_y * 0.6;
            let mut sx = jx as f64;
            if let Surface::Water(_, z) = s {
                // the river's marks move with it: the same marks, a little further along
                sx += flow * v.scale(z) % (step_x as f64);
            }
            let mut here = surface(v, sx, jy as f64);
            if let Surface::Water(wx, wz) = here {
                // and its paint is the river's where the current has carried it: the light on it drifts
                // downstream as the water does, rather than lying still under the moving marks
                let along = flow / 0.9 * crate::herd::current(wz);
                here = Surface::Water(wx - along, wz);
            }
            let r = pen.r();
            let col = ground(here, v, jy as f64, r);
            let w = size * (0.56 + 0.2 * pen.r() as f32);
            let tilt = ang + (pen.r() as f32 - 0.5) * 0.25;
            pen.dab([sx as f32, jy], tilt, len, w, col, alpha);
            x += step_x;
        }
        y += step_y;
    }
}

/// The canvas's row of a surface's edge: the lip, the far bank's foot, the near bank's foot and its top.
pub fn rows(v: &View) -> [f32; 5] {
    [
        v.px(0.0, Z_LIP, H_FAR)[1],
        v.px(0.0, Z_FOOT, 0.0)[1],
        v.px(0.0, Z_NEAR, 0.0)[1],
        v.px(0.0, Z_CUT, H_NEAR)[1],
        v.hz as f32,
    ]
}
