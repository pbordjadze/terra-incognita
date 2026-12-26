//! The field as the toy opens on it: a low wide pan of salt pools, each a flat floor of brine behind a
//! white salt rim, stepping down a little from the springs in the middle and ageing outward: green by
//! the springs, then yellow, ochre, red and the brown of the oldest at the edges; here and there a pool
//! run dry, its crust gone rusty, and the chimneys of springs long dry. Three springs run, one just
//! opened near you in a dry pool, which it starts to fill.
//!
//! The pools are a scatter of points, each cell belonging to the nearest (a Voronoi pattern), a rim
//! where two pools meet; the same rule (`ground`) gives the terraces beyond the grid's far edge, so the
//! field runs on unbroken to the plain.

use crate::brine::{at, Field};
use crate::vent::Vent;
use crate::view::{GD, GW};

/// The pools' spacing (cells), and how many there are across the grid's lattice (with a ring round).
const S: f32 = 7.0;
pub const POOLS_A: usize = GW / 7 + 3;
pub const POOLS_B: usize = GD / 7 + 3;
pub const POOLS: usize = POOLS_A * POOLS_B;
/// Where the springs well up (the middle of the pan) and the spring just opened near you.
const SOURCE: (f32, f32) = (64.0, 22.0);
pub const NEAR_SPRING: (usize, usize) = (70, 54);
/// A pool's floor at the middle, how fast it falls away, and the lowest it goes.
const TOP: f32 = 3.0;
const FALL: f32 = 0.045;
const LOW: f32 = 0.3;
/// A rim's width (cells, between the two nearest points) and height above its pool's floor; the
/// brine standing in a pool.
const RIM_W: f32 = 0.9;
const RIM: f32 = 0.8;
const POOL: f32 = 0.3;

/// What the land is at a cell before the springs touch it.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// The salt's height, and the brine standing on it.
    pub height: f32,
    pub brine: f32,
    /// How old the brine and the salt look (s): their colours (`colour.rs`).
    pub brine_age: f32,
    pub salt_age: f32,
    /// The pool it belongs to (an index for the grid's pools) and the pool's middle, whether it is a
    /// rim, and whether it is part of an old mound (the pillar of a spring long dry).
    pub pool: u16,
    pub centre: (f32, f32),
    pub rim: bool,
    pub mound: bool,
}

fn hash(a: i32, b: i32, k: u32, seed: u32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ k.wrapping_mul(0xC2B2_AE3D)
        ^ seed;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Lattice point (a, b)'s pool centre.
fn centre(a: i32, b: i32, seed: u32) -> (f32, f32) {
    (
        (a as f32 + 0.05 + 0.9 * hash(a, b, 1, seed)) * S,
        (b as f32 + 0.05 + 0.9 * hash(a, b, 2, seed)) * S,
    )
}

/// The nearest pool to a point, the next nearest, and how much nearer the first is.
fn nearest(x: f32, y: f32, seed: u32) -> ((i32, i32), (i32, i32), f32) {
    let (a0, b0) = ((x / S).floor() as i32, (y / S).floor() as i32);
    let (mut best, mut next, mut d1, mut d2) = ((a0, b0), (a0, b0), f32::MAX, f32::MAX);
    for b in b0 - 1..=b0 + 1 {
        for a in a0 - 1..=a0 + 1 {
            let c = centre(a, b, seed);
            let d = (c.0 - x).hypot(c.1 - y);
            if d < d1 {
                (d2, next) = (d1, best);
                (d1, best) = (d, (a, b));
            } else if d < d2 {
                (d2, next) = (d, (a, b));
            }
        }
    }
    (best, next, d2 - d1)
}

/// A pool's floor, falling away from the springs.
fn floor_of(a: i32, b: i32, seed: u32) -> (f32, f32) {
    let c = centre(a, b, seed);
    let r = (c.0 - SOURCE.0).hypot(c.1 - SOURCE.1);
    ((TOP - FALL * r).max(LOW), r)
}

/// A cell's place bent a little, so the rims scallop and wander as the real ones do.
fn warp(x: f32, y: f32) -> (f32, f32) {
    (
        x + 1.1 * (0.47 * y + 0.21 * x).sin(),
        y + 1.1 * (0.43 * x - 0.17 * y).sin(),
    )
}

/// The land at cell (gx, j), on the grid or beyond it.
pub fn ground(gx: i32, j: i32, seed: u32) -> Ground {
    let (x, y) = warp(gx as f32 + 0.5, j as f32 + 0.5);
    let ((a, b), other, margin) = nearest(x, y, seed);
    let (floor, r) = floor_of(a, b, seed);
    let jitter = hash(a, b, 4, seed);
    // a rim stands above both the pools it parts, so neither spills through it
    let parted = floor_of(other.0, other.1, seed).0.max(floor);
    let spring = warp(NEAR_SPRING.0 as f32 + 0.5, NEAR_SPRING.1 as f32 + 0.5);
    let near = nearest(spring.0, spring.1, seed).0;
    let dry = (a, b) == near || (r > 10.0 && hash(a, b, 3, seed) < 0.2);
    let rim = margin < RIM_W;
    // one pool in twelve away from the springs holds an old mound, the relic of a spring long dry
    let c = centre(a, b, seed);
    let from_middle = (gx as f32 + 0.5 - c.0).hypot(j as f32 + 0.5 - c.1);
    let bump = if r > 18.0 && hash(a, b, 6, seed) < 0.09 {
        (4.0 + 3.0 * jitter) * (1.0 - from_middle / 2.4).max(0.0).powf(0.7)
    } else {
        0.0
    };
    let mound = bump > 0.3;
    let pool = ((b + 1).clamp(0, POOLS_B as i32 - 1) as usize * POOLS_A
        + (a + 1).clamp(0, POOLS_A as i32 - 1) as usize) as u16;
    Ground {
        height: if rim { parted + RIM } else { floor } + bump,
        brine: if rim || dry || mound { 0.0 } else { POOL },
        // far from any spring a pool is dead: ochre, the brown of the old, or the near-black of the oldest
        brine_age: match hash(a, b, 7, seed) {
            k if k < 0.3 => 90.0,
            k if k < 0.85 => 140.0,
            _ => 220.0,
        },
        salt_age: if rim {
            3.0 + 20.0 * hash(gx, j, 5, seed)
        } else {
            480.0 + 160.0 * jitter
        },
        pool,
        centre: c,
        rim,
        mound,
    }
}

/// A new field from `seed`, already running.
pub fn field(seed: u32) -> Field {
    let mut f = Field::empty(seed);
    for j in 0..GD {
        for gx in 0..GW {
            let g = ground(gx as i32, j as i32, seed);
            let i = at(gx, j);
            f.height[i] = g.height;
            f.brine[i] = g.brine;
            f.born[i] = -g.salt_age;
            f.welled[i] = -g.brine_age;
            f.ground.push(g);
        }
    }
    for (gx, j, h) in [(44usize, 26usize, 8.0f32), (88, 18, 10.0), (54, 46, 6.0)] {
        cone(&mut f, gx, j, h, -400.0);
    }
    let springs = [
        (NEAR_SPRING.0, NEAR_SPRING.1, 2.0f32, 0.0f32),
        (62, 20, 30.0, 3.0),
        (78, 27, 45.0, 1.5),
    ];
    for (k, (gx, j, age, built)) in springs.into_iter().enumerate() {
        // the first field is the one drawn; one loaded again has its springs elsewhere
        let (gx, j) = if seed == crate::SEED || k == 0 {
            (gx, j)
        } else {
            (
                (gx as f32 + 24.0 * (f.rand() - 0.5)) as usize,
                (j as f32 + 12.0 * (f.rand() - 0.5)) as usize,
            )
        };
        let base = f.height[at(gx, j)];
        if built > 0.0 {
            cone(&mut f, gx, j, built, -8.0);
        }
        let mut v = Vent::new(gx, j, base, 60.0 + 25.0 * k as f32);
        v.age = age;
        // the first is just opening: it runs strong for a while
        v.surge = if k == 0 { 8.0 } else { 0.0 };
        f.vents.push(v);
    }
    f.next_open = 8.0;
    for _ in 0..3 {
        f.step();
    }
    f.events.clear();
    f
}

/// A chimney `h` high at a cell, its salt born at `born`.
fn cone(f: &mut Field, gx: usize, j: usize, h: f32, born: f32) {
    for dj in -3i32..=3 {
        for dx in -3i32..=3 {
            let (nx, nj) = (gx as i32 + dx, j as i32 + dj);
            if nx < 0 || nj < 0 || nx as usize >= GW || nj as usize >= GD {
                continue;
            }
            let k = (1.0 - (dx as f32).hypot(dj as f32) / 2.8)
                .max(0.0)
                .powf(0.7);
            if k <= 0.0 {
                continue;
            }
            let i = at(nx as usize, nj as usize);
            f.height[i] += h * k;
            f.brine[i] = 0.0;
            f.born[i] = born - 10.0 * (1.0 - k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools_have_rims_and_the_near_spring_opens_in_a_dry_one() {
        let f = field(crate::SEED);
        let (gx, j) = NEAR_SPRING;
        let g = f.ground[at(gx, j)];
        assert!(!g.rim && g.brine == 0.0, "{g:?}");
        let rims = f.ground.iter().filter(|g| g.rim).count();
        let wet = f.ground.iter().filter(|g| g.brine > 0.0).count();
        assert!(rims > GW * GD / 10 && wet > GW * GD / 3, "{rims} {wet}");
        // the far terraces carry on past the grid's edge
        assert!(ground(64, -20, crate::SEED).height > 0.0);
    }
}
