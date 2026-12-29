//! The cut-outs: each piece on the stand is an engraving cut from its page with scissors and coloured by
//! hand, laid on the engraved background and moved a little for every exposure. Its edge is a run of short
//! straight cuts, the same cut from exposure to exposure; what was engraved on its page (`Kind`) and the
//! wash painted over it move with it; it lies a hair above what is under it and throws a small shadow from
//! the stand's lamps. This file makes the pieces' triangles; `engrave.wgsl` shades them.

/// One corner of a piece, as the engraving shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own page, in pixels (its engraving moves with it).
    pub sheet: [f32; 2],
    /// The hand-painted wash here (rgb) and how much of it there is.
    pub wash: [f32; 4],
    /// How dark the engraver cut here (0 bare paper .. 1 black), the engraving's kind, the page's seed,
    /// the piece's opacity.
    pub look: [f32; 4],
}

/// What was engraved on a piece's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Black paper: a shadow, a door's dark inside.
    Black = 0,
    /// A machine-ruled sky: level lines, thicker where darker.
    Sky = 1,
    /// Hills: hatching across the slope, crossed in the darks.
    Hills = 2,
    /// A cloud: lines running round its lobes.
    Cloud = 3,
    /// The sun: rings within its disc.
    Sun = 4,
    /// Fine lines along the page's length (a ray, a streak of rain or wind).
    Lines = 5,
    /// Cut stone: courses and an upright hatch.
    Stone = 6,
    /// White card stippled (hail, a star).
    Stipple = 7,
    /// Foliage: short curled strokes.
    Leaves = 8,
    /// The page's bare paper: the white margin the scissors leave round a piece.
    Paper = 9,
    /// Land engraved along its own skyline: lines that follow the ridge's shape down the slope, crossed
    /// in the shade (laid with `Stand::contour`).
    Contour = 10,
    /// Coloured paper, no engraving: a plane in full light, a cloud at night.
    Wash = 11,
}

/// A page: its engraving, how dark from top to bottom, its wash from top to bottom, over which rows of
/// the stand (pixels) the two change.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub kind: Kind,
    pub tone: [f32; 2],
    pub wash: [[f32; 3]; 2],
    pub strength: f32,
    pub rows: [f32; 2],
    pub seed: f32,
    pub alpha: f32,
}

impl Look {
    pub fn new(kind: Kind, tone: f32, wash: [f32; 3], strength: f32, seed: f32) -> Look {
        Look {
            kind,
            tone: [tone; 2],
            wash: [wash; 2],
            strength,
            rows: [0.0, 1.0],
            seed,
            alpha: 1.0,
        }
    }
    /// The same page, darker or washed differently from row `y0` to row `y1`.
    pub fn down(mut self, y0: f32, y1: f32, tone: f32, wash: [f32; 3]) -> Look {
        self.rows = [y0, y1];
        self.tone[1] = tone;
        self.wash[1] = wash;
        self
    }
    pub fn alpha(mut self, a: f32) -> Look {
        self.alpha = a;
        self
    }
    fn at(&self, y: f32) -> ([f32; 4], f32) {
        let span = self.rows[1] - self.rows[0];
        let t = if span.abs() < 1e-3 {
            0.0
        } else {
            ((y - self.rows[0]) / span).clamp(0.0, 1.0)
        };
        let w = |i: usize| self.wash[0][i] + (self.wash[1][i] - self.wash[0][i]) * t;
        (
            [w(0), w(1), w(2), self.strength],
            self.tone[0] + (self.tone[1] - self.tone[0]) * t,
        )
    }
}

/// A tiny deterministic noise: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The most corners an outline is cut with.
const MAX_CORNERS: usize = 640;
/// The most corners in one exposure: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 40_000;
pub const MAX_IDX: usize = 3 * MAX_VERTS;

/// Pieces laid once and kept (the background and what doesn't move), by slot.
#[derive(Default)]
struct Kept {
    key: Option<u64>,
    verts: Vec<Vert>,
    idx: Vec<u32>,
}

/// The pieces of one exposure, in the order they are laid on the stand (first is lowest).
pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point: the cuts and the shadows scale with the screen.
    pub ppp: f32,
    /// The shadow's offset, in pixels (the lamps are above and to the left).
    pub shadow: [f32; 2],
    work: Vec<[f32; 2]>,
    spare: Vec<[f32; 2]>,
    kept: [Kept; 3],
}

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(8_192),
            idx: Vec::with_capacity(24_576),
            ppp,
            shadow: [1.1 * ppp, 1.6 * ppp],
            work: Vec::with_capacity(MAX_CORNERS),
            spare: Vec::with_capacity(MAX_CORNERS),
            kept: Default::default(),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    /// Lays what `lay` lays, cut and triangulated only when `key` changes, and otherwise copied as it was
    /// (a background is laid once and left on the stand).
    pub fn kept(&mut self, slot: usize, key: u64, lay: impl FnOnce(&mut Stand)) {
        let slot = slot.min(self.kept.len() - 1);
        if self.kept[slot].key != Some(key) {
            let (v0, i0) = (self.verts.len(), self.idx.len());
            lay(self);
            let k = &mut self.kept[slot];
            k.verts.clear();
            k.verts.extend_from_slice(&self.verts[v0..]);
            k.idx.clear();
            k.idx.extend(self.idx[i0..].iter().map(|&i| i - v0 as u32));
            k.key = Some(key);
            return;
        }
        let k = &self.kept[slot];
        if self.verts.len() + k.verts.len() > MAX_VERTS {
            return;
        }
        let base = self.verts.len() as u32;
        self.verts.extend_from_slice(&k.verts);
        self.idx.extend(k.idx.iter().map(|&i| i + base));
    }

    /// Lays a piece cut along `outline` (pixels, either winding) with its shadow under it. `origin` is
    /// where the page's own coordinates start (its engraving moves with it); `turn` the page's angle.
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + 3 * self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let mut moved = std::mem::take(&mut self.spare);
        moved.clear();
        let off = self.shadow;
        moved.extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
        let shade = Look::new(Kind::Black, 1.0, [0.0; 3], 0.0, look.seed).alpha(0.2 * look.alpha);
        self.lay(&moved, origin, turn, shade);
        let rim = self.ppp * 0.9;
        widen(&pts, rim, &mut moved);
        let paper = Look::new(Kind::Paper, 0.0, [1.0; 3], 0.0, look.seed).alpha(look.alpha);
        self.lay(&moved, origin, turn, paper);
        self.lay(&pts, origin, turn, look);
        self.work = pts;
        self.spare = moved;
    }

    /// Lays a piece of land like `piece`: `outline` is its skyline, left to right or back, closed by
    /// two corners at the bottom; its engraving runs along `top` (the skyline's row under each column,
    /// pixels), the page's rows measured down from that line so its lines follow the land's shape. The
    /// land is laid in upright strips, which keeps those rows true.
    pub fn contour(&mut self, outline: &[[f32; 2]], top: &dyn Fn(f32) -> f32, look: Look) {
        let bottom = outline.iter().fold(f32::MIN, |m, p| m.max(p[1]));
        let v0 = self.verts.len();
        self.piece(outline, [0.0, 0.0], 0.0, look);
        if self.verts.len() == v0 {
            return;
        }
        // the piece's own layer is laid again below as strips; its shadow and margin stay
        let n = self.work.len();
        self.verts.truncate(self.verts.len() - n);
        let keep = self
            .idx
            .iter()
            .rposition(|&i| (i as usize) < self.verts.len());
        self.idx.truncate(keep.map_or(0, |k| (k / 3 + 1) * 3));
        let mut sky: Vec<[f32; 2]> = self
            .work
            .iter()
            .copied()
            .filter(|p| p[1] < bottom - self.ppp)
            .collect();
        sky.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if sky.len() < 2 || self.verts.len() + 2 * sky.len() > MAX_VERTS {
            return;
        }
        let base = self.verts.len() as u32;
        for p in &sky {
            for q in [*p, [p[0], bottom]] {
                let (wash, tone) = look.at(q[1]);
                self.verts.push(Vert {
                    pos: q,
                    sheet: [q[0], q[1] - top(q[0])],
                    wash,
                    look: [tone, look.kind as u32 as f32, look.seed, look.alpha],
                });
            }
        }
        for i in 0..sky.len() as u32 - 1 {
            let (a, b) = (base + 2 * i, base + 2 * i + 2);
            self.idx.extend([a, b, a + 1, b, b + 1, a + 1]);
        }
    }

    /// Lays a piece flat, with no shadow (a wash, a mark on the page below rather than a piece cut).
    pub fn flat(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, turn, look);
        self.work = pts;
    }

    /// The outline as the scissors cut it: straight cuts a few points long, each corner a little off the
    /// line the way a hand cuts, the same way every time for the same seed.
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
        let step = (3.5 * self.ppp).max(perim / MAX_CORNERS as f32);
        let wobble = 0.35 * self.ppp;
        let mut k = 0usize;
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            if len < 1e-3 {
                continue;
            }
            let (ux, uy) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
            let cuts = (len / step).ceil().clamp(1.0, MAX_CORNERS as f32) as usize;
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

    fn lay(&mut self, pts: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        let base = self.verts.len() as u32;
        let (s, c) = turn.sin_cos();
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            let (wash, tone) = look.at(p[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                wash,
                look: [tone, look.kind as u32 as f32, look.seed, look.alpha],
            });
        }
        triangulate(pts, base, &mut self.idx);
    }
}

/// `p` grown outward by `by` at every corner (into `out`), as a margin left round a cut.
fn widen(p: &[[f32; 2]], by: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    let n = p.len();
    let s = if area(p) >= 0.0 { by } else { -by };
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let nrm = |u: [f32; 2], v: [f32; 2]| {
            let (dx, dy) = (v[0] - u[0], v[1] - u[1]);
            let l = dx.hypot(dy).max(1e-4);
            [dy / l, -dx / l]
        };
        let (n1, n2) = (nrm(a, b), nrm(b, c));
        let m = [n1[0] + n2[0], n1[1] + n2[1]];
        // a miter, held to twice the margin at a sharp corner
        let k = 2.0 / (m[0] * m[0] + m[1] * m[1]).max(1.0);
        out.push([b[0] + m[0] * k * s, b[1] + m[1] * k * s]);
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
/// finished as a fan, which shows at worst as a sliver.
pub fn triangulate(p: &[[f32; 2]], base: u32, out: &mut Vec<u32>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    let ccw = area(p) > 0.0;
    let mut ring: Vec<usize> = if ccw {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };
    let mut guard = 0;
    let mut i = 0;
    while ring.len() > 3 && guard < 4 * n * n {
        guard += 1;
        let m = ring.len();
        i %= m;
        let (ia, ib, ic) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
        let (a, b, c) = (p[ia], p[ib], p[ic]);
        let ear = cross(a, b, c) > 0.0
            && !ring
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && inside(p[j], a, b, c));
        if ear {
            out.extend([base + ia as u32, base + ib as u32, base + ic as u32]);
            ring.remove(i);
            guard = 0;
        } else {
            i += 1;
            if guard > 2 * m {
                break;
            }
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

/// A strip of paper from `a` to `b`, `w` wide.
pub fn bar(a: [f32; 2], b: [f32; 2], w: f32) -> [[f32; 2]; 4] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy).max(1e-4);
    let (nx, ny) = (-dy / l * w * 0.5, dx / l * w * 0.5);
    [
        [a[0] + nx, a[1] + ny],
        [b[0] + nx, b[1] + ny],
        [b[0] - nx, b[1] - ny],
        [a[0] - nx, a[1] - ny],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_margin_lies_outside_either_winding() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let mut out = Vec::new();
        for p in [sq.to_vec(), sq.iter().rev().copied().collect()] {
            widen(&p, 1.0, &mut out);
            assert!(area(&out).abs() > area(&p).abs() + 30.0, "{out:?}");
        }
    }

    #[test]
    fn a_concave_piece_is_covered_once() {
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut idx = Vec::new();
        triangulate(&p, 0, &mut idx);
        assert_eq!(idx.len(), 9);
        let tri: f32 = idx
            .chunks(3)
            .map(|t| cross(p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]).abs() * 0.5)
            .sum();
        assert!((tri - area(&p).abs()).abs() < 1e-3);
    }

    #[test]
    fn a_kept_background_is_laid_again_the_same() {
        let mut s = Stand::new(2.0);
        let o = ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0);
        let look = Look::new(Kind::Hills, 0.5, [1.0; 3], 0.5, 3.0);
        s.kept(0, 1, |s| s.piece(&o, [0.0; 2], 0.0, look));
        let (v, i) = (s.verts.clone(), s.idx.clone());
        s.clear();
        s.kept(0, 1, |_| panic!("laid twice"));
        assert_eq!(s.idx, i);
        assert!(s.verts.iter().zip(&v).all(|(a, b)| a.pos == b.pos));
    }
}
