//! The bay's block: Post Office Bay's water before Floreana and its beach, where the barrel stands
//! (`designs.rs` holds the others).

use crate::designs::{ellipse, path, Design, Stuff};

/// A stroke's outline: `pts` widened by `half(u)` either side (u: 0..1 along it).
fn strip(pts: &[[f32; 2]], half: &dyn Fn(f32) -> f32) -> Vec<[f32; 2]> {
    let n = pts.len();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let a = pts[i.saturating_sub(1)];
        let b = pts[(i + 1).min(n - 1)];
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let nrm = [-d[1] / l, d[0] / l];
        let h = half(i as f32 / (n - 1).max(1) as f32);
        let p = pts[i];
        left.push([p[0] + nrm[0] * h, p[1] + nrm[1] * h]);
        right.push([p[0] - nrm[0] * h, p[1] - nrm[1] * h]);
    }
    right.reverse();
    left.extend(right);
    left
}

/// Post Office Bay from the sea: the water cut as a wood engraver cuts a sea, in broken lines of waves
/// that stand and print, fine and close at the horizon, heavier and further apart toward the eye; on the
/// right the bay's beach comes round, its edge a heavier line with the wet sand's line inside it and a
/// little shingle stippled at the foot, where the barrel stands. Drawn for the toy; no log's box held a bay.
pub fn bay() -> Design {
    let aspect = 0.15_f32;
    let mut r = crate::noise::Rng::new(0xBA7);
    // the shore: where the beach meets the water, coming up from the foot and lying low along the right
    const SHORE: [[f32; 2]; 6] = [
        [0.54, 0.0],
        [0.60, 0.026],
        [0.68, 0.042],
        [0.78, 0.052],
        [0.90, 0.057],
        [1.0, 0.059],
    ];
    let top = SHORE[SHORE.len() - 1][1];
    let shore = |y: f32| -> f32 {
        if y >= top {
            return 2.0;
        }
        SHORE.windows(2).find(|w| y <= w[1][1]).map_or(1.0, |w| {
            let k = (y - w[0][1]) / (w[1][1] - w[0][1]).max(1e-6);
            w[0][0] + (w[1][0] - w[0][0]) * k
        })
    };
    let mut fill = Vec::new();
    let lines = 15;
    for i in 0..lines {
        let t = i as f32 / (lines - 1) as f32;
        let y = aspect * 0.985 * (1.0 - t.powf(1.5)) + 0.004;
        let thick = 0.0008 + 0.0027 * t;
        let amp = 0.0006 + 0.0028 * t;
        let freq = 70.0 - 40.0 * t;
        let end = shore(y).min(1.0);
        let mut x = r.range(0.0, 0.04);
        while x < end - 0.02 {
            let len = r.range(0.04, 0.16) * (0.6 + 0.6 * t);
            let x1 = (x + len).min(end);
            let ph = r.range(0.0, std::f32::consts::TAU);
            let pts: Vec<[f32; 2]> = (0..=16)
                .map(|k| {
                    let xx = x + (x1 - x) * k as f32 / 16.0;
                    [xx, y + amp * (xx * freq + ph).sin()]
                })
                .collect();
            fill.push(strip(&pts, &|u| {
                thick * (std::f32::consts::PI * u).sin().max(0.15).sqrt()
            }));
            x = x1 + r.range(0.008, 0.035) * (1.4 - t);
        }
    }
    // the beach's edge, the wet sand's line just inside it, the sand shaded in short level strokes thinning
    // away from the water, and a little shingle
    let edge = path(&SHORE, 6);
    fill.push(strip(&edge, &|u| 0.0042 * (1.0 - 0.45 * u)));
    let wet: Vec<[f32; 2]> = edge
        .iter()
        .filter(|p| p[0] > 0.58)
        .map(|p| [p[0] + 0.01, p[1] - 0.009])
        .collect();
    fill.push(strip(&wet, &|u| 0.0016 * (1.0 - 0.4 * u)));
    for _ in 0..26 {
        let y = r.range(0.004, 0.042);
        let x0 = shore(y + 0.012) + r.range(0.01, 0.12);
        let len = r.range(0.012, 0.035);
        if x0 + len < 0.99 {
            let pts = [[x0, y], [x0 + len * 0.5, y + 0.0015], [x0 + len, y]];
            fill.push(strip(&pts, &|u| {
                0.0011 * (std::f32::consts::PI * u).sin().max(0.2)
            }));
        }
    }
    for _ in 0..24 {
        let y = r.range(0.0, 0.02);
        let x = r.range(shore(y) + 0.05, 1.0);
        if x < 0.99 {
            let rr = r.range(0.0012, 0.0028);
            fill.push(ellipse([x, y], [rr, rr * 1.1], 6));
        }
    }
    Design {
        aspect,
        width_pt: 300.0,
        stuff: Stuff::Wood,
        fill,
        holes: vec![],
        cuts: vec![],
    }
}
