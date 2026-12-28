//! The stones and the hill they lie on: each stone's outline from its seed (the link carries only the seed),
//! the summit's ground, the cairn's old core that walkers built long ago (fixed: it doesn't move in a toy's
//! days), and the stones the hill's own walkers have added since, dropped one by one when the toy opens.
//!
//! Metres, x across the picture (east), y up; the summit's ground is at y = 0 under the cairn's middle.

use crate::physics::{Body, Shape, World, V2};
use std::sync::OnceLock;

/// A small, fast, seeded random stream (SplitMix64), the same on every platform.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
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

/// A walker's stone from its seed: a granite lump of 8 to 10 corners, fist to head sized, often flatter
/// than it is tall (a stone picked up from a frost-split boulder field). Its outline and its thickness
/// into the picture (m).
pub fn stone(seed: u16) -> (Shape, f64) {
    let mut r = Rng::new(0xCA1E_0000 | seed as u64);
    let size = r.range(0.085, 0.17);
    let flat = r.range(1.0, 1.9);
    let (w, h) = (size * flat.sqrt(), size / flat.sqrt());
    outline(&mut r, w, h, 0.24)
        .unwrap_or_else(|| outline(&mut Rng::new(1), 0.12, 0.09, 0.0).unwrap())
}

/// A lump `w` by `h` half-sizes with corners jittered by `jag`, and its depth.
fn outline(r: &mut Rng, w: f64, h: f64, jag: f64) -> Option<(Shape, f64)> {
    let n = 5 + (r.next() % 4) as usize;
    let skew = r.range(-0.25, 0.25);
    let pts: Vec<V2> = (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * (i as f64 + r.range(-0.35, 0.35)) / n as f64;
            let k = 1.0 + r.range(-jag, jag);
            let (s, c) = a.sin_cos();
            [w * k * (c + skew * s * 0.3), h * k * s]
        })
        .collect();
    let (shape, _) = Shape::new(&hull(pts))?;
    Some((shape, 1.6 * w.min(h).max(0.05)))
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
/// its meta (laid long ago).
pub fn hill() -> Vec<(Body, Meta)> {
    static HILL: OnceLock<Vec<(Body, Meta)>> = OnceLock::new();
    HILL.get_or_init(make_hill).clone()
}

fn make_hill() -> Vec<(Body, Meta)> {
    let mut out = Vec::new();
    let mut r = Rng::new(1843);
    let old = |r: &mut Rng| Meta {
        seed: (r.next() & 0xffff) as u16,
        // laid by 1960 (a link counts from 1950: older is older still): the core wears its lichen
        day: (r.range(0.0, 10.0) * 365.25) as u16,
        who: Who::Hill,
    };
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
    out.extend(core(&mut r, &old));
    out
}

/// The core, laid as walkers lay stones: each carried to where the heap is furthest below the cairn's
/// outline, then set into the lowest hollow near there that will take it (lowered until it touches, then
/// slid downhill while that takes it lower, as a stone settles under a hand). Bigger stones low, smaller
/// toward the top.
fn core(r: &mut Rng, old: &dyn Fn(&mut Rng) -> Meta) -> Vec<(Body, Meta)> {
    const BINS: usize = 40;
    let bin_x = |k: usize| -CORE_HALF + (k as f64 + 0.5) * 2.0 * CORE_HALF / BINS as f64;
    let mut surface = [0.0f64; BINS];
    let mut full = [0.0f64; BINS];
    let mut laid = World::default();
    let mut out = Vec::new();
    for _ in 0..400 {
        // the place most short of the outline, give or take
        let mut best = (0, f64::NEG_INFINITY);
        for k in 0..BINS {
            let short = core_top(bin_x(k)) - surface[k] - full[k] + 0.03 * r.f();
            if short > best.1 {
                best = (k, short);
            }
        }
        if best.1 < 0.05 {
            break;
        }
        let x0 = bin_x(best.0);
        let m = old(r);
        let size = 0.15 - 0.065 * (surface[best.0] / CORE_TALL).min(1.0);
        let (w, h) = (size * r.range(0.9, 1.6), size * r.range(0.5, 0.85));
        let Some((shape, _)) = outline(&mut Rng::new(m.seed as u64 ^ 7), w, h, 0.18) else {
            continue;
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
            if let Some(b) = settle(&laid, shape, x, a) {
                if pick.is_none_or(|p| b.p[1] < p.p[1]) {
                    pick = Some(b);
                }
            }
        }
        let Some(b) = pick.filter(|b| b.top() < core_top(b.p[0]) + 0.05) else {
            // too high for the heap here: count the place as fuller
            full[best.0] += 0.12;
            continue;
        };
        for (k, s) in surface.iter_mut().enumerate() {
            if (bin_x(k) - b.p[0]).abs() < w * 0.55 {
                *s = s.max(b.top() - 0.25 * h);
            }
        }
        laid.add(b);
        out.push((b, m));
    }
    // the hearting: small stones wedged into the gaps the big ones leave
    for _ in 0..900 {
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
            continue;
        };
        let b = Body::fixed(shape, [x, y.max(shape.r * 0.5)], r.range(-1.0, 1.0));
        if !laid.overlaps(&b) {
            laid.add(b);
            out.push((b, m));
        }
    }
    out
}

/// A stone lowered at x until it touches, then moved a centimetre at a time either way while that lets it
/// sink lower: where it would come to lie. None if it can't be put there at all.
fn settle(all: &World, shape: Shape, x: f64, a: f64) -> Option<Body> {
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
                seed: (r.next() & 0xffff) as u16,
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
        let h = make_hill();
        println!("hill: {} bodies in {:?}", h.len(), t.elapsed());
        assert!(h.len() > 40, "{}", h.len());
    }
}
