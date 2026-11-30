//! A Victoria flower's shape in three dimensions: four prickly sepals and four whorls of petals round a
//! heart, each petal a curved oval leaning out from the vertical by its whorl's angle. The angles are the
//! stage's pose (a bud's tight cone, the first night's open cup, the closed day, the second night's petals
//! lying back on the water), eased between as the flower changes. The animator's drawings are this shape,
//! projected afresh for every drawing (drawing.rs).

use crate::life::{ring_of, Flower, Stage, PETALS, RINGS};

/// A whorl's petal: length, half-width and how far from the axis it springs, metres (a Victoria flower is
/// 25 to 40 cm across open).
const DIMS: [[f32; 3]; 5] = [
    [0.15, 0.048, 0.034],
    [0.17, 0.052, 0.040],
    [0.15, 0.046, 0.034],
    [0.12, 0.036, 0.028],
    [0.085, 0.026, 0.021],
];

/// Each whorl's lean from the vertical (radians) and the flower's size, in a pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub lean: [f32; 5],
    pub size: f32,
}

const BUD: Pose = Pose {
    lean: [0.13, 0.08, 0.06, 0.05, 0.04],
    size: 0.72,
};
const WHITE: Pose = Pose {
    lean: [1.78, 1.42, 1.12, 0.78, 0.40],
    size: 1.0,
};
const CLOSED: Pose = Pose {
    lean: [0.5, 0.32, 0.22, 0.15, 0.1],
    size: 0.95,
};
const PINK: Pose = Pose {
    lean: [1.98, 1.86, 1.66, 1.32, 0.5],
    size: 1.04,
};

fn ease(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

fn between(a: Pose, b: Pose, p: f32, outer_first: bool) -> Pose {
    let mut out = a;
    for r in 0..5 {
        // the outer whorls lead, the inner follow
        let k = if outer_first {
            r as f32
        } else {
            (4 - r) as f32
        };
        let q = ease((p * 1.5 - 0.1 * k).clamp(0.0, 1.0));
        out.lean[r] = a.lean[r] + (b.lean[r] - a.lean[r]) * q;
    }
    out.size = a.size + (b.size - a.size) * ease(p);
    out
}

/// The pose the flower's stage holds it in now.
pub fn pose(f: &Flower) -> Pose {
    match f.stage {
        Stage::Rising | Stage::Bud | Stage::Gone => BUD,
        Stage::Opening1 => between(BUD, WHITE, f.p, true),
        Stage::White => WHITE,
        Stage::Closing => between(WHITE, CLOSED, f.p, false),
        Stage::Closed => CLOSED,
        Stage::Opening2 => between(CLOSED, PINK, f.p, true),
        Stage::Pink => PINK,
        Stage::Sinking => {
            let mut p = PINK;
            for l in p.lean.iter_mut() {
                *l += 0.25 * f.p;
            }
            p
        }
    }
}

/// How high the flower's heart sits over the water, metres (under it while rising or sinking).
/// How high a flower's base stands over the water: barely, so its outer sepals lie on the surface.
pub const AFLOAT: f32 = 0.012;

pub fn height(f: &Flower) -> f32 {
    match f.stage {
        Stage::Rising => -0.3 + (0.3 + AFLOAT) * ease(f.p),
        Stage::Sinking => AFLOAT - 0.42 * f.p.powf(1.4),
        Stage::Gone => -0.5,
        _ => AFLOAT,
    }
}

/// One petal as drawn: its outline (left edge from the base to the tip, then the right back), its base and
/// tip, and its outward normal at the middle.
pub struct Petal {
    pub k: usize,
    pub ring: usize,
    pub outline: Vec<[f32; 3]>,
    pub base: [f32; 3],
    pub tip: [f32; 3],
    pub normal: [f32; 3],
}

fn add(a: [f32; 3], b: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

/// Petal `k` of a flower at `centre` in `pose`, its edges `n` points a side.
pub fn petal(centre: [f32; 3], pose: &Pose, seed: f32, k: usize, n: usize) -> Petal {
    let (ring, j) = ring_of(k);
    let count = RINGS[ring] as f32;
    let [len, half, rb] = DIMS[ring];
    let s = pose.size;
    let (len, half, rb) = (len * s, half * s, rb * s);
    let phi = std::f32::consts::TAU * (j as f32 + 0.5 * (ring % 2) as f32) / count
        + seed * 6.0
        + 0.11 * ring as f32
        + 0.06 * ((k as f32 * 2.3 + seed * 30.0).sin());
    let lean = pose.lean[ring] + 0.05 * ((k as f32 * 1.7).sin());
    let (sp, cp) = phi.sin_cos();
    let w = [-sp, 0.0, cp];
    let out = [cp, 0.0, sp];
    let base = [centre[0] + rb * cp, centre[1], centre[2] + rb * sp];
    // open petals droop at the tip; closed ones curl in
    let bend = 0.42 * (lean / 1.6) - 0.12;
    let mut spine = Vec::with_capacity(n + 1);
    let mut p = base;
    let mut normal = [0.0; 3];
    for i in 0..=n {
        let t = i as f32 / n as f32;
        spine.push((p, t, lean + bend * t));
        let th = lean + bend * t;
        let a = add([0.0, th.cos(), 0.0], out, th.sin());
        if i == n / 2 {
            // a x w, the outward side
            normal = [
                a[1] * w[2] - a[2] * w[1],
                a[2] * w[0] - a[0] * w[2],
                a[0] * w[1] - a[1] * w[0],
            ];
        }
        p = add(p, a, len / n as f32);
    }
    let width = |t: f32| {
        half * (std::f32::consts::PI * t.powf(0.8))
            .sin()
            .max(0.0)
            .powf(0.75)
    };
    let mut outline = Vec::with_capacity(2 * n + 2);
    for &(q, t, th) in spine.iter() {
        let hw = width(t);
        // the edges curl up toward the flower's heart a little: a cupped petal
        let inward = add([0.0, -th.sin(), 0.0], out, th.cos());
        let e = add(q, w, -hw);
        outline.push(add(e, inward, -0.25 * hw));
    }
    for &(q, t, th) in spine.iter().rev() {
        let hw = width(t);
        let inward = add([0.0, -th.sin(), 0.0], out, th.cos());
        let e = add(q, w, hw);
        outline.push(add(e, inward, -0.25 * hw));
    }
    let tip = spine.last().map(|s| s.0).unwrap_or(base);
    Petal {
        k,
        ring,
        outline,
        base,
        tip,
        normal,
    }
}

/// Every petal of a flower at its pose, nearest last (the painter's order).
pub fn petals(f: &Flower, centre: [f32; 3], detail: usize) -> Vec<Petal> {
    let pose = pose(f);
    let mut out: Vec<Petal> = (0..PETALS)
        .map(|k| petal(centre, &pose, f.seed, k, detail))
        .collect();
    // farther from the eye first; the mid-point of base and tip is where a petal is
    let depth = |p: &Petal| {
        let m = add(p.base, p.tip, 1.0);
        let m = [m[0] * 0.5, m[1] * 0.5, m[2] * 0.5];
        (m[0] * m[0] + (m[1] - crate::scene::EYE).powi(2) + m[2] * m[2]).sqrt()
    };
    out.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
    out
}
