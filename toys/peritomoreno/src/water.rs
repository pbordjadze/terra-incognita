//! The water and the ice that falls into it, on the same frame as `scene.rs`: the tunnel and the Brazo
//! Rico pouring out of it, the seep under a dam that still holds, the channel after the roof has fallen,
//! the Canal de los Témpanos in front, the blocks and their splashes.

use crate::dam::ARCH_X;
use crate::needle::{Hand, ICE as BLUE, MILK};
use crate::scene::{hash, Look, K, SHORE_X, WATER_Y};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The seep: while the dam holds and the arm stands above the lake, water forced along the bed under the
/// ice comes out at its foot, a jet that grows with the head and the conduit.
pub fn seep(h: &mut Hand, l: &Look) {
    if l.p.front < 0.0 || l.p.arch > 3.0 || l.p.head < 2.0 {
        return;
    }
    let ax = SHORE_X + ARCH_X * K;
    let k = (l.p.head / 20.0).min(1.3) + l.p.arch * 0.3;
    let hole = 3.0 + 6.0 * k;
    // the dark mouth at the foot of the ice
    let pts: Vec<[f64; 2]> = (0..=10)
        .map(|i| {
            let a = PI * i as f64 / 10.0;
            [ax - hole * a.cos(), l.water - hole * 0.8 * a.sin()]
        })
        .collect();
    h.scratch(&pts, 0.9);
    let n = (6.0 + 14.0 * k) as usize;
    for i in 0..n {
        let s = hash(i as f64 * 4.3);
        let ph = (l.p.t * (1.2 + k) + s) % 1.0;
        let ang = FRAC_PI_2 + (s - 0.5) * 1.4;
        let r = hole + ph * (20.0 + 40.0 * k);
        let a = [ax + ang.cos() * r, l.water + ang.sin() * r * 0.5];
        h.scratch(&[a, [a[0] + ang.cos() * 5.0, a[1] + ang.sin() * 3.0]], 0.7);
    }
}

/// The tunnel: dark inside, the Brazo Rico's light at its far end, and its water pouring out toward you.
pub fn tunnel(h: &mut Hand, l: &Look) {
    if l.p.front < 0.0 || l.p.arch <= 0.0 {
        return;
    }
    let ax = SHORE_X + ARCH_X * K;
    let (hw, ah) = (l.p.half * K, l.p.arch * K);
    // the arch's edge, scratched hard
    let arch: Vec<[f64; 2]> = (0..=24)
        .map(|i| {
            let a = PI * i as f64 / 24.0;
            [ax - hw * a.cos(), WATER_Y - ah * a.sin()]
        })
        .filter(|q| q[1] <= l.water + 1.0)
        .collect();
    h.scratch(&arch, 1.3);
    // the far mouth: smaller, higher, its water standing at the Brazo Rico's level
    let far_h = ah * 0.42;
    let far_w = hw * 0.42;
    let far_y = (WATER_Y - l.p.head * K * 0.5).min(l.water);
    let in_far = |q: [f64; 2]| {
        let dx = (q[0] - ax) / far_w.max(0.1);
        let dy = (far_y - q[1]) / far_h.max(0.1);
        dx * dx + dy * dy < 1.0 && q[1] <= far_y
    };
    let (lo, hi) = ([ax - hw, WATER_Y - ah], [ax + hw, l.water]);
    h.bleach(lo, hi, 0.0, 2.0, 0.75, &in_far);
    h.ink(lo, hi, 0.0, 3.0, MILK, 0.45, &in_far);
    // the water: a white race from the far mouth down to the near, frames apart moving toward you
    let rush = (l.p.flow / 9000.0).clamp(0.08, 1.0);
    let foam = |q: [f64; 2]| {
        let u = ((q[1] - far_y) / (l.water - far_y).max(1.0)).clamp(0.0, 1.0);
        let w = far_w + (hw - far_w) * u;
        let band = (l.water - far_y) * (0.25 + 0.5 * rush) + 6.0;
        q[1] > l.water - band * (1.0 - ((q[0] - ax) / w.max(1.0)).powi(2)).max(0.0)
            && (q[0] - ax).abs() < w * (0.6 + 0.4 * rush)
            && l.in_tunnel(q)
    };
    h.bleach(lo, hi, 0.0, 2.2, 0.55 + 0.4 * rush, &foam);
    h.ink(lo, hi, 0.0, 4.0, MILK, 0.25, &foam);
    let n = (6.0 + 22.0 * rush) as usize;
    for k in 0..n {
        let s = hash(k as f64 * 3.3);
        let ph = (l.p.t * (0.9 + 1.4 * rush) + s) % 1.0;
        let y = far_y + (l.water - far_y) * ph;
        let x = ax + (s - 0.5) * 2.0 * (far_w + (hw - far_w) * ph) * 0.8;
        h.scratch(&[[x, y], [x + (x - ax) * 0.08, y + 6.0 + 14.0 * rush]], 0.7);
    }
}

/// After the roof falls: the channel between the front and the wall left on the shore, the arm still
/// pouring through while it is higher.
pub fn gap(h: &mut Hand, l: &Look) {
    if l.p.front >= 0.0 {
        return;
    }
    let left = l.edge();
    let right = SHORE_X - l.p.pillar * K;
    if right - left < 1.0 {
        return;
    }
    let ing = |q: [f64; 2]| l.in_gap(q);
    let (lo, hi) = ([left, 380.0], [right, l.water]);
    // the dark channel, its water inked to show where it is scratched; the far arm's light at its top
    h.ink(lo, hi, 0.0, 6.0, MILK, 0.7, &ing);
    let far = l.lake.max(l.ice_top((left + right) * 0.5) + 8.0);
    let band = 10.0 + l.p.head * 2.0;
    h.bleach(lo, hi, 0.0, 2.5, 0.55, &|q| ing(q) && q[1] < far + band);
    // the water running down the channel toward you, faster while the arm is higher
    let n = (8.0 + l.p.head * 2.0) as usize;
    let speed = 0.4 + 0.12 * l.p.head;
    for k in 0..n {
        let s = hash(k as f64 * 5.9);
        let ph = (l.p.t * speed + s) % 1.0;
        let x = left + (right - left) * (0.1 + 0.8 * hash(k as f64 * 1.7));
        let y = far + (l.water - far) * ph;
        h.scratch(
            &[[x, y], [x + (s - 0.5) * 2.0, y + 6.0 + 10.0 * ph]],
            0.5 + 0.5 * ph,
        );
    }
    // its walls, scratched
    h.scratch(&[[left, l.ice_top(left)], [left - 2.0, l.water]], 1.1);
    h.scratch(
        &[[right, l.ice_top(right) + 34.0], [right + 2.0, l.water]],
        1.0,
    );
}

/// The Canal de los Témpanos in front: dark water, milky where the light catches it, the ice mirrored in
/// it, and the fan of the outflow spreading toward you.
pub fn canal(h: &mut Hand, l: &Look, lo: [f64; 2], hi: [f64; 2]) {
    let frame = (l.p.t * 24.0).floor();
    let water = |q: [f64; 2]| q[1] > l.water;
    // the ink over all of it shows on the scratches; a thin wash where the light lies on the water
    h.ink(lo, hi, 0.0, 7.0, MILK, 0.7, &water);
    h.bleach(lo, hi, 0.0, 6.0, 0.08, &|q| {
        water(q) && hash((q[0] / 40.0).floor() * 3.7 + (q[1] / 14.0).floor() * 1.3) > 0.8
    });
    // the front's reflection: broken vertical washes under the ice
    let edge = SHORE_X + l.p.front.max(0.0) * K;
    let refl = |q: [f64; 2]| {
        q[1] > l.water + 2.0
            && q[1] < l.water + 30.0 + 80.0 * hash((q[0] / 4.0).floor())
            && q[0] < edge
            && hash((q[0] / 4.0).floor() * 1.7 + (q[1] / 9.0).floor() * 0.31 + frame * 0.013) > 0.45
    };
    h.bleach(
        [lo[0], l.water],
        [edge, l.water + 110.0],
        FRAC_PI_2,
        2.2,
        0.13,
        &refl,
    );
    h.ink(
        [lo[0], l.water],
        [edge, l.water + 110.0],
        FRAC_PI_2,
        4.0,
        BLUE,
        0.45,
        &refl,
    );
    // the ripples, scratched new every frame
    for k in 0..70 {
        let s = hash(k as f64 * 1.37 + frame * 0.013);
        let row = hash(k as f64 * 7.1);
        let y = l.water + 6.0 + (hi[1] - l.water) * row * row;
        let x = lo[0] + (hi[0] - lo[0]) * s;
        let len = 6.0 + 26.0 * row;
        h.scratch(&[[x, y], [x + len, y + 0.5]], 0.4 + 0.6 * row);
    }
    // the outflow: lines fanning out from the tunnel or the gap toward the viewer
    let src = if l.p.front >= 0.0 {
        SHORE_X + ARCH_X * K
    } else {
        SHORE_X + (l.p.front - l.p.pillar) * K * 0.5
    };
    let rush = (l.p.flow / 9000.0).clamp(0.0, 1.0);
    let n = (rush * 30.0) as usize;
    for k in 0..n {
        let s = hash(k as f64 * 2.7);
        let ph = (l.p.t * 0.7 + s) % 1.0;
        let ang = FRAC_PI_2 + (s - 0.5) * 2.2;
        let r = 10.0 + 220.0 * ph;
        let a = [
            src + ang.cos() * r * 1.4,
            l.water + 4.0 + ang.sin() * r * 0.8,
        ];
        let b = [a[0] + ang.cos() * 12.0, a[1] + ang.sin() * 8.0];
        h.scratch(&[a, b], 0.9 * (1.0 - ph) + 0.3);
    }
    // the boil where it comes out: curls of foam scratched in a heap, new every frame
    let curls = (rush * 60.0) as usize;
    for k in 0..curls {
        let a = hash(k as f64 * 1.3 + frame * 0.07) * TAU;
        let r = hash(k as f64 * 2.9 + frame * 0.11).sqrt();
        let c = [
            src + a.cos() * r * (30.0 + 70.0 * rush),
            l.water + 3.0 + (a.sin() * 0.5 + 0.5) * r * (10.0 + 40.0 * rush),
        ];
        let pts: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let b = a + i as f64 * 0.9;
                [c[0] + b.cos() * 3.5, c[1] + b.sin() * 2.0]
            })
            .collect();
        h.scratch(&pts, 0.8);
    }
}

/// The blocks, falling and afloat: bleached, inked, outlined by the needle.
pub fn blocks(h: &mut Hand, l: &Look) {
    for b in &l.p.blocks {
        let c = [
            SHORE_X + b.x * K,
            if b.wet < 0.0 {
                WATER_Y - b.y * K
            } else {
                l.water + 4.0 - b.vy * b.wet * 3.0
            },
        ];
        let r = 1.35
            * b.size
            * K
            * if b.wet < 0.0 {
                0.5
            } else {
                0.5 / (1.0 + 0.4 * b.wet)
            };
        let (s, co) = b.turn.sin_cos();
        let corner = |i: usize| {
            let a = i as f64 * FRAC_PI_2 + 0.2 * hash(b.seed as f64 + i as f64);
            let rr = r * (0.8 + 0.35 * hash(b.seed as f64 * 0.7 + i as f64));
            let (x, y) = (
                rr * a.cos(),
                rr * a.sin() * if b.wet < 0.0 { 1.0 } else { 0.55 },
            );
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        };
        let pts: Vec<[f64; 2]> = (0..=4).map(|i| corner(i % 4)).collect();
        let inside = |q: [f64; 2]| {
            (0..4).all(|i| {
                let (a, bq) = (pts[i], pts[i + 1]);
                (bq[0] - a[0]) * (q[1] - a[1]) - (bq[1] - a[1]) * (q[0] - a[0]) >= 0.0
            })
        };
        let (lo, hi) = (
            [c[0] - r * 1.5, c[1] - r * 1.5],
            [c[0] + r * 1.5, c[1] + r * 1.5],
        );
        h.bleach(lo, hi, 0.7, 2.2, 0.85, &inside);
        h.ink(lo, hi, 0.7, 3.0, BLUE, 0.6, &inside);
        h.scratch(&pts, 1.3);
    }
}

/// Splashes where blocks hit the water: spray pricked into the film and rings scratched round.
pub fn splashes(h: &mut Hand, l: &Look) {
    for s in &l.p.splashes {
        let (x, size, age) = (s[0], s[1], s[2]);
        let k = (size / 10.0).clamp(0.4, 2.5);
        if age < 1.2 {
            let n = (10.0 * k) as usize;
            for i in 0..n {
                let u = hash(x + i as f64 * 1.9);
                let v = hash(x * 0.3 + i as f64 * 4.1);
                let vx = (u - 0.5) * 60.0 * k;
                let vy = (50.0 + 70.0 * v) * k;
                let y = l.water - vy * age + 0.5 * 160.0 * age * age;
                if y < l.water {
                    h.prick([x + vx * age, y], 1.0 + 1.6 * v);
                }
            }
        }
        if age < 3.0 {
            let rr = (12.0 + 50.0 * age) * k;
            let pts: Vec<[f64; 2]> = (0..=18)
                .map(|i| {
                    let a = PI * i as f64 / 18.0;
                    [x - rr * a.cos(), l.water + 3.0 + rr * 0.22 * a.sin()]
                })
                .collect();
            h.scratch(&pts, 0.9 * (1.0 - age / 3.0) + 0.2);
        }
    }
}
