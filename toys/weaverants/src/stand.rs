//! The stand under the camera: a blackboard, cut paper laid on it and moved a frame at a time, and chalk
//! drawn on it, as Harry Julius worked for the Australasian Gazette's *Cartoons of the Moment* (Sydney,
//! 1915–16): a lightning sketch in chalk on a board, and figures cut from paper. Every piece is an outline
//! cut with scissors (a run of short straight cuts, the same piece keeping the same edge from frame to frame)
//! and lies a hair above the board, throwing a small shadow; a chalk line is a stroke of a real stick of
//! chalk, broken where the board's grain skips it.
//!
//! This file makes the triangles: `paper.wgsl` shades them, and `dye.rs` the colourist's wash laid over the
//! print afterwards.

/// One corner, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    pub pos: [f32; 2],
    /// Where on the piece's own sheet (its ink moves with it), or along a chalk stroke.
    pub sheet: [f32; 2],
    /// The sheet's grey, its kind, a size, its seed.
    pub look: [f32; 4],
    /// Alpha, and a second number by kind.
    pub alpha: [f32; 2],
}

/// What a corner is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Paper = 0,
    /// A leaf: veins inked about its midrib (sheet x along it, y across; size its length).
    Leaf = 1,
    Board = 2,
    /// Chalk: sheet x along the stroke (px), y across (-1..1); size its width.
    Chalk = 3,
    Shadow = 4,
    /// The larvae's silk, drawn as fine chalk.
    Silk = 5,
    /// Ink on card (a tag's number).
    Ink = 6,
}

/// The most corners an outline is cut with, and in one exposure (a storm can't grow the stand past this).
const MAX_CORNERS: usize = 240;
pub const MAX_VERTS: usize = 90_000;

pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    pub ppp: f32,
    pub shadow: [f32; 2],
    /// How unsteady the scissors are (px): a figure's card is cut rougher than a leaf's long edge.
    pub rough: f32,
    work: Vec<[f32; 2]>,
    tri: Vec<usize>,
}

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(32_768),
            idx: Vec::with_capacity(80_000),
            ppp,
            shadow: [1.4 * ppp, 2.0 * ppp],
            rough: 0.5 * ppp,
            work: Vec::with_capacity(MAX_CORNERS),
            tri: Vec::with_capacity(MAX_CORNERS),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    fn room(&self, n: usize) -> bool {
        self.verts.len() + n <= MAX_VERTS
    }

    /// The board itself, the whole frame.
    pub fn board(&mut self, size: [f32; 2], seed: f32) {
        let q = [
            [0.0, 0.0],
            [size[0], 0.0],
            [size[0], size[1]],
            [0.0, size[1]],
        ];
        let base = self.verts.len() as u32;
        for p in q {
            self.verts.push(Vert {
                pos: p,
                sheet: p,
                look: [0.0, Kind::Board as u32 as f32, 0.0, seed],
                alpha: [1.0, 0.0],
            });
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A piece cut along `outline`, with its shadow. `origin` and `turn` set its sheet's own coordinates.
    pub fn piece(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: [f32; 4]) {
        self.cut(outline, look[3]);
        if self.work.len() < 3 || !self.room(2 * self.work.len()) {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let off = self.shadow;
        let base = self.verts.len() as u32;
        for p in &pts {
            self.verts.push(Vert {
                pos: [p[0] + off[0], p[1] + off[1]],
                sheet: [0.0, 0.0],
                look: [0.0, Kind::Shadow as u32 as f32, 0.0, 0.0],
                alpha: [0.5, 0.0],
            });
        }
        self.triangulate(&pts, base);
        self.lay(&pts, origin, turn, look);
        self.work = pts;
    }

    /// A piece with no shadow (lying flat on another).
    pub fn flat(&mut self, outline: &[[f32; 2]], origin: [f32; 2], turn: f32, look: [f32; 4]) {
        self.cut(outline, look[3]);
        if self.work.len() < 3 || !self.room(self.work.len()) {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, turn, look);
        self.work = pts;
    }

    fn lay(&mut self, pts: &[[f32; 2]], origin: [f32; 2], turn: f32, look: [f32; 4]) {
        let base = self.verts.len() as u32;
        let (s, c) = turn.sin_cos();
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                look,
                alpha: [1.0, 0.0],
            });
        }
        self.triangulate(pts, base);
    }

    /// A stroke of chalk along `line` (px), `w` wide, `alpha` pressed, drawn up to `upto` of its length
    /// (a stroke being drawn). Kind `Chalk` or `Silk`.
    pub fn chalk(
        &mut self,
        line: &[[f32; 2]],
        w: f32,
        alpha: f32,
        seed: f32,
        kind: Kind,
        upto: f32,
    ) {
        if line.len() < 2 || alpha <= 0.0 || upto <= 0.0 || !self.room(2 * line.len()) {
            return;
        }
        let total: f32 = line
            .windows(2)
            .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
            .sum();
        if !total.is_finite() || total < 0.5 {
            return;
        }
        let stop = total * upto.min(1.0);
        let mut along = 0.0;
        let base = self.verts.len() as u32;
        for (n, i) in (0..line.len()).enumerate() {
            let n = n as u32;
            let a = line[i.saturating_sub(1)];
            let b = line[(i + 1).min(line.len() - 1)];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-4);
            let (nx, ny) = (-dy / l * w * 0.5, dx / l * w * 0.5);
            if i > 0 {
                let p = line[i - 1];
                along += (line[i][0] - p[0]).hypot(line[i][1] - p[1]);
            }
            let mut q = line[i];
            if along > stop {
                // the stick is here now: the last corner pulled back to where it has drawn to
                let p = line[i - 1];
                let seg = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-4);
                let k = 1.0 - (along - stop) / seg;
                q = [p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k];
                along = stop;
            }
            let look = [1.0, kind as u32 as f32, w, seed];
            for side in [-1.0f32, 1.0] {
                self.verts.push(Vert {
                    pos: [q[0] + nx * side, q[1] + ny * side],
                    sheet: [along, side],
                    look,
                    alpha: [alpha, total],
                });
            }
            if n > 0 {
                let k = base + 2 * (n - 1);
                self.idx.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
            if along >= stop {
                break;
            }
        }
    }

    /// The outline as the scissors cut it: short straight cuts, each corner nudged off the line as a hand
    /// cuts, the same for the same seed.
    fn cut(&mut self, outline: &[[f32; 2]], seed: f32) {
        self.work.clear();
        let n = outline.len();
        if n < 3 {
            return;
        }
        let perim: f32 = (0..n)
            .map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % n]);
                (b[0] - a[0]).hypot(b[1] - a[1])
            })
            .sum();
        if !perim.is_finite() || perim < 1.0 {
            return;
        }
        let step = (5.0 * self.ppp).max(perim / (MAX_CORNERS.saturating_sub(n).max(8)) as f32);
        let wobble = self.rough;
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
                let mut j = (hash(seed, k as f32) - 0.5) * 2.0 * wobble;
                // now and then the blades bite in: a nick
                if hash(k as f32, seed + 0.5) < 0.05 {
                    j -= 2.2 * wobble;
                }
                k += 1;
                self.work
                    .push([a[0] + ux * s - uy * j, a[1] + uy * s + ux * j]);
            }
        }
    }

    /// The camera's iris closed to radius `r` about `c`: black all round a round hole.
    pub fn iris(&mut self, size: [f32; 2], c: [f32; 2], r: f32) {
        let n = 48u32;
        let far = 2.0 * size[0].hypot(size[1]);
        if !self.room(2 * n as usize + 2) || !r.is_finite() {
            return;
        }
        let r = r.max(0.0);
        let base = self.verts.len() as u32;
        for k in 0..=n {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            let (s, co) = a.sin_cos();
            for rr in [r, far] {
                self.verts.push(Vert {
                    pos: [c[0] + rr * co, c[1] + rr * s],
                    sheet: [0.0, 0.0],
                    look: [0.0, Kind::Shadow as u32 as f32, 0.0, 0.0],
                    alpha: [1.0, 0.0],
                });
            }
        }
        for k in 0..n {
            let i = base + 2 * k;
            self.idx.extend([i, i + 1, i + 3, i, i + 3, i + 2]);
        }
    }

    /// Everything laid since `from` (a vertex count) slid by `d`: the stand's sheet moved under the camera.
    pub fn slide(&mut self, from: usize, d: [f32; 2]) {
        for v in self.verts.iter_mut().skip(from) {
            v.pos[0] += d[0];
            v.pos[1] += d[1];
        }
    }

    fn triangulate(&mut self, p: &[[f32; 2]], base: u32) {
        ear_clip(p, base, &mut self.idx, &mut self.tri);
    }
}

/// Ear clipping (a cut piece has no holes); what defeats it is finished as a fan.
pub fn ear_clip(p: &[[f32; 2]], base: u32, idx: &mut Vec<u32>, tri: &mut Vec<usize>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    tri.clear();
    if area(p) > 0.0 {
        tri.extend(0..n);
    } else {
        tri.extend((0..n).rev());
    }
    let mut guard = 0;
    let mut i = 0;
    while tri.len() > 3 && guard < 8 * n {
        guard += 1;
        let m = tri.len();
        i %= m;
        let (ia, ib, ic) = (tri[(i + m - 1) % m], tri[i], tri[(i + 1) % m]);
        let (a, b, c) = (p[ia], p[ib], p[ic]);
        let ear = cross(a, b, c) > 0.0
            && !tri
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && inside(p[j], a, b, c));
        if ear {
            idx.extend([base + ia as u32, base + ib as u32, base + ic as u32]);
            tri.remove(i);
        } else {
            i += 1;
        }
    }
    for k in 1..tri.len().saturating_sub(1) {
        idx.extend([
            base + tri[0] as u32,
            base + tri[k] as u32,
            base + tri[k + 1] as u32,
        ]);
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

/// An ellipse's outline, `n` corners, turned by `turn`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], turn: f32, n: usize) -> Vec<[f32; 2]> {
    let (s, co) = turn.sin_cos();
    (0..n)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            let (x, y) = (r[0] * a.cos(), r[1] * a.sin());
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        })
        .collect()
}

/// A strip of paper from `a` to `b`, `w` wide at `a` tapering to `w2` at `b`.
pub fn bar(a: [f32; 2], b: [f32; 2], w: f32, w2: f32) -> [[f32; 2]; 4] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy).max(1e-4);
    let (nx, ny) = (-dy / l * 0.5, dx / l * 0.5);
    [
        [a[0] + nx * w, a[1] + ny * w],
        [b[0] + nx * w2, b[1] + ny * w2],
        [b[0] - nx * w2, b[1] - ny * w2],
        [a[0] - nx * w, a[1] - ny * w],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concave_piece_is_covered_once() {
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut s = Stand::new(1.0);
        s.triangulate(&p, 0);
        assert_eq!(s.idx.len(), 9);
    }

    #[test]
    fn chalk_drawn_part_way_stops_short() {
        let mut s = Stand::new(1.0);
        s.chalk(
            &[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]],
            2.0,
            1.0,
            1.0,
            Kind::Chalk,
            0.25,
        );
        let far = s.verts.iter().map(|v| v.pos[0]).fold(0.0, f32::max);
        assert!((far - 5.0).abs() < 1e-3, "{far}");
    }
}
