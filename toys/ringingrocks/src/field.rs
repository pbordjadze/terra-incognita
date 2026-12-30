//! The boulder field: some fifteen hundred diabase boulders heaped across the slope, as at Ringing Rocks
//! Park, each a squashed, turned ellipsoid with a few flat faces where it split along its joints. About a
//! third are free to ring (they rest on points of the rocks under them); the rest are wedged and go thud.
//! A ringer's pitch is its size's: the lowest of Lamb's modes for its volume (`modes.rs`). The camera stands
//! on a boulder at the field's lower edge looking up it to the woods.

use crate::modes;

/// The eye's height over the ground (m) and how far it looks down (radians).
pub const EYE: f32 = 3.3;
pub const PITCH: f32 = 0.5;
/// Where the field ends and the woods begin (m ahead).
pub const WOODS: f32 = 46.0;
/// Joint faces a block has.
pub const FACES: u32 = 7;
/// Of the boulders, the share that ring.
const RINGERS: f32 = 0.34;

/// Ott's scale: he chipped his rocks to tune them; here to the major pentatonic on D (Hz of D5).
const SCALE: [i32; 5] = [0, 2, 4, 7, 9];
const D5: f32 = 587.33;

#[derive(Clone, Copy, Debug)]
pub struct Rock {
    /// centre (m: x right, y up, z ahead)
    pub c: [f32; 3],
    /// semi-axes (m) along its own x, y, z
    pub r: [f32; 3],
    /// turned about the vertical (radians), and its sine and cosine
    pub yaw: f32,
    pub cs: [f32; 2],
    pub seed: u32,
    /// it rings when struck (it rests on points)
    pub ringer: bool,
    /// its lowest mode as it lies (Hz), and as Ott's chisel would leave it
    pub raw: f32,
    pub tuned: f32,
    /// how far from a sphere (0 round), which splits its modes
    pub odd: f32,
    /// the shade of its rind: 0 fresh dark diabase, 1 weathered pale
    pub rind: f32,
}

/// A small, fixed hash (the field must be the same on every device, every run).
pub fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

pub fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / 16_777_216.0
}

pub struct Rng(pub u32);

impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9);
        unit(self.0)
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// The pitch Ott's chisel leaves: chipping only takes stone away, so only raises a rock's note, to the next
/// note of his scale at or above it.
pub fn chiselled(raw: f32) -> f32 {
    let semis = 12.0 * (raw / D5).log2();
    let octave = (semis / 12.0).floor();
    let mut best = f32::MAX;
    for o in [octave, octave + 1.0] {
        for s in SCALE {
            let n = o * 12.0 + s as f32;
            if n >= semis - 0.05 && n < best {
                best = n;
            }
        }
    }
    D5 * (best / 12.0).exp2()
}

pub struct Field {
    pub rocks: Vec<Rock>,
}

impl Field {
    pub fn new() -> Field {
        let mut rocks = Vec::with_capacity(1800);
        let cell = 1.3_f32;
        let mut seed = 0x5EED_0001_u32;
        let rows = (WOODS / cell) as i32 + 2;
        for row in 0..rows {
            let z0 = 0.4 + row as f32 * cell;
            let half = 1.25 * z0 + 5.0;
            let cols = (2.0 * half / cell) as i32;
            for col in 0..cols {
                seed = hash(seed ^ (row as u32 * 7919 + col as u32));
                let mut g = Rng(seed);
                let x = -half + (col as f32 + g.range(0.1, 0.9)) * cell;
                let z = z0 + g.range(0.0, 0.9) * cell;
                if z > WOODS + 1.0 {
                    continue;
                }
                // sizes: mostly a metre or two across, a few big blocks
                let big = g.f();
                let a = 0.48 + 0.5 * big * big + 0.45 * g.f() * g.f() * g.f();
                // the near ones a little smaller, so the foreground is stones, not slabs
                let a = a * (0.62 + 0.38 * (z / 6.0).min(1.0));
                let flat = g.range(0.55, 0.85);
                let long = g.range(0.78, 1.3);
                let r = [a * long, a * flat, a / long];
                // heaped: partly sunk among the others, some riding high
                let y = r[1] * g.range(-0.1, 0.55);
                let yaw = g.range(0.0, std::f32::consts::TAU);
                let vol = (r[0] * r[1] * r[2]).cbrt();
                let raw = modes::fundamental(vol);
                let odd = ((r[0] - r[2]).abs() + (r[0].max(r[2]) - r[1])) / (r[0] + r[1] + r[2]);
                rocks.push(Rock {
                    c: [x, y, z],
                    r,
                    yaw,
                    cs: [yaw.sin(), yaw.cos()],
                    seed: hash(seed ^ 0xB0B),
                    ringer: g.f() < RINGERS,
                    raw,
                    tuned: chiselled(raw),
                    odd,
                    rind: g.f(),
                });
            }
        }
        // the far ones first, so a painter's pass draws the near over them
        rocks.sort_by(|a, b| b.c[2].total_cmp(&a.c[2]));
        Field { rocks }
    }

    /// Into a rock's own frame (unturned, unscaled: its surface the unit sphere).
    pub fn local(r: &Rock, p: [f32; 3]) -> [f32; 3] {
        let d = [p[0] - r.c[0], p[1] - r.c[1], p[2] - r.c[2]];
        let (s, c) = (r.cs[0], r.cs[1]);
        [
            (c * d[0] - s * d[2]) / r.r[0],
            d[1] / r.r[1],
            (s * d[0] + c * d[2]) / r.r[2],
        ]
    }

    fn local_dir(r: &Rock, d: [f32; 3]) -> [f32; 3] {
        let (s, c) = (r.cs[0], r.cs[1]);
        [
            (c * d[0] - s * d[2]) / r.r[0],
            d[1] / r.r[1],
            (s * d[0] + c * d[2]) / r.r[2],
        ]
    }

    /// A rock's joint faces in its own frame: a block of diabase split along its joints, then rounded by
    /// the weather, is an ellipsoid cut by a few planes (unit normal, distance from the centre).
    pub fn face(r: &Rock, k: u32) -> ([f32; 3], f32) {
        let h = r.seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
        // about the waist mostly, one on top: blocks lie on their flat sides
        let a = (k as f32 + unit(h) * 0.6) * std::f32::consts::TAU / (FACES - 1) as f32;
        let n = if k == FACES - 1 {
            norm([unit(h ^ 3) - 0.5, 2.5, unit(h ^ 4) - 0.5])
        } else {
            norm([a.cos(), unit(h ^ 1) * 1.2 - 0.45, a.sin()])
        };
        (n, 0.6 + 0.25 * unit(h ^ 2))
    }

    /// Where a ray from `o` along `d` first meets the rock (its distance along `d`) and which face it meets
    /// there (FACES for the rounded skin), if it does.
    pub fn hit(r: &Rock, o: [f32; 3], d: [f32; 3]) -> Option<(f32, u32)> {
        let lo = Self::local(r, o);
        let ld = Self::local_dir(r, d);
        let a = dot(ld, ld);
        let b = dot(lo, ld);
        let c = dot(lo, lo) - 1.0;
        let disc = b * b - a * c;
        if disc < 0.0 {
            return None;
        }
        let q = disc.sqrt();
        let (mut t0, mut t1) = ((-b - q) / a, (-b + q) / a);
        let mut on = FACES;
        for k in 0..FACES {
            let (n, dist) = Self::face(r, k);
            let den = dot(n, ld);
            let num = dist - dot(n, lo);
            if den.abs() < 1e-7 {
                if num < 0.0 {
                    return None;
                }
                continue;
            }
            let t = num / den;
            if den < 0.0 {
                if t > t0 {
                    t0 = t;
                    on = k;
                }
            } else if t < t1 {
                t1 = t;
            }
        }
        (t0 < t1 && t0 > 1e-3).then_some((t0, on))
    }

    /// The surface's normal (world) at a point on it, on the face `on` (`hit`).
    pub fn normal(r: &Rock, p: [f32; 3], on: u32) -> [f32; 3] {
        let l = if on < FACES {
            Self::face(r, on).0
        } else {
            Self::local(r, p)
        };
        // a normal in the unit frame goes back to the world's through the inverse transpose
        let n = [l[0] / r.r[0], l[1] / r.r[1], l[2] / r.r[2]];
        let (s, c) = (r.cs[0], r.cs[1]);
        norm([c * n[0] + s * n[2], n[1], -s * n[0] + c * n[2]])
    }

    /// The surface's normal rounded where faces meet: the block is the intersection of its skin and its
    /// joint faces, and the weather rounds each edge, so the normal is a smooth maximum of theirs (each
    /// weighted by how near the point lies to it), never a knife edge between two flat planes.
    pub fn rounded(r: &Rock, p: [f32; 3]) -> [f32; 3] {
        let lo = Self::local(r, p);
        let len = dot(lo, lo).sqrt().max(1e-6);
        // the edge's radius in the unit frame (two or three centimetres on a metre-wide block)
        const S: f32 = 0.025;
        let skin = len - 1.0;
        let mut f = [0.0f32; FACES as usize + 1];
        f[FACES as usize] = skin;
        let mut top = skin;
        for k in 0..FACES {
            let (n, d) = Self::face(r, k);
            f[k as usize] = dot(n, lo) - d;
            top = top.max(f[k as usize]);
        }
        let mut g = [0.0f32; 3];
        for (k, &fk) in f.iter().enumerate() {
            let w = ((fk - top) / S).exp();
            if w < 1e-3 {
                continue;
            }
            let n = if k == FACES as usize {
                [lo[0] / len, lo[1] / len, lo[2] / len]
            } else {
                Self::face(r, k as u32).0
            };
            for i in 0..3 {
                g[i] += w * n[i];
            }
        }
        let n = [g[0] / r.r[0], g[1] / r.r[1], g[2] / r.r[2]];
        let (s, c) = (r.cs[0], r.cs[1]);
        norm([c * n[0] + s * n[2], n[1], -s * n[0] + c * n[2]])
    }

    /// A point in the rock's own frame in metres (turned with it, unscaled): where its stone's marks sit.
    pub fn grain(r: &Rock, p: [f32; 3]) -> [f32; 3] {
        let d = [p[0] - r.c[0], p[1] - r.c[1], p[2] - r.c[2]];
        let (s, c) = (r.cs[0], r.cs[1]);
        [c * d[0] - s * d[2], d[1], s * d[0] + c * d[2]]
    }

    /// The camera's ray through a point on the screen (`u` 0..1 across, `v` 0..1 down), for an aspect
    /// (width / height): from the eye, its unit direction.
    pub fn ray(u: f32, v: f32, aspect: f32) -> [f32; 3] {
        let th = tan_half(aspect);
        let x = (u * 2.0 - 1.0) * th * aspect;
        let y = (1.0 - v * 2.0) * th;
        let (sp, cp) = PITCH.sin_cos();
        // right (1,0,0), up (0, cp, sp), forward (0, -sp, cp)
        norm([x, y * cp - sp, y * sp + cp])
    }

    /// Where a world point lands on the screen (u, v as `ray` takes them), and its depth ahead.
    pub fn project(p: [f32; 3], aspect: f32) -> Option<([f32; 2], f32)> {
        let th = tan_half(aspect);
        let (sp, cp) = PITCH.sin_cos();
        let d = [p[0], p[1] - EYE, p[2]];
        let f = -sp * d[1] + cp * d[2];
        if f < 0.05 {
            return None;
        }
        let up = cp * d[1] + sp * d[2];
        let x = d[0] / f / (th * aspect);
        let y = up / f / th;
        Some(([(x + 1.0) * 0.5, (1.0 - y) * 0.5], f))
    }

    /// The nearest rock a ray meets, and how far.
    pub fn first(&self, o: [f32; 3], d: [f32; 3]) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (i, r) in self.rocks.iter().enumerate() {
            // a cheap miss: the ray passes farther from the centre than the rock's longest axis
            let oc = [r.c[0] - o[0], r.c[1] - o[1], r.c[2] - o[2]];
            let along = dot(oc, d);
            let big = r.r[0].max(r.r[2]).max(r.r[1]);
            if along < -big {
                continue;
            }
            let near2 = dot(oc, oc) - along * along;
            if near2 > big * big {
                continue;
            }
            if let Some((t, _)) = Self::hit(r, o, d) {
                if best.is_none_or(|b| t < b.1) {
                    best = Some((i, t));
                }
            }
        }
        best
    }
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

/// The half-height of the view (tan of half the vertical field of view) for an aspect.
pub fn tan_half(aspect: f32) -> f32 {
    0.62 * (1.0 / aspect.max(0.2)).sqrt().min(1.0)
}

pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

pub fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chisel_only_raises() {
        for f in [600.0, 1000.0, 1234.5, 2900.0] {
            let t = chiselled(f);
            assert!(t >= f * 0.997 && t < f * 1.2, "{f} -> {t}");
        }
    }

    #[test]
    fn a_ray_finds_what_it_projects() {
        let f = Field::new();
        let r = f.rocks.last().unwrap();
        let top = [r.c[0], r.c[1] + r.r[1] * 0.9, r.c[2]];
        let (uv, _) = Field::project(top, 0.46).unwrap();
        let d = Field::ray(uv[0], uv[1], 0.46);
        assert!(f.first([0.0, EYE, 0.0], d).is_some());
    }
}
