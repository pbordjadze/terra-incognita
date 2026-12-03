//! The field as the toy opens on it: a low wide dome of salt on the plain, stepped down in terraces
//! whose rims hold pools of brine, the youngest salt white at the top and older, rustier, outward to the
//! brown at its foot; three springs running, one just opened, and the chimneys of springs long dry.

use crate::brine::{at, Field};
use crate::vent::Vent;
use crate::view::{GD, GW};

/// The dome's top (height units), its middle and its reach (cells).
const CREST: f32 = 6.5;
const MIDDLE: (f32, f32) = (64.0, 30.0);
const REACH: (f32, f32) = (78.0, 33.0);
/// A terrace's step, and how far a rim stands above its pool's floor; the pools stand a little lower.
const STEP: f32 = 0.8;
const RIM: f32 = 0.4;
const POOL: f32 = 0.34;

/// How far out a cell is (0 at the middle, 1 at the foot).
fn out(gx: usize, j: usize) -> f32 {
    let u = (gx as f32 + 0.5 - MIDDLE.0) / REACH.0;
    let v = (j as f32 + 0.5 - MIDDLE.1) / REACH.1;
    (u * u + v * v).sqrt()
}

/// The dome before its terraces: rounded, with a wobble so the rims scallop.
fn swell(gx: usize, j: usize) -> f32 {
    let r = out(gx, j);
    let (x, y) = (gx as f32, j as f32);
    let wobble = 0.9 * (x * 0.21 + y * 0.13).sin() * (y * 0.29 - x * 0.07).cos();
    (CREST * (1.0 - r * r) + wobble * (1.0 - r).max(0.0)).max(0.0)
}

fn level(gx: usize, j: usize) -> f32 {
    (swell(gx, j) / STEP).floor() * STEP
}

/// Whether a cell is a rim: a lower step beside it.
fn rim(gx: usize, j: usize) -> bool {
    let here = level(gx, j);
    [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)]
        .iter()
        .any(|(dx, dj)| {
            let (nx, nj) = (gx as i32 + dx, j as i32 + dj);
            nx >= 0
                && nj >= 0
                && (nx as usize) < GW
                && (nj as usize) < GD
                && level(nx as usize, nj as usize) < here
        })
}

/// A new field from `seed`, already running.
pub fn field(seed: u32) -> Field {
    let mut f = Field::empty(seed);
    for j in 0..GD {
        for gx in 0..GW {
            lay(&mut f, gx, j);
        }
    }
    for (gx, j, h) in [(24usize, 34usize, 4.0f32), (104, 26, 5.0), (90, 50, 3.0)] {
        cone(&mut f, gx, j, h, -230.0);
    }
    let springs = [
        (52usize, 38usize, 0.0f32, 2.5f32),
        (78, 32, 30.0, 0.0),
        (62, 22, 45.0, 3.0),
    ];
    for (k, (gx, j, age, built)) in springs.into_iter().enumerate() {
        // the first field is the one drawn; one loaded again has its springs elsewhere
        let (gx, j) = if seed == crate::SEED {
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
    for _ in 0..30 {
        f.step();
    }
    f.events.clear();
    f
}

/// One cell: its salt, its age by how far out it lies, and its pool.
fn lay(f: &mut Field, gx: usize, j: usize) {
    let r = out(gx, j);
    if r >= 1.0 {
        return;
    }
    let i = at(gx, j);
    let floor = level(gx, j);
    let edge = rim(gx, j);
    // the salt ages outward: white at the top, green, yellow, orange, red, brown at the foot
    let age = 4.0 + 118.0 * r.powf(3.0) + if edge { 30.0 } else { 0.0 } + 6.0 * (f.rand() - 0.5);
    f.born[i] = -age;
    if edge {
        f.height[i] = floor + RIM;
    } else {
        f.height[i] = floor;
        if floor > 0.0 {
            f.brine[i] = POOL;
            f.welled[i] = -(3.0 + 160.0 * r.powf(1.5));
        }
    }
}

/// A chimney `h` high at a cell, its salt born at `born`.
fn cone(f: &mut Field, gx: usize, j: usize, h: f32, born: f32) {
    for dj in -3i32..=3 {
        for dx in -3i32..=3 {
            let (nx, nj) = (gx as i32 + dx, j as i32 + dj);
            if nx < 0 || nj < 0 || nx as usize >= GW || nj as usize >= GD {
                continue;
            }
            let k = (1.0 - (dx as f32).hypot(dj as f32) / 3.6)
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
