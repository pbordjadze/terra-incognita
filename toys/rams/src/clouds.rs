//! Clouds drifting between the ledge and the valley floor: from this high the weather goes by below you.
//! Each is a flat wash, its top lit cream on the west and lilac-grey in shade on the east (and all grey
//! where it drifts into the mountain's shadow), with its shadow on the valley floor laid east of it. They
//! pass under the bench, which is laid over them (`layer.rs`).

use crate::brush::{hex, mix, scale, Hand, Rng};
use crate::ground::blob;
use crate::view::View;

/// Each cloud: across the valley (m), its size (m), where it starts along the ledge (m), its speed (m/s).
const CLOUDS: [(f64, f64, f64, f64); 4] = [
    (-1.8, 0.62, -1.5, 0.11),
    (1.9, 0.55, 2.0, 0.08),
    (-2.05, 0.4, 3.6, 0.13),
    (1.7, 0.36, -3.4, 0.1),
];

/// How far east a cloud's shadow falls on the valley floor (m, as the screen draws it).
const SHADOW: f64 = 0.42;

pub fn paint(h: &mut Hand, v: &View, t: f64) {
    let span = crate::view::LONG + 3.0;
    h.wash = 1.0;
    h.grain = 0.04;
    h.rag = 0.15;
    h.dry = 0.0;
    for (k, &(x, size, s0, speed)) in CLOUDS.iter().enumerate() {
        let s = (s0 + speed * t + span * 0.5).rem_euclid(span) - span * 0.5;
        // the same cloud every sheet (its lobes seeded by which it is), painted afresh each time
        let mut r = Rng::new(100 + k as u64);
        let lobes: Vec<([f64; 2], f64)> = (0..5)
            .map(|j| {
                let u = j as f64 / 4.0 - 0.5;
                let c = [
                    s + u * size * 2.0 + r.signed() * 0.08,
                    x + r.signed() * size * 0.25,
                ];
                (c, size * r.range(0.45, 0.7) * (1.0 - u.abs() * 0.6))
            })
            .collect();
        for &(c, rr) in &lobes {
            let o = blob(&mut r, [c[0], c[1] + SHADOW], [rr * 1.15, rr], 26);
            let px: Vec<[f64; 2]> = o.iter().map(|p| v.px(p[0], p[1])).collect();
            // the floor where the cloud's shadow lies, painted darker and cooler: opaque, as gouache is
            let vv = *v;
            h.shape(
                &px,
                v.along,
                v.len(0.05),
                |_, p| {
                    let g = vv.ground(p);
                    mix(
                        scale(crate::ground::floor(g[0], g[1]), 0.72),
                        hex(0x55546e),
                        0.2,
                    )
                },
                1.0,
            );
        }
        let in_shadow = x > 0.3;
        for &(c, rr) in &lobes {
            let o = blob(&mut r, c, [rr * 1.15, rr], 26);
            let px: Vec<[f64; 2]> = o.iter().map(|p| v.px(p[0], p[1])).collect();
            let vv = *v;
            h.shape(
                &px,
                v.along,
                v.len(0.05),
                |_, p| {
                    let g = vv.ground(p);
                    let east = ((g[1] - c[1]) / rr * 0.6 + 0.5).clamp(0.0, 1.0);
                    if in_shadow {
                        mix(hex(0xaeaec2), hex(0x8b8ca6), east)
                    } else {
                        mix(hex(0xf3ecda), hex(0xc4bdcb), east * east)
                    }
                },
                1.0,
            );
        }
    }
}
