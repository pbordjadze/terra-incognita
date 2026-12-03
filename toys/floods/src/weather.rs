//! The rain, scratched into the film: *La Mort de Gandji* ends in frames scratched through the emulsion,
//! pale lines flickering over the dark, and the rain here is scratched so, new lines every frame. A near
//! storm's cloud is a grey wash with pen scribbled round it, its rain runs all the way down to the near
//! bank, and its runoff (red, the laterite) runs down the bank into the river. A far storm is small, on
//! the horizon upstream. The front of the dark water coming down the river is marked by the pen too.

use crate::pen::{Pen, BLACK};
use crate::river::{River, Storm, NX, NY};
use crate::scene::Layout;

const SCRATCH: [f32; 3] = [0.93, 0.94, 0.86];
const CLOUD: [f32; 3] = [0.30, 0.30, 0.34];
const RUNOFF: [f32; 3] = [0.66, 0.24, 0.10];

pub fn storms(pen: &mut Pen, at: &Layout, river: &River) {
    for s in &river.storms {
        let r = s.rain(river.t);
        if r <= 0.01 {
            continue;
        }
        if s.near {
            near(pen, at, s, r, (river.t - s.t0) as f32, river.on[1]);
        } else {
            far(pen, at, s, r);
        }
    }
}

fn cloud(pen: &mut Pen, at: &Layout, c: [f32; 2], wide: f32, tall: f32, r: f32) {
    let k = at.k;
    for i in 0..9 {
        let t = i as f32 / 8.0 - 0.5;
        let q = [c[0] + t * wide, c[1] + (1.0 - 4.0 * t * t) * -tall * 0.3];
        pen.blot(q, tall * (0.55 - 0.3 * t.abs()), CLOUD, 0.85 * r.min(1.0));
    }
    // the pen round its top: the outline of the blots together
    let mut pts = [[0.0f32; 2]; 14];
    for (i, q) in pts.iter_mut().enumerate() {
        let x = (i as f32 / 13.0 - 0.5) * wide * 1.1;
        let mut top = c[1];
        for j in 0..9 {
            let t = j as f32 / 8.0 - 0.5;
            let (bx, by) = (t * wide, (1.0 - 4.0 * t * t) * -tall * 0.3);
            let r = tall * (0.55 - 0.3 * t.abs());
            let d = x - bx;
            if d.abs() < r {
                top = top.min(c[1] + by - (r * r - d * d).sqrt());
            }
        }
        *q = [c[0] + x, top];
    }
    pen.line(&pts, 0.6 * k, BLACK);
}

fn near(pen: &mut Pen, at: &Layout, s: &Storm, r: f32, since: f32, runs_off: bool) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let cx = s.x * at.w;
    let half = at.w * 0.2;
    cloud(pen, at, [cx, at.far_top * 0.3], half * 2.2, 70.0 * u, r);
    // lightning in the first moment: a jagged scratch, white
    if (0.06..0.22).contains(&since) {
        let mut q = [cx + pen.rng.signed() * half * 0.4, at.far_top * 0.35];
        let mut pts = [[0.0f32; 2]; 8];
        for p in pts.iter_mut() {
            *p = q;
            q = [q[0] + pen.rng.signed() * 18.0 * u, q[1] + at.far_top * 0.11];
        }
        pen.line(&pts, 1.1 * k, [1.0, 1.0, 0.92]);
    }
    // the rain: scratches slanting down to the near bank, new ones every frame
    let ground = (at.near_shore + (at.h - at.near_shore) * 0.85).min(at.h);
    let n = (70.0 * r) as usize;
    for _ in 0..n {
        let x = cx + pen.rng.signed() * half;
        let y0 = at.far_top * 0.3 + pen.rng.uniform() * (ground - at.far_top * 0.3);
        let len = (30.0 + 50.0 * pen.rng.uniform()) * u;
        let y1 = (y0 + len).min(ground);
        pen.stroke([x, y0], [x - (y1 - y0) * 0.18, y1], 0.42 * k, SCRATCH);
    }
    // where it hits the water, rings
    for _ in 0..(14.0 * r) as usize {
        let x = (cx + pen.rng.signed() * half) / at.w;
        let v = 0.15 + 0.85 * pen.rng.uniform();
        let p = at.on_river(x, v);
        let rr = (2.0 + 4.0 * pen.rng.uniform()) * u * at.scale(v);
        pen.ring(p, rr, 0.35 * k, SCRATCH, 0.8);
    }
    // the runoff: red rivulets running down the bank into the river, longer as the rain goes on
    let grow = ((since - 0.15) / 0.6).clamp(0.0, 1.0);
    if !runs_off {
        // the ground drinks it: dark patches where it soaks in
        for i in 0..6 {
            let seed = s.x * 1000.0 + i as f32 * 23.1;
            let x = cx + ((seed.sin() * 43758.5).fract() - 0.5) * half * 1.5;
            let y = at.near_shore
                + (at.h - at.near_shore)
                    * (0.15 + 0.7 * ((seed * 1.3).cos() * 9431.1).fract().abs());
            pen.blot(
                [x, y],
                (10.0 + 14.0 * grow) * u,
                [0.42, 0.30, 0.18],
                0.45 * grow,
            );
        }
        return;
    }
    if grow > 0.0 && s.hard > 0.0 {
        for i in 0..5 {
            let seed = s.x * 1000.0 + i as f32 * 17.3;
            let x = cx + ((seed.sin() * 43758.5).fract() - 0.5) * half * 1.4;
            let from = at.near_shore
                + (at.h - at.near_shore)
                    * (0.35 + 0.4 * ((seed * 1.7).cos() * 9431.1).fract().abs());
            let to = at.near_shore - 2.0 * k;
            let end = from + (to - from) * grow;
            let mut pts = [[0.0f32; 2]; 12];
            for (j, p) in pts.iter_mut().enumerate() {
                let t = j as f32 / 11.0;
                let y = from + (end - from) * t;
                *p = [
                    x + ((y / (40.0 * u) + seed).sin() + 0.4 * (y / (13.0 * u) + seed * 2.0).sin())
                        * 4.0
                        * u,
                    y,
                ];
            }
            pen.line(&pts, 0.9 * k, RUNOFF);
        }
    }
}

fn far(pen: &mut Pen, at: &Layout, s: &Storm, r: f32) {
    let k = at.k;
    let u = at.unit() / 390.0;
    let cx = s.x * at.w;
    let cy = at.far_top - 40.0 * u;
    cloud(pen, at, [cx, cy], 90.0 * u, 26.0 * u, r);
    for _ in 0..(26.0 * r) as usize {
        let x = cx + pen.rng.signed() * 40.0 * u;
        let y0 = cy + pen.rng.uniform() * 20.0 * u;
        let y1 = (y0 + (8.0 + 14.0 * pen.rng.uniform()) * u).min(at.far_top);
        pen.stroke([x, y0], [x - 2.0 * u, y1], 0.35 * k, SCRATCH);
    }
}

/// The front of the dark water: where, along each row, it gives way to the water ahead of it, a pale
/// curl drawn in pen, so the wave can be watched coming down the river.
pub fn front(pen: &mut Pen, at: &Layout, river: &River) {
    let k = at.k;
    let u = at.unit() / 390.0;
    for j in (1..NY).step_by(2) {
        let v = (j as f32 + 0.5) / NY as f32;
        for i in 1..NX {
            let (_, a) = river.dye(i - 1, j);
            let (_, b) = river.dye(i, j);
            if a > 0.4 && b < 0.4 && a - b > 0.06 {
                let x = (i as f32 - 0.5 + (a - 0.4) / (a - b).max(1e-3) - 0.5) / NX as f32;
                let p = at.on_river(x, v);
                let sc = at.scale(v);
                let l = 16.0 * u * sc;
                pen.line(
                    &[
                        [p[0] - l, p[1] + 1.0 * u * sc],
                        [p[0] - l * 0.3, p[1] - 1.5 * u * sc],
                        [p[0] + l * 0.2, p[1] - 0.5 * u * sc],
                        [p[0] + l * 0.4, p[1] + 1.0 * u * sc],
                    ],
                    (0.4 + 0.4 * sc) * k,
                    [0.80, 0.84, 0.82],
                );
                break;
            }
        }
    }
}

/// While the dark water is on its way, the upstream edge of the river darkens in pen hatching, thicker as
/// it comes: something is coming down the river.
pub fn coming(pen: &mut Pen, at: &Layout, river: &River) {
    let c = river.coming();
    if c <= 0.0 {
        return;
    }
    let k = at.k;
    let n = (4.0 + 22.0 * c * c) as usize;
    let reach = 0.02 + 0.07 * c;
    for _ in 0..n {
        let v = pen.rng.uniform();
        let x = pen.rng.uniform() * reach;
        let p = at.on_river(x, v);
        let l = 9.0 * at.unit() / 390.0 * at.scale(v);
        pen.stroke(
            [p[0] - l, p[1]],
            [p[0] + l, p[1] - 0.5 * l],
            (0.5 + 0.5 * c) * k,
            [0.06, 0.08, 0.10],
        );
    }
}
