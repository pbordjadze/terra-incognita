//! The paper and the scissors. Every figure in the toy is a piece of coloured paper cut once, here, into
//! an atlas, and never redrawn: a stop-motion animator at Shanghai moved the same cut piece a little each
//! frame, so its edge is the same edge in every frame (no boil, as a drawing has). A piece's outline is
//! cut the way scissors cut a curve, in short straight snips with a slight wobble of the hand
//! (`snip`); folk paper-cut's two motifs, the sawtooth (锯齿纹) and the crescent (月牙纹), are cut along
//! edges and out of bodies as holes, so the paper behind shows through (镂空). Only the leaves are cut
//! again while the toy runs: an ant's bite takes a real piece out of the leaf's paper, and that same
//! paper becomes the piece it carries (`Atlas::bite`).
//!
//! The atlas's channels: R the paper (coverage, with its holes), G the same blurred (the shadow a lamp
//! throws of it), B the paper's fibre (its own grain, fixed to the piece), A unused (1).

/// The atlas's side, pixels.
pub const SIDE: usize = 2048;
/// Pixels a point the pieces are cut at (a phone's 3x: the paper is as fine as the screen).
pub const PX: f32 = 3.0;
/// The packer's column width, pixels.
const COL: usize = 8;
/// The blur of the shadow channel, pixels.
const SHADOW_R: usize = 4;

/// A place in the atlas: its corner and size, pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tile {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Tile {
    /// Its rectangle in the atlas's [0, 1] coordinates.
    pub fn uv(&self) -> [f32; 4] {
        let s = SIDE as f32;
        [
            self.x as f32 / s,
            self.y as f32 / s,
            self.w as f32 / s,
            self.h as f32 / s,
        ]
    }
}

/// A small deterministic random stream (the hand's wobble, the fibre).
#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    /// Uniform in [0, 1).
    pub fn f(&mut self) -> f32 {
        (self.bits() & 0xff_ffff) as f32 / 16_777_216.0
    }
    /// Uniform in [a, b).
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// An integer hash to [0, 1) (the fibre's noise).
pub fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as u32).wrapping_mul(0xd816_3841))
        .wrapping_add(s.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65536.0
}

/// A closed smooth curve through `pts` (Catmull-Rom), sampled `per` points a span.
pub fn smooth(pts: &[[f32; 2]], per: usize) -> Vec<[f32; 2]> {
    let n = pts.len();
    let mut out = Vec::with_capacity(n * per);
    for i in 0..n {
        let p0 = pts[(i + n - 1) % n];
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        let p3 = pts[(i + 2) % n];
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    out
}

/// A closed outline cut with scissors: walked in snips about `len` long, each corner nudged by the hand
/// (up to `wobble`), so a curve shows as a run of short straight cuts. Corners of the input sharper than
/// about 60 degrees are kept where they are (a scissor turns there).
pub fn snip(outline: &[[f32; 2]], len: f32, wobble: f32, rng: &mut Rng) -> Vec<[f32; 2]> {
    let n = outline.len();
    if n < 3 {
        return outline.to_vec();
    }
    let mut out = Vec::with_capacity(n);
    let mut carry = 0.0;
    for i in 0..n {
        let a = outline[i];
        let b = outline[(i + 1) % n];
        let prev = outline[(i + n - 1) % n];
        let (d0, d1) = ([a[0] - prev[0], a[1] - prev[1]], [b[0] - a[0], b[1] - a[1]]);
        let l0 = d0[0].hypot(d0[1]).max(1e-6);
        let l1 = d1[0].hypot(d1[1]).max(1e-6);
        let turn = (d0[0] * d1[0] + d0[1] * d1[1]) / (l0 * l1);
        if turn < 0.5 {
            out.push(a);
            carry = 0.0;
        }
        let mut s = len - carry;
        while s < l1 {
            let t = s / l1;
            let j = rng.range(-wobble, wobble);
            out.push([
                a[0] + d1[0] * t - d1[1] / l1 * j,
                a[1] + d1[1] * t + d1[0] / l1 * j,
            ]);
            s += len * rng.range(0.7, 1.3);
        }
        carry = l1 - (s - len);
    }
    out
}

/// Sawtooth teeth (锯齿纹) cut into an outline's points `from..to` (indices, wrapping): every other point
/// pushed in by `depth` along the inward normal.
pub fn sawtooth(outline: &mut [[f32; 2]], from: usize, to: usize, depth: f32) {
    let n = outline.len();
    if n < 3 {
        return;
    }
    let src = outline.to_vec();
    let mut i = from % n;
    let mut k = 0;
    while i != to % n {
        if k % 2 == 1 {
            let a = src[(i + n - 1) % n];
            let b = src[(i + 1) % n];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-6);
            // the outlines run clockwise on screen (y down): inward is to the right of the way
            outline[i] = [src[i][0] - dy / l * depth, src[i][1] + dx / l * depth];
        }
        i = (i + 1) % n;
        k += 1;
    }
}

/// A crescent moon (月牙纹): the disc at `c` of radius `r` less the disc pushed `bite` along `angle`.
pub fn crescent(c: [f32; 2], r: f32, bite: f32, angle: f32) -> [Vec<[f32; 2]>; 2] {
    let ring = |c: [f32; 2], r: f32| {
        let n = 20;
        (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            })
            .collect::<Vec<_>>()
    };
    let (s, co) = angle.sin_cos();
    [
        ring(c, r),
        ring([c[0] + co * bite, c[1] + s * bite], r * 0.92),
    ]
}

/// A disc as a polygon (a punched hole, a pin).
pub fn disc(c: [f32; 2], r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

/// A piece being cut: its coverage, pixels, before it goes into the atlas.
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pub cov: Vec<f32>,
    /// One shape's coverage, reused.
    scratch: Vec<f32>,
}

/// Sub-rows a pixel, for coverage.
const SUB: usize = 5;

impl Sheet {
    pub fn new(w: usize, h: usize) -> Sheet {
        Sheet {
            w,
            h,
            cov: vec![0.0; w * h],
            scratch: Vec::new(),
        }
    }

    /// The coverage of the polygon `poly` (pixels, even-odd), into `out` (same size as the sheet).
    /// Only the rows the polygon spans are written; they are returned (the rest are left as they were).
    fn coverage(&self, poly: &[[f32; 2]], out: &mut [f32]) -> (usize, usize) {
        let n = poly.len();
        if n < 3 {
            return (0, 0);
        }
        let (ymin, ymax) = poly
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        let y0 = (ymin.floor().max(0.0)) as usize;
        let y1 = (ymax.ceil().clamp(0.0, self.h as f32)) as usize;
        if y1 <= y0 {
            return (0, 0);
        }
        out[y0 * self.w..y1 * self.w].fill(0.0);
        let mut xs: Vec<f32> = Vec::with_capacity(16);
        for py in y0..y1 {
            for sub in 0..SUB {
                let y = py as f32 + (sub as f32 + 0.5) / SUB as f32;
                xs.clear();
                for i in 0..n {
                    let a = poly[i];
                    let b = poly[(i + 1) % n];
                    if (a[1] <= y) != (b[1] <= y) {
                        xs.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                    }
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                for pair in xs.as_chunks::<2>().0 {
                    self.span(&mut out[py * self.w..(py + 1) * self.w], pair[0], pair[1]);
                }
            }
        }
        (y0, y1)
    }

    /// Adds one sub-row's span `[a, b)` to a row, with the fractional ends.
    fn span(&self, row: &mut [f32], a: f32, b: f32) {
        let w = self.w as f32;
        let (a, b) = (a.clamp(0.0, w), b.clamp(0.0, w));
        if b <= a {
            return;
        }
        let k = 1.0 / SUB as f32;
        let (ia, ib) = (a.floor() as usize, b.floor() as usize);
        if ia == ib {
            if ia < row.len() {
                row[ia] += (b - a) * k;
            }
            return;
        }
        row[ia] += (ia as f32 + 1.0 - a) * k;
        for x in ia + 1..ib.min(row.len()) {
            row[x] += k;
        }
        if ib < row.len() {
            row[ib] += (b - ib as f32) * k;
        }
    }

    /// Lays paper over the polygon (a union).
    pub fn add(&mut self, poly: &[[f32; 2]]) {
        let mut c = std::mem::take(&mut self.scratch);
        c.resize(self.w * self.h, 0.0);
        let (a, b) = self.coverage(poly, &mut c);
        let r = a * self.w..b * self.w;
        for (m, c) in self.cov[r.clone()].iter_mut().zip(&c[r]) {
            *m = m.max(c.min(1.0));
        }
        self.scratch = c;
    }

    /// Cuts the polygon out (a hole).
    pub fn cut(&mut self, poly: &[[f32; 2]]) {
        let mut c = std::mem::take(&mut self.scratch);
        c.resize(self.w * self.h, 0.0);
        let (a, b) = self.coverage(poly, &mut c);
        let r = a * self.w..b * self.w;
        for (m, c) in self.cov[r.clone()].iter_mut().zip(&c[r]) {
            *m *= 1.0 - c.min(1.0);
        }
        self.scratch = c;
    }

    /// Cuts a crescent out (the first ring less the second).
    pub fn cut_crescent(&mut self, moon: &[Vec<[f32; 2]>; 2]) {
        let mut a = vec![0.0; self.w * self.h];
        let mut b = vec![0.0; self.w * self.h];
        let (y0, y1) = self.coverage(&moon[0], &mut a);
        self.coverage(&moon[1], &mut b);
        for i in y0 * self.w..y1 * self.w {
            let c = (a[i].min(1.0) * (1.0 - b[i].min(1.0))).clamp(0.0, 1.0);
            self.cov[i] *= 1.0 - c;
        }
    }
}

/// The atlas on the CPU (kept, for the leaves' bites) and its packer.
pub struct Atlas {
    pub rgba: Vec<u8>,
    /// The skyline: each column's lowest free row.
    sky: Vec<u32>,
    /// Rectangles changed since the GPU last took them.
    pub dirty: Vec<Tile>,
}

impl Default for Atlas {
    fn default() -> Self {
        Self::new()
    }
}

impl Atlas {
    pub fn new() -> Atlas {
        Atlas {
            rgba: vec![0; SIDE * SIDE * 4],
            sky: vec![0; SIDE / COL],
            dirty: Vec::new(),
        }
    }

    /// A free place `w` x `h` (with a margin), lowest first along a skyline of 8-pixel columns; when the
    /// atlas is full, an empty tile (the piece is left off, never a crash).
    pub fn alloc(&mut self, w: u32, h: u32) -> Tile {
        let (w, h) = (w.min(SIDE as u32 - 2), h.min(SIDE as u32 - 2));
        let cols = (w as usize + 2).div_ceil(COL);
        let mut best: Option<(usize, u32)> = None;
        for x in 0..=self.sky.len().saturating_sub(cols) {
            let y = self.sky[x..x + cols].iter().copied().max().unwrap_or(0);
            if best.is_none_or(|(_, b)| y < b) {
                best = Some((x, y));
            }
        }
        let Some((x, y)) = best.filter(|&(_, y)| y + h + 2 <= SIDE as u32) else {
            return Tile::default();
        };
        for c in &mut self.sky[x..x + cols] {
            *c = y + h + 2;
        }
        Tile {
            x: (x * COL) as u32 + 1,
            y: y + 1,
            w,
            h,
        }
    }

    /// The atlas's height in use (pixels).
    pub fn used(&self) -> u32 {
        self.sky.iter().copied().max().unwrap_or(0)
    }

    /// Lays a cut sheet into `tile`: its paper, its shadow and its fibre (`grain` seeds the fibre, so a
    /// piece keeps the same fibre wherever it is).
    pub fn put(&mut self, tile: Tile, sheet: &Sheet, grain: u32) {
        let (w, h) = (tile.w as usize, tile.h as usize);
        let blur = blurred(&sheet.cov, sheet.w, sheet.h, SHADOW_R);
        for y in 0..h.min(sheet.h) {
            for x in 0..w.min(sheet.w) {
                let i = y * sheet.w + x;
                let o = ((tile.y as usize + y) * SIDE + tile.x as usize + x) * 4;
                self.rgba[o] = (sheet.cov[i].clamp(0.0, 1.0) * 255.0) as u8;
                self.rgba[o + 1] = (blur[i].clamp(0.0, 1.0) * 255.0) as u8;
                self.rgba[o + 2] = (fibre(x as i32, y as i32, grain) * 255.0) as u8;
                self.rgba[o + 3] = 255;
            }
        }
        self.dirty.push(tile);
    }

    /// Lays only the part `[x0, y0, x1)`-`y1` (pixels in the tile) of a sheet cut again into its tile:
    /// what a bite changed, so the rest is neither blurred again nor sent to the GPU.
    pub fn put_part(&mut self, tile: Tile, sheet: &Sheet, grain: u32, part: [i32; 4]) {
        let m = (3 * SHADOW_R + 2) as i32;
        let (w, h) = (
            sheet.w.min(tile.w as usize) as i32,
            sheet.h.min(tile.h as usize) as i32,
        );
        let [x0, y0, x1, y1] = [
            part[0].max(0),
            part[1].max(0),
            part[2].min(w),
            part[3].min(h),
        ];
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        // the blur's source: the part and a margin round it
        let [bx0, by0, bx1, by1] = [
            (x0 - m).max(0),
            (y0 - m).max(0),
            (x1 + m).min(w),
            (y1 + m).min(h),
        ];
        let (bw, bh) = ((bx1 - bx0) as usize, (by1 - by0) as usize);
        let mut src = vec![0.0; bw * bh];
        for y in 0..bh {
            let row = (by0 as usize + y) * sheet.w + bx0 as usize;
            src[y * bw..(y + 1) * bw].copy_from_slice(&sheet.cov[row..row + bw]);
        }
        let blur = blurred(&src, bw, bh, SHADOW_R);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y as usize * sheet.w + x as usize;
                let b = (y - by0) as usize * bw + (x - bx0) as usize;
                let o = ((tile.y as usize + y as usize) * SIDE + tile.x as usize + x as usize) * 4;
                self.rgba[o] = (sheet.cov[i].clamp(0.0, 1.0) * 255.0) as u8;
                self.rgba[o + 1] = (blur[b].clamp(0.0, 1.0) * 255.0) as u8;
                self.rgba[o + 2] = (fibre(x, y, grain) * 255.0) as u8;
                self.rgba[o + 3] = 255;
            }
        }
        self.dirty.push(Tile {
            x: tile.x + x0 as u32,
            y: tile.y + y0 as u32,
            w: (x1 - x0) as u32,
            h: (y1 - y0) as u32,
        });
    }

    /// The paper of `tile` as a sheet (to cut it again).
    pub fn take(&self, tile: Tile) -> Sheet {
        let mut s = Sheet::new(tile.w as usize, tile.h as usize);
        for y in 0..s.h {
            for x in 0..s.w {
                let o = ((tile.y as usize + y) * SIDE + tile.x as usize + x) * 4;
                s.cov[y * s.w + x] = self.rgba[o] as f32 / 255.0;
            }
        }
        s
    }

    /// One pixel's paper (0..1), outside the tile 0.
    pub fn paper(&self, tile: Tile, x: i32, y: i32) -> f32 {
        if x < 0 || y < 0 || x >= tile.w as i32 || y >= tile.h as i32 {
            return 0.0;
        }
        let o = ((tile.y as usize + y as usize) * SIDE + tile.x as usize + x as usize) * 4;
        self.rgba[o] as f32 / 255.0
    }
}

/// The fibre of a paper at a pixel: long soft streaks across, a finer tooth, and now and then a fleck.
pub fn fibre(x: i32, y: i32, grain: u32) -> f32 {
    let streak = hash(x / 9, y / 2, grain) * 0.5 + hash(x / 5, y, grain ^ 0x51) * 0.3;
    let tooth = hash(x, y, grain ^ 0xa3) * 0.2;
    let fleck = if hash(x / 2, y / 2, grain ^ 0x77) > 0.996 {
        -0.5
    } else {
        0.0
    };
    (0.35 + streak + tooth + fleck).clamp(0.0, 1.0)
}

/// A box blur three times over (nearly a gaussian), radius `r`.
pub fn blurred(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut a = src.to_vec();
    let mut b = vec![0.0; a.len()];
    for _ in 0..3 {
        box_pass(&a, &mut b, w, h, r, true);
        box_pass(&b, &mut a, w, h, r, false);
    }
    a
}

fn box_pass(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: usize, across: bool) {
    let (n, lines) = if across { (w, h) } else { (h, w) };
    let at = |line: usize, i: usize| if across { line * w + i } else { i * w + line };
    let k = 1.0 / (2 * r + 1) as f32;
    for line in 0..lines {
        let mut sum = 0.0;
        for i in 0..=r.min(n.saturating_sub(1)) {
            sum += src[at(line, i)];
        }
        for i in 0..n {
            dst[at(line, i)] = sum * k;
            if i + r + 1 < n {
                sum += src[at(line, i + r + 1)];
            }
            if i >= r {
                sum -= src[at(line, i - r)];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_covers_its_pixels_and_a_hole_uncovers_them() {
        let mut s = Sheet::new(20, 20);
        s.add(&[[2.0, 2.0], [18.0, 2.0], [18.0, 18.0], [2.0, 18.0]]);
        assert!((s.cov[10 * 20 + 10] - 1.0).abs() < 1e-3);
        assert!(s.cov[20 + 1] < 1e-3);
        s.cut(&disc([10.0, 10.0], 4.0, 24));
        assert!(s.cov[10 * 20 + 10] < 1e-3);
        assert!(s.cov[3 * 20 + 3] > 0.99);
    }

    #[test]
    fn snipped_curves_keep_their_size() {
        let mut rng = Rng(7);
        let c = smooth(&disc([50.0, 50.0], 30.0, 8), 8);
        let s = snip(&c, 5.0, 0.3, &mut rng);
        assert!(s.len() > 20);
        for p in s {
            let r = (p[0] - 50.0).hypot(p[1] - 50.0);
            assert!((r - 30.0).abs() < 3.0, "{r}");
        }
    }

    #[test]
    fn the_packer_never_overlaps() {
        let mut a = Atlas::new();
        let t: Vec<Tile> = (0..40).map(|i| a.alloc(100 + i * 7, 60 + i * 3)).collect();
        for (i, p) in t.iter().enumerate() {
            for q in &t[i + 1..] {
                let apart =
                    p.x + p.w <= q.x || q.x + q.w <= p.x || p.y + p.h <= q.y || q.y + q.h <= p.y;
                assert!(apart);
            }
        }
    }
}
