//! The cels: each figure inked in black outline on the front of a sheet of celluloid and painted flat on
//! the back, as the Iwerks studio's ink and paint girls did. Here a cel is a list of triangles: a shape's
//! paint (filled, no edge of its own) and over it its ink, a line of even weight with round ends, softened
//! by a pixel at its edges as a pen line is in a print (`cel.wgsl`). The painted shape's edge always lies
//! under its ink, as paint on the back of a cel lies under the line on its front.

/// One corner, as the cel shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Pixels.
    pub pos: [f32; 2],
    /// Across a line: the distance from its middle (px), and its half width (0 for paint).
    pub line: [f32; 2],
    /// Premultiplied colour.
    pub col: [f32; 4],
}

pub type Rgb = [f32; 3];

/// The most corners a drawing holds: a pointer storm can't grow it past this.
pub const MAX_VERTS: usize = 60_000;

/// One drawing's cels, laid in order (the first is lowest).
pub struct Cels {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point.
    pub ppp: f32,
    /// The ink's weight, in points.
    pub ink_pt: f32,
}

pub const INK: Rgb = [0.08, 0.06, 0.05];

impl Cels {
    pub fn new(ppp: f32) -> Cels {
        Cels {
            verts: Vec::with_capacity(16_384),
            idx: Vec::with_capacity(40_000),
            ppp,
            ink_pt: 1.6,
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    fn room(&self, n: usize) -> bool {
        self.verts.len() + n <= MAX_VERTS
    }

    fn vert(&mut self, p: [f32; 2], line: [f32; 2], c: Rgb, a: f32) {
        self.verts.push(Vert {
            pos: p,
            line,
            col: [c[0] * a, c[1] * a, c[2] * a, a],
        });
    }

    /// Paint inside an outline (px), a simple polygon either way round.
    pub fn paint(&mut self, outline: &[[f32; 2]], c: Rgb, a: f32) {
        if outline.len() < 3 || !self.room(outline.len()) {
            return;
        }
        let base = self.verts.len() as u32;
        for p in outline {
            self.vert(*p, [0.0, 0.0], c, a);
        }
        triangulate(outline, base, &mut self.idx);
    }

    /// Paint, then ink round it: the usual cel.
    pub fn shape(&mut self, outline: &[[f32; 2]], c: Rgb) {
        self.paint(outline, c, 1.0);
        let w = self.ink_pt;
        self.ink(outline, true, w);
    }

    /// An ink line through `pts` (px), `w` points wide, closed or open, with round joins and ends.
    pub fn ink(&mut self, pts: &[[f32; 2]], closed: bool, w: f32) {
        self.line(pts, closed, w, INK, 1.0);
    }

    /// A line of any colour.
    pub fn line(&mut self, pts: &[[f32; 2]], closed: bool, w: f32, c: Rgb, a: f32) {
        let n = pts.len();
        if n < 2 || !self.room(n * 16) {
            return;
        }
        let hw = 0.5 * w * self.ppp;
        let segs = if closed { n } else { n - 1 };
        for i in 0..segs {
            self.segment(pts[i], pts[(i + 1) % n], hw, c, a);
        }
        // a round cap at every corner covers the joins and the ends
        for (i, p) in pts.iter().enumerate() {
            if closed || i == 0 || i == n - 1 || hw > 1.2 * self.ppp {
                self.dot(*p, hw, c, a);
            }
        }
    }

    fn segment(&mut self, a: [f32; 2], b: [f32; 2], hw: f32, c: Rgb, al: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        if l.is_nan() || l <= 1e-3 {
            return;
        }
        // a pixel more than the line each side, for its soft edge
        let e = hw + 1.0;
        let (nx, ny) = (-dy / l * e, dx / l * e);
        let base = self.verts.len() as u32;
        self.vert([a[0] + nx, a[1] + ny], [e, hw], c, al);
        self.vert([b[0] + nx, b[1] + ny], [e, hw], c, al);
        self.vert([b[0] - nx, b[1] - ny], [-e, hw], c, al);
        self.vert([a[0] - nx, a[1] - ny], [-e, hw], c, al);
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A round dot of radius `r` px (soft edged).
    pub fn dot(&mut self, p: [f32; 2], r: f32, c: Rgb, a: f32) {
        let e = r + 1.0;
        let n = if e < 3.0 { 6 } else { 12 };
        let base = self.verts.len() as u32;
        self.vert(p, [0.0, r], c, a);
        for k in 0..n {
            let t = std::f32::consts::TAU * k as f32 / n as f32;
            // the rim a little out, so the flat sides of the fan still hold the whole disc
            let rr = e / (std::f32::consts::PI / n as f32).cos();
            self.vert([p[0] + rr * t.cos(), p[1] + rr * t.sin()], [rr, r], c, a);
        }
        for k in 0..n as u32 {
            self.idx
                .extend([base, base + 1 + k, base + 1 + (k + 1) % n as u32]);
        }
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

/// Ear clipping: the triangles of a simple polygon. One that defeats it (a squeezed, self-crossing
/// outline) is finished as a fan, which shows at worst as a sliver under its ink.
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

/// An ellipse's outline: `n` corners round `c` with radii `r`, turned by `turn`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, turn: f32) -> Vec<[f32; 2]> {
    let (s, co) = turn.sin_cos();
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (x, y) = (r[0] * a.cos(), r[1] * a.sin());
            [c[0] + co * x - s * y, c[1] + s * x + co * y]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concave_shape_is_covered_once() {
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut idx = Vec::new();
        triangulate(&p, 0, &mut idx);
        assert_eq!(idx.len(), 9);
    }

    #[test]
    fn a_storm_cannot_grow_a_drawing_past_its_cap() {
        let mut c = Cels::new(3.0);
        let o = ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0);
        for _ in 0..10_000 {
            c.shape(&o, [0.5; 3]);
        }
        assert!(c.verts.len() <= MAX_VERTS);
    }
}
