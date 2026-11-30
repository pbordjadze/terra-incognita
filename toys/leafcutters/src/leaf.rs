//! The leaves, and what the ants cut from them. A leaf is a piece of green paper cut with its veins
//! as slits (镂空); an ant at its edge cuts a disc out of it, and the paper inside the disc, its own
//! edge and veins with it, becomes the fragment the ant carries home (`Leaves::bite`). The sapling's
//! leaves are eaten down and, when one is gone, a fresh one is cut and pinned in its place after a
//! while; a leaf dropped by a finger lies on the trail until it has all been carried away.

use crate::cut::{crescent, smooth, Atlas, Rng, Sheet, Tile, PX};
use crate::pattern::Pattern;
use crate::xf::{Piece, Xf};

/// Fragments that can be in the air at once (carried, or lying in the garden).
pub const FRAGMENTS: usize = 84;
/// A bite's radius, points (a media worker's reach as it pivots on its hind legs).
pub const BITE: f32 = 19.0;
/// Paper left (of the whole) below which a leaf is spent: the plant sheds it and grows another.
pub const SPENT: f32 = 0.25;
/// Seconds a fresh leaf takes to unfold to its full size.
const GROW_S: f32 = 5.0;
/// Fragment tiles' side, pixels.
const FRAG_PX: u32 = ((BITE * 2.0 + 2.0) * PX) as u32 + 20;
/// The sapling's leaves.
pub const PLANT: usize = 7;
/// Leaves a finger can have on the trail at once.
pub const DROPPED: usize = 3;

/// A cut fragment: its piece, the way from its grip to its middle (radians, in its tile), its paper (pixels).
#[derive(Clone, Copy, Debug, Default)]
pub struct Fragment {
    pub piece: Piece,
    pub lean: f32,
    pub area: f32,
    /// Which leaf it came from (its green).
    pub from: usize,
}

/// A leaf on the stage.
#[derive(Clone, Debug)]
pub struct Leaf {
    pub piece: Piece,
    /// Where it is pinned (points) and how it hangs.
    pub xf: Xf,
    /// Its paper left, of what it was cut with (0..1).
    pub left: f32,
    pub whole: f32,
    /// On the sapling, or dropped on the trail (its distance along).
    pub on_trail: Option<f32>,
    /// Falling: its height above where it will rest (points), and its sway's phase.
    pub fall: Option<(f32, f32)>,
    /// Gone (eaten), and seconds until a fresh one (the sapling's).
    pub gone: Option<f32>,
    pub green: [f32; 4],
    /// Ants cutting it now.
    pub cutters: u32,
    pub seed: u32,
    /// Grown, 0..1: a fresh leaf unfolds from its bud before the ants may cut it.
    pub grow: f32,
}

/// A place to cut: on the edge (points), the way out of the leaf there, and along the edge.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub leaf: usize,
    pub at: [f32; 2],
    pub out: [f32; 2],
    pub along: [f32; 2],
}

pub struct Leaves {
    pub leaves: Vec<Leaf>,
    pub frags: Vec<Fragment>,
    free: Vec<usize>,
    /// The leaves' tiles, reused when a leaf is cut afresh.
    tiles: Vec<Tile>,
    rng: Rng,
}

/// The greens of the paper (a few sheets, as a cutter would have).
pub const GREENS: [[f32; 4]; 4] = [
    [0.33, 0.58, 0.27, 1.0],
    [0.42, 0.64, 0.25, 1.0],
    [0.27, 0.50, 0.30, 1.0],
    [0.50, 0.66, 0.30, 1.0],
];

/// The leaf's pattern: a broad blade with a drip tip (rainforest leaves shed rain from a long point),
/// the midrib and side veins cut as slits, a crescent at the base. Points, the stalk's end at the pin,
/// the blade along +x.
fn pattern(len: f32, wid: f32) -> Pattern {
    let mut pts = Vec::new();
    let n = 14;
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let x = 3.0 + u * (len - 3.0);
        let w = wid * 0.5 * (u * std::f32::consts::PI).sin().powf(0.75) * (1.0 - 0.25 * u);
        pts.push([x, -w]);
    }
    pts.push([len + 6.0, 0.0]);
    for i in (0..=n).rev() {
        let u = i as f32 / n as f32;
        let x = 3.0 + u * (len - 3.0);
        let w = wid * 0.5 * (u * std::f32::consts::PI).sin().powf(0.75) * (1.0 - 0.25 * u);
        pts.push([x, w]);
    }
    let blade = smooth(&pts, 2);
    let mut p = Pattern::new(1.4, 0.12)
        .paper(blade)
        .paper(crate::pattern::strip([0.0, 0.0], [5.0, 0.0], 1.6, 1.4));
    // the midrib, a thin slit
    p = p.hole(crate::pattern::strip(
        [6.0, 0.0],
        [len - 4.0, 0.0],
        0.55,
        0.3,
    ));
    // side veins as slits, paired
    for k in 1..6 {
        let x = len * (0.12 + k as f32 * 0.14);
        let w = wid * 0.5 * ((x / len) * std::f32::consts::PI).sin().powf(0.75) * 0.62;
        for side in [-1.0f32, 1.0] {
            p = p.hole(crate::pattern::strip(
                [x, side * 1.1],
                [x + w * 0.75, side * w],
                0.5,
                0.3,
            ));
        }
    }
    p.moon(crescent([7.0, 0.0], 2.2, 1.2, 0.0))
}

impl Leaves {
    pub fn new(atlas: &mut Atlas, seed: u32) -> Leaves {
        let mut frags = Vec::with_capacity(FRAGMENTS);
        for _ in 0..FRAGMENTS {
            let tile = atlas.alloc(FRAG_PX, FRAG_PX);
            frags.push(Fragment {
                piece: Piece {
                    tile,
                    pivot: [FRAG_PX as f32 * 0.5; 2],
                },
                ..Default::default()
            });
        }
        let mut tiles = Vec::new();
        for _ in 0..PLANT + DROPPED {
            tiles.push(atlas.alloc((128.0 * PX) as u32 + 28, (50.0 * PX) as u32 + 28));
        }
        Leaves {
            leaves: Vec::new(),
            frags,
            free: (0..FRAGMENTS).rev().collect(),
            tiles,
            rng: Rng(0x51ee_d000 ^ seed as u64),
        }
    }

    /// Pins the sapling's leaves along the top of its stem.
    pub fn plant(&mut self, atlas: &mut Atlas, stem: [[f32; 2]; 2]) {
        self.leaves.clear();
        let foot = stem[0];
        let top = stem[1];
        for i in 0..PLANT {
            let u = i as f32 / (PLANT - 1) as f32;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let f = 0.02 + u * 0.42;
            let at = [
                top[0] + (foot[0] - top[0]) * f,
                top[1] + (foot[1] - top[1]) * f,
            ];
            // leaves reach out and droop, the top ones more upright
            let a = -0.5 + u * 1.0;
            let a = if side < 0.0 {
                std::f32::consts::PI - a
            } else {
                a
            };
            let len = 100.0 + 15.0 * self.rng.f();
            let wid = 40.0 + 6.0 * self.rng.f();
            let seed = 100 + i as u32;
            let (piece, whole) = Scratch::cut_into(atlas, self.tiles[i], &pattern(len, wid), seed);
            let (s, c) = a.sin_cos();
            self.leaves.push(Leaf {
                piece,
                xf: Xf::new(at, [c, s], [-s, c]),
                left: 1.0,
                whole,
                on_trail: None,
                fall: None,
                gone: None,
                grow: 1.0,
                green: GREENS[i % GREENS.len()],
                cutters: 0,
                seed,
            });
        }
    }

    /// A leaf let go: it falls from `from` (points) to the trail at distance `s`, where it lies at `rest`
    /// turned along `way`. Replaces the oldest dropped leaf if there are already as many as there can be.
    pub fn drop_leaf(
        &mut self,
        atlas: &mut Atlas,
        from: [f32; 2],
        s: f32,
        rest: [f32; 2],
        way: [f32; 2],
    ) -> usize {
        let dropped: Vec<usize> = (0..self.leaves.len())
            .filter(|&i| self.leaves[i].on_trail.is_some())
            .collect();
        let slot_leaf = if dropped.len() >= DROPPED {
            dropped[0]
        } else {
            self.leaves.len()
        };
        let slot_tile = PLANT + (self.leaves.len().max(PLANT) - PLANT + dropped.len()) % DROPPED;
        let slot_tile = if slot_leaf < self.leaves.len() {
            self.tile_of(slot_leaf).unwrap_or(slot_tile)
        } else {
            self.free_drop_tile().unwrap_or(slot_tile)
        };
        let seed = self.rng.bits();
        let len = 88.0 + 12.0 * self.rng.f();
        let wid = 36.0 + 6.0 * self.rng.f();
        let (piece, whole) =
            Scratch::cut_into(atlas, self.tiles[slot_tile], &pattern(len, wid), seed);
        // it lies with its lower edge on the surface: its pin a little behind, raised by half its width
        let up = [way[1], -way[0]];
        let up = if up[1] > 0.0 { [-up[0], -up[1]] } else { up };
        let pin = [
            rest[0] - way[0] * len * 0.5 + up[0] * wid * 0.42,
            rest[1] - way[1] * len * 0.5 + up[1] * wid * 0.42,
        ];
        let leaf = Leaf {
            piece,
            xf: Xf::new(pin, way, [-up[0], -up[1]]),
            left: 1.0,
            whole,
            on_trail: Some(s),
            fall: Some(((rest[1] - from[1]).max(0.0), self.rng.f() * 6.0)),
            gone: None,
            grow: 1.0,
            green: GREENS[(seed % 4) as usize],
            cutters: 0,
            seed,
        };
        if slot_leaf < self.leaves.len() {
            self.leaves[slot_leaf] = leaf;
            slot_leaf
        } else {
            self.leaves.push(leaf);
            self.leaves.len() - 1
        }
    }

    fn tile_of(&self, leaf: usize) -> Option<usize> {
        let t = self.leaves.get(leaf)?.piece.tile;
        self.tiles.iter().position(|x| x.x == t.x && x.y == t.y)
    }

    fn free_drop_tile(&self) -> Option<usize> {
        (PLANT..PLANT + DROPPED).find(|&k| {
            let t = self.tiles[k];
            !self
                .leaves
                .iter()
                .any(|l| l.piece.tile.x == t.x && l.piece.tile.y == t.y)
        })
    }

    /// A place on leaf `i`'s edge to cut, near the way `toward` (points) if it can.
    pub fn spot(&mut self, atlas: &Atlas, i: usize, toward: [f32; 2]) -> Option<Spot> {
        let leaf = self.leaves.get(i)?;
        if leaf.gone.is_some() || leaf.fall.is_some() || leaf.left < SPENT || leaf.grow < 1.0 {
            return None;
        }
        let tile = leaf.piece.tile;
        let inv = Inverse::of(&leaf.xf);
        let to_px = |p: [f32; 2]| {
            let l = inv.at(p);
            [
                l[0] * PX + leaf.piece.pivot[0],
                l[1] * PX + leaf.piece.pivot[1],
            ]
        };
        let paper = |q: [f32; 2]| atlas.paper(tile, q[0] as i32, q[1] as i32);
        for attempt in 0..14 {
            // from a point well inside the paper, walk out along a ray to the edge
            let cx = tile.w as f32 * self.rng.range(0.25, 0.75);
            let cy = tile.h as f32 * 0.5;
            if paper([cx, cy]) < 0.5 {
                continue;
            }
            let tw = to_px(toward);
            let base = (tw[1] - cy).atan2(tw[0] - cx);
            let a = if attempt < 6 {
                base + self.rng.range(-1.2, 1.2)
            } else {
                self.rng.range(0.0, std::f32::consts::TAU)
            };
            let (s, c) = a.sin_cos();
            // out to the last paper before a long run of none (a vein's slit is not the edge)
            let (mut r, mut last, mut empty) = (0.0, 0.0, 0.0);
            while r < tile.w as f32 && empty < 4.0 * PX {
                if paper([cx + c * r, cy + s * r]) > 0.5 {
                    last = r;
                    empty = 0.0;
                } else {
                    empty += 1.0;
                }
                r += 1.0;
            }
            let e = [cx + c * last, cy + s * last];
            // the edge's way out, from the paper's slope there
            let g = [
                paper([e[0] + 3.0, e[1]]) - paper([e[0] - 3.0, e[1]]),
                paper([e[0], e[1] + 3.0]) - paper([e[0], e[1] - 3.0]),
            ];
            let gl = g[0].hypot(g[1]);
            let out_px = if gl > 1e-3 {
                [-g[0] / gl, -g[1] / gl]
            } else {
                [c, s]
            };
            let at = leaf.xf.at([
                (e[0] - leaf.piece.pivot[0]) / PX,
                (e[1] - leaf.piece.pivot[1]) / PX,
            ]);
            let out = norm(leaf.xf.dir(out_px));
            // ants cut from an edge they can stand on: not from under a leaf lying on the ground
            if leaf.on_trail.is_some() && out[1] > 0.2 {
                continue;
            }
            let along = if self.rng.f() < 0.5 {
                [-out[1], out[0]]
            } else {
                [out[1], -out[0]]
            };
            return Some(Spot {
                leaf: i,
                at,
                out,
                along,
            });
        }
        None
    }

    /// Cuts the disc at `c` (points) out of leaf `i`: the paper inside becomes a fragment (its index),
    /// gripped at `grip` (points). None if there's no paper there, or no fragment free.
    pub fn bite(
        &mut self,
        atlas: &mut Atlas,
        i: usize,
        c: [f32; 2],
        grip: [f32; 2],
    ) -> Option<usize> {
        let f = *self.free.last()?;
        let leaf = self.leaves.get(i)?;
        let tile = leaf.piece.tile;
        let inv = Inverse::of(&leaf.xf);
        let lc = inv.at(c);
        let lg = inv.at(grip);
        let cpx = [
            lc[0] * PX + leaf.piece.pivot[0],
            lc[1] * PX + leaf.piece.pivot[1],
        ];
        let gpx = [
            lg[0] * PX + leaf.piece.pivot[0],
            lg[1] * PX + leaf.piece.pivot[1],
        ];
        let ftile = self.frags[f].piece.tile;
        let half = FRAG_PX as f32 * 0.5;
        let r = BITE * PX;
        let mut leaf_sheet = atlas.take(tile);
        let mut frag = Sheet::new(FRAG_PX as usize, FRAG_PX as usize);
        let (mut area, mut mx, mut my) = (0.0, 0.0, 0.0);
        for y in 0..FRAG_PX as i32 {
            for x in 0..FRAG_PX as i32 {
                // the fragment's pixel, the leaf's pixel under it
                let lx = cpx[0] - half + x as f32;
                let ly = cpx[1] - half + y as f32;
                let d = (lx - cpx[0]).hypot(ly - cpx[1]);
                let inside = (r - d + 0.5).clamp(0.0, 1.0);
                if inside <= 0.0 {
                    continue;
                }
                let (ix, iy) = (lx as i32, ly as i32);
                if ix < 0 || iy < 0 || ix >= tile.w as i32 || iy >= tile.h as i32 {
                    continue;
                }
                let k = iy as usize * leaf_sheet.w + ix as usize;
                let m = leaf_sheet.cov[k];
                let took = m * inside;
                frag.cov[y as usize * frag.w + x as usize] = took;
                leaf_sheet.cov[k] = m - took;
                area += took;
                mx += took * x as f32;
                my += took * y as f32;
            }
        }
        if area < 60.0 {
            return None;
        }
        self.free.pop();
        let reach = (r + 2.0) as i32;
        let (cx, cy) = (cpx[0] as i32, cpx[1] as i32);
        atlas.put_part(
            tile,
            &leaf_sheet,
            leaf.seed,
            [cx - reach, cy - reach, cx + reach, cy + reach],
        );
        atlas.put(ftile, &frag, leaf.seed);
        let pivot = [gpx[0] - cpx[0] + half, gpx[1] - cpx[1] + half];
        let (mx, my) = (mx / area, my / area);
        // its lean in the leaf's own turn, so it hangs as cut
        let lean_tile = (my - pivot[1]).atan2(mx - pivot[0]);
        let whole = leaf.whole.max(1.0);
        let leaf = &mut self.leaves[i];
        leaf.left = (leaf.left - area / whole).max(0.0);
        self.frags[f] = Fragment {
            piece: Piece { tile: ftile, pivot },
            lean: lean_tile,
            area,
            from: i,
        };
        Some(f)
    }

    /// A fragment is done with (rotted into the garden): its tile is free again.
    pub fn release(&mut self, f: usize) {
        if f < FRAGMENTS && !self.free.contains(&f) {
            self.free.push(f);
        }
    }

    pub fn free_count(&self) -> usize {
        self.free.len()
    }

    /// The leaves' own time: falling leaves settle, eaten ones go, the sapling's grow back.
    pub fn tick(&mut self, atlas: &mut Atlas, dt: f32) -> Vec<usize> {
        let mut landed = Vec::new();
        let mut regrow = Vec::new();
        for (i, l) in self.leaves.iter_mut().enumerate() {
            l.grow = (l.grow + dt / GROW_S).min(1.0);
            if let Some((h, ph)) = l.fall.as_mut() {
                *h -= 46.0 * dt;
                *ph += dt * 2.6;
                if *h <= 0.0 {
                    l.fall = None;
                    landed.push(i);
                }
            }
            if l.gone.is_none() && l.left < SPENT && l.cutters == 0 && l.fall.is_none() {
                l.gone = Some(if l.on_trail.is_some() { -1.0 } else { 1.5 });
            }
            if let Some(g) = l.gone.as_mut() {
                if *g > 0.0 {
                    *g -= dt;
                    if *g <= 0.0 {
                        regrow.push(i);
                    }
                }
            }
        }
        for i in regrow {
            let seed = self.rng.bits();
            let len = 100.0 + 15.0 * self.rng.f();
            let wid = 40.0 + 6.0 * self.rng.f();
            if let Some(slot) = self.tile_of(i) {
                let (piece, whole) =
                    Scratch::cut_into(atlas, self.tiles[slot], &pattern(len, wid), seed);
                let l = &mut self.leaves[i];
                l.piece = piece;
                l.whole = whole;
                l.left = 1.0;
                l.gone = None;
                l.seed = seed;
                l.grow = 0.0;
            }
        }
        landed
    }
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = v[0].hypot(v[1]).max(1e-6);
    [v[0] / l, v[1] / l]
}

/// The inverse of a placement whose axes are unit and square (a leaf's).
struct Inverse {
    o: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
}

impl Inverse {
    fn of(xf: &Xf) -> Inverse {
        let det = xf.x[0] * xf.y[1] - xf.y[0] * xf.x[1];
        let det = if det.abs() < 1e-6 { 1.0 } else { det };
        Inverse {
            o: xf.o,
            x: [xf.y[1] / det, -xf.x[1] / det],
            y: [-xf.y[0] / det, xf.x[0] / det],
        }
    }
    fn at(&self, p: [f32; 2]) -> [f32; 2] {
        let d = [p[0] - self.o[0], p[1] - self.o[1]];
        [
            self.x[0] * d[0] + self.y[0] * d[1],
            self.x[1] * d[0] + self.y[1] * d[1],
        ]
    }
}

/// Cutting a leaf straight into a fixed tile (a leaf's place in the atlas is kept for it).
struct Scratch;

impl Scratch {
    /// Cuts `p` into `tile`, its pin at the tile's left middle; returns the piece and its paper (pixels).
    fn cut_into(atlas: &mut Atlas, tile: Tile, p: &Pattern, seed: u32) -> (Piece, f32) {
        let piece = p.cut_at(atlas, tile, [14.0, tile.h as f32 * 0.5], seed);
        let sheet = atlas.take(tile);
        let area: f32 = sheet.cov.iter().sum();
        (piece, area)
    }
}
