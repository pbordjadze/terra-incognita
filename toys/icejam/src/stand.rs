//! The animation stand: flat marionettes, every piece an outline cut from paper with scissors (so its
//! edge is a run of short straight cuts, the same piece keeping the same edge from drawing to drawing),
//! laid on the stand's card one over another, each lifted a hair and throwing a small shadow from the
//! lamps. A piece carries its paper's grey (all the black-and-white camera saw), what was drawn on its
//! sheet before it was cut (hatching, ripples, planks, needles), and which dye the colourist will brush
//! over it on the print (`print.wgsl`).
//!
//! This file makes the pieces' triangles, layer by layer; `paper.wgsl` shades them.

/// One corner of a piece, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its ink and fibre move with it).
    pub sheet: [f32; 2],
    /// The paper's grey (0 black, 1 white card), the ink drawn on it, the dye it will get, the seed.
    pub look: [f32; 4],
    /// Alpha (a shadow's darkness), the sheen of wet things (water, a flood).
    pub alpha: [f32; 2],
}

/// What was drawn on a sheet before it was cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    None = 0,
    /// Fine parallel pen lines (a bank's slope, a shadowed side).
    Hatch = 1,
    /// The current's ripples, short strokes across the flow.
    Ripple = 2,
    /// Planks: a log house's courses.
    Planks = 3,
    /// Needles: a larch's tiers.
    Needles = 4,
    /// The crust of river ice: a faint net of cracks.
    Crust = 5,
    /// Dots: sand, a shoal, gravel on the street.
    Dots = 6,
}

/// The dyes the colourist brushes onto the print, by number (`print.wgsl` holds their colours).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dye {
    None = 0,
    River = 1,
    Earth = 2,
    Larch = 3,
    Red = 4,
    Wood = 5,
    Sand = 6,
    Ice = 7,
    Taiga = 8,
    Bank = 9,
    Smoke = 10,
}

/// A sheet of paper: its grey, what is drawn on it, its dye, its seed, its sheen.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub tone: f32,
    pub ink: Ink,
    pub dye: Dye,
    pub seed: f32,
    pub sheen: f32,
    /// Whether its cut edge shows: the paper's pale core catching the lamp along the edge toward it.
    pub rim: bool,
}

impl Look {
    pub fn new(tone: f32, ink: Ink, dye: Dye, seed: f32) -> Look {
        Look {
            tone,
            ink,
            dye,
            seed,
            sheen: 0.0,
            rim: true,
        }
    }
    pub fn wet(mut self, sheen: f32) -> Look {
        self.sheen = sheen;
        self
    }
    /// A piece too small or thin to show its edge (a chip, a band of paint, a line).
    pub fn flat(mut self) -> Look {
        self.rim = false;
        self
    }
}

/// A tiny deterministic noise for a piece's scissor edge: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// A layer: the shadows its pieces throw on what is under them, then the pieces.
#[derive(Clone, Copy, Debug, Default)]
pub struct Layer {
    pub shadows: [u32; 2],
    pub pieces: [u32; 2],
}

/// The pieces of one drawing.
pub struct Stand {
    pub verts: Vec<Vert>,
    /// Pieces' triangles and shadows' triangles, and where each layer's begin and end.
    pub idx: Vec<u32>,
    pub sidx: Vec<u32>,
    pub layers: Vec<Layer>,
    /// Pixels a point: edges and shadows scale with the screen.
    pub ppp: f32,
    /// The shadow's offset, pixels (the lamps are above and to the left).
    pub shadow: [f32; 2],
    work: Vec<[f32; 2]>,
    moved: Vec<[f32; 2]>,
    tri: Vec<u32>,
    open: Layer,
}

/// The most corners an outline is cut with after the scissors' resampling.
const MAX_CORNERS: usize = 200;
/// The most corners in one drawing: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 90_000;

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(24_000),
            idx: Vec::with_capacity(60_000),
            sidx: Vec::with_capacity(30_000),
            layers: Vec::with_capacity(12),
            ppp,
            shadow: [1.3 * ppp, 1.8 * ppp],
            work: Vec::with_capacity(MAX_CORNERS),
            moved: Vec::with_capacity(MAX_CORNERS),
            tri: Vec::with_capacity(3 * MAX_CORNERS),
            open: Layer::default(),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
        self.sidx.clear();
        self.layers.clear();
        self.open = Layer::default();
    }

    /// Ends the layer being laid: what comes next lies over all of it, shadows and all.
    pub fn layer(&mut self) {
        self.open.shadows[1] = self.sidx.len() as u32;
        self.open.pieces[1] = self.idx.len() as u32;
        if self.open.shadows[1] > self.open.shadows[0] || self.open.pieces[1] > self.open.pieces[0]
        {
            self.layers.push(self.open);
        }
        self.open = Layer {
            shadows: [self.sidx.len() as u32; 2],
            pieces: [self.idx.len() as u32; 2],
        };
    }

    /// Lays a piece cut along `outline` (pixels, either winding), lifted `lift` (0 flat on the card, 1 a
    /// thick sheet) so it throws a shadow. `origin` is where the sheet's own coordinates start (its ink
    /// moves with it), `turn` the sheet's angle.
    pub fn piece(
        &mut self,
        outline: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        lift: f32,
    ) {
        self.cut(outline, look.seed);
        if self.work.len() < 3 || self.verts.len() + 3 * self.work.len() > MAX_VERTS {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        // the outline's triangles, clipped once: its shadow and its rim are the same outline moved
        let mut tri = std::mem::take(&mut self.tri);
        tri.clear();
        triangulate(&pts, 0, &mut tri);
        if lift > 0.0 {
            let off = [self.shadow[0] * lift, self.shadow[1] * lift];
            self.moved.clear();
            self.moved
                .extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
            let moved = std::mem::take(&mut self.moved);
            let base = self.lay(&moved, origin, turn, look, 0.26);
            self.sidx.extend(tri.iter().map(|i| i + base));
            self.moved = moved;
        }
        // (a small piece's edge is lost at phone size: only the bigger ones show it)
        if look.rim && lift >= 0.2 && pts.len() >= 10 {
            let base = self.rim(&pts, origin, turn, look);
            self.idx.extend(tri.iter().map(|i| i + base));
        }
        let base = self.lay(&pts, origin, turn, look, 1.0);
        self.idx.extend(tri.iter().map(|i| i + base));
        self.tri = tri;
        self.work = pts;
    }

    /// The torn edge of a lifted piece: under it, the same outline a little larger, pushed out by an
    /// uneven amount corner to corner and toward the lamps, in the paper's pale core (no dye), so a
    /// ragged white margin of fibres shows round it as round a sheet torn rather than cut.
    fn rim(&mut self, pts: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) -> u32 {
        let n = pts.len();
        let out = if area(pts) > 0.0 { 1.0 } else { -1.0 };
        let toward = -0.45 * self.ppp;
        self.moved.clear();
        for i in 0..n {
            let (a, b) = (pts[(i + n - 1) % n], pts[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-4);
            let (nx, ny) = (dy / l * out, -dx / l * out);
            let grow = (0.5 + 1.9 * hash(look.seed + 3.1, i as f32).powi(2)) * self.ppp;
            let p = pts[i];
            self.moved
                .push([p[0] + nx * grow + toward, p[1] + ny * grow + toward]);
        }
        let moved = std::mem::take(&mut self.moved);
        let base = self.lay(&moved, origin, turn, core(look), 1.0);
        self.moved = moved;
        base
    }

    /// Lays a long strip between two edges given row by row (`left[i]` across from `right[i]`): a river's
    /// sheet, a bank's band. Each corner is nudged as a hand's cut is; the strip is two rows of corners, so
    /// it is laid as quads without the cost of clipping a long outline's ears.
    pub fn ribbon(
        &mut self,
        left: &[[f32; 2]],
        right: &[[f32; 2]],
        origin: [f32; 2],
        look: Look,
        lift: f32,
    ) {
        let n = left.len().min(right.len());
        if n < 2 || self.verts.len() + 4 * n > MAX_VERTS {
            return;
        }
        let wobble = 0.4 * self.ppp;
        self.work.clear();
        for (i, p) in left.iter().take(n).enumerate() {
            let j = (hash(look.seed, i as f32) - 0.5) * 2.0 * wobble;
            self.work.push([p[0] + j, p[1]]);
        }
        for (i, p) in right.iter().take(n).enumerate() {
            let j = (hash(look.seed + 0.5, i as f32) - 0.5) * 2.0 * wobble;
            self.work.push([p[0] + j, p[1]]);
        }
        let pts = std::mem::take(&mut self.work);
        let quads = |base: u32, out: &mut Vec<u32>| {
            let m = n as u32;
            for i in 0..m - 1 {
                let (a, b, c, d) = (base + i, base + i + 1, base + m + i + 1, base + m + i);
                out.extend([a, b, c, a, c, d]);
            }
        };
        if lift > 0.0 {
            let off = [self.shadow[0] * lift, self.shadow[1] * lift];
            self.moved.clear();
            self.moved
                .extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
            let moved = std::mem::take(&mut self.moved);
            let base = self.lay(&moved, origin, 0.0, look, 0.26);
            quads(base, &mut self.sidx);
            self.moved = moved;
        }
        if look.rim && lift > 0.0 {
            // its torn edges: a ragged white margin of the paper's core showing along both sides
            self.moved.clear();
            for (i, p) in pts.iter().enumerate() {
                let side = if i < n { -1.0 } else { 1.0 };
                let grow = (0.5 + 1.9 * hash(look.seed + 5.3, i as f32).powi(2)) * self.ppp;
                self.moved.push([p[0] + side * grow, p[1] - 0.3 * self.ppp]);
            }
            let moved = std::mem::take(&mut self.moved);
            let base = self.lay(&moved, origin, 0.0, core(look), 1.0);
            quads(base, &mut self.idx);
            self.moved = moved;
        }
        let base = self.lay(&pts, origin, 0.0, look, 1.0);
        quads(base, &mut self.idx);
        self.work = pts;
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
        // (every edge keeps at least its own corner, so a long outline is never cut short)
        let n = n.min(MAX_CORNERS);
        let step = (5.0 * self.ppp).max(perim / (MAX_CORNERS - n + 1) as f32);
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

    fn lay(
        &mut self,
        pts: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        alpha: f32,
    ) -> u32 {
        let base = self.verts.len() as u32;
        let (s, c) = turn.sin_cos();
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                look: [
                    look.tone,
                    look.ink as u32 as f32,
                    look.dye as u32 as f32,
                    look.seed,
                ],
                alpha: [alpha, look.sheen],
            });
        }
        base
    }
}

/// A sheet's pale core, where it is torn: undyed, uninked, lighter than its face.
fn core(look: Look) -> Look {
    Look {
        tone: (look.tone + 0.3).clamp(0.82, 0.97),
        ink: Ink::None,
        dye: Dye::None,
        sheen: 0.0,
        ..look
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

/// Ear clipping: the triangles of a simple polygon (a cut piece has no holes). One that defeats it (a
/// self-crossing outline) is finished as a fan, which shows at worst as a sliver.
pub fn triangulate(p: &[[f32; 2]], base: u32, out: &mut Vec<u32>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    let ccw = area(p) > 0.0;
    let mut ring = [0u16; MAX_CORNERS + 8];
    let mut m = n.min(ring.len());
    for (i, r) in ring.iter_mut().take(m).enumerate() {
        *r = if ccw { i } else { n - 1 - i } as u16;
    }
    let mut guard = 0;
    while m > 3 && guard < 4 * n {
        guard += 1;
        let ear = (0..m).find_map(|i| {
            let (ia, ib, ic) = (
                ring[(i + m - 1) % m] as usize,
                ring[i] as usize,
                ring[(i + 1) % m] as usize,
            );
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 0.0 {
                return None;
            }
            let blocked = ring[..m].iter().any(|&j| {
                let j = j as usize;
                j != ia && j != ib && j != ic && inside(p[j], a, b, c)
            });
            (!blocked).then_some((i, [ia, ib, ic]))
        });
        let Some((i, [ia, ib, ic])) = ear else {
            break;
        };
        out.extend([base + ia as u32, base + ib as u32, base + ic as u32]);
        ring.copy_within(i + 1..m, i);
        m -= 1;
    }
    for k in 1..m.saturating_sub(1) {
        out.extend([
            base + ring[0] as u32,
            base + ring[k] as u32,
            base + ring[k + 1] as u32,
        ]);
    }
}

/// A rough round outline: `n` corners round `c` of radius `r`, its edge broken by the seed (a floe's).
pub fn blob(
    c: [f32; 2],
    r: f32,
    n: usize,
    turn: f32,
    seed: f32,
    rough: f32,
    out: &mut Vec<[f32; 2]>,
) {
    out.clear();
    for i in 0..n {
        let a = turn + std::f32::consts::TAU * i as f32 / n as f32;
        let k = 1.0 + rough * (hash(seed, i as f32) - 0.5);
        out.push([c[0] + r * k * a.cos(), c[1] + r * k * a.sin()]);
    }
}

/// A strip of paper along a line from `a` to `b`, `w` wide.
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
    fn the_same_seed_cuts_the_same_edge() {
        let mut a = Stand::new(3.0);
        let mut b = Stand::new(3.0);
        let mut o = Vec::new();
        blob([50.0, 50.0], 30.0, 16, 0.0, 3.0, 0.2, &mut o);
        let look = Look::new(0.9, Ink::Crust, Dye::Ice, 3.0);
        a.piece(&o, [0.0, 0.0], 0.0, look, 1.0);
        b.piece(&o, [0.0, 0.0], 0.0, look, 1.0);
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
        a.layer();
        assert_eq!(a.layers.len(), 1);
        assert!(a.layers[0].shadows[1] > 0 && a.layers[0].pieces[1] > a.layers[0].pieces[0]);
    }
}
