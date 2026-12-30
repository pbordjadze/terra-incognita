//! The papers on the table under the camera, as Sofia El Khyari made *Ayam* (Royal College of Art,
//! London, 2017): "mixed-media paper cut-out, stop-motion, acrylic paint and soft pastels, ink and crayon
//! on brown paper". Each piece is a sheet painted first (acrylic, pastel, crayon, an ink line), then cut
//! out, so its paint moves with it and its edge is a run of short scissor cuts; the pieces lie on the
//! brown paper ground, each a hair above the one under it with a small shadow, and are moved by hand
//! between frames.
//!
//! This file makes the pieces' triangles; `paper.wgsl` paints them. (The cutting and the triangles are
//! Lökbatan's and Pisa's, `toys/pisa/src/cut.rs`; the papers and their paint are this toy's own.)

/// One corner of a piece, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the table, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its paint moves with it).
    pub sheet: [f32; 2],
    /// The paint it was coloured with (linear-ish rgb) and what was laid over it (`Ink`).
    pub paint: [f32; 4],
    /// The ink's two measures (`Look::a`, `b`), the sheet's seed, and alpha (a shadow is a dark piece,
    /// partly see-through; the glass is a tinted film).
    pub more: [f32; 4],
}

/// What a sheet was painted with before it was cut.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub rgb: [f32; 3],
    pub ink: Ink,
    /// The ink's measures, in points of the sheet (a tile's size, a band's height...).
    pub a: f32,
    pub b: f32,
    pub seed: f32,
}

/// What was painted on a sheet: the materials *Ayam* lists, and the patterns of the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    /// Acrylic alone, its brush marks dragged along the sheet.
    Acrylic = 0,
    /// The brown paper itself (kraft), its fibres and flecks.
    Kraft = 1,
    /// Soft pastel rubbed on: chalky, catching the paper's tooth, soft at its edges.
    Pastel = 2,
    /// Wax crayon dragged across, skipping in streaks.
    Crayon = 3,
    /// Zellige: eight-pointed stars and crosses, each tile a colour, ink between (`a` the star's size).
    Zellige = 4,
    /// A tea glass's painted gold: a band at the rim and at the foot, dots between (`a` the glass's height).
    GlassGold = 5,
    /// The brass tray: chased rings and a running leaf, ink in the lines (`a` the tray's radius).
    Brass = 6,
    /// The teapot's metal: bands of light and dark along it, a chased line of dots (`a` its width).
    Metal = 7,
    /// The tea: amber, lighter where it is shallow (`a` its depth).
    Tea = 8,
    /// The head of foam: cream pastel, bubbles drawn in ink rings (`a` the bubbles' size).
    Foam = 9,
    /// A mint leaf: green, its midrib and veins scratched in (`a` its length).
    Leaf = 10,
    /// The wall's plaster, painted Marrakech's red earth, trowelled (`a` the strokes' size).
    Plaster = 11,
    /// The evening sky through the arch, pastel bands (`a` its height).
    Dusk = 12,
    /// A stripe of ink brushed on (a woven cloth's bands, `a` apart).
    Stripes = 13,
}

impl Look {
    pub fn plain(rgb: [f32; 3], seed: f32) -> Look {
        Look {
            rgb,
            ink: Ink::Acrylic,
            a: 0.0,
            b: 0.0,
            seed,
        }
    }
    pub fn inked(rgb: [f32; 3], ink: Ink, a: f32, b: f32, seed: f32) -> Look {
        Look {
            rgb,
            ink,
            a,
            b,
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
    /// The hand's small error placing this frame's moving pieces (pixels), the same for each piece of a
    /// frame and new each frame; the pieces that stay put are laid without it.
    pub nudge: [f32; 2],
    work: Vec<[f32; 2]>,
    moved: Vec<[f32; 2]>,
    /// The pieces that don't move between drawings (the card, the hill, the section's beds), kept
    /// triangulated, and what they were laid for.
    base: (Vec<Vert>, Vec<u32>),
    key: Option<u64>,
}

/// The most corners an outline is cut with after the scissors' resampling.
const MAX_CORNERS: usize = 160;
/// The most corners in one exposure: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 60_000;

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(16_384),
            idx: Vec::with_capacity(48_000),
            ppp,
            shadow: [1.6 * ppp, 2.2 * ppp],
            nudge: [0.0, 0.0],
            work: Vec::with_capacity(MAX_CORNERS),
            moved: Vec::with_capacity(MAX_CORNERS),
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
        let nudge = std::mem::take(&mut self.nudge);
        lay(self);
        self.nudge = nudge;
        self.base = (self.verts.clone(), self.idx.clone());
        self.key = Some(key);
    }

    /// Lays a piece cut along `outline` (pixels, either winding), with a shadow under it if `lifted`.
    /// `origin` is where the sheet's own coordinates start (its ink moves with it); `turn` the sheet's
    /// angle.
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        self.cut(outline, look.seed, false);
        self.lay_cut(origin, turn, look, None);
    }

    /// Lays a piece torn from its sheet rather than cut: a ragged edge, and the white core of the paper
    /// showing in a thin rim along it on the side `rim` points to (pixels), where the tear ran at a slant
    /// through the sheet's thickness.
    pub fn torn(
        &mut self,
        outline: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        rim: [f32; 2],
    ) {
        self.cut(outline, look.seed, true);
        self.lay_cut(origin, turn, look, Some(rim));
    }

    fn lay_cut(&mut self, origin: [f32; 2], turn: f32, look: Look, rim: Option<[f32; 2]>) {
        if self.work.len() < 3 || self.verts.len() + 3 * self.work.len() > MAX_VERTS {
            return;
        }
        let shadow = Look::plain([0.04, 0.03, 0.06], look.seed);
        let pts = std::mem::take(&mut self.work);
        let mut moved = std::mem::take(&mut self.moved);
        let off = self.shadow;
        moved.clear();
        moved.extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
        self.lay(&moved, origin, turn, shadow, 0.3);
        if let Some(r) = rim {
            moved.clear();
            moved.extend(pts.iter().map(|p| [p[0] + r[0], p[1] + r[1]]));
            let core = Look::inked([0.97, 0.95, 0.88], Ink::Acrylic, 0.0, 0.0, look.seed + 0.5);
            self.lay(&moved, origin, turn, core, 1.0);
        }
        self.lay(&pts, origin, turn, look, 1.0);
        self.work = pts;
        self.moved = moved;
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
        self.cut(outline, look.seed, false);
        if self.work.len() < 3 || self.verts.len() + self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, turn, look, alpha);
        self.work = pts;
    }

    /// Lays a torn piece with no shadow: a bed of the ground pressed down into the one under it (it lies
    /// in the same sheet as the bed it belongs to, so only its tear and the white core along it show).
    pub fn torn_flat(&mut self, outline: &[[f32; 2]], origin: [f32; 2], look: Look, rim: [f32; 2]) {
        self.cut(outline, look.seed, true);
        if self.work.len() < 3 || self.verts.len() + 2 * self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let mut moved = std::mem::take(&mut self.moved);
        moved.clear();
        moved.extend(pts.iter().map(|p| [p[0] + rim[0], p[1] + rim[1]]));
        let core = Look::inked([0.97, 0.95, 0.88], Ink::Acrylic, 0.0, 0.0, look.seed + 0.5);
        self.lay(&moved, origin, 0.0, core, 1.0);
        self.lay(&pts, origin, 0.0, look, 1.0);
        self.work = pts;
        self.moved = moved;
    }

    /// The outline as the scissors cut it: resampled into straight cuts a few points long, each corner
    /// nudged a little off the line the way a hand cuts, the same way every time for the same seed. Torn,
    /// the steps are shorter and the edge wanders more, in runs (a tear drifts, then catches on a fibre).
    fn cut(&mut self, outline: &[[f32; 2]], seed: f32, torn: bool) {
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
        let step = (if torn { 3.0 } else { 4.5 } * self.ppp).max(perim / MAX_CORNERS as f32);
        let wobble = if torn { 1.5 } else { 0.7 } * self.ppp;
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
                let fine = hash(seed, k as f32) - 0.5;
                let drift = if torn {
                    // the tear's slow wander: a value noise along the edge
                    let u = k as f32 / 5.0;
                    let (i, f) = (u.floor(), u.fract());
                    let (a0, a1) = (hash(seed + 9.0, i), hash(seed + 9.0, i + 1.0));
                    (a0 + (a1 - a0) * f - 0.5) * 2.2
                } else {
                    0.0
                };
                let j = (fine + drift) * 2.0 * wobble;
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
                pos: [p[0] + self.nudge[0], p[1] + self.nudge[1]],
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                paint: [
                    look.rgb[0],
                    look.rgb[1],
                    look.rgb[2],
                    look.ink as u32 as f32,
                ],
                more: [look.a, look.b, look.seed, alpha],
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

/// A strip of paper along a line from `a` to `b`, `w` wide: a derrick's member, a crack's edge.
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
        a.piece(&o, [0.0, 0.0], 0.0, Look::plain([0.5; 3], 3.0));
        b.piece(&o, [0.0, 0.0], 0.0, Look::plain([0.5; 3], 3.0));
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
