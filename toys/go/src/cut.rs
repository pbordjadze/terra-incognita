//! Kirigami on the stand, as Murata's figures were made: drawn in pen and brush on paper, cut out with
//! scissors, laid over a painted ground and moved a little between exposures (`SOURCES.md`). So every
//! piece here is an outline cut in short straight snips (never a true curve), the same edge every
//! exposure; it carries what was drawn on its sheet before it was cut (the board's grain, the shell's
//! stripes, a sleeve's pattern) so the drawing moves with it; and a piece lifted off the ground (a stone
//! held, a hand) throws a soft shadow from the stand's lamps, more the higher it is.
//!
//! This file makes the pieces' triangles; `paper.wgsl` shades them.

/// One corner of a piece, as the paper shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the stand, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its drawing moves with it).
    pub sheet: [f32; 2],
    /// The paper's grey (0 black, 1 white card), what was drawn on it, how strongly, the sheet's seed.
    pub look: [f32; 4],
    /// Alpha (a shadow is a dark piece, part opaque), and the piece's size (px) for the drawing's scale.
    pub alpha: [f32; 2],
}

/// What was drawn on a sheet before it was cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    None = 0,
    /// Kaya's straight grain, in fine brush lines along the sheet.
    Grain = 1,
    /// A turned bowl's rings, round the sheet's origin.
    Rings = 2,
    /// Tatami: rows of rush in pen, bound in bands.
    Tatami = 3,
    /// Slate: matte, a brushed crescent of light at one side.
    Slate = 4,
    /// Shell: white with the clam's fine stripes across.
    Shell = 5,
    /// Pen hatching (a shadowed sleeve, the inside of a lid).
    Hatch = 6,
    /// A kimono's woven pattern (kasuri crosses).
    Kasuri = 7,
    /// The grid's ink: solid, a little uneven, as lacquer laid with a blade.
    Solid = 8,
    /// Smoke: a wash, fading to its edge.
    Wash = 9,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub tone: f32,
    pub ink: Ink,
    pub inked: f32,
    pub seed: f32,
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

/// A tiny deterministic noise: the same piece, the same cut.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The most corners in one exposure: nothing can grow the stand past this.
pub const MAX_VERTS: usize = 90_000;
pub const MAX_IDX: usize = 3 * MAX_VERTS;
const MAX_CORNERS: usize = 96;

/// The pieces of one exposure, lowest first.
pub struct Stand {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point: snips and shadows scale with the screen.
    pub ppp: f32,
    work: Vec<[f32; 2]>,
    moved: Vec<[f32; 2]>,
    /// The ground and everything that stays put, kept laid, and what it was laid for.
    base: (Vec<Vert>, Vec<u32>),
    key: Option<u64>,
}

impl Stand {
    pub fn new(ppp: f32) -> Stand {
        Stand {
            verts: Vec::with_capacity(MAX_VERTS),
            idx: Vec::with_capacity(MAX_IDX),
            ppp,
            work: Vec::with_capacity(MAX_CORNERS),
            moved: Vec::with_capacity(MAX_CORNERS),
            base: (
                Vec::with_capacity(MAX_VERTS / 2),
                Vec::with_capacity(MAX_IDX / 2),
            ),
            key: None,
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    /// Starts an exposure with what stays put: laid by `lay` only when `key` changes, else copied.
    pub fn still(&mut self, key: u64, lay: impl FnOnce(&mut Stand)) {
        self.clear();
        if self.key == Some(key) {
            self.verts.extend_from_slice(&self.base.0);
            self.idx.extend_from_slice(&self.base.1);
            return;
        }
        lay(self);
        self.base.0.clear();
        self.base.0.extend_from_slice(&self.verts);
        self.base.1.clear();
        self.base.1.extend_from_slice(&self.idx);
        self.key = Some(key);
    }

    /// Forgets what stays put (the screen or the board changed).
    pub fn unkeep(&mut self) {
        self.key = None;
    }

    /// A piece cut along `outline` (pixels), its sheet's origin at `origin` turned by `turn`, with its
    /// shadow `lift` (pixels) down and to the right if `lift > 0`. `convex` outlines are filled as fans.
    pub fn piece(
        &mut self,
        outline: &[[f32; 2]],
        origin: [f32; 2],
        turn: f32,
        look: Look,
        lift: f32,
    ) {
        self.cut(outline, look.seed);
        let n = self.work.len();
        if n < 3 || self.verts.len() + 2 * n > MAX_VERTS || self.idx.len() + 6 * n > MAX_IDX {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        if lift > 0.0 {
            let off = [lift * 0.7, lift];
            let mut moved = std::mem::take(&mut self.moved);
            moved.clear();
            moved.extend(pts.iter().map(|p| [p[0] + off[0], p[1] + off[1]]));
            let a = (0.3 - lift / (60.0 * self.ppp)).clamp(0.12, 0.3);
            self.lay(&moved, origin, turn, Look::plain(0.0, look.seed), a);
            self.moved = moved;
        }
        self.lay(&pts, origin, turn, look, 1.0);
        self.work = pts;
    }

    /// A round piece (a stone, a bowl) cut round `c` with radii `r`: fanned from its middle, which every
    /// snip can see, so no clipping is needed however the scissors wandered.
    pub fn disc(&mut self, c: [f32; 2], r: [f32; 2], turn: f32, look: Look, lift: f32) {
        let n = ((r[0].max(r[1]) / self.ppp * 0.9) as usize).clamp(12, MAX_CORNERS / 2);
        let mut ring = std::mem::take(&mut self.moved);
        ellipse(c, r, n, look.seed, &mut ring);
        self.cut(&ring, look.seed);
        self.moved = ring;
        let m = self.work.len();
        if m < 3 || self.verts.len() + 2 * (m + 1) > MAX_VERTS || self.idx.len() + 6 * m > MAX_IDX {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        let span = 2.0 * r[0].max(r[1]);
        let (s, co) = turn.sin_cos();
        let fan = |stand: &mut Stand, off: [f32; 2], look: Look, alpha: f32| {
            let base = stand.verts.len() as u32;
            let vert = |p: [f32; 2]| {
                let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
                Vert {
                    pos: [p[0] + off[0], p[1] + off[1]],
                    sheet: [co * dx + s * dy, -s * dx + co * dy],
                    look: [look.tone, look.ink as u32 as f32, look.inked, look.seed],
                    alpha: [alpha, span],
                }
            };
            stand.verts.push(vert(c));
            for p in &pts {
                stand.verts.push(vert(*p));
            }
            for k in 0..m as u32 {
                stand
                    .idx
                    .extend([base, base + 1 + k, base + 1 + (k + 1) % m as u32]);
            }
        };
        if lift > 0.0 {
            let a = (0.32 - lift / (60.0 * self.ppp)).clamp(0.12, 0.32);
            fan(self, [lift * 0.7, lift], Look::plain(0.0, look.seed), a);
        }
        fan(self, [0.0, 0.0], look, 1.0);
        self.work = pts;
    }

    /// A piece laid flat with no shadow, part transparent (a wash, a mark drawn on what is under it).
    pub fn flat(&mut self, outline: &[[f32; 2]], origin: [f32; 2], look: Look, alpha: f32) {
        self.cut(outline, look.seed);
        let n = self.work.len();
        if n < 3 || self.verts.len() + n > MAX_VERTS || self.idx.len() + 3 * n > MAX_IDX {
            return;
        }
        let pts = std::mem::take(&mut self.work);
        self.lay(&pts, origin, 0.0, look, alpha);
        self.work = pts;
    }

    /// A strip from `a` to `b`, `w` wide, laid flat: a line of the grid, an incense stick.
    pub fn strip(&mut self, a: [f32; 2], b: [f32; 2], w: f32, look: Look, alpha: f32) {
        let o = bar(a, b, w);
        if self.verts.len() + 4 > MAX_VERTS || self.idx.len() + 6 > MAX_IDX {
            return;
        }
        let base = self.verts.len() as u32;
        for p in o {
            self.verts.push(Vert {
                pos: p,
                sheet: [p[0] - a[0], p[1] - a[1]],
                look: [look.tone, look.ink as u32 as f32, look.inked, look.seed],
                alpha: [alpha, w],
            });
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// The outline as the scissors cut it: snips a few points long, each corner a little off the line as a
    /// hand cuts, the same for the same seed.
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
        // each side takes at least one snip, so the snips past those are what the corners have to spare
        let spare = MAX_CORNERS.saturating_sub(n).max(1) as f32;
        let step = (3.2 * self.ppp).max(perim / spare);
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
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in pts {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
        for p in pts {
            let (dx, dy) = (p[0] - origin[0], p[1] - origin[1]);
            self.verts.push(Vert {
                pos: *p,
                sheet: [c * dx + s * dy, -s * dx + c * dy],
                look: [look.tone, look.ink as u32 as f32, look.inked, look.seed],
                alpha: [alpha, span],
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

/// The triangles of a simple polygon: a fan when it is convex, else ear clipping (finished as a fan if
/// it defeats it, a sliver at worst).
pub fn triangulate(p: &[[f32; 2]], base: u32, out: &mut Vec<u32>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    let ccw = area(p) > 0.0;
    let convex = (0..n).all(|i| {
        let c = cross(p[i], p[(i + 1) % n], p[(i + 2) % n]);
        if ccw {
            c >= -1e-3
        } else {
            c <= 1e-3
        }
    });
    if convex {
        for k in 1..n - 1 {
            out.extend([base, base + k as u32, base + k as u32 + 1]);
        }
        return;
    }
    let mut ring: [u16; MAX_CORNERS] = [0; MAX_CORNERS];
    let mut m = n.min(MAX_CORNERS);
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

/// An ellipse's outline: `n` corners round `c` with radii `r`, from angle `a0`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, a0: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    for i in 0..n {
        let a = a0 + std::f32::consts::TAU * i as f32 / n as f32;
        out.push([c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]);
    }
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
        ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0, &mut o);
        a.piece(&o, [0.0, 0.0], 0.0, Look::plain(0.5, 3.0), 2.0);
        b.piece(&o, [0.0, 0.0], 0.0, Look::plain(0.5, 3.0), 2.0);
        assert_eq!(a.verts.len(), b.verts.len());
        assert!(a.verts.iter().zip(&b.verts).all(|(x, y)| x.pos == y.pos));
    }
}
