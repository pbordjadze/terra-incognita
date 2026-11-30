//! Painted glass, the way Robertson's slides were made (Mémoires, 1831, I p. 328, note): "the great
//! lights come from the transparency of glass that has had no colour, the shaded parts are done in oil
//! in transparent layers; the grounds of these paintings are entirely opaque". So a slide here is a
//! plate of clear glass (transmittance 1) on which transparent oil glazes are laid, each multiplying
//! what passes by its pigment's colour raised to its thickness, and lamp black laid as the opaque
//! ground round the picture. Brushwork is in the thickness: every glaze is laid in strokes whose
//! bristles leave streaks along the stroke.
//!
//! All the slides share one atlas, painted on the CPU in rows (so the work can be sliced, `Toy::warm`)
//! and its mip levels made by halving, for the lens's focus (a defocused lens is a blurred slide).

/// Transparent oil pigments a slide painter of the 1790s had (their glaze colours, transmittance of a
/// unit layer, linear light). Prussian blue (1704), indigo, gamboge, madder lake, copper resinate green,
/// burnt sienna and bistre; lamp black is the opaque ground.
pub const PRUSSIAN: [f32; 3] = [0.10, 0.26, 0.62];
pub const INDIGO: [f32; 3] = [0.20, 0.22, 0.42];
pub const GAMBOGE: [f32; 3] = [0.97, 0.78, 0.22];
pub const MADDER: [f32; 3] = [0.92, 0.32, 0.38];
pub const VERDIGRIS: [f32; 3] = [0.30, 0.62, 0.42];
pub const SIENNA: [f32; 3] = [0.80, 0.42, 0.20];
pub const BISTRE: [f32; 3] = [0.52, 0.38, 0.24];

/// The atlas: RGBA, linear; rgb is what the glass lets through, a is how much of it is picture
/// (the figure's silhouette, the rocks' mass), which the other lanterns' masks are painted from.
pub struct Atlas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
    /// the same, encoded for the GPU as it is painted (the first mip level)
    bytes: Vec<u8>,
}

/// A region of the atlas, in texels.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

impl Region {
    /// The region as [u0, v0, du, dv] in the atlas's 0..1.
    pub fn uv(&self, a: [usize; 2]) -> [f32; 4] {
        [
            self.x as f32 / a[0] as f32,
            self.y as f32 / a[1] as f32,
            self.w as f32 / a[0] as f32,
            self.h as f32 / a[1] as f32,
        ]
    }
}

impl Atlas {
    pub fn new(w: usize, h: usize) -> Atlas {
        Atlas {
            w,
            h,
            px: vec![[0.0, 0.0, 0.0, 0.0]; w * h],
            bytes: vec![0; w * h * 4],
        }
    }

    /// Paints rows `rows` of region `r` with `f(u, v) -> [r, g, b, a]` (u, v in 0..1 across the region).
    pub fn paint_rows(
        &mut self,
        r: Region,
        rows: std::ops::Range<usize>,
        f: &dyn Fn(f32, f32) -> [f32; 4],
    ) {
        for j in rows.start.min(r.h)..rows.end.min(r.h) {
            let v = (j as f32 + 0.5) / r.h as f32;
            for i in 0..r.w {
                let u = (i as f32 + 0.5) / r.w as f32;
                let c = f(u, v).map(|x| x.clamp(0.0, 1.0));
                let k = (r.y + j) * self.w + r.x + i;
                self.px[k] = c;
                self.bytes[k * 4..k * 4 + 4].copy_from_slice(&encode(c));
            }
        }
    }
}

/// The atlas's mip chain, made one level at a time (so the work can be sliced, `Toy::warm`).
pub struct Mips {
    w: usize,
    h: usize,
    cur: Vec<[f32; 4]>,
    first: Option<Vec<u8>>,
}

impl Mips {
    pub fn new(a: Atlas) -> Mips {
        Mips {
            w: a.w,
            h: a.h,
            cur: a.px,
            first: Some(a.bytes),
        }
    }

    /// The next level: its size and RGBA8 bytes (rgb sRGB-encoded, for an `Rgba8UnormSrgb` texture, so
    /// the glazes' darks keep their steps), each level half the last, by 2×2 averages in linear light.
    pub fn next_level(&mut self) -> (usize, usize, Vec<u8>) {
        if let Some(bytes) = self.first.take() {
            return (self.w, self.h, bytes);
        }
        let (w, h) = (self.w, self.h);
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![[0.0f32; 4]; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                let mut s = [0.0f32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = self.cur[(y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)];
                    for k in 0..4 {
                        s[k] += p[k] * 0.25;
                    }
                }
                next[y * nw + x] = s;
            }
        }
        self.cur = next;
        self.w = nw;
        self.h = nh;
        let bytes = self.cur.iter().flat_map(|&p| encode(p)).collect();
        (self.w, self.h, bytes)
    }
}

/// A texel as the GPU takes it: rgb sRGB-encoded, a linear.
fn encode(p: [f32; 4]) -> [u8; 4] {
    [
        to_srgb8(p[0]),
        to_srgb8(p[1]),
        to_srgb8(p[2]),
        (p[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
    ]
}

/// Linear light to an sRGB byte, by a table (the atlas has millions of texels to encode).
fn to_srgb8(x: f32) -> u8 {
    const N: usize = 16384;
    static TABLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| {
        (0..=N)
            .map(|i| {
                let x = i as f32 / N as f32;
                let s = if x <= 0.003_130_8 {
                    x * 12.92
                } else {
                    1.055 * x.powf(1.0 / 2.4) - 0.055
                };
                (s * 255.0 + 0.5) as u8
            })
            .collect()
    });
    t[(x.clamp(0.0, 1.0) * N as f32 + 0.5) as usize]
}

/// A glazed plate being built up at one point: start clear, lay glazes, lay black.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub t: [f32; 3],
    pub a: f32,
}

impl Plate {
    pub fn clear() -> Plate {
        Plate {
            t: [1.0; 3],
            a: 0.0,
        }
    }
    /// A glaze of `pigment` `thick` layers deep (0 none).
    pub fn glaze(&mut self, pigment: [f32; 3], thick: f32) -> &mut Plate {
        let k = thick.max(0.0);
        if k > 0.0 {
            for c in 0..3 {
                self.t[c] *= pigment[c].powf(k);
            }
        }
        self
    }
    /// Lamp black, `cover` 0..1 of it: the opaque ground.
    pub fn black(&mut self, cover: f32) -> &mut Plate {
        let k = 1.0 - cover.clamp(0.0, 1.0);
        for c in 0..3 {
            self.t[c] *= k;
        }
        self
    }
    /// This much of the plate is picture (for the masks).
    pub fn mass(&mut self, a: f32) -> &mut Plate {
        self.a = self.a.max(a.clamp(0.0, 1.0));
        self
    }
    pub fn rgba(&self) -> [f32; 4] {
        [self.t[0], self.t[1], self.t[2], self.a]
    }
}

/// A hash of an integer lattice point, 0..1.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Smooth value noise, 0..1.
pub fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash(xi, yi, seed);
    let b = hash(xi + 1, yi, seed);
    let c = hash(xi, yi + 1, seed);
    let d = hash(xi + 1, yi + 1, seed);
    a + (b - a) * wx + (c - a) * wy + (a - b - c + d) * wx * wy
}

/// Fractal noise, `oct` octaves, 0..1.
pub fn fbm(x: f32, y: f32, oct: u32, seed: u32) -> f32 {
    let (mut s, mut amp, mut f, mut tot) = (0.0, 0.5, 1.0, 0.0);
    for o in 0..oct {
        s += amp * noise(x * f, y * f, seed.wrapping_add(o * 101));
        tot += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    s / tot
}

/// Bristle streaks: noise stretched along the direction `angle` (radians) of a stroke, `scale` texels
/// a bristle across, -1..1. What a stiff brush leaves in a glaze.
pub fn bristles(x: f32, y: f32, angle: f32, scale: f32, seed: u32) -> f32 {
    let (c, s) = (angle.cos(), angle.sin());
    let along = (x * c + y * s) / (scale * 14.0);
    let across = (-x * s + y * c) / scale;
    (noise(along, across, seed) * 0.7 + noise(along * 2.1, across * 2.3, seed ^ 0x55) * 0.3) * 2.0
        - 1.0
}

/// 0 outside to 1 inside, over `soft` around the edge `d` = 0 (d negative inside).
pub fn inside(d: f32, soft: f32) -> f32 {
    (0.5 - d / soft.max(1e-6)).clamp(0.0, 1.0)
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Signed distance to a capsule from `a` to `b`, radius `r`.
pub fn capsule(p: [f32; 2], a: [f32; 2], b: [f32; 2], r: f32) -> f32 {
    let (pa, ba) = ([p[0] - a[0], p[1] - a[1]], [b[0] - a[0], b[1] - a[1]]);
    let h = ((pa[0] * ba[0] + pa[1] * ba[1]) / (ba[0] * ba[0] + ba[1] * ba[1]).max(1e-9))
        .clamp(0.0, 1.0);
    ((pa[0] - ba[0] * h).powi(2) + (pa[1] - ba[1] * h).powi(2)).sqrt() - r
}

/// Signed distance to an ellipse-ish blob centred `c` with radii `r` (a scaled circle; fine for painting).
pub fn blob(p: [f32; 2], c: [f32; 2], r: [f32; 2]) -> f32 {
    let q = [(p[0] - c[0]) / r[0], (p[1] - c[1]) / r[1]];
    ((q[0] * q[0] + q[1] * q[1]).sqrt() - 1.0) * r[0].min(r[1])
}

/// Signed distance to a rounded box centred `c`, half size `b`, corner radius `r`.
pub fn rbox(p: [f32; 2], c: [f32; 2], b: [f32; 2], r: f32) -> f32 {
    let q = [
        (p[0] - c[0]).abs() - b[0] + r,
        (p[1] - c[1]).abs() - b[1] + r,
    ];
    let o = [q[0].max(0.0), q[1].max(0.0)];
    (o[0] * o[0] + o[1] * o[1]).sqrt() + q[0].max(q[1]).min(0.0) - r
}
