//! The camera stand's table: what lies under the lens for one exposure, as triangles for `stand.wgsl`.
//!
//! Two kinds of thing lie there, as on Ypê Nakashima's stand for *Piconzé*. The background: a painting on
//! board, its sky and ground brushed in gouache and the rest collaged from cuttings of magazines and
//! newspapers, each piece cut with scissors (a run of short straight cuts) or torn (a ragged edge with
//! the paper's white core showing along it), glued down in the order it was laid. Over it the cels:
//! clear sheets with the figures traced in ink on the front and painted flat on the back, each colour
//! from a numbered pot (`Pot`), stacked in levels and pressed flat under the platen glass, so they throw
//! no shadow.
//!
//! The scissors and the triangulation are Lökbatan's (`toys/lokbatan/src/cut.rs`), copied so neither toy
//! moves the other; the tearing, the cel's ink and paint, and the colours are this toy's.

/// One corner of a piece, as the stand shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (what was printed or brushed on it moves with it).
    pub sheet: [f32; 2],
    /// Its colour (straight alpha).
    pub col: [f32; 4],
    /// What it is (`Kind`), the sheet's seed, and two numbers the kind reads.
    pub look: [f32; 4],
}

/// What a piece is made of, as the shader reads `look.x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Cel paint, brushed flat on the back of the cel.
    Paint = 0,
    /// Gouache on the board, in brushstrokes along the sheet's x.
    Gouache = 1,
    /// A cutting from a colour magazine: a photograph printed in four halftone screens. `p1` is what
    /// the photograph showed (`Photo`), `p2` how near it was taken.
    Magazine = 2,
    /// A cutting from a newspaper: one black screen, coarser, on greyer paper. `p1` as for a magazine
    /// (`Photo::Type` is a column of print).
    News = 3,
    /// The white core of the paper along a torn edge.
    Core = 4,
    /// Dry-brushed cel paint: a stroke that skipped over the cel (spray, foam).
    Dry = 5,
    /// Airbrushed onto the cel: soft-edged, a fine speckle of droplets. `p1` the radius (px) from the
    /// sheet's origin, `p2` the height's share of it.
    Air = 6,
    /// White tissue paper glued to the cel (the spray): translucent, its fibres thicker in places.
    Tissue = 7,
}

/// What a cutting's photograph showed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Photo {
    Leaves = 0,
    Rock = 1,
    Water = 2,
    Type = 3,
    Moss = 4,
}

/// How a piece was freed from its page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Scissors,
    Torn,
    /// Painted, not cut: a brush's edge (gouache) or a cel's paint (which follows the inked line).
    Brush,
}

/// A piece's look: what it is, its colour and its two numbers.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub kind: Kind,
    pub col: [f32; 4],
    pub seed: f32,
    pub p: [f32; 2],
}

impl Look {
    pub fn paint(col: [f32; 4]) -> Look {
        Look {
            kind: Kind::Paint,
            col,
            seed: 0.0,
            p: [0.0, 0.0],
        }
    }
    pub fn of(kind: Kind, col: [f32; 4], seed: f32, p: [f32; 2]) -> Look {
        Look { kind, col, seed, p }
    }
}

/// A tiny deterministic noise: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The pieces of one exposure, in the order they are laid (first is lowest).
pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point: edges scale with the screen.
    pub ppp: f32,
    work: Vec<[f32; 2]>,
}

/// The most corners an outline is cut with.
const MAX_CORNERS: usize = 220;
/// The most corners in one exposure: a pointer storm can't grow the stand past this.
pub const MAX_VERTS: usize = 90_000;

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(16_384),
            idx: Vec::with_capacity(48_000),
            ppp,
            work: Vec::with_capacity(MAX_CORNERS),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    /// Lays a piece along `outline` (pixels, either winding). `origin` and `turn` place the sheet's own
    /// coordinates (what is printed on it, or the direction of its brushstrokes).
    pub fn piece(
        &mut self,
        outline: &[[f32; 2]],
        edge: Edge,
        origin: [f32; 2],
        turn: f32,
        look: Look,
    ) {
        match edge {
            Edge::Scissors => self.cut(outline, look.seed),
            Edge::Brush => self.brush(outline, look.seed),
            Edge::Torn => {
                // the white core first, a little proud of the printed face, which tears back from it
                self.tear(outline, look.seed, 1.0);
                let core = Look::of(Kind::Core, [0.95, 0.94, 0.9, 1.0], look.seed, [0.0, 0.0]);
                let pts = std::mem::take(&mut self.work);
                self.lay(&pts, origin, turn, core);
                self.work = pts;
                self.tear(outline, look.seed + 0.37, -1.0);
            }
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, turn, look);
        self.work = pts;
    }

    /// A shape of cel paint inside a line of ink `ink` pixels wide (the ink traced on the front shows as
    /// a rim round the paint on the back). Convex-ish shapes; a figure's parts are laid inks first, then
    /// paints (`inked`).
    pub fn ink(&mut self, outline: &[[f32; 2]], w: f32, col: [f32; 4]) {
        let n = outline.len();
        if n < 3 {
            return;
        }
        let c = centroid(outline);
        self.work.clear();
        for (i, p) in outline.iter().enumerate() {
            let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
            let l = dx.hypot(dy).max(1e-3);
            // a hand's line: a little heavier in places, never even
            let ww = w * (0.8 + 0.45 * hash(i as f32, c[0] * 0.013 + c[1] * 0.007));
            self.work.push([p[0] + dx / l * ww, p[1] + dy / l * ww]);
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, [0.0, 0.0], 0.0, Look::paint(col));
        self.work = pts;
    }

    /// Paint laid exactly on an outline (no resampling): the inside of an inked line, a cel's flat shape.
    pub fn fill(&mut self, outline: &[[f32; 2]], look: Look) {
        if outline.len() < 3 {
            return;
        }
        self.lay(outline, [0.0, 0.0], 0.0, look);
    }

    /// Paint laid on an outline with the sheet's own coordinates (dry brush strokes run along its x).
    pub fn fill_sheet(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        if outline.len() < 3 {
            return;
        }
        self.lay(outline, origin, turn, look);
    }

    /// The outline as the scissors cut it: straight cuts a few points long, each corner nudged off the
    /// line the way a hand cuts.
    fn cut(&mut self, outline: &[[f32; 2]], seed: f32) {
        let step = 4.5 * self.ppp;
        let wobble = 0.5 * self.ppp;
        resample(outline, step, &mut self.work, |k, _| {
            (hash(seed, k as f32) - 0.5) * 2.0 * wobble
        });
    }

    /// A brush's edge: smooth, swelling and thinning a little as the brush loads and runs dry.
    fn brush(&mut self, outline: &[[f32; 2]], seed: f32) {
        let step = 3.0 * self.ppp;
        let amp = 0.9 * self.ppp;
        resample(outline, step, &mut self.work, |_, s| {
            let s = s / (14.0 * amp.max(0.1));
            amp * ((s + seed * 7.0).sin() * 0.6 + (s * 2.3 + seed).sin() * 0.4)
        });
    }

    /// A torn edge: ragged at every scale. `side` +1 tears the core a little outward, -1 the printed
    /// face a little inward of it, with its own rag, so the white shows unevenly between.
    fn tear(&mut self, outline: &[[f32; 2]], seed: f32, side: f32) {
        let step = 1.6 * self.ppp;
        let amp = 2.2 * self.ppp;
        let ppp = self.ppp.max(0.1);
        resample(outline, step, &mut self.work, |k, s| {
            let a = s / (9.0 * ppp);
            let wide = (vnoise1(a * 0.35 + seed * 13.0) - 0.5) * 2.2;
            let fine = (hash(seed + 1.7, k as f32) - 0.5) * 0.9;
            let lip = if side > 0.0 {
                1.0
            } else {
                -0.5 - 1.3 * vnoise1(a * 0.8 + seed * 5.0)
            };
            amp * (wide + fine + lip)
        });
    }

    fn lay(&mut self, pts: &[[f32; 2]], origin: [f32; 2], turn: f32, look: Look) {
        if pts.len() < 3 || self.verts.len() + pts.len() > MAX_VERTS {
            return;
        }
        // a shape worked out from a number that wasn't one is left off, not drawn wild
        if pts.iter().any(|p| !(p[0].is_finite() && p[1].is_finite())) {
            return;
        }
        let base = self.verts.len() as u32;
        let (s, c) = turn.sin_cos();
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                col: look.col,
                look: [look.kind as u32 as f32, look.seed, look.p[0], look.p[1]],
            });
        }
        triangulate(pts, base, &mut self.idx);
    }

    /// Sets the colour of the corners laid since `from` by their height: a gouache sky brushed from one
    /// colour at `y0` into another at `y1`.
    pub fn blend_down(&mut self, from: usize, y0: f32, a: [f32; 4], y1: f32, b: [f32; 4]) {
        for v in self.verts.iter_mut().skip(from) {
            let t = ((v.pos[1] - y0) / (y1 - y0)).clamp(0.0, 1.0);
            let t = t * t * (3.0 - 2.0 * t);
            for (k, c) in v.col.iter_mut().enumerate() {
                *c = a[k] + (b[k] - a[k]) * t;
            }
        }
    }
}

/// A smooth noise of one variable, 0..1.
fn vnoise1(x: f32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let s = f * f * (3.0 - 2.0 * f);
    hash(i, 0.5) + (hash(i + 1.0, 0.5) - hash(i, 0.5)) * s
}

/// Walks `outline` in steps of about `step` pixels, pushing each point off the line by `off(k, s)` (k
/// the point's number, s the distance walked).
fn resample(
    outline: &[[f32; 2]],
    step: f32,
    out: &mut Vec<[f32; 2]>,
    off: impl Fn(usize, f32) -> f32,
) {
    out.clear();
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
    let step = step.max(perim / MAX_CORNERS as f32);
    // outward is to the left of travel for a clockwise outline on a y-down screen; flip for the other
    let sign = if area(outline) > 0.0 { -1.0 } else { 1.0 };
    let mut k = 0usize;
    let mut walked = 0.0;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        if len < 1e-3 {
            continue;
        }
        let (ux, uy) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
        let cuts = (len / step).ceil().max(1.0) as usize;
        for c in 0..cuts {
            if out.len() >= MAX_CORNERS {
                return;
            }
            let s = len * c as f32 / cuts as f32;
            let j = off(k, walked + s) * sign;
            k += 1;
            out.push([a[0] + ux * s + uy * j, a[1] + uy * s - ux * j]);
        }
        walked += len;
    }
}

fn centroid(p: &[[f32; 2]]) -> [f32; 2] {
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

/// Ear clipping: the triangles of a simple polygon. One that defeats it (a self-crossing outline) is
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

/// An ellipse's outline: `n` corners round `c` with radii `r`, turned by `a0`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, a0: f32) -> Vec<[f32; 2]> {
    let (s, co) = a0.sin_cos();
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (x, y) = (r[0] * a.cos(), r[1] * a.sin());
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect()
}

/// A quadrilateral strip along a line from `a` to `b`, `wa` wide at `a` and `wb` at `b`.
pub fn bar(a: [f32; 2], b: [f32; 2], wa: f32, wb: f32) -> [[f32; 2]; 4] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy).max(1e-4);
    let (nx, ny) = (-dy / l * 0.5, dx / l * 0.5);
    [
        [a[0] + nx * wa, a[1] + ny * wa],
        [b[0] + nx * wb, b[1] + ny * wb],
        [b[0] - nx * wb, b[1] - ny * wb],
        [a[0] - nx * wa, a[1] - ny * wa],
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
    fn a_torn_piece_shows_its_core_and_tears_the_same_way_twice() {
        let o = ellipse([200.0, 200.0], [120.0, 60.0], 32, 0.3);
        let look = Look::of(Kind::Magazine, [0.4, 0.6, 0.3, 1.0], 2.0, [0.0, 1.0]);
        let mut a = Stand::new(3.0);
        let mut b = Stand::new(3.0);
        a.piece(&o, Edge::Torn, [0.0, 0.0], 0.0, look);
        b.piece(&o, Edge::Torn, [0.0, 0.0], 0.0, look);
        assert!(a
            .verts
            .iter()
            .any(|v| v.look[0] == Kind::Core as u32 as f32));
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
