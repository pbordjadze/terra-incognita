//! The pieces, as cut: every shape on the table is a flat piece of coloured cellophane, paraffin paper or black
//! card, cut with scissors (so its curves are runs of short straight cuts) and laid on the glass. A piece is
//! triangles carrying what the table's shader needs: where it lies, its own grain (crinkles and creases move with
//! the piece), how far each point is from the cut edge (for the edge itself and its softness), what light it lets
//! through, and what it is made of.
//!
//! Two ways of cutting: `fan`, a piece round a centre (any shape whose edge the centre sees all of: a cloud, a
//! head, a pool), and `ribbon`, a long piece along a line, wider on either side (a band of sky, a jet, an arm).

use bytemuck::{Pod, Zeroable};

/// What a piece is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Coloured cellophane: clear colour, glossy, crinkled.
    Cello = 0,
    /// Paraffin (waxed) paper: milky, it scatters the light.
    Wax = 1,
    /// Black card: a shadow puppet.
    Card = 2,
}

/// A material: what light the piece lets through (each of red, green, blue), what it is, and how soft its
/// edge looks (px): pieces on the glass the camera is focused on are sharp, those on a plate nearer the lens
/// are soft.
#[derive(Clone, Copy, Debug)]
pub struct Mat {
    pub t: [f32; 3],
    pub kind: Kind,
    pub soft: f32,
    /// how thick a sheet (1 a full sheet; a thinner tissue scatters less)
    pub thick: f32,
}

impl Mat {
    pub const fn cello(t: [f32; 3]) -> Mat {
        Mat {
            t,
            kind: Kind::Cello,
            soft: 1.0,
            thick: 1.0,
        }
    }
    pub const fn wax(t: [f32; 3]) -> Mat {
        Mat {
            t,
            kind: Kind::Wax,
            soft: 1.0,
            thick: 1.0,
        }
    }
    pub const fn card() -> Mat {
        Mat {
            t: [0.03, 0.025, 0.03],
            kind: Kind::Card,
            soft: 1.0,
            thick: 1.0,
        }
    }
    pub fn soft(mut self, s: f32) -> Mat {
        self.soft = s;
        self
    }
    /// The same material with its colour pulled toward clear by `k` (0 none .. 1 clear).
    pub fn paler(mut self, k: f32) -> Mat {
        for c in &mut self.t {
            *c += (1.0 - *c) * k;
        }
        self.thick *= 1.0 - k;
        self
    }
}

/// One corner, as the table's shader reads it (`table.wgsl`'s `V`).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct V {
    pub pos: [f32; 2],
    pub local: [f32; 2],
    /// px from the cut edge, and the edge's softness (px)
    pub edge: [f32; 2],
    pub t: [f32; 3],
    /// the material's kind, the piece's seed
    pub ks: [f32; 2],
    /// the sheet's thickness (`Mat::thick`)
    pub thick: f32,
}

/// The pieces of one frame, as laid.
#[derive(Default)]
pub struct Cuts {
    pub v: Vec<V>,
    pub i: Vec<u32>,
    /// black card's triangles, laid last: card on the plate nearest the lens stops even the paraffin's glow
    pub card: Vec<u32>,
}

impl Cuts {
    pub fn clear(&mut self) {
        self.v.clear();
        self.i.clear();
        self.card.clear();
    }

    fn put(&mut self, pos: [f32; 2], local: [f32; 2], edge: f32, m: &Mat, seed: f32) -> u32 {
        self.v.push(V {
            pos,
            local,
            edge: [edge, m.soft],
            t: m.t,
            ks: [m.kind as u32 as f32, seed],
            thick: m.thick,
        });
        (self.v.len() - 1) as u32
    }

    fn tri(&mut self, m: &Mat, ix: &[u32]) {
        if m.kind == Kind::Card {
            self.card.extend_from_slice(ix);
        } else {
            self.i.extend_from_slice(ix);
        }
    }

    /// Adds another frame's pieces (already cut) to these.
    pub fn extend(&mut self, o: &Cuts) {
        let base = self.v.len() as u32;
        self.v.extend_from_slice(&o.v);
        self.i.extend(o.i.iter().map(|k| k + base));
        self.card.extend(o.card.iter().map(|k| k + base));
    }

    /// A piece round `c` whose edge is `rim` (px, in order round it); `rot` turns its grain with it.
    pub fn fan(&mut self, c: [f32; 2], rim: &[[f32; 2]], m: &Mat, seed: f32, rot: f32) {
        let n = rim.len();
        if n < 3 {
            return;
        }
        let (s, co) = (-rot).sin_cos();
        let local = |p: [f32; 2]| {
            let d = [p[0] - c[0], p[1] - c[1]];
            [d[0] * co - d[1] * s, d[0] * s + d[1] * co]
        };
        for k in 0..n {
            let a = rim[k];
            let b = rim[(k + 1) % n];
            // the centre's distance from this cut: linear across the triangle, so every point's distance
            // from the edge is exact
            let e = [b[0] - a[0], b[1] - a[1]];
            let len = (e[0] * e[0] + e[1] * e[1]).sqrt().max(1e-4);
            let d = ((c[0] - a[0]) * e[1] - (c[1] - a[1]) * e[0]).abs() / len;
            let i0 = self.put(c, local(c), d, m, seed);
            let i1 = self.put(a, local(a), 0.0, m, seed);
            let i2 = self.put(b, local(b), 0.0, m, seed);
            self.tri(m, &[i0, i1, i2]);
        }
    }

    /// A long piece along `line`, `half[k]` wide to its left and right at each point (px).
    pub fn ribbon(&mut self, line: &[[f32; 2]], half: &[[f32; 2]], m: &Mat, seed: f32) {
        let n = line.len().min(half.len());
        if n < 2 {
            return;
        }
        let o = line[0];
        let mut prev: Option<[u32; 4]> = None;
        for k in 0..n {
            let a = line[k.saturating_sub(1)];
            let b = line[(k + 1).min(n - 1)];
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
            let nl = [d[1] / len, -d[0] / len];
            let p = line[k];
            let [wl, wr] = half[k];
            let l = [p[0] + nl[0] * wl, p[1] + nl[1] * wl];
            let r = [p[0] - nl[0] * wr, p[1] - nl[1] * wr];
            let loc = |q: [f32; 2]| [q[0] - o[0], q[1] - o[1]];
            let cl = self.put(p, loc(p), wl, m, seed);
            let il = self.put(l, loc(l), 0.0, m, seed);
            let cr = self.put(p, loc(p), wr, m, seed);
            let ir = self.put(r, loc(r), 0.0, m, seed);
            if let Some([pcl, pil, pcr, pir]) = prev {
                self.tri(m, &[pcl, pil, il, pcl, il, cl]);
                self.tri(m, &[pcr, cr, ir, pcr, ir, pir]);
            }
            prev = Some([cl, il, cr, ir]);
        }
    }
}

impl Cuts {
    /// A sheet hung from (or standing on) a cut edge: at each x of `cols` the cut is at y `cut` and the sheet
    /// runs straight up or down to `far` (off the glass). Bands of sky, strips of ground, hills.
    pub fn curtain(&mut self, cols: &[[f32; 3]], m: &Mat, seed: f32) {
        let o = [cols[0][0], cols[0][1]];
        let mut prev: Option<[u32; 2]> = None;
        for &[x, cut, far] in cols {
            let loc = |q: [f32; 2]| [q[0] - o[0], q[1] - o[1]];
            let a = self.put([x, cut], loc([x, cut]), 0.0, m, seed);
            let b = self.put([x, far], loc([x, far]), (far - cut).abs(), m, seed);
            if let Some([pa, pb]) = prev {
                self.tri(m, &[pa, a, b, pa, b, pb]);
            }
            prev = Some([a, b]);
        }
    }

    /// A sheet with a hole cut in it: between `inner` and `outer`, two loops of the same length whose points
    /// correspond (each pair on one ray from the hole's middle).
    pub fn holed(&mut self, inner: &[[f32; 2]], outer: &[[f32; 2]], m: &Mat, seed: f32) {
        let n = inner.len().min(outer.len());
        if n < 3 {
            return;
        }
        let o = inner[0];
        let mut ring = Vec::with_capacity(n);
        for k in 0..n {
            let (a, b) = (inner[k], outer[k]);
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let half = ((b[0] - a[0]).hypot(b[1] - a[1]) * 0.5).max(0.5);
            let loc = |q: [f32; 2]| [q[0] - o[0], q[1] - o[1]];
            let ia = self.put(a, loc(a), 0.0, m, seed);
            let ma = self.put(mid, loc(mid), half, m, seed);
            let mb = self.put(mid, loc(mid), half, m, seed);
            let ib = self.put(b, loc(b), 0.0, m, seed);
            ring.push([ia, ma, mb, ib]);
        }
        for k in 0..n {
            let [a0, m0, n0, b0] = ring[k];
            let [a1, m1, n1, b1] = ring[(k + 1) % n];
            self.tri(m, &[a0, a1, m1, a0, m1, m0]);
            self.tri(m, &[n0, n1, b1, n0, b1, b0]);
        }
    }
}

/// Seeded numbers: the same seed cuts the same piece.
#[derive(Clone)]
pub struct Rng(pub u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9) ^ 0x5EED_1234 | 1)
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
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// A scissor-cut outline round `c`: `n` cuts, the radius at each angle from `r` (a rotation `rot` turns it),
/// each corner a little off where the hand put it.
pub fn outline(
    c: [f32; 2],
    n: usize,
    rot: f32,
    rng: &mut Rng,
    jitter: f32,
    r: impl Fn(f32) -> [f32; 2],
) -> Vec<[f32; 2]> {
    let (s, co) = rot.sin_cos();
    (0..n)
        .map(|k| {
            let a = (k as f32 + 0.5 * rng.s() * jitter) / n as f32 * std::f32::consts::TAU;
            let [x, y] = r(a);
            let j = 1.0 + rng.s() * jitter * 0.08;
            let (x, y) = (x * j, y * j);
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect()
}

/// An ellipse's point at angle `a` (rx, ry).
pub fn ell(rx: f32, ry: f32, a: f32) -> [f32; 2] {
    [rx * a.cos(), ry * a.sin()]
}

/// A puffed cloud's radius at angle `a`: a ring of `lobes` bulges of seeded sizes.
pub fn puff(rx: f32, ry: f32, lobes: f32, phase: f32, a: f32) -> [f32; 2] {
    let k = 1.0
        + 0.16 * ((a * lobes + phase).sin()).abs()
        + 0.06 * (a * lobes * 2.3 + phase * 1.7).sin();
    [rx * k * a.cos(), ry * k * a.sin()]
}
