//! What doesn't move, laid on the glass first, as a painter lays the ground: the evening sky, the willows
//! on the far meadows, the meadow on the near bank with its path and buttercups, the sedge along the
//! water, the far bank, and the gravel bed of the stream under the water. Laid once for a size of glass,
//! a fingertip's dab at a time (`dabs`): each a short soft stroke, turned the way a finger sweeps there
//! (along the grass, across the sky, down the stream), its colour the place's own a little varied, as no
//! two dabs of paint are the same. The stream's shader (`glass.wgsl`) reads it and moves the water over it.

use crate::river::{self, View};
use crate::scene::oil;
use toy_kit::paint::Painter;

fn hash(x: f64, y: f64) -> f64 {
    let s = (x * 127.1 + y * 311.7).sin() * 43_758.545_3;
    s - s.floor()
}

fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let (u, v) = (f * f * (3.0 - 2.0 * f), g * g * (3.0 - 2.0 * g));
    let a = hash(i, j) + (hash(i + 1.0, j) - hash(i, j)) * u;
    let b = hash(i, j + 1.0) + (hash(i + 1.0, j + 1.0) - hash(i, j + 1.0)) * u;
    a + (b - a) * v
}

fn fbm(x: f64, y: f64) -> f64 {
    0.55 * noise(x, y)
        + 0.3 * noise(x * 2.1 + 3.1, y * 2.1 + 1.7)
        + 0.15 * noise(x * 4.3 + 7.0, y * 4.3 + 2.0)
}

fn mix3(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    let k = k.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let k = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Where the sky's band ends and the willows' line is, down the glass (points).
pub fn hedge(v: &View, x: f64) -> f64 {
    let h = v.size[1];
    h * 0.115 + h * 0.02 * (0.5 + 0.5 * (x * 0.03).sin() * (x * 0.011 + 1.0).cos())
}

/// The ground's colour at a point of the glass (points), and the way a finger would sweep there (radians).
pub fn colour(v: &View, q: [f64; 2]) -> ([f64; 3], f64) {
    let hedge = hedge(v, q[0]);
    // the crowns of the willows and the poplars rise over the line, in round lumps
    let x = q[0];
    let crown =
        ((x * 0.045).sin() + 0.6 * (x * 0.13 + 1.0).sin() + 0.3 * (x * 0.31).sin()).max(0.0);
    let crowns = hedge - v.size[1] * 0.018 * crown;
    if q[1] < crowns {
        let h = q[1] / hedge.max(1.0);
        let sky = mix3([0.66, 0.74, 0.80], [1.0, 0.82, 0.52], smooth(0.1, 0.95, h));
        let dx = (q[0] - v.size[0] * 0.56) / v.size[0];
        let sun = (-(dx * dx + (h - 0.86).powi(2) * 0.3) / 0.006).exp();
        let c = mix3(sky, [1.0, 0.95, 0.78], sun);
        return (c, 0.05 * (q[0] * 0.02).sin());
    }
    if q[1] < hedge + v.size[1] * 0.03 {
        let w = fbm(q[0] * 0.05, q[1] * 0.05);
        if q[1] < hedge {
            let lit = smooth(crowns + 10.0, crowns, q[1]);
            let c = mix3([0.18, 0.24, 0.16], [0.52, 0.44, 0.24], lit * 0.6 + 0.2 * w);
            // dabbed across, so no stroke sticks up into the sky
            return (c, 0.25 * (q[0] * 0.07).sin());
        }
        // the willows and the poplars on the far meadows, in round dabs
        return (
            mix3([0.16, 0.22, 0.15], [0.34, 0.40, 0.24], w),
            0.25 * (q[0] * 0.07).sin(),
        );
    }
    let p = v.plan(q);
    let (x, y) = (p[0], p[1]);
    let near = river::near_edge(y);
    let far = river::far_edge(y);
    if x > near && x < far {
        // the gravel bed, olive and gold, darker where it is deep
        let depth = smooth(0.0, 2.5, (x - near).min(far - x));
        let g = fbm(x * 2.2, y * 1.6);
        let mut c = mix3(
            [0.70, 0.62, 0.38],
            [0.30, 0.36, 0.26],
            depth * 0.85 + 0.15 * g,
        );
        let stone = 0.82 + 0.3 * noise(x * 4.0, y * 2.5);
        c = c.map(|k| k * stone);
        return (c, std::f64::consts::FRAC_PI_2);
    }
    let g = fbm(x * 1.3, y * 0.9);
    let mut c = mix3([0.40, 0.52, 0.22], [0.64, 0.64, 0.30], g);
    let edge = if x <= near { near - x } else { x - far };
    if x <= near {
        let path = smooth(
            0.6,
            0.2,
            (x + 2.4 + 0.3 * (y * 0.2).sin() - river::bend(y) * 0.9).abs(),
        );
        c = mix3(c, [0.72, 0.68, 0.44], path * 0.55);
    } else {
        c = mix3(c, [0.24, 0.32, 0.16], smooth(0.0, 1.8, edge));
    }
    let sedge = smooth(0.8, 0.0, edge) * (0.6 + 0.4 * noise(y * 9.0, x * 2.0));
    c = mix3(c, [0.24, 0.30, 0.13], sedge * 0.75);
    // the grass leans: strokes along it, turning slowly over the meadow
    let a = 1.2 + 1.4 * (fbm(x * 0.25, y * 0.25) - 0.5) + if sedge > 0.3 { 0.4 } else { 0.0 };
    (c, a)
}

/// The dabs that lay the ground for a glass `size` (paint px) at `k` paint px a point.
pub fn dabs(p: &mut Painter, v: &View, k: f64, size: [u32; 2]) {
    let step = (5.5 * k).max(2.0);
    let (w, h) = (size[0] as f64, size[1] as f64);
    // a wash first, so no glass shows between dabs
    let mut j = 0.0;
    let mut row = 0u32;
    while j < h + step {
        let mut i = if row.is_multiple_of(2) {
            0.0
        } else {
            step * 0.5
        };
        while i < w + step {
            let q = [i / k, j / k];
            let (c, _) = colour(v, q);
            p.disc(
                [i as f32, j as f32],
                (step * 0.9) as f32,
                (step * 0.6) as f32,
                oil(f3(c), 1.0),
            );
            i += step;
        }
        j += step * 0.85;
        row += 1;
    }
    // then the fingers: short soft strokes, a little varied in colour and turn
    let fine = step * 0.75;
    let mut j = 0.0;
    while j < h + fine {
        let mut i = 0.0;
        while i < w + fine {
            let (jx, jy) = (hash(i, j) - 0.5, hash(j, i + 3.0) - 0.5);
            let at = [i + jx * fine, j + jy * fine];
            let q = [at[0] / k, at[1] / k];
            let (c, a) = colour(v, q);
            let a = a + (hash(i + 9.0, j) - 0.5) * 0.6;
            // the sky is laid in long level sweeps, the land in short ones
            let sky = q[1] < hedge(v, q[0]) - v.size[1] * 0.02;
            let spread = if sky { 0.07 } else { 0.2 };
            let vary = 1.0 - spread * 0.5 + spread * hash(i + 1.7, j + 5.3);
            let warm = (hash(j + 2.0, i) - 0.5) * 0.05;
            let c = [c[0] * vary + warm, c[1] * vary, c[2] * vary - warm];
            let len = fine * (1.1 + 0.9 * hash(i, j + 7.0)) * if sky { 2.4 } else { 1.0 };
            let (dx, dy) = (a.cos() * len, a.sin() * len);
            p.line(
                [(at[0] - dx) as f32, (at[1] - dy) as f32],
                [(at[0] + dx) as f32, (at[1] + dy) as f32],
                (fine * 0.45) as f32,
                (fine * 0.35) as f32,
                oil(f3(c), 0.85),
            );
            i += fine;
        }
        j += fine;
    }
    buttercups(p, v, k);
}

fn f3(c: [f64; 3]) -> [f32; 3] {
    [
        c[0].clamp(0.0, 1.0) as f32,
        c[1].clamp(0.0, 1.0) as f32,
        c[2].clamp(0.0, 1.0) as f32,
    ]
}

/// Buttercups in the meadow: a dab of yellow each, thicker toward the water.
fn buttercups(p: &mut Painter, v: &View, k: f64) {
    for n in 0..260 {
        let x = -4.5 + 9.0 * hash(n as f64, 1.3);
        let y = -9.0 + 34.0 * hash(2.7, n as f64);
        if x > river::near_edge(y) - 0.2 {
            continue;
        }
        let q = v.at([x, y, 0.0]);
        if q[1] < hedge(v, q[0]) + v.size[1] * 0.03 {
            continue;
        }
        let r = (1.3 * v.shrink(y) * k) as f32;
        p.disc(
            [(q[0] * k) as f32, (q[1] * k) as f32],
            r,
            r * 0.6,
            oil([0.98, 0.82, 0.22], 0.95),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_point_of_the_glass_has_a_colour() {
        let v = View::new([393.0, 852.0]);
        for i in 0..40 {
            for j in 0..80 {
                let (c, a) = colour(&v, [i as f64 * 10.0, j as f64 * 10.7]);
                assert!(c.iter().all(|x| x.is_finite()) && a.is_finite());
            }
        }
    }
}
