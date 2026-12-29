//! The set's ground as one pressed and smoothed sheet of plasticine (drawn by ground.wgsl): a mesh over the
//! gorge, finest where the camera is near and coarse at the back of the set, coloured by what it is (the
//! season's hill, the walls' grey rock, the mountains' snow).

use crate::set::{ground, hill, lip, river_x, smooth, Rng};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct GV {
    pub p: [f32; 4],
    pub n: [f32; 4],
    pub c: [f32; 4],
}

/// The rows across the gorge, each as (a fraction of the lip's half-width, metres beyond it): close
/// together on the walls, wider apart into the hills. The lip itself is a row, so its edge is smooth.
fn rows() -> Vec<(f64, f64)> {
    let mut side = vec![];
    for k in 0..=36 {
        side.push((k as f64 / 36.0, 0.0));
    }
    let mut d: f64 = 0.5;
    while d < 220.0 {
        side.push((1.0, d));
        d += if d < 8.0 {
            0.5
        } else if d < 26.0 {
            1.4
        } else {
            3.0 + (d - 26.0) * 0.06
        };
    }
    let mut out: Vec<(f64, f64)> = side.iter().rev().map(|&(f, a)| (-f, -a)).collect();
    out.extend(side.into_iter().skip(1));
    out
}

/// The columns along the gorge (z, m).
fn cols() -> Vec<f64> {
    let mut out = vec![];
    let mut z: f64 = -70.0;
    while z < 200.0 {
        out.push(z);
        let a = z.abs();
        z += if a < 25.0 {
            0.7
        } else {
            0.7 + (a - 25.0) * 0.05
        };
    }
    out
}

fn height(s: f64, z: f64) -> f64 {
    ground(s, lip(z), z)
}

/// Builds the ground's mesh for a season.
pub fn mesh(dry: f32, verts: &mut Vec<GV>, idx: &mut Vec<u32>) {
    verts.clear();
    idx.clear();
    let rs = rows();
    let cs = cols();
    let mut r = Rng::new(0x5e7);
    for &z in &cs {
        let xr = river_x(z);
        let w = lip(z);
        for &(f, add) in &rs {
            let s = f * w + add;
            let y = height(s, z);
            let e = 0.3;
            let dx = (height(s + e, z) - height(s - e, z)) / (2.0 * e);
            let dz = (height(s, z + e) - height(s, z - e)) / (2.0 * e);
            let n = [-dx, 1.0, -dz];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let steep = (dx * dx + dz * dz).sqrt();
            let mut c_m = colour(y, steep, dry, &mut r);
            if f >= 1.0 && add > 0.0 && c_m.1 == 0.0 {
                c_m.0 = field(add, z, dry, c_m.0);
            }
            let (c, mat) = c_m;
            verts.push(GV {
                p: [(xr + s) as f32, y as f32, z as f32, mat],
                n: [
                    (n[0] / l) as f32,
                    (n[1] / l) as f32,
                    (n[2] / l) as f32,
                    (r.unit() * 50.0) as f32,
                ],
                c: [c[0], c[1], c[2], 0.0],
            });
        }
    }
    let w = rs.len() as u32;
    for j in 0..cs.len() as u32 - 1 {
        for i in 0..w - 1 {
            let a = j * w + i;
            let (b, c, d) = (a + 1, a + w, a + w + 1);
            idx.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
}

/// What the ground is at a height and steepness: the river's stones, the walls' rock, the season's
/// slopes, the mountains' snow.
fn colour(y: f64, steep: f64, dry: f32, r: &mut Rng) -> ([f32; 3], f32) {
    if y > 60.0 {
        let k = smooth((y - 60.0) / 25.0) as f32;
        let h = hill(dry, r);
        let snow = [0.94, 0.94, 0.95];
        return (
            [
                h[0] + (snow[0] - h[0]) * k,
                h[1] + (snow[1] - h[1]) * k,
                h[2] + (snow[2] - h[2]) * k,
            ],
            0.0,
        );
    }
    if y <= crate::set::RIVER_Y + 0.01 {
        // the river: blue-green clay under crumpled cellophane
        return ([0.12, 0.27, 0.3], 4.0);
    }
    if steep > 0.9 && y < -0.6 || y < crate::set::RIVER_Y + 1.2 {
        // the walls' rock, banded as it was laid down, browner high up where soil washes over it
        let band = ((y * 0.7).sin() * 0.5 + 0.5) as f32;
        let v = 0.38 + 0.08 * band + 0.06 * r.unit() as f32;
        let soil = smooth((y + 6.0) / 6.0) as f32;
        let h = hill(dry, r);
        let rock = [v * 1.06, v * 0.95, v * 0.84];
        let mut c = [0.0; 3];
        for k in 0..3 {
            c[k] = rock[k] + (h[k] * 0.8 - rock[k]) * soil * 0.6;
        }
        return (c, 2.0);
    }
    (hill(dry, r), 0.0)
}

/// The far bank's fields between the walls (set.rs › far_bank): each plot its own crop, stubble or
/// ploughed earth, pressed into the sheet in its own clay.
fn field(u: f64, z: f64, dry: f32, hill: [f32; 3]) -> [f32; 3] {
    let band = crate::set::WALLS
        .iter()
        .filter(|&&b| u > b + 0.6 * (z / 4.0).sin())
        .count()
        + usize::from(u > 30.0);
    if band == 0 || band >= 3 || z.abs() > 24.0 {
        return hill;
    }
    let plot = ((z + 30.0) / (7.0 + band as f64 * 2.0) + band as f64 * 0.5).floor() as i64;
    let k = (plot * 7 + band as i64 * 3).rem_euclid(4);
    let wet = 1.0 - dry;
    match k {
        // ploughed earth
        0 => [0.46, 0.32, 0.22],
        // potatoes or beans in leaf (green in the rains, browner in the dry)
        1 => [0.36 + 0.2 * dry, 0.48 - 0.06 * dry, 0.22],
        // barley stubble, gold
        2 => [0.8, 0.66 + 0.04 * wet, 0.36],
        _ => hill,
    }
}
