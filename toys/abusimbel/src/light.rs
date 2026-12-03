//! The sunlight, as the second exposure. A 1930s cartoon studio lit a beam by shooting the frame twice: once
//! as painted, once through a matte cut in the beam's shape with the lamps turned up, so the paint under the
//! matte comes out brighter (a burn-in), and a gauze or a smear of grease on glass for the glow in the air.
//! Here the matte is cut where the sun really reaches (`sun::light`, sampled across the screen on a coarse
//! grid of soft dabs: its edges are as soft as the sun's half degree makes them), and the air's glow is a
//! stack of gauze slices across the beam, one every half metre down the passage.

use crate::brush::Brush;
use crate::sun::{self, Ball, Beam};
use crate::view::{View, EYE};

/// The grid the matte is cut on (points).
const CELL: f64 = 3.0;

/// Cuts the sunlight's matte for the beam now, the balls in its way casting shadows: a soft dab (x, y px,
/// light 0..1) wherever the sun reaches, into `out`; returns how much of the sanctuary's back wall is lit
/// (0..1), for the bounce of light off it. (The simulation's side: run once a drawing, in `update`.)
pub fn cut(v: &View, beam: &Beam, balls: &[Ball], doors: bool, out: &mut Vec<[f32; 3]>) -> f32 {
    out.clear();
    if beam.power <= 0.0 {
        return 0.0;
    }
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
            let l = sun::light_through(p, beam, shadowed, doors);
            if kind == 4 && p[2] > 59.0 {
                back += l;
                back_n += 1.0;
            }
            if l > 0.01 {
                out.push([x as f32, y as f32, l as f32]);
            }
        }
    }
    if back_n > 0.0 {
        (back / back_n * 3.0).min(1.0) as f32
    } else {
        0.0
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
                let a_z = 0.013 * strength * beam.power as f32;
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
