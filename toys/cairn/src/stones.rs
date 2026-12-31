//! The stones and the hill they lie on: each stone's outline from its seed (the link carries only the seed),
//! the summit's ground, the cairn's old core that walkers built long ago (fixed: it doesn't move in a toy's
//! days), and the stones the hill's own walkers have added since, dropped one by one when the toy opens.
//!
//! Metres, x across the picture (east), y up; the summit's ground is at y = 0 under the cairn's middle.

use crate::physics::{Body, Shape, World, CORNERS, V2};
use std::sync::OnceLock;

/// A small, fast, seeded random stream (SplitMix64), the same on every platform.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
}

/// The convex hull of points, counter-clockwise (Andrew's monotone chain).
pub fn hull(mut p: Vec<V2>) -> Vec<V2> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let turn = |o: V2, a: V2, b: V2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut h: Vec<V2> = Vec::with_capacity(p.len() * 2);
    for pass in 0..2 {
        let start = h.len();
        let it: Box<dyn Iterator<Item = &V2>> = if pass == 0 {
            Box::new(p.iter())
        } else {
            Box::new(p.iter().rev())
        };
        for &q in it {
            while h.len() >= start + 2 && turn(h[h.len() - 2], h[h.len() - 1], q) <= 1e-12 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
    }
    h
}

/// A walker's stone from its seed: a block of granite split along its joints (the plateau's granite splits
/// into blocks and slabs), its corners worn round by the frost and the weather, fist to head sized, often
/// flatter than it is tall (a stone picked up from a frost-split boulder field). Its outline and its
/// thickness into the picture (m).
pub fn stone(seed: u16) -> (Shape, f64) {
    let mut r = Rng::new(0xCA1E_0000 | seed as u64);
    // mostly fist to head sized, now and then a bigger one, and some long and flat (a split slab)
    let mut size = r.range(0.07, 0.15) * if r.f() < 0.2 { 1.2 } else { 1.0 };
    let flat = if r.f() < 0.3 {
        size *= 0.8;
        r.range(1.9, 2.6)
    } else {
        r.range(1.15, 1.8)
    };
    let (w, h) = (size * flat.sqrt(), size / flat.sqrt());
    weathered(&mut r, w, h, 0.26)
        .unwrap_or_else(|| outline(&mut Rng::new(1), 0.12, 0.09, 0.0).unwrap())
}

/// A weathered stone `w` by `h` half-sizes, its block's faces jittered by `jag`, and its depth.
fn outline(r: &mut Rng, w: f64, h: f64, jag: f64) -> Option<(Shape, f64)> {
    weathered(r, w, h, jag)
}

/// A stone as the summit's weather leaves one: a block of four or five faces split along the granite's
/// joints, its corners worn back by frost and wind, some much more than others, each a curve from one face
/// into the next, so that two or three flat bedding faces are left between rounded ends; at most `CORNERS`
/// points, convex (the physics is of convex outlines).
fn weathered(r: &mut Rng, w: f64, h: f64, jag: f64) -> Option<(Shape, f64)> {
    let n = [4, 4, 5, 5, 6][(r.u64() % 5) as usize];
    // (a little larger than its half-sizes: the wear takes its corners back in)
    let block = hull(lump(r, n, 0.5, 1.15 * w, 1.15 * h, jag));
    let m = block.len();
    if m < 3 {
        return None;
    }
    // how worn each corner is: a few nearly egg-round stones, most with some corners worn far back and
    // others still sharp-ish where a newer break or a sheltered side left them
    let wear = r.range(0.12, 0.36);
    let worn: Vec<f64> = (0..m)
        .map(|_| (wear * r.range(0.3, 1.6)).min(0.48))
        .collect();
    // points to spend: a corner barely worn keeps one, a worn one two, the most worn three (its curve's
    // middle), within CORNERS
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| worn[b].total_cmp(&worn[a]));
    let mut points = vec![1usize; m];
    let mut left = CORNERS - m;
    for pass in 0..2 {
        for &i in &order {
            if left > 0 && worn[i] > if pass == 0 { 0.12 } else { 0.25 } {
                points[i] += 1;
                left -= 1;
            }
        }
    }
    let mut pts = Vec::with_capacity(CORNERS);
    for i in 0..m {
        let (p, v, nx) = (block[(i + m - 1) % m], block[i], block[(i + 1) % m]);
        if points[i] == 1 {
            pts.push(v);
            continue;
        }
        let (lp, ln) = (dist(p, v), dist(v, nx));
        let d = worn[i] * lp.min(ln);
        let a = toward(v, p, d / lp.max(1e-9));
        let b = toward(v, nx, d / ln.max(1e-9));
        pts.push(a);
        if points[i] > 2 {
            // (the curve's middle: a quadratic through the corner, halfway along)
            pts.push([
                0.25 * a[0] + 0.5 * v[0] + 0.25 * b[0],
                0.25 * a[1] + 0.5 * v[1] + 0.25 * b[1],
            ]);
        }
        pts.push(b);
    }
    // (no stone reaches past 28 cm from its middle: a sharp corner of a jagged long slab is taken in)
    let far = pts.iter().map(|p| dist(*p, [0.0, 0.0])).fold(0.0, f64::max);
    let k = (0.27 / far.max(1e-9)).min(1.0);
    let pts: Vec<V2> = pts.iter().map(|p| [p[0] * k, p[1] * k]).collect();
    let (shape, _) = Shape::new(&hull(pts))?;
    Some((shape, 1.6 * w.min(h).max(0.05)))
}

fn dist(a: V2, b: V2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// The point `k` of the way from `a` to `b`.
fn toward(a: V2, b: V2, k: f64) -> V2 {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

/// A block's corners: `n` of them round its middle, `w` by `h`, jittered by `jag`.
fn lump(r: &mut Rng, n: usize, phase: f64, w: f64, h: f64, jag: f64) -> Vec<V2> {
    let skew = r.range(-0.25, 0.25);
    (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * (i as f64 + phase + r.range(-0.3, 0.3)) / n as f64;
            let k = 1.0 + r.range(-jag, jag);
            let (s, c) = a.sin_cos();
            [w * k * (c + skew * s * 0.3), h * k * s]
        })
        .collect()
}

/// The ground's height under x (m): the summit's broad dome, falling away to either side.
pub fn ground(x: f64) -> f64 {
    let a = x.abs();
    -0.018 * a * a - 0.012 * a.powi(3).min(60.0)
}

/// How far either way the hill reaches in the toy (m): a stone past it has rolled away down the hill.
pub const REACH: f64 = 4.6;

/// The cairn's old core: half its width at the foot (m) and its height.
pub const CORE_HALF: f64 = 0.98;
pub const CORE_TALL: f64 = 1.2;

/// The core's outline: its height over x (m), a rounded heap.
pub fn core_top(x: f64) -> f64 {
    let u = (x.abs() / CORE_HALF).min(1.0);
    CORE_TALL * (1.0 - u.powf(2.0)).max(1e-9).powf(0.9)
}

/// What a stone is, besides its body: its seed, the day it was laid (days since 1950), and whose it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meta {
    pub seed: u16,
    pub day: u16,
    pub who: Who,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// the summit's ground (drawn with the hill, not as a stone)
    Ground,
    /// the core and the boulders (not carried by a link)
    Hill,
    /// a stone of the hill's own walkers, or of a link's earlier friends
    Walker,
    /// the last stone the link's sender laid
    Sender,
    /// a stone the reader laid
    Mine,
}

/// The fixed hill: ground slabs and boulders, then the core's stones, course by course. Each comes with
/// its meta (laid long ago). Made once (a toy makes it a slice at a time with `Hill` and hands it over with
/// `keep_hill`; else it is made here, whole).
pub fn hill() -> Vec<(Body, Meta)> {
    HILL.get_or_init(|| {
        let mut h = Hill::new();
        while !h.run(usize::MAX) {}
        h.out
    })
    .clone()
}

static HILL: OnceLock<Vec<(Body, Meta)>> = OnceLock::new();

/// Whether the hill is made.
pub fn hill_made() -> bool {
    HILL.get().is_some()
}

/// Keeps a hill made a slice at a time.
pub fn keep_hill(h: Hill) {
    let _ = HILL.set(h.out);
}

const BINS: usize = 40;

/// The hill being made, a few stones at a time: the ground and boulders at once, then the core laid as
/// walkers lay stones (each carried to where the heap is furthest below the cairn's outline, then set into
/// the lowest hollow near there that will take it: lowered until it touches, then slid downhill while
/// that takes it lower, as a stone settles under a hand; bigger stones low, smaller toward the top), then
/// the hearting, small stones wedged into the gaps the big ones leave.
pub struct Hill {
    r: Rng,
    out: Vec<(Body, Meta)>,
    laid: World,
    surface: [f64; BINS],
    full: [f64; BINS],
    /// the big stones tried so far, then the hearting's tries
    big: usize,
    small: usize,
}

fn old(r: &mut Rng) -> Meta {
    Meta {
        seed: (r.u64() & 0xffff) as u16,
        // laid by 1960 (a link counts from 1950: older is older still): the core wears its lichen
        day: (r.range(0.0, 10.0) * 365.25) as u16,
        who: Who::Hill,
    }
}

fn bin_x(k: usize) -> f64 {
    -CORE_HALF + (k as f64 + 0.5) * 2.0 * CORE_HALF / BINS as f64
}

impl Default for Hill {
    fn default() -> Hill {
        Hill::new()
    }
}

impl Hill {
    pub fn new() -> Hill {
        let mut out = Vec::new();
        let mut r = Rng::new(1843);
        // the ground: slabs a metre or so long, following the dome, down to well below the picture
        let mut x = -REACH - 1.2;
        while x < REACH + 1.2 {
            let w = r.range(0.7, 1.1);
            let (a, b) = (x, x + w);
            let pts = vec![[a, -4.0], [b, -4.0], [b, ground(b)], [a, ground(a)]];
            if let Some((s, c)) = Shape::new(&pts) {
                let m = Meta {
                    who: Who::Ground,
                    ..old(&mut r)
                };
                out.push((Body::fixed(s, c, 0.0), m));
            }
            x = b;
        }
        // the boulder field's bigger stones, half sunk, away from the cairn
        for k in 0..9 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * r.range(CORE_HALF + 0.35, REACH - 0.2);
            let m = old(&mut r);
            let (w, h) = (r.range(0.18, 0.38), r.range(0.1, 0.2));
            if let Some((s, _)) = outline(&mut Rng::new(m.seed as u64), w, h, 0.12) {
                let y = ground(x) + h * 0.35;
                out.push((Body::fixed(s, [x, y], r.range(-0.3, 0.3)), m));
            }
        }
        Hill {
            r,
            out,
            laid: World::default(),
            surface: [0.0; BINS],
            full: [0.0; BINS],
            big: 0,
            small: 0,
        }
    }

    /// Lays up to `n` more stones (or tries); true once the hill is made.
    pub fn run(&mut self, n: usize) -> bool {
        for _ in 0..n {
            if self.big < 400 {
                self.big += 1;
                if !self.lay_big() {
                    self.big = 400;
                }
            } else if self.small < 900 {
                self.small += 1;
                self.lay_small();
            } else {
                return true;
            }
        }
        false
    }

    /// One of the core's big stones; false once the core is up to its outline.
    fn lay_big(&mut self) -> bool {
        let r = &mut self.r;
        // the place most short of the outline, give or take
        let mut best = (0, f64::NEG_INFINITY);
        for k in 0..BINS {
            let short = core_top(bin_x(k)) - self.surface[k] - self.full[k] + 0.03 * r.f();
            if short > best.1 {
                best = (k, short);
            }
        }
        if best.1 < 0.05 {
            return false;
        }
        let x0 = bin_x(best.0);
        let m = old(r);
        let size =
            (0.15 - 0.065 * (self.surface[best.0] / CORE_TALL).min(1.0)) * r.range(0.75, 1.3);
        let (w, h) = (size * r.range(0.8, 1.8), size * r.range(0.45, 0.9));
        let Some((shape, _)) = outline(&mut Rng::new(m.seed as u64 ^ 7), w, h, 0.18) else {
            return true;
        };
        let a0 = r.range(-0.15, 0.15);
        let mut pick: Option<Body> = None;
        for c in 0..4 {
            let x = x0 + (c as f64 - 1.5) * 0.025;
            let a = a0
                + if c % 2 == 0 {
                    0.0
                } else {
                    0.12 * (r.f() - 0.5)
                };
            if let Some(b) = settle(&self.laid, shape, x, a) {
                if pick.is_none_or(|p| b.p[1] < p.p[1]) {
                    pick = Some(b);
                }
            }
        }
        let Some(b) = pick.filter(|b| b.top() < core_top(b.p[0]) + 0.05) else {
            // too high for the heap here: count the place as fuller
            self.full[best.0] += 0.12;
            return true;
        };
        for (k, s) in self.surface.iter_mut().enumerate() {
            if (bin_x(k) - b.p[0]).abs() < w * 0.55 {
                *s = s.max(b.top() - 0.25 * h);
            }
        }
        self.laid.add(b);
        self.out.push((b, m));
        true
    }

    /// One try at a small stone of the hearting.
    fn lay_small(&mut self) {
        let r = &mut self.r;
        let x = r.range(-CORE_HALF, CORE_HALF);
        let y = r.range(0.0, core_top(x) - 0.03);
        let m = old(r);
        let size = r.range(0.04, 0.075);
        let Some((shape, _)) = outline(
            &mut Rng::new(m.seed as u64 ^ 11),
            size * r.range(0.9, 1.4),
            size * r.range(0.6, 1.0),
            0.2,
        ) else {
            return;
        };
        let b = Body::fixed(shape, [x, y.max(shape.r * 0.5)], r.range(-1.0, 1.0));
        if !self.laid.overlaps(&b) {
            self.laid.add(b);
            self.out.push((b, m));
        }
    }
}

/// A stone lowered at x until it touches, then moved a centimetre at a time either way while that lets it
/// sink lower: where it would come to lie. None if it can't be put there at all.
pub fn settle(all: &World, shape: Shape, x: f64, a: f64) -> Option<Body> {
    // only what it could touch on its way (a slide goes at most 15 cm)
    let mut laid = World::default();
    for o in &all.bodies {
        if (o.p[0] - x).abs() < o.shape.r + shape.r + 0.16 {
            laid.add(*o);
        }
    }
    let laid = &laid;
    let fits = |x: f64, y: f64| {
        let b = Body::fixed(shape, [x, y], a);
        b.bottom() >= ground(x) - 0.03 && !laid.overlaps(&b)
    };
    let lower = |x: f64| -> Option<f64> {
        let over = laid
            .bodies
            .iter()
            .filter(|o| (o.p[0] - x).abs() < o.shape.r + shape.r)
            .map(|o| o.top())
            .fold(ground(x), f64::max);
        let (mut lo, mut hi) = (ground(x) - 0.1, over + shape.r + 0.02);
        if !fits(x, hi) {
            return None;
        }
        for _ in 0..12 {
            let mid = 0.5 * (lo + hi);
            if fits(x, mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(hi)
    };
    let (mut x, mut y) = (x, lower(x)?);
    for _ in 0..12 {
        let mut moved = false;
        for dx in [-0.012, 0.012] {
            if let Some(y2) = lower(x + dx) {
                if y2 < y - 0.002 {
                    (x, y, moved) = (x + dx, y2, true);
                    break;
                }
            }
        }
        if !moved {
            break;
        }
    }
    Some(Body::fixed(shape, [x, y], a))
}

/// The boulders of the summit in front of the cairn, nearer the camera and so drawn larger, standing out of
/// the snow (drawn only: nothing rolls that far toward the camera). Their seeds and bodies.
pub fn foreground() -> &'static [(u16, Body)] {
    static NEAR: OnceLock<Vec<(u16, Body)>> = OnceLock::new();
    NEAR.get_or_init(make_foreground)
}

fn make_foreground() -> Vec<(u16, Body)> {
    let mut r = Rng::new(1245);
    // (x, y on the picture; y below the cairn's foot is nearer)
    let places = [[-1.2, -1.25], [1.05, -0.4], [0.45, -1.05]];
    let mut out = Vec::new();
    for p in places {
        let seed = (r.u64() & 0xffff) as u16;
        // (how much nearer than the cairn: the ground's distance goes as one over the drop below the eye)
        let near = (crate::view::HORIZON - p[1]) / crate::view::HORIZON;
        let (w, h) = (r.range(0.16, 0.3) * near, r.range(0.07, 0.13) * near);
        if let Some((s, _)) = outline(&mut Rng::new(seed as u64 ^ 5), w, h, 0.15) {
            out.push((seed, Body::fixed(s, p, r.range(-0.12, 0.12))));
        }
    }
    out
}

/// A walker's stone as a loose body at a pose.
pub fn body(seed: u16, p: V2, a: f64) -> Body {
    let (s, depth) = stone(seed);
    Body::stone(s, p, a, depth)
}

/// Where the hill's own walkers dropped their stones (x, turn) and when (days since 1950): the same for
/// everyone, so the cairn alone is always the same cairn.
pub fn walkers() -> Vec<(Meta, f64, f64)> {
    let mut r = Rng::new(4085);
    (0..16)
        .map(|k| {
            let m = Meta {
                seed: (r.u64() & 0xffff) as u16,
                // laid between 1985 and late 2026, the newest last
                day: ((35.0 + 41.8 * (k as f64 / 15.0).powf(0.6)) * 365.25) as u16,
                who: Who::Walker,
            };
            let x = r.range(-0.75, 0.75) * (1.0 - 0.5 * (k as f64 / 15.0));
            (m, x, r.range(0.0, std::f64::consts::TAU))
        })
        .collect()
}

/// Adds the hill to a world, returning the metas by body (the world's bodies' order).
pub fn lay_hill(w: &mut World) -> Vec<Meta> {
    let mut metas = Vec::new();
    for (b, m) in hill() {
        w.add(b);
        metas.push(m);
    }
    metas
}

/// The height a stone dropped at x starts from: just above everything under it.
pub fn drop_height(w: &World, x: f64, r: f64) -> f64 {
    let mut top = ground(x).max(core_top(x));
    for b in &w.bodies {
        if (b.p[0] - x).abs() < b.shape.r + r {
            top = top.max(b.top());
        }
    }
    top + r + 0.05
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seed_makes_a_stone() {
        for s in 0..=u16::MAX {
            let (shape, depth) = stone(s);
            assert!(shape.n >= 3 && shape.area > 0.002 && depth > 0.04, "{s}");
            assert!(shape.r < 0.3, "{s} {}", shape.r);
        }
    }

    #[test]
    fn the_core_is_a_heap_of_stones() {
        let t = std::time::Instant::now();
        let h = hill();
        println!("hill: {} bodies in {:?}", h.len(), t.elapsed());
        assert!(h.len() > 40, "{}", h.len());
    }
}
