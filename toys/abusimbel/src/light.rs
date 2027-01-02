//! The sunlight, as the second exposure. A 1930s cartoon studio lit a beam by shooting the frame twice: once
//! as painted, once through a matte cut in the beam's shape with the lamps turned up, so the paint under the
//! matte comes out brighter (a burn-in), and a gauze or a smear of grease on glass for the glow in the air.
//! Here the matte is cut where the sun really reaches (`sun::light`, sampled across the screen on a coarse
//! grid of soft dabs: its edges are as soft as the sun's half degree makes them), and the air's glow is a
//! stack of gauze slices across the beam, one every half metre down the passage, with rays and dust in it:
//! the dust in the air is uneven, so the beam shows as streaks running back from the lit wall toward the
//! door behind us, and a few motes turning in it.

use crate::brush::{Brush, Rng};
use crate::sun::{self, Ball, Beam};
use crate::view::{View, EYE};

/// The grid the matte is cut on (points).
const CELL: f64 = 4.0;

/// Cuts the sunlight's matte for the beam now, the balls in its way casting shadows: a soft dab (x, y px,
/// light 0..1) wherever the sun reaches, into `out`; returns how much of the sanctuary's back wall is lit
/// (0..1), for the bounce of light off it, and the lit patch on that wall (x0, x1, y0, y1 in metres).
/// (The simulation's side: run once a drawing, in `update`.)
pub fn cut(
    v: &View,
    beam: &Beam,
    balls: &[Ball],
    doors: bool,
    boil: u64,
    out: &mut Vec<[f32; 3]>,
) -> (f32, Option<[f64; 4]>) {
    out.clear();
    if beam.power <= 0.0 {
        return (0.0, None);
    }
    let mut patch: Option<[f64; 4]> = None;
    let cell = CELL * v.ppp;
    let (nx, ny) = (
        (v.size[0] / cell).ceil() as i32,
        (v.size[1] / cell).ceil() as i32,
    );
    let mut back = 0.0;
    let mut back_n = 0.0;
    for j in 0..ny {
        let y = (j as f64 + 0.5) * cell;
        for i in 0..nx {
            let x = (i as f64 + 0.5) * cell;
            let (p, kind) = v.surface([x, y]);
            // a surface turned away from the light, or the ceiling, never sees the sun
            let faces = match kind {
                1 => false,
                2 => beam.tx < 0.0,
                3 => beam.tx > 0.0,
                _ => true,
            };
            if !faces {
                continue;
            }
            let shadowed = if kind == 4 || kind == 0 && p[2] > 52.0 {
                balls
            } else {
                &[][..]
            };
            // the matte's edge, cut by hand with scissors: ragged, a little different each drawing
            let (dx, dy) = ragged(i, j, boil);
            let q = if kind == 0 {
                [p[0] + dx, p[1], p[2] + dy * 2.5]
            } else {
                [p[0] + dx, p[1] + dy, p[2]]
            };
            // and cut hard: the soft sun's edge becomes the scissors' line
            let l = sun::light_through(q, beam, shadowed, doors);
            let l = if l > 0.0 && l < 1.0 {
                let s = ((l - 0.3) / 0.4).clamp(0.0, 1.0);
                s * s * (3.0 - 2.0 * s)
            } else {
                l
            };
            if kind == 4 && p[2] > 59.0 {
                back += l;
                back_n += 1.0;
                if l > 0.5 {
                    let q = patch.get_or_insert([p[0], p[0], p[1], p[1]]);
                    *q = [
                        q[0].min(p[0]),
                        q[1].max(p[0]),
                        q[2].min(p[1]),
                        q[3].max(p[1]),
                    ];
                }
            }
            if l > 0.01 {
                out.push([x as f32, y as f32, l as f32]);
            }
        }
    }
    let bounce = if back_n > 0.0 {
        (back / back_n * 3.0).min(1.0) as f32
    } else {
        0.0
    };
    (bounce, patch)
}

/// How far the matte's edge is pushed at grid cell (i, j) (m across, m up): a coarse wobble the scissors
/// made, the same each drawing, and a fine one that boils, as a matte cut again each drawing does.
fn ragged(i: i32, j: i32, boil: u64) -> (f64, f64) {
    let coarse = |s: u64| noise(i as f64 / 5.0, j as f64 / 5.0, s);
    let fine = |s: u64| {
        noise(
            i as f64 / 1.7,
            j as f64 / 1.7,
            s ^ boil.wrapping_mul(0x9E37),
        )
    };
    (
        0.09 * coarse(11) + 0.05 * fine(12),
        0.07 * coarse(13) + 0.04 * fine(14),
    )
}

/// Value noise, -1..1, smooth between whole numbers.
fn noise(x: f64, y: f64, seed: u64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let h = |a: f64, b: f64| {
        let mut v = (a as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (b as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
        v ^= v >> 29;
        v = v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        v ^= v >> 32;
        (v >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let top = h(xi, yi) + (h(xi + 1.0, yi) - h(xi, yi)) * sx;
    let bot = h(xi, yi + 1.0) + (h(xi + 1.0, yi + 1.0) - h(xi, yi + 1.0)) * sx;
    top + (bot - top) * sy
}

/// Back from a point on the lit wall toward the sun, `s` metres along the axis.
fn back_from(p: [f64; 3], beam: &Beam, s: f64) -> [f64; 3] {
    [p[0] - s * beam.tx, p[1] + s * beam.ty, p[2] - s]
}

/// The rays: streaks of brighter dust running from the lit patch on the wall back toward the door behind
/// us, each a line along the light (so they all point to one vanishing point, as a beam's rays do), wider
/// as they come nearer, each brightening and dimming as its dust drifts.
pub fn rays(b: &mut Brush, v: &View, beam: &Beam, patch: Option<[f64; 4]>, t: f64, doors: bool) {
    let Some([x0, x1, y0, y1]) = patch else {
        return;
    };
    if beam.power <= 0.0 {
        return;
    }
    let mut r = Rng::new(0x5_0A7);
    for i in 0..26 {
        let (u, w) = (r.unit() as f64, r.unit() as f64);
        let width = 0.012 + 0.035 * r.unit() as f64;
        let phase = r.unit() as f64 * 6.3;
        let p = [x0 + u * (x1 - x0), y0 + w * (y1 - y0), sun::BACK - 0.4];
        if sun::light_through(p, beam, &[], doors) < 0.5 {
            continue;
        }
        let a = (0.5 + 0.5 * (t * 0.45 + phase + i as f64).sin()).powi(2);
        let alpha = (0.15 * a * beam.power) as f32;
        if alpha < 0.004 {
            continue;
        }
        let mut s = 0.0;
        // they fade out before they reach us, so they read as rays, not as fog over the whole frame
        while s < sun::BACK - EYE[2] - 4.0 {
            let ds = 1.0 + s * 0.15;
            let (pa, pe) = (back_from(p, beam, s), back_from(p, beam, s + ds));
            let rad = (width * v.scale(pe[2])) as f32;
            let fade = (1.0 - s / (sun::BACK - EYE[2] - 4.0)) as f32;
            b.light(
                v.at(pa),
                v.at(pe),
                rad,
                rad,
                0.0,
                alpha * (0.35 + 0.65 * fade),
            );
            s += ds;
        }
    }
}

/// The dust: motes turning slowly in the beam, each lit only while it is in it.
pub fn motes(b: &mut Brush, v: &View, beam: &Beam, patch: Option<[f64; 4]>, t: f64, doors: bool) {
    let Some([x0, x1, y0, y1]) = patch else {
        return;
    };
    let mut r = Rng::new(0xD057);
    for _ in 0..48 {
        let (u, w, s) = (r.unit() as f64, r.unit() as f64, r.unit() as f64);
        let ph = r.unit() as f64 * 6.3;
        let p = back_from(
            [x0 + u * (x1 - x0), y0 + w * (y1 - y0), sun::BACK - 0.5],
            beam,
            1.0 + s * 10.0,
        );
        let q = [
            p[0] + 0.06 * (t * 0.31 + ph).sin(),
            p[1] + 0.08 * (t * 0.17 + ph * 2.0).sin(),
            p[2] + 0.1 * (t * 0.23 + ph).cos(),
        ];
        let l = sun::light_through(q, beam, &[], doors) * beam.power;
        if l < 0.2 {
            continue;
        }
        let rad = ((0.008 * v.scale(q[2])) as f32).max(0.8 * b.ppp);
        let tw = 0.6 + 0.4 * (t * 2.3 + ph * 5.0).sin();
        b.light(v.at(q), v.at(q), rad, rad, 0.0, (0.5 * l * tw) as f32);
    }
}

/// Lays the matte's dabs on the sheet (green: the second exposure's light).
pub fn matte(b: &mut Brush, v: &View, dabs: &[[f32; 3]]) {
    let cell = CELL * v.ppp;
    let r = (cell * 0.7) as f32;
    let soft = (cell * 0.65) as f32;
    for d in dabs {
        let q = [d[0], d[1]];
        b.light(q, q, r, soft, d[2], 0.0);
    }
}

/// The glow in the air: gauze slices across the beam every half metre from just ahead of us to the gods,
/// each the lit rectangle there, faint.
pub fn shaft(b: &mut Brush, v: &View, beam: &Beam, strength: f32, doors: bool) {
    if beam.power <= 0.0 || strength <= 0.0 {
        return;
    }
    let mut z = EYE[2] + 1.2;
    while z < sun::BACK - 0.3 {
        if let Some([x0, x1, top]) = sun::slice(z, beam, doors) {
            let a = v.at([x0, top, z]);
            let c = v.at([x1, 0.0, z]);
            let (w, h) = (c[0] - a[0], c[1] - a[1]);
            if w > 1.0 && h > 1.0 {
                // laid as horizontal bands, so the slice is a rectangle with soft edges
                let band = (w.min(h) * 0.5).clamp(4.0, 60.0);
                let soft = band * 0.8;
                let n = (h / band).ceil().max(1.0) as i32;
                let a_z = 0.012 * strength * beam.power as f32;
                for k in 0..n {
                    let yy = a[1] + (k as f32 + 0.5) * h / n as f32;
                    b.light(
                        [a[0] + band * 0.5, yy],
                        [c[0] - band * 0.5, yy],
                        band * 0.5,
                        soft,
                        0.0,
                        a_z,
                    );
                }
            }
        }
        z += 0.5;
    }
}
