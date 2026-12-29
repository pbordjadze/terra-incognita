//! The water and the ice that falls into it, on the same frame as `scene.rs`: the tunnel and the Brazo
//! Rico pouring out of it, the seep under a dam that still holds, the channel after the roof has fallen,
//! the Canal de los Témpanos in front, the blocks and their splashes.

use crate::dam::ARCH_X;
use crate::needle::{Hand, ICE as BLUE, LENGA, MILK, VIOLET};
use crate::scene::{hash, Look, Slab, K, SHORE_X, WATER_Y};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The seep: while the dam holds, water forced along the bed under the ice comes out at its foot, from the
/// moment the gap shuts: a glint at the waterline, then a jet that grows with the head and the conduit.
pub fn seep(h: &mut Hand, l: &Look) {
    let hole = l.seep_hole();
    if hole <= 0.0 {
        return;
    }
    let ax = SHORE_X + ARCH_X * K;
    let k = (hole - 26.0) / 14.0;
    let frame = (l.p.t * 24.0).floor();
    // the dark mouth at the foot of the ice, its rim scratched afresh each frame
    let mouth = |q: [f64; 2]| {
        let dx = (q[0] - ax) / hole;
        let dy = (l.water - q[1]) / (hole * 0.8);
        q[1] <= l.water && dx * dx + dy * dy < 1.0
    };
    let pts: Vec<[f64; 2]> = (0..=12)
        .map(|i| {
            let a = PI * i as f64 / 12.0;
            let j = 1.0 + 0.12 * (hash(i as f64 + frame * 0.3) - 0.5);
            [ax - hole * j * a.cos(), l.water - hole * 0.8 * j * a.sin()]
        })
        .collect();
    // its shadow inked dark just inside the rim, then the rim scratched
    let shadow: Vec<[f64; 2]> = pts
        .iter()
        .map(|p| [ax + (p[0] - ax) * 0.9, l.water - (l.water - p[1]) * 0.88])
        .collect();
    for ink in [LENGA, BLUE, VIOLET] {
        h.line_ink(&shadow, 2.4, ink, 0.9);
    }
    h.scratch(&pts, 1.3);
    // the water in it, bleached white and inked
    let lo = [ax - hole, l.water - hole];
    let hi = [ax + hole, l.water + 1.0];
    h.bleach(lo, hi, 0.0, 1.6, 0.35 + 0.3 * k.min(1.0), &|q| {
        mouth(q) && q[1] > l.water - hole * 0.35
    });
    h.ink(lo, hi, 0.0, 3.0, MILK, 0.35, &mouth);
    // the glint where it meets the lake, catching the light on some frames and not others
    for i in 0..3 {
        if hash(frame * 0.7 + i as f64 * 2.1) > 0.4 {
            let x = ax + (hash(frame * 1.3 + i as f64) - 0.5) * hole * 1.4;
            h.prick([x, l.water + 1.0], 1.6 + 1.2 * k);
        }
    }
    // the jet: drops fanned out over the canal, more and further as the head builds
    let n = (10.0 + 18.0 * k) as usize;
    for i in 0..n {
        let s = hash(i as f64 * 4.3);
        let ph = (l.p.t * (1.2 + k) + s) % 1.0;
        let ang = FRAC_PI_2 + (s - 0.5) * 1.4;
        let r = hole + ph * (24.0 + 50.0 * k);
        let a = [ax + ang.cos() * r, l.water + ang.sin() * r * 0.5];
        h.scratch(&[a, [a[0] + ang.cos() * 6.0, a[1] + ang.sin() * 3.0]], 0.9);
    }
    // the swell it lifts: rings on the canal at its mouth
    for i in 0..2 {
        let ph = (l.p.t * 0.5 + i as f64 * 0.5) % 1.0;
        let rr = hole + ph * (20.0 + 30.0 * k);
        let ring: Vec<[f64; 2]> = (0..=12)
            .map(|j| {
                let a = PI * j as f64 / 12.0;
                [ax - rr * a.cos(), l.water + 3.0 + rr * 0.2 * a.sin()]
            })
            .collect();
        h.scratch(&ring, 0.8 * (1.0 - ph) + 0.1);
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

/// After the roof falls: the channel between the front and the wall left on the shore, its walls ragged
/// where the roof broke away, the arm pouring down it toward you while it is higher.
pub fn gap(h: &mut Hand, l: &Look) {
    if l.p.front >= 0.0 {
        return;
    }
    let left = l.edge();
    let right = SHORE_X - l.p.pillar * K;
    if right - left < 1.0 {
        return;
    }
    let frame = (l.p.t * 24.0).floor();
    let ing = |q: [f64; 2]| l.in_gap(q);
    let top = l.ice_top((left + right) * 0.5) + 6.0;
    let (lo, hi) = ([left, top - 40.0], [right, l.water]);
    // the river comes into the dark channel once the roof's slabs are down
    let open = ((l.p.fell - 1.3) / 1.5).clamp(0.0, 1.0);
    let rush = (l.p.flow / 9000.0).clamp(0.0, 1.0).max(0.4) * open;
    let mid = (left + right) * 0.5;
    let wide = (right - left) * 0.5 * (0.35 + 0.65 * rush.sqrt()).max(0.3);
    spray(h, l, mid, (right - left) * 0.5);
    if open <= 0.0 {
        walls(h, l, left, right, 0.3);
        return;
    }
    // the far arm's light at the channel's top: lines scratched across, closer together lower down
    let far = l.lake.max(top + 2.0);
    let band = (10.0 + l.p.head * 2.0) * open;
    let mut y = far;
    let mut k = 0.0;
    while y < far + band {
        let pts: Vec<[f64; 2]> = (0..=8)
            .map(|i| {
                let x = left + (right - left) * i as f64 / 8.0;
                [x, y + 1.2 * (hash(x * 0.3 + k + frame * 0.17) - 0.5)]
            })
            .filter(|q| ing(*q))
            .collect();
        h.scratch(&pts, 0.9);
        y += 2.6 + 2.0 * k / 6.0;
        k += 1.0;
    }
    let fall = (l.water - far).max(1.0);
    let river = move |q: [f64; 2]| {
        let u = ((q[1] - far) / fall).clamp(0.0, 1.0);
        ing(q) && q[1] >= far && (q[0] - mid).abs() < wide * (0.5 + 0.5 * u)
    };
    // green ink laid down some of its lanes: the needle's lines through them read green, the rest white
    let green = |q: [f64; 2]| hash((q[0] / 3.5).floor() * 0.91) > 0.5;
    h.ink(lo, hi, FRAC_PI_2, 2.0, MILK, 0.75, &|q| {
        river(q) && green(q)
    });
    // the river itself: the needle drawn down it, line after line, racing toward you
    let n = ((80.0 + 140.0 * rush) * open) as usize;
    let speed = 0.7 + 1.6 * rush;
    for k in 0..n {
        let kf = k as f64;
        let s = hash(kf * 5.9);
        let ph = (l.p.t * speed * (0.8 + 0.4 * hash(kf * 0.7)) + s) % 1.0;
        let lane = (hash(kf * 1.7) - 0.5) * 2.0;
        let len = 14.0 + 50.0 * hash(kf * 2.9) * (0.4 + rush);
        let y0 = far + (fall + len) * ph - len;
        let pts: Vec<[f64; 2]> = (0..=3)
            .map(|i| {
                let y = y0 + len * i as f64 / 3.0;
                let u = ((y - far) / fall).clamp(0.0, 1.0);
                let wob = 1.5 * (hash(kf + i as f64 * 3.3 + frame * 0.21) - 0.5);
                [mid + lane * wide * (0.5 + 0.5 * u) + wob, y]
            })
            .filter(|q| river(*q))
            .collect();
        h.scratch(&pts, 0.45 + 0.7 * hash(kf * 4.1));
    }
    // standing waves across it: short broken chevrons, scratched anew each frame, running down
    for k in 0..((8.0 + 16.0 * rush) * open) as usize {
        let kf = k as f64;
        let ph = (l.p.t * speed * 1.3 + hash(kf * 7.7)) % 1.0;
        let y = far + fall * ph;
        let u = ph;
        let c = mid + (hash(kf * 3.1 + frame * 0.05) - 0.5) * wide * (0.5 + 0.5 * u);
        let w = 4.0 + 6.0 * hash(kf);
        let pts = [[c - w, y - 2.0], [c, y + 1.5], [c + w, y - 2.0]];
        if river(pts[1]) {
            h.scratch(&pts, 0.8);
        }
    }
    foam(h, l, [mid, wide], rush, open);
    walls(h, l, left, right, rush);
}

/// The foam where the channel's river meets the canal: a ragged white line, curls heaped over it and
/// drops thrown off it, scratched anew every frame.
fn foam(h: &mut Hand, l: &Look, [mid, wide]: [f64; 2], rush: f64, open: f64) {
    let frame = (l.p.t * 24.0).floor();
    let foam_h = (6.0 + 20.0 * rush) * open;
    let line: Vec<[f64; 2]> = (0..=12)
        .map(|i| {
            let x = mid - wide + 2.0 * wide * i as f64 / 12.0;
            [x, l.water - 2.0 - 4.0 * hash(x * 0.7 + frame * 0.3)]
        })
        .collect();
    h.scratch(&line, 1.4);
    for k in 0..((14.0 + 46.0 * rush) * open) as usize {
        let a = hash(k as f64 * 1.9 + frame * 0.05) * TAU;
        let c = [
            mid + (hash(k as f64 * 3.1 + frame * 0.13) - 0.5) * 2.0 * wide,
            l.water - foam_h * hash(k as f64 * 0.7 + frame * 0.21),
        ];
        let pts: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let b = a + i as f64 * 1.0;
                [c[0] + b.cos() * 3.0, c[1] + b.sin() * 2.0]
            })
            .collect();
        h.scratch(&pts, 0.9);
    }
    for k in 0..((6.0 + 26.0 * rush) * open) as usize {
        let s = hash(k as f64 * 2.3);
        let age = (l.p.t * 1.5 + s) % 1.0;
        let vx = (hash(k as f64 * 4.7) - 0.5) * 70.0;
        let vy = 40.0 + 60.0 * rush * hash(k as f64 * 6.1);
        let x = mid + (s - 0.5) * wide + vx * age;
        let y = l.water - foam_h * 0.5 - vy * age + 80.0 * age * age;
        if y < l.water {
            h.prick([x, y], 0.8 + 1.2 * (1.0 - age));
        }
    }
}

/// The roof's fall throwing water up: a curtain of spray rising out of the channel as its slabs go in,
/// streaks and drops scratched white, climbing, then falling back, gone in a few seconds.
fn spray(h: &mut Hand, l: &Look, mid: f64, half: f64) {
    let age = l.p.fell - 1.0;
    if !(0.0..4.0).contains(&age) {
        return;
    }
    let fade = 1.0 - age / 4.0;
    let n = (160.0 * fade) as usize;
    for k in 0..n {
        let kf = k as f64;
        let x0 = mid + (hash(kf * 1.3) - 0.5) * 2.4 * half;
        let start = 0.9 * hash(kf * 2.1);
        let a = age - start;
        if a <= 0.0 {
            continue;
        }
        let v = 70.0 + 110.0 * hash(kf * 3.7);
        let y = l.water - v * a + 55.0 * a * a;
        if y >= l.water {
            continue;
        }
        let x = x0 + (hash(kf * 5.3) - 0.5) * 40.0 * a;
        let rise = (v - 110.0 * a).max(-60.0) * 0.12;
        if hash(kf * 0.7) > 0.45 {
            h.scratch(
                &[[x, y], [x - 0.3 * rise, y + rise.abs() + 2.0]],
                0.7 + 0.5 * fade,
            );
        } else {
            h.prick([x, y], 0.8 + 1.4 * fade * hash(kf * 9.1));
        }
    }
}

/// The channel's walls, ragged where the roof broke away, blue ice showing on their faces, chips coming off.
fn walls(h: &mut Hand, l: &Look, left: f64, right: f64, rush: f64) {
    let ing = |q: [f64; 2]| l.in_gap(q);
    let moved = l.p.moved.floor();
    let jag = |side: f64, y: f64| 7.0 * (hash(y * 0.13 + side * 3.0 + moved * 0.01) - 0.3);
    for (side, x, sign) in [(0.0, left, 1.0), (1.0, right, -1.0)] {
        let y0 = l.ice_top(x) + if side > 0.5 { 34.0 } else { 6.0 };
        let pts: Vec<[f64; 2]> = (0..=((l.water - y0) / 8.0) as usize)
            .map(|i| {
                let y = (y0 + i as f64 * 8.0).min(l.water);
                [x + sign * jag(side, y), y]
            })
            .collect();
        h.scratch(&pts, 1.3);
        let face = |q: [f64; 2]| {
            let d = (q[0] - x) * sign;
            ing(q) && q[1] > y0 && d > 0.0 && d < 6.0 + jag(side, q[1]) * 1.4
        };
        let (flo, fhi) = ([x - 14.0, y0], [x + 14.0, l.water]);
        h.bleach(flo, fhi, FRAC_PI_2, 2.0, 0.6, &face);
        h.ink(flo, fhi, FRAC_PI_2, 3.0, BLUE, 0.7, &face);
        // ice coming away from the broken edge, chips dropping into the river
        for k in 0..(3.0 + 5.0 * rush) as usize {
            let s = hash(k as f64 * 7.3 + side * 11.0);
            let ph = (l.p.t * (0.5 + 0.4 * s) + s) % 1.0;
            let y = y0 + (l.water - y0) * ph * ph;
            let cx = x + sign * (4.0 + 10.0 * s + 6.0 * ph);
            h.tick([cx, y], 0.6 + 3.0 * s, 2.5 + 2.5 * s, 0.9);
        }
    }
}

/// The Canal de los Témpanos in front: dark water, milky where the light catches it, the ice mirrored in
/// it, and the fan of the outflow spreading toward you.
pub fn canal(h: &mut Hand, l: &Look, lo: [f64; 2], hi: [f64; 2]) {
    let frame = (l.p.t * 24.0).floor();
    let floes = floes(l, lo, hi);
    let water = |q: [f64; 2]| q[1] > l.water && !floes.iter().any(|f| f.holds(q, 1.5));
    // the ink over all of it shows on the scratches; a thin wash where the light lies on the water
    h.ink(lo, hi, 0.0, 4.0, MILK, 0.7, &water);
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
    for (i, f) in floes.iter().enumerate() {
        floe(h, f, i as f64);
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

/// The canal's floes: old ice from earlier falls riding out on the current, flat slabs drifting across,
/// bigger nearer.
fn floes(l: &Look, lo: [f64; 2], hi: [f64; 2]) -> Vec<Slab> {
    (0..7)
        .map(|i| {
            let f = i as f64;
            let depth = (f + 0.5 * hash(f * 3.1)) / 7.0;
            let y = l.water + 34.0 + (hi[1] - l.water - 70.0) * depth;
            let r = 10.0 + 40.0 * depth;
            let span = hi[0] - lo[0] + 2.0 * r + 40.0;
            let x = lo[0] - r - 20.0 + (hash(f * 7.3) * span + l.p.t * (1.5 + 4.0 * depth)) % span;
            Slab::shape(
                [x, y],
                r,
                f * 13.0 + 3.0,
                0.2 * (hash(f) - 0.5),
                0.42,
                false,
            )
        })
        .collect()
}

/// A floe: washed white, its shaded side blue, its outline scratched, its foot in the water and its
/// reflection broken under it.
fn floe(h: &mut Hand, sl: &Slab, i: f64) {
    let r = sl.r;
    let (lo, hi) = ([sl.c[0] - r, sl.c[1] - r], [sl.c[0] + r, sl.c[1] + r]);
    let core = |q: [f64; 2]| sl.holds(q, 0.85);
    h.bleach(lo, hi, 0.2, 1.5, 0.95, &core);
    h.ink(lo, hi, 0.2, 1.5, BLUE, 0.6, &|q| {
        core(q) && q[1] > sl.c[1] + r * 0.08
    });
    let mut pts = sl.pts.clone();
    pts.push(sl.pts[0]);
    h.scratch(&pts, 1.3);
    let foot = sl.c[1] + r * 0.36;
    h.scratch(
        &[[sl.c[0] - r * 0.9, foot], [sl.c[0] + r * 0.9, foot + 0.5]],
        0.9,
    );
    for k in 0..(4.0 + r / 3.0) as usize {
        let u = hash(i * 5.1 + k as f64 * 1.3) - 0.5;
        let y = foot + 3.0 + r * 0.5 * hash(i + k as f64 * 2.7);
        let x = sl.c[0] + u * r * 1.6;
        h.scratch(&[[x, y], [x + 3.0 + r * 0.2 * hash(k as f64 + i), y]], 0.5);
    }
}

/// The blocks, falling and afloat: slabs of broken ice washed white, blue laid on their shaded side, their
/// jagged edges scratched; a falling one has cut its place out of the ice behind it (`Look::behind_slab`).
pub fn blocks(h: &mut Hand, l: &Look) {
    for (sl, b) in l.slabs.iter().zip(&l.p.blocks) {
        let inside = |q: [f64; 2]| sl.holds(q, 1.0);
        let r = sl.r;
        let (lo, hi) = ([sl.c[0] - r, sl.c[1] - r], [sl.c[0] + r, sl.c[1] + r]);
        // the crack round it, inked dark (every ink at once takes all the light)
        let mut ring: Vec<[f64; 2]> = sl
            .pts
            .iter()
            .map(|p| {
                [
                    sl.c[0] + (p[0] - sl.c[0]) * 1.12,
                    sl.c[1] + (p[1] - sl.c[1]) * 1.12,
                ]
            })
            .collect();
        ring.push(ring[0]);
        let w = (0.03 * r).clamp(0.5, 0.9);
        if sl.falling {
            for ink in [LENGA, BLUE, VIOLET] {
                h.line_ink(&ring, w, ink, 0.55);
            }
        }
        h.bleach(lo, hi, 0.7, 1.4, 1.0, &inside);
        h.bleach(lo, hi, -0.7, 1.8, 0.7, &inside);
        let (s, co) = (b.turn * 0.7 + 0.6).sin_cos();
        let shade = |q: [f64; 2]| inside(q) && (q[0] - sl.c[0]) * co + (q[1] - sl.c[1]) * s > 0.0;
        h.ink(lo, hi, 0.7, 2.0, BLUE, 0.55, &shade);
        h.ink(lo, hi, -0.7, 3.0, BLUE, 0.12, &inside);
        // its broken faces: the outline scratched hard and a fracture or two across it
        let mut pts = sl.pts.clone();
        pts.push(sl.pts[0]);
        h.scratch(&pts, 1.1);
        let n = sl.pts.len();
        let k = (b.seed % n as u64) as usize;
        h.scratch(&[sl.pts[k], sl.c, sl.pts[(k + n / 2) % n]], 0.6);
        // falling: chips torn off with it
        if sl.falling && b.vy < -2.0 {
            let v = (-b.vy).min(40.0);
            for i in 0..6 {
                let u = hash(b.seed as f64 * 0.13 + i as f64);
                let q = [
                    sl.c[0] + (u - 0.5) * r * 1.6,
                    sl.c[1] - r - v * (0.3 + 1.0 * hash(u * 9.0)),
                ];
                h.prick(q, 0.8 + 1.0 * u);
            }
        }
    }
}

/// Splashes where blocks hit the water: a column of spray pricked into the film, foam heaped where it
/// went in, and a wave running out from it both ways.
pub fn splashes(h: &mut Hand, l: &Look) {
    for s in &l.p.splashes {
        let (x, size, age) = (s[0], s[1], s[2]);
        let k = (size / 10.0).clamp(0.5, 4.0);
        if age < 1.4 {
            let n = (22.0 * k) as usize;
            for i in 0..n {
                let u = hash(x + i as f64 * 1.9);
                let v = hash(x * 0.3 + i as f64 * 4.1);
                let vx = (u - 0.5) * 80.0 * k;
                let vy = (80.0 + 110.0 * v) * k.sqrt();
                let y = l.water - vy * age + 0.5 * 220.0 * age * age;
                if y < l.water {
                    h.prick([x + vx * age, y], 1.2 + 2.0 * v);
                }
            }
            // the sheet thrown up, scratched in streaks
            for i in 0..(6.0 * k) as usize {
                let u = hash(x * 0.7 + i as f64 * 2.3) - 0.5;
                let tall = (30.0 + 40.0 * hash(i as f64 + x))
                    * k.sqrt()
                    * (age * 3.0).min(1.0)
                    * (1.0 - age / 1.4);
                let b = [x + u * 18.0 * k, l.water];
                h.scratch(&[b, [b[0] + u * 26.0 * k, b[1] - tall]], 0.8);
            }
        }
        if age < 0.8 {
            let fr = 8.0 * k * (1.0 - age / 0.8);
            h.bleach(
                [x - fr * 2.0, l.water - fr],
                [x + fr * 2.0, l.water + fr],
                0.0,
                2.0,
                0.8,
                &|q| ((q[0] - x) / (fr * 2.0)).powi(2) + ((q[1] - l.water) / fr).powi(2) < 1.0,
            );
        }
        if age < 3.0 {
            // the wave: a hump of water running out each way, foam on its crest, lower as it goes
            let run = (14.0 + 55.0 * age) * k;
            let tall = 7.0 * k.sqrt() * (1.0 - age / 3.0);
            for dir in [-1.0, 1.0] {
                let crest: Vec<[f64; 2]> = (0..=10)
                    .map(|i| {
                        let u = i as f64 / 10.0;
                        let wx = x + dir * (run - 14.0 + 28.0 * u);
                        [wx, l.water + 2.0 - tall * (u * std::f64::consts::PI).sin()]
                    })
                    .collect();
                h.scratch(&crest, 1.3 * (1.0 - age / 3.0) + 0.3);
                h.prick([x + dir * run, l.water + 1.0 - tall], 1.2);
            }
            let rr = (12.0 + 50.0 * age) * k;
            let pts: Vec<[f64; 2]> = (0..=18)
                .map(|i| {
                    let a = PI * i as f64 / 18.0;
                    [x - rr * a.cos(), l.water + 3.0 + rr * 0.22 * a.sin()]
                })
                .collect();
            h.scratch(&pts, 0.7 * (1.0 - age / 3.0) + 0.2);
        }
    }
}
