//! Paper cut-outs, as Kōuchi animated *Namakura Gatana* (1917): every piece is a figure drawn in ink on
//! paper and cut out with scissors, so its edge is a run of short straight cuts, never a true curve, and the
//! same piece keeps the same edge from exposure to exposure; what was inked on its sheet before it was cut
//! (a line just inside its edge, a weave, a pattern of cloth) moves with it. Each piece lies a hair above the
//! one under it and throws a small shadow from the stand's lamps. A piece swapped for another between
//! exposures (a top's face for its spinning face) is the cut-out animator's replacement.
//!
//! This file makes the pieces' triangles; `paper.wgsl` shades them.

/// One corner of a piece, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its ink and fibre move with it).
    pub sheet: [f32; 2],
    /// The paper's grey (0 black paper, 1 white card), the ink's kind and strength, the sheet's seed.
    pub look: [f32; 4],
    /// Alpha (a shadow is a dark piece, a third opaque), unused.
    pub alpha: [f32; 2],
}

/// What a sheet of paper is and what was inked on it.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub tone: f32,
    pub ink: Ink,
    /// How dark and dense the ink is (0..1).
    pub inked: f32,
    pub seed: f32,
}

/// The ink on a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    None = 0,
    /// Cotton sheeting: a faint weave.
    Weave = 1,
    /// The alley's flagstones: their joints in a brush line, a stipple of grit.
    Stones = 2,
    /// The tub's staves: the wood's grain along them.
    Grain = 3,
    /// A kimono's kasuri: small blurred crosses in rows.
    Kasuri = 4,
    /// Twisted rope: short slanting strokes.
    Rope = 5,
    /// Cast iron: a pitting of the sand mould.
    Iron = 6,
    /// Stripes along the sheet (a sleeve's).
    Stripes = 7,
}

impl Look {
    pub fn plain(tone: f32, seed: f32) -> Look {
        Look {
            tone,
            ink: Ink::None,
            inked: 0.0,
            seed,
        }
    }
    pub fn inked(tone: f32, ink: Ink, inked: f32, seed: f32) -> Look {
        Look {
            tone,
            ink,
            inked,
            seed,
        }
    }
}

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
    /// The pieces that don't move between drawings (the card, the hill, the section's beds), kept
    /// triangulated, and what they were laid for.
    base: (Vec<Vert>, Vec<u32>),
    key: Option<u64>,
}

/// The most corners an outline is cut with after the scissors' resampling.
const MAX_CORNERS: usize = 400;
/// The most corners in one exposure: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 60_000;

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(16_384),
            idx: Vec::with_capacity(48_000),
            ppp,
            shadow: [1.6 * ppp, 2.2 * ppp],
            work: Vec::with_capacity(MAX_CORNERS),
            base: (Vec::new(), Vec::new()),
            key: None,
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    /// Starts a drawing with the pieces that stay put: laid by `lay` only when `key` changes, and
    /// otherwise copied as they were (a cut-out's background is laid once and left on the stand).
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

    /// Lays a piece cut along `outline` (pixels, either winding), with a shadow under it if `lifted`.
    /// `origin` is where the sheet's own coordinates start (its ink moves with it); `turn` the sheet's
    /// angle.
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + 2 * self.work.len() > MAX_VERTS {
            return;
        }
        let shadow = Look::plain(0.0, look.seed);
        let pts = std::mem::take(&mut self.work);
        let off = self.shadow;
        let moved: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]).collect();
        self.lay(&moved, origin, turn, shadow, 0.22);
        self.lay(&pts, origin, turn, look, 1.0);
        self.work = pts;
    }

    /// A piece of any simple outline with its ink line just outside the cut (`line` px): a dark piece a
    /// line wider all round under the sheet's own, both with the cut's same edge.
    pub fn outlined(&mut self, outline: &[[f32; 2]], look: Look, line: f32) {
        let n = outline.len();
        if n < 3 {
            return;
        }
        let ccw = area(outline) > 0.0;
        let grown: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let (a, b, c) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
                let e1 = [b[0] - a[0], b[1] - a[1]];
                let e2 = [c[0] - b[0], c[1] - b[1]];
                let norm = |e: [f32; 2]| {
                    let l = e[0].hypot(e[1]).max(1e-4);
                    if ccw {
                        [e[1] / l, -e[0] / l]
                    } else {
                        [-e[1] / l, e[0] / l]
                    }
                };
                let (n1, n2) = (norm(e1), norm(e2));
                let m = [(n1[0] + n2[0]) * 0.5, (n1[1] + n2[1]) * 0.5];
                let ml = m[0].hypot(m[1]).max(0.35);
                [b[0] + m[0] / ml * line, b[1] + m[1] / ml * line]
            })
            .collect();
        let o = centroid(outline);
        self.piece(&grown, o, 0.0, Look::plain(0.07, look.seed + 0.5));
        self.flat(outline, o, 0.0, look, 1.0);
    }

    /// Lays a piece with no shadow (one drawn on the sheet below rather than cut: a stain, a ring of ink).
    pub fn flat(
        &mut self,
        outline: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        alpha: f32,
    ) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, turn, look, alpha);
        self.work = pts;
    }

    /// A convex piece (a disc, a polygon): laid as a fan, which is all a convex outline needs.
    pub fn convex(&mut self, outline: &[[f32; 2]], look: Look, shadow: bool) {
        self.cut(outline, look.seed);
        let n = self.work.len();
        if n < 3 || self.verts.len() + 2 * n > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let o = pts[0];
        if shadow {
            let off = self.shadow;
            let moved: Vec<[f32; 2]> = pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]).collect();
            self.fan(&moved, o, Look::plain(0.0, look.seed), 0.22);
        }
        self.fan(&pts, o, look, 1.0);
        self.work = pts;
    }

    /// A convex piece with its ink line drawn just inside the cut (`line` px), as a figure drawn before it
    /// was cut out: a dark piece and, a line's width in, the sheet's own tone.
    pub fn inked(&mut self, outline: &[[f32; 2]], look: Look, line: f32, shadow: bool) {
        let mut ink = Look::plain(0.07, look.seed + 0.5);
        ink.inked = 0.0;
        self.convex(outline, ink, shadow);
        let c = centroid(outline);
        let inner: Vec<[f32; 2]> = outline
            .iter()
            .map(|p| {
                let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
                let l = dx.hypot(dy).max(1e-3);
                let k = ((l - line) / l).max(0.0);
                [c[0] + dx * k, c[1] + dy * k]
            })
            .collect();
        self.convex(&inner, look, false);
    }

    fn fan(&mut self, pts: &[[f32; 2]], origin: [f32; 2], look: Look, alpha: f32) {
        let base = self.verts.len() as u32;
        for p in pts {
            self.verts.push(Vert {
                pos: *p,
                sheet: [p[0] - origin[0], p[1] - origin[1]],
                look: [look.tone, look.ink as u32 as f32, look.inked, look.seed],
                alpha: [alpha, 0.0],
            });
        }
        for k in 1..pts.len() as u32 - 1 {
            self.idx.extend([base, base + k, base + k + 1]);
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
        let step = (4.5 * self.ppp).max(perim / (MAX_CORNERS - n.min(MAX_CORNERS / 2)) as f32);
        let wobble = 0.45 * self.ppp;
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
                look: [look.tone, look.ink as u32 as f32, look.inked, look.seed],
                alpha: [alpha, 0.0],
            });
        }
        triangulate(pts, base, &mut self.idx);
    }
}

/// The middle of an outline's corners.
pub fn centroid(p: &[[f32; 2]]) -> [f32; 2] {
    let n = p.len().max(1) as f32;
    let s = p.iter().fold([0.0, 0.0], |a, q| [a[0] + q[0], a[1] + q[1]]);
    [s[0] / n, s[1] / n]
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

/// An oval turned to lie along `d` (a unit direction): `along` its radius that way, `across` the other.
pub fn oval(c: [f32; 2], d: [f32; 2], along: f32, across: f32, n: usize) -> Vec<[f32; 2]> {
    let m = [-d[1], d[0]];
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (x, y) = (a.cos() * along, a.sin() * across);
            [c[0] + d[0] * x + m[0] * y, c[1] + d[1] * x + m[1] * y]
        })
        .collect()
}

/// A strip of paper along a line from `a` to `b`, `w` wide: a cord, a stroke of a character.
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
        // a notch: a cone with a bite out of its top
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
        a.piece(&o, [0.0, 0.0], 0.0, Look::plain(0.5, 3.0));
        b.piece(&o, [0.0, 0.0], 0.0, Look::plain(0.5, 3.0));
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
