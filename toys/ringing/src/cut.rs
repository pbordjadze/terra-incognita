//! Cardboard cut-outs as Smallfilms made them: each piece drawn in ink and painted in watercolour on card,
//! cut out with scissors (so its edge is a run of short straight cuts, the same every time it is laid), and
//! laid on the painted background under the camera, a hair above what it lies on, so the lamps throw a small
//! shadow under it. Where a piece is cut a little outside its ink line, a sliver of the white card shows.
//! A jointed piece is pinned (a brass pin's head at the joint) and held with Blu-Tack.
//!
//! The pieces' outline code (the scissors, ear clipping) is Lökbatan's cut-paper stand (`toys/lokbatan`),
//! taken into this crate and given colour, ink lines and card edges. This file makes the triangles;
//! `card.wgsl` paints them.

/// One corner of a piece, as the card shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own card, in pixels (its paint and grain move with it).
    pub sheet: [f32; 2],
    /// The pigment (straight colour) and the piece's alpha.
    pub color: [f32; 4],
    /// What the card is (`Kind`), its seed, how wet the wash was (0..1), spare.
    pub look: [f32; 4],
}

/// What is painted on a piece's card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// a flat watercolour wash, pooling and blooming as washes do
    Wash = 0,
    /// Indian ink, the drawn line
    Ink = 1,
    /// a shadow on the stand
    Shadow = 2,
    /// the card's white edge where the scissors went wide of the line
    Card = 3,
    /// a sally: the striped wool, stripes across its length
    Wool = 4,
    /// boards: grain along the sheet's x
    Wood = 5,
    /// gold paint
    Gilt = 6,
    /// rope: a twist of hemp along the sheet's x
    Rope = 7,
    /// lime-washed plaster over stone
    Plaster = 8,
    /// the window's glass and the sky through it
    Glass = 9,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub color: [f32; 3],
    pub kind: Kind,
    pub seed: f32,
    /// the ink line round it, in points (0: none)
    pub ink: f32,
    /// how wet the wash went on (blooms, tide lines)
    pub wet: f32,
}

impl Look {
    pub fn wash(color: [f32; 3], seed: f32) -> Look {
        Look {
            color,
            kind: Kind::Wash,
            seed,
            ink: 1.0,
            wet: 0.5,
        }
    }
    pub fn kind(mut self, k: Kind) -> Look {
        self.kind = k;
        self
    }
    pub fn ink(mut self, w: f32) -> Look {
        self.ink = w;
        self
    }
    pub fn wet(mut self, w: f32) -> Look {
        self.wet = w;
        self
    }
}

/// Indian ink as it dried on card: not quite black.
pub const INK: [f32; 3] = [0.09, 0.075, 0.07];
/// The card itself.
pub const CARD: [f32; 3] = [0.96, 0.94, 0.88];

/// A tiny deterministic noise for a piece's scissor edge: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The pieces of one exposure, in the order they are laid on the stand (first is lowest).
pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point: edges and shadows scale with the screen.
    pub ppp: f32,
    /// The shadow's offset, in pixels (the lamps are above and to the left).
    pub shadow: [f32; 2],
    work: Vec<[f32; 2]>,
    grown: Vec<[f32; 2]>,
    /// The pieces that don't move between exposures (the set), kept triangulated, and what they were laid for.
    base: (Vec<Vert>, Vec<u32>),
    key: Option<u64>,
}

/// The most corners an outline is cut with after the scissors' resampling.
const MAX_CORNERS: usize = 160;
/// The most corners in one exposure: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 120_000;

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(32_768),
            idx: Vec::with_capacity(96_000),
            ppp,
            shadow: [1.4 * ppp, 2.0 * ppp],
            work: Vec::with_capacity(MAX_CORNERS),
            grown: Vec::with_capacity(MAX_CORNERS),
            base: (Vec::new(), Vec::new()),
            key: None,
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    /// Starts an exposure with the pieces that stay put: laid by `lay` only when `key` changes, and
    /// otherwise copied as they were (the set is laid once and left on the stand).
    pub fn still(&mut self, key: u64, lay: impl FnOnce(&mut Stand)) {
        self.clear();
        if self.key == Some(key) {
            self.verts.extend_from_slice(&self.base.0);
            self.idx.extend_from_slice(&self.base.1);
            return;
        }
        lay(self);
        self.base = (self.verts.clone(), self.idx.clone());
        self.key = Some(key);
    }

    /// Forgets the set (a new screen size).
    pub fn forget(&mut self) {
        self.key = None;
    }

    /// Lays a piece cut along `outline` (pixels, either winding): its shadow, the card's edge, the ink line
    /// and the paint inside it. `origin` and `turn` place the card's own coordinates (its paint moves with it).
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.lay_piece(outline, origin, turn, look, true);
    }

    /// The same, lying flat on the one below (painted on it rather than cut and laid): no shadow, no edge.
    pub fn painted(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.lay_piece(outline, origin, turn, look, false);
    }

    fn lay_piece(
        &mut self,
        outline: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        cut: bool,
    ) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + 4 * self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let ppp = self.ppp;
        if cut {
            let off = self.shadow;
            self.grow(&pts, 0.7 * ppp);
            let mut g = std::mem::take(&mut self.grown);
            for p in g.iter_mut() {
                p[0] += off[0];
                p[1] += off[1];
            }
            let sh = Look::wash([0.0; 3], look.seed).kind(Kind::Shadow);
            self.lay(&g, origin, turn, sh, 0.3);
            for p in g.iter_mut() {
                p[0] -= off[0];
                p[1] -= off[1];
            }
            let card = Look::wash(CARD, look.seed).kind(Kind::Card);
            self.lay(&g, origin, turn, card, 1.0);
            self.grown = g;
        }
        if look.ink > 0.0 {
            let ink = Look::wash(INK, look.seed).kind(Kind::Ink);
            self.lay(&pts, origin, turn, ink, 1.0);
            self.grow(&pts, -look.ink * ppp);
            let g = std::mem::take(&mut self.grown);
            self.lay(&g, origin, turn, look, 1.0);
            self.grown = g;
        } else {
            self.lay(&pts, origin, turn, look, 1.0);
        }
        self.work = pts;
    }

    /// A pin's head at `c` (pixels), `r` points across: brass, catching the lamp.
    pub fn pin(&mut self, c: [f32; 2], r: f32) {
        let o = ellipse(c, [r * self.ppp, r * self.ppp], 10, 0.0);
        let mut look = Look::wash([0.72, 0.58, 0.28], c[0] + c[1]).kind(Kind::Gilt);
        look.ink = 0.5;
        self.piece(&o, c, 0.0, look);
    }

    /// `pts` moved out (or in, `by` < 0) along each corner's normal, into `grown`.
    fn grow(&mut self, pts: &[[f32; 2]], by: f32) {
        self.grown.clear();
        let n = pts.len();
        let s = if area(pts) > 0.0 { 1.0 } else { -1.0 };
        for i in 0..n {
            let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-4);
            // outward from a positive-area outline (clockwise on a y-down screen) is (dy, -dx)
            let (nx, ny) = (dy / l * s, -dx / l * s);
            self.grown.push([p[0] + nx * by, p[1] + ny * by]);
        }
    }

    /// The outline as the scissors cut it: resampled into straight cuts a few points long, each corner
    /// nudged a little off the line the way a hand cuts, the same way every time for the same seed.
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
        let wobble = 0.35 * self.ppp;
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

    fn lay(&mut self, pts: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look, alpha: f32) {
        let base = self.verts.len() as u32;
        let (s, c) = turn.sin_cos();
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                color: [look.color[0], look.color[1], look.color[2], alpha],
                look: [look.kind as u32 as f32, look.seed, look.wet, 0.0],
            });
        }
        triangulate(pts, base, &mut self.idx);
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

/// Ear clipping: the triangles of a simple polygon (a cut piece has no holes). A polygon that defeats
/// it (a self-crossing outline from a squeezed shape) is finished as a fan, which shows at worst as a
/// sliver.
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

/// An ellipse's outline: `n` corners round (cx, cy) with radii (rx, ry), from angle `a0`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, a0: f32) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = a0 + std::f32::consts::TAU * i as f32 / n as f32;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// A strip of card along a line from `a` to `b`, `w` wide: a rope, a beam.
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
    fn a_concave_piece_is_covered_once() {
        // a crater's notch: a cone with a bite out of its top
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut idx = Vec::new();
        triangulate(&p, 0, &mut idx);
        assert_eq!(idx.len(), 9);
        let tri_area: f32 = idx
            .chunks(3)
            .map(|t| cross(p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]).abs() * 0.5)
            .sum();
        assert!((tri_area - area(&p).abs()).abs() < 1e-3);
    }

    #[test]
    fn the_same_seed_cuts_the_same_edge() {
        let mut a = Stand::new(3.0);
        let mut b = Stand::new(3.0);
        let o = ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0);
        a.piece(&o, [0.0, 0.0], 0.0, Look::wash([0.5; 3], 3.0));
        b.piece(&o, [0.0, 0.0], 0.0, Look::wash([0.5; 3], 3.0));
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
