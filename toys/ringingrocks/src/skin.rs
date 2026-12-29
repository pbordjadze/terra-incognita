//! A boulder's skin as the lens saw it in sun: the marks that make a photographed stone read as stone and
//! not as a smooth shape, all fixed to the rock (in its own frame, in metres), so a near block shows them
//! as sharply as a far one.
//!
//! - **Its surface** is never a plane: a weathered joint face warps a few centimetres over a metre and is
//!   pitted finer, so the sun catches it in small lights and shadows (`bump`, a normal tilted by the
//!   slope of a few octaves of noise).
//! - **Its grain**: diabase is pale plagioclase laths in dark pyroxene, a millimetre or two; on film, at
//!   this distance, a fine speckle.
//! - **Lichen**: crustose lichens grow in round colonies a few centimetres to a hand across, mostly on the
//!   tops, each with a dark rim where it meets the next. Their greys print far paler than the rusty rind on
//!   blue-sensitive film, so they are the stone's brightest marks (the boulders at the park are mottled
//!   with them; the colonies' sizes are drawn, not measured).
//! - **Cracks**: the rock split along its joints; a few hairline cracks run on across each block, dark
//!   with the shadow in them.

use crate::field::{hash, unit, Rock};
use crate::photo::value2;

fn value3(p: [f32; 3], seed: u32) -> f32 {
    let a = value2([p[0], p[1]], seed);
    let b = value2([p[1] + 17.3, p[2]], seed ^ 0x77);
    let c = value2([p[2] + 5.1, p[0]], seed ^ 0x99);
    (a + b + c) / 3.0
}

fn scale(p: [f32; 3], k: f32) -> [f32; 3] {
    [p[0] * k, p[1] * k, p[2] * k]
}

/// The surface's height (m) at a point of the rock's frame: a warp over the metre, pits over centimetres.
fn height(m: [f32; 3], seed: u32) -> f32 {
    0.11 * value3(scale(m, 2.2), seed)
        + 0.04 * value3(scale(m, 7.0), seed ^ 0x5A)
        + 0.011 * value3(scale(m, 23.0), seed ^ 0xA5)
}

/// The surface's slope at a point, in the rock's frame (to tilt its normal by).
pub fn bump(r: &Rock, m: [f32; 3]) -> [f32; 3] {
    let e = 0.012;
    let h = height(m, r.seed);
    let gx = (height([m[0] + e, m[1], m[2]], r.seed) - h) / e;
    let gy = (height([m[0], m[1] + e, m[2]], r.seed) - h) / e;
    let gz = (height([m[0], m[1], m[2] + e], r.seed) - h) / e;
    [gx, gy, gz]
}

/// A colony of lichen on the 2×2×2 cells round a point, cells `cell` m wide: 0 bare stone, 1 lichen,
/// -1 its dark rim; `share` of the cells hold one.
fn colony(m: [f32; 3], cell: f32, share: f32, seed: u32) -> f32 {
    let q = scale(m, 1.0 / cell);
    let base = [
        (q[0] - 0.5).floor(),
        (q[1] - 0.5).floor(),
        (q[2] - 0.5).floor(),
    ];
    let wobble = value3(scale(m, 34.0 / cell * 0.1), seed ^ 0x1C) - 0.5;
    let mut out = 0.0f32;
    for i in 0..8u32 {
        let c = [
            base[0] + (i & 1) as f32,
            base[1] + ((i >> 1) & 1) as f32,
            base[2] + ((i >> 2) & 1) as f32,
        ];
        let h = hash(
            (c[0] as i32 as u32).wrapping_mul(73_856_093)
                ^ (c[1] as i32 as u32).wrapping_mul(19_349_663)
                ^ (c[2] as i32 as u32).wrapping_mul(83_492_791)
                ^ seed,
        );
        if unit(h) > share {
            continue;
        }
        let at = [
            c[0] + 0.25 + 0.5 * unit(h ^ 1),
            c[1] + 0.25 + 0.5 * unit(h ^ 2),
            c[2] + 0.25 + 0.5 * unit(h ^ 3),
        ];
        let rad = 0.1 + 0.4 * unit(h ^ 4) * unit(h ^ 5).sqrt();
        let d = ((q[0] - at[0]).powi(2) + (q[1] - at[1]).powi(2) + (q[2] - at[2]).powi(2)).sqrt();
        let d = d / (rad * (1.0 + 0.9 * wobble));
        if d < 1.0 {
            return 1.0;
        }
        if d < 1.1 {
            out = -1.0;
        }
    }
    out
}

/// How dark a crack makes a point: 1 none, toward 0 in one.
fn cracks(r: &Rock, m: [f32; 3]) -> f32 {
    let mut k = 1.0f32;
    for i in 0..2u32 {
        let h = hash(r.seed ^ (0xC0C0 + i));
        let n = crate::field::norm([unit(h) - 0.5, (unit(h ^ 1) - 0.5) * 0.6, unit(h ^ 2) - 0.5]);
        let o = (unit(h ^ 3) - 0.5) * r.r[0];
        let wig =
            0.06 * (value3(scale(m, 4.0), h) - 0.5) + 0.01 * (value3(scale(m, 25.0), h) - 0.5);
        let d = (m[0] * n[0] + m[1] * n[1] + m[2] * n[2] - o + wig).abs();
        // each crack runs only part way across
        if value3(scale(m, 2.6), h ^ 9) < 0.52 {
            continue;
        }
        let w = 0.004 + 0.005 * unit(h ^ 4);
        if d < w {
            k = k.min(0.12 + 0.5 * d / w);
        }
    }
    k
}

/// The stone's brightness on the film before light (its albedo there), and whether it is lichen (the
/// lichen is matt and keeps its pallor in shadow).
pub fn albedo(r: &Rock, m: [f32; 3], up: f32) -> f32 {
    let s = r.seed;
    // the rind: rusty brown to weathered grey, its blotches a hand to a metre across
    let blotch = value3(scale(m, 1.6), s ^ 0x11C) - 0.5;
    let mut a = 0.085 + 0.05 * r.rind + 0.05 * blotch;
    // the grain of the stone, under the lens's softness a fine speckle
    a += 0.04 * (value3(scale(m, 55.0), s ^ 0x3D) - 0.5);
    a += 0.03 * (value3(scale(m, 16.0), s ^ 0x3E) - 0.5);
    // lichen: big colonies on the tops, small ones everywhere but under
    if up > -0.3 {
        let tops = ((up + 0.3) / 1.0).clamp(0.0, 1.0);
        // lichen takes to some stretches of a rock and not others
        let patchy = (value3(scale(m, 0.9), s ^ 0x6C) * 2.0 - 0.3).clamp(0.0, 1.0);
        let k = tops * patchy;
        let mut l = colony(m, 0.32, 0.4 * k * (0.5 + 0.7 * (1.0 - r.rind)), s ^ 0x1C);
        if l == 0.0 {
            l = colony(m, 0.13, 0.5 * k, s ^ 0x2C);
        }
        if l == 0.0 {
            l = colony(m, 0.05, 0.12 * k, s ^ 0x3C);
        }
        // and the black crusts, small dots that print darker than the rind
        if l == 0.0 && colony(m, 0.035, 0.18 * tops, s ^ 0x4D) > 0.0 {
            a *= 0.45;
        }
        if l > 0.0 {
            // its own crust: mottled, paler at its heart
            let crust = value3(scale(m, 70.0), s ^ 0x4C);
            // grown into the rind, its edge soft: it prints a little paler, never as a painted spot
            let crust_a = 0.125 + 0.07 * crust + 0.03 * r.rind + 0.04 * blotch;
            a += (crust_a - a) * 0.75;
        } else if l < 0.0 {
            a *= 0.85;
        }
    }
    // the hollows of the surface hold the dark of old leaves and soil
    let hollow = value3(scale(m, 7.0), s ^ 0x5A);
    a * cracks(r, m) * (0.7 + 0.6 * hollow)
}
