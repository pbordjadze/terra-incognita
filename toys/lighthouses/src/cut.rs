//! The pieces on the stand: each one cut with scissors from a sheet painted beforehand in gouache, so
//! its edge is a run of short straight cuts, the same from drawing to drawing, and its paint (a wash, a
//! brushing, a tower's courses of stone) moves with it. A cut piece lies a hair above the one under it and
//! throws a small shadow. Over them lie a few sheets of tissue (a ship's whistle, a horn reaching it),
//! torn rather than cut, and the lamps' light, which only adds (`paper.wgsl` shades them all).

/// One corner, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its paint moves with it).
    pub sheet: [f32; 2],
    /// The paint's colour and how opaque the piece is.
    pub colour: [f32; 4],
    /// The kind of sheet, how strongly its paint shows, its seed, and how far in from a torn edge
    /// (1 at a fan's middle, 0 at its rim).
    pub look: [f32; 4],
}

/// What a sheet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Gouache on paper, opaque, brushed.
    Gouache = 0,
    /// A shadow on the stand.
    Shadow = 1,
    /// Tissue, torn at its edge, light shining through.
    Tissue = 2,
    /// Light, which only adds: brightest at the middle.
    Glow = 3,
    /// Stone in courses (the towers).
    Stone = 4,
    /// The sea, brushed in long strokes across.
    Sea = 5,
    /// The sky's wash.
    Sky = 6,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub rgb: [f32; 3],
    pub alpha: f32,
    pub kind: Kind,
    pub paint: f32,
    pub seed: f32,
}

impl Look {
    pub fn paper(rgb: [f32; 3], seed: f32) -> Look {
        Look {
            rgb,
            alpha: 1.0,
            kind: Kind::Gouache,
            paint: 1.0,
            seed,
        }
    }
    pub fn of(kind: Kind, rgb: [f32; 3], alpha: f32, seed: f32) -> Look {
        Look {
            rgb,
            alpha,
            kind,
            paint: 1.0,
            seed,
        }
    }
}

/// A tiny deterministic noise: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// The most corners one outline is cut with; the most in a drawing (a storm of fingers can't grow it).
const MAX_CORNERS: usize = 160;
pub const MAX_VERTS: usize = 40_000;

/// The pieces of one drawing, in the order they are laid (first is lowest).
pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point.
    pub ppp: f32,
    shadow: [f32; 2],
    work: Vec<[f32; 2]>,
    moved: Vec<[f32; 2]>,
    ring: Vec<usize>,
}

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(16_384),
            idx: Vec::with_capacity(40_000),
            ppp,
            shadow: [1.3 * ppp, 1.8 * ppp],
            work: Vec::with_capacity(MAX_CORNERS),
            moved: Vec::with_capacity(MAX_CORNERS),
            ring: Vec::with_capacity(MAX_CORNERS),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    fn room(&self, n: usize) -> bool {
        self.verts.len() + n <= MAX_VERTS
    }

    /// A cut piece along `outline` (pixels, either winding), with its shadow under it.
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], look: Look) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || !self.room(2 * self.work.len()) {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let mut moved = std::mem::take(&mut self.moved);
        moved.clear();
        let off = self.shadow;
        moved.extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
        let shadow = Look::of(
            Kind::Shadow,
            [0.02, 0.03, 0.06],
            0.35 * look.alpha,
            look.seed,
        );
        self.lay(&moved, origin, shadow);
        self.lay(&pts, origin, look);
        self.work = pts;
        self.moved = moved;
    }

    /// A cut piece with no shadow (one painted on the sheet below, or lying flat on it).
    pub fn flat(&mut self, outline: &[[f32; 2]], origin: [f32; 2], look: Look) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || !self.room(self.work.len()) {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, look);
        self.work = pts;
    }

    /// Four corners with a colour each (top left, top right, bottom right, bottom left): the sky's and the
    /// sea's washes, which change colour down the sheet.
    pub fn wash(&mut self, q: [[f32; 2]; 4], cols: [[f32; 3]; 4], look: Look) {
        if !self.room(4) {
            return;
        }
        let base = self.verts.len() as u32;
        for (p, c) in q.iter().zip(cols) {
            self.verts.push(Vert {
                pos: *p,
                sheet: *p,
                colour: [c[0], c[1], c[2], look.alpha],
                look: [look.kind as u32 as f32, look.paint, look.seed, 1.0],
            });
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A torn sheet or a light: a fan from `centre` out to `rim`, its edge left to the shader (a tissue
    /// tears raggedly there; a light fades out to it).
    pub fn fan(&mut self, centre: [f32; 2], rim: &[[f32; 2]], look: Look) {
        let n = rim.len();
        if n < 3 || !self.room(n + 1) {
            return;
        }
        let base = self.verts.len() as u32;
        let v = |p: [f32; 2], edge: f32| Vert {
            pos: p,
            sheet: [p[0] - centre[0], p[1] - centre[1]],
            colour: [look.rgb[0], look.rgb[1], look.rgb[2], look.alpha],
            look: [look.kind as u32 as f32, look.paint, look.seed, edge],
        };
        self.verts.push(v(centre, 1.0));
        for p in rim {
            self.verts.push(v(*p, 0.0));
        }
        for k in 0..n as u32 {
            self.idx
                .extend([base, base + 1 + k, base + 1 + (k + 1) % n as u32]);
        }
    }

    /// A band between two outlines (a ring of tissue: a horn reaching a ship), inner edge 1, outer 0, so it tears at
    /// both edges.
    pub fn band(&mut self, inner: &[[f32; 2]], outer: &[[f32; 2]], look: Look) {
        let n = inner.len().min(outer.len());
        if n < 3 || !self.room(3 * n) {
            return;
        }
        let base = self.verts.len() as u32;
        let o = inner[0];
        let v = |p: [f32; 2], edge: f32| Vert {
            pos: p,
            sheet: [p[0] - o[0], p[1] - o[1]],
            colour: [look.rgb[0], look.rgb[1], look.rgb[2], look.alpha],
            look: [look.kind as u32 as f32, look.paint, look.seed, edge],
        };
        for k in 0..n {
            let mid = [
                (inner[k][0] + outer[k][0]) * 0.5,
                (inner[k][1] + outer[k][1]) * 0.5,
            ];
            self.verts.push(v(inner[k], 0.0));
            self.verts.push(v(mid, 1.0));
            self.verts.push(v(outer[k], 0.0));
        }
        let n = n as u32;
        for k in 0..n {
            let (a, b) = (base + 3 * k, base + 3 * ((k + 1) % n));
            self.idx.extend([a, a + 1, b, b, a + 1, b + 1]);
            self.idx.extend([a + 1, a + 2, b + 1, b + 1, a + 2, b + 2]);
        }
    }

    /// The outline as scissors cut it: straight cuts a few points long, each corner a little off the line
    /// as a hand cuts, the same for the same seed.
    fn cut(&mut self, outline: &[[f32; 2]], seed: f32) {
        self.work.clear();
        let n = outline.len();
        if n < 3 {
            return;
        }
        let mut perim = 0.0;
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            perim += (b[0] - a[0]).hypot(b[1] - a[1]);
        }
        if !perim.is_finite() || perim < 1.0 {
            return;
        }
        let step = (5.0 * self.ppp).max(perim / MAX_CORNERS as f32);
        let wobble = 0.4 * self.ppp;
        let mut k = 0usize;
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            if len < 1e-3 {
                continue;
            }
            let (ux, uy) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
            let cuts = (len / step).ceil().max(1.0) as usize;
            for c in 0..cuts {
                if self.work.len() >= MAX_CORNERS {
                    break;
                }
                let s = len * c as f32 / cuts as f32;
                let j = (hash(seed, k as f32) - 0.5) * 2.0 * wobble;
                k += 1;
                self.work
                    .push([a[0] + ux * s - uy * j, a[1] + uy * s + ux * j]);
            }
        }
    }

    fn lay(&mut self, pts: &[[f32; 2]], origin: [f32; 2], look: Look) {
        let base = self.verts.len() as u32;
        for p in pts {
            self.verts.push(Vert {
                pos: *p,
                sheet: [p[0] - origin[0], p[1] - origin[1]],
                colour: [look.rgb[0], look.rgb[1], look.rgb[2], look.alpha],
                look: [look.kind as u32 as f32, look.paint, look.seed, 1.0],
            });
        }
        let mut ring = std::mem::take(&mut self.ring);
        triangulate(pts, base, &mut self.idx, &mut ring);
        self.ring = ring;
    }
}

fn area(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f32>()
        * 0.5
}

fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn inside(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0
}

/// Ear clipping: the triangles of a simple polygon (a cut piece has no holes); one that defeats it is
/// finished as a fan.
pub fn triangulate(p: &[[f32; 2]], base: u32, out: &mut Vec<u32>, ring: &mut Vec<usize>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    ring.clear();
    if area(p) > 0.0 {
        ring.extend(0..n);
    } else {
        ring.extend((0..n).rev());
    }
    let mut guard = 0;
    while ring.len() > 3 && guard < 4 * n {
        guard += 1;
        let m = ring.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 0.0 {
                continue;
            }
            let blocked = ring
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && inside(p[j], a, b, c));
            if blocked {
                continue;
            }
            out.extend([base + ia as u32, base + ib as u32, base + ic as u32]);
            ring.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    for k in 1..ring.len().saturating_sub(1) {
        out.extend([
            base + ring[0] as u32,
            base + ring[k] as u32,
            base + ring[k + 1] as u32,
        ]);
    }
}

/// An ellipse's outline: `n` corners round `c` with radii `r`, from angle `a0`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, a0: f32) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = a0 + std::f32::consts::TAU * i as f32 / n as f32;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concave_piece_is_covered_once() {
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut idx = Vec::new();
        triangulate(&p, 0, &mut idx, &mut Vec::new());
        assert_eq!(idx.len(), 9);
    }

    #[test]
    fn the_same_seed_cuts_the_same_edge() {
        let mut a = Stand::new(3.0);
        let mut b = Stand::new(3.0);
        let o = ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0);
        a.piece(&o, [0.0, 0.0], Look::paper([0.5; 3], 3.0));
        b.piece(&o, [0.0, 0.0], Look::paper([0.5; 3], 3.0));
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
