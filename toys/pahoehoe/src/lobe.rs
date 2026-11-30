//! A toe's cut shape: not one smooth strip but a run of round dots along it (Smith's stencils were gummed
//! dots), of different sizes, a little off the line, swelling to the bud at its end, so each toe comes out
//! lumpy and its own; and the ropes of a chilling skin, arcs bowed toward where the toe was going, as
//! pāhoehoe's skin wrinkles when the lava under it drags it on.

use crate::flow::Toe;
use crate::stencil::hash;

/// Dots along the toe: (centre, radius), points; at most `MAX_DOTS`.
pub const MAX_DOTS: usize = 7;

pub fn dots(toe: &Toe) -> ([([f32; 2], f32); MAX_DOTS], usize) {
    let mut out = [([0.0f32; 2], 0.0f32); MAX_DOTS];
    let d = [toe.tip[0] - toe.root[0], toe.tip[1] - toe.root[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let r = toe.r.max(0.5);
    let n = (2 + (len / (r * 0.7)) as usize).min(MAX_DOTS);
    let dir = if len > 1e-3 {
        [d[0] / len, d[1] / len]
    } else {
        toe.dir
    };
    let nrm = [-dir[1], dir[0]];
    for (i, o) in out.iter_mut().enumerate().take(n) {
        // dots keep their places as the toe grows: one every so far from the root, the last at the bud
        let step = r * 0.7;
        let u = if i == n - 1 {
            1.0
        } else {
            (i as f32 * step / len.max(1e-3)).min(1.0)
        };
        let id = toe.id.wrapping_mul(16).wrapping_add(i as u32);
        // the neck narrower, the bud the fattest; each dot its own size and a little off the line
        let swell = 0.62 + 0.38 * u;
        let rr = r * swell * (0.85 + 0.3 * hash(id, 3));
        let side = (hash(id, 4) - 0.5) * r * 0.5 * (1.0 - u * 0.6);
        let along = len * u - if i == n - 1 { rr * 0.15 } else { 0.0 };
        *o = (
            [
                toe.root[0] + dir[0] * along + nrm[0] * side,
                toe.root[1] + dir[1] * along + nrm[1] * side,
            ],
            rr,
        );
    }
    (out, n)
}

/// The ropes on a toe's skin: up to three arcs, each four segments (a, b) bowed toward the tip.
pub fn ropes(toe: &Toe) -> ([[[f32; 2]; 5]; 3], usize) {
    let mut out = [[[0.0f32; 2]; 5]; 3];
    let d = [toe.tip[0] - toe.root[0], toe.tip[1] - toe.root[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let r = toe.r;
    if r < 6.0 || len < r * 0.5 {
        return (out, 0);
    }
    let dir = [d[0] / len, d[1] / len];
    let nrm = [-dir[1], dir[0]];
    let n = (1 + (len / (r * 0.9)) as usize).min(3);
    for (j, arc) in out.iter_mut().enumerate().take(n) {
        let id = toe.id.wrapping_mul(8).wrapping_add(j as u32);
        let u = 0.3 + 0.55 * (j as f32 + hash(id, 5) * 0.6) / n as f32;
        let c = [toe.root[0] + d[0] * u, toe.root[1] + d[1] * u];
        let half = r * (0.5 + 0.2 * hash(id, 6));
        let bow = r * (0.25 + 0.2 * hash(id, 7));
        for (k, p) in arc.iter_mut().enumerate() {
            let s = k as f32 / 2.0 - 1.0;
            let back = bow * (1.0 - s * s);
            *p = [
                c[0] + nrm[0] * s * half + dir[0] * back,
                c[1] + nrm[1] * s * half + dir[1] * back,
            ];
        }
    }
    (out, n)
}
