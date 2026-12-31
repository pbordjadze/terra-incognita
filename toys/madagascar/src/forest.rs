//! The gallery forest's tamarinds as the camera sees them: each a short, crooked, buttressed trunk parting
//! low into heavy limbs that lean out and up, and on the limbs' ends rounded crowns of fine feathery leaves
//! with the sky between them; the near trees' limbs climb out of the top of the picture, the far trees'
//! crowns stand against the sky. All in the scene's natural colours (`view::ink`).

use crate::troop::{lane_trunk, Trunk, N};
use crate::view::{ink, View};
use toy_kit::paint::Painter;

/// The trees that are not anybody's, further back (x, z, r).
const STANDING: [(f32, f32, f32); 6] = [
    (-4.4, 11.5, 0.42),
    (6.6, 13.5, 0.50),
    (-9.5, 9.0, 0.55),
    (2.4, 17.5, 0.38),
    (-2.2, 24.0, 0.45),
    (10.5, 20.0, 0.60),
];

pub fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// A point `along` (0..1) a polyline of screen points, pushed across it by `u` of its width there.
fn along(spine: &[[f32; 2]; 4], wide: &[f32; 4], f: f32, u: f32) -> [f32; 2] {
    let k = (f * 3.0).clamp(0.0, 2.999);
    let j = k as usize;
    let g = k - j as f32;
    let x = spine[j][0] + (spine[j + 1][0] - spine[j][0]) * g;
    let y = spine[j][1] + (spine[j + 1][1] - spine[j][1]) * g;
    [x + u * (wide[j] + (wide[j + 1] - wide[j]) * g), y]
}

/// One tamarind, crown and all.
pub fn tree(p: &mut Painter, v: &View, t: &Trunk, seed: u32) {
    let s = v.scale(t.z);
    let r = t.r * s;
    let soft = 0.8 * v.k;
    // tamarinds fork low: a metre and a half to three metres up
    let fork = 1.5 + 1.4 * hash(seed * 3 + 1);
    let mut spine = [[0.0f32; 2]; 4];
    let mut spine3 = [[0.0f32; 3]; 4];
    let mut wide = [0.0f32; 4];
    let mut bend = 0.0;
    for i in 0..4 {
        let a = i as f32 / 3.0;
        let y = fork * a;
        if i > 0 {
            bend += (hash(seed * 19 + i as u32) - 0.5) * 1.5 * t.r;
        }
        spine3[i] = [t.x + t.lean * y + bend, y, t.z];
        spine[i] = v.project(spine3[i]);
        wide[i] = r * (1.3 - 0.3 * a) * (0.9 + 0.2 * hash(seed * 23 + i as u32));
    }
    buttresses(p, v, t, seed, spine[0], r, soft);
    // the limbs first, so the trunk's top covers where they part
    limbs(p, v, t, seed, spine3[3], wide[3] / s);
    // the body, then its light and its dark side, each one stroke from foot to fork (no rings)
    for i in 0..3 {
        let w = wide[i].max(wide[i + 1]);
        p.line(spine[i], spine[i + 1], w, soft, ink::BARK);
    }
    for (off, w, col) in [
        (-0.55f32, 0.34f32, ink::BARK_LIT),
        (0.58, 0.36, ink::BARK_DARK),
    ] {
        for i in 0..3 {
            let pa = [spine[i][0] + off * wide[i], spine[i][1]];
            let pb = [spine[i + 1][0] + off * wide[i + 1], spine[i + 1][1]];
            p.line(pa, pb, w * wide[i], wide[i] * 0.35 + soft, col);
        }
    }
    bark(p, v, &spine, &wide, r, seed, soft);
    // the crown's shade over the trunk's upper part
    p.line(
        along(&spine, &wide, 0.55, 0.0),
        spine[3],
        wide[3] * 1.05,
        wide[3] * 0.8 + soft,
        [0.09, 0.08, 0.07, 0.55],
    );
}

/// The bark: long dark furrows, and the light catching the ridges between them in broken patches.
fn bark(
    p: &mut Painter,
    v: &View,
    spine: &[[f32; 2]; 4],
    wide: &[f32; 4],
    r: f32,
    seed: u32,
    soft: f32,
) {
    let n = 2 + (r / (8.0 * v.k)).min(6.0) as u32;
    for i in 0..n {
        let u = (hash(seed * 97 + i) - 0.5) * 1.4;
        let a = 0.8 * hash(seed * 131 + i * 7);
        let b = (a + 0.12 + 0.3 * hash(seed * 17 + i * 3)).min(1.0);
        let w = (0.035 * r).max(0.6 * v.k);
        p.line(
            along(spine, wide, a, u),
            along(spine, wide, b, u),
            w,
            soft,
            [0.06, 0.05, 0.04, 0.45],
        );
    }
    if r < 6.0 * v.k {
        return;
    }
    for i in 0..2 * n {
        let u = -0.25 - 0.55 * hash(seed * 211 + i);
        let a = hash(seed * 223 + i * 5);
        let l = 0.04 + 0.12 * hash(seed * 227 + i);
        let col = [0.44, 0.41, 0.38, 0.35 + 0.4 * hash(seed * 229 + i)];
        p.line(
            along(spine, wide, a, u),
            along(spine, wide, (a + l).min(1.0), u),
            (0.035 * r).max(0.5 * v.k),
            soft,
            col,
        );
    }
}

/// The heavy limbs parting at the fork, each bending out and then up in three tapering lengths, the
/// crowns on their ends.
fn limbs(p: &mut Painter, v: &View, t: &Trunk, seed: u32, fork: [f32; 3], rw: f32) {
    let s = v.scale(t.z);
    let soft = 0.8 * v.k;
    let n = 2 + (hash(seed * 7) * 1.8) as u32;
    for i in 0..n {
        // most limbs lean out over the open sand's edges, away from the picture's middle
        let outward = if t.x < 0.0 { -1.0 } else { 1.0 };
        // out at the fork, turning up as it goes; the one toward the sand rises steeply
        let mut ang = if i == 1 {
            -outward * (0.12 + 0.2 * hash(seed * 11 + i))
        } else {
            outward * (0.45 + 0.5 * hash(seed * 11 + i))
        };
        let len = 1.7 + 1.1 * hash(seed * 13 + i);
        let mut rl = rw * (0.62 + 0.2 * hash(seed * 17 + i));
        let mut at = fork;
        for seg in 0..3u32 {
            let l = len * [0.4, 0.33, 0.27][seg as usize];
            let next = [at[0] + ang.sin() * l, at[1] + ang.cos() * l, at[2]];
            let (pa, pb) = (v.project(at), v.project(next));
            // up under the leaves the limbs are in shade, dark against the sky
            p.line(pa, pb, rl * s, soft, ink::LIMB);
            p.line(
                [pa[0] - 0.45 * rl * s, pa[1]],
                [pb[0] - 0.45 * rl * s, pb[1]],
                rl * s * 0.22,
                rl * s * 0.3 + soft,
                [0.30, 0.27, 0.25, 0.7],
            );
            at = next;
            ang *= 0.55 + 0.2 * hash(seed * 59 + i * 3 + seg);
            rl *= 0.72;
        }
        let k = seed * 53 + i * 7;
        clump(p, v, [at[0], at[1] + 0.35, at[2]], 1.2 + 0.6 * hash(k), k);
    }
}

/// The buttresses: three or four roots flaring out from a metre up the trunk into the sand.
fn buttresses(p: &mut Painter, v: &View, t: &Trunk, seed: u32, base: [f32; 2], r: f32, soft: f32) {
    let n = 3 + (hash(seed * 5 + 2) * 2.0) as u32;
    for i in 0..n {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let reach = t.r * (1.4 + 1.0 * hash(seed * 29 + i));
        let dz = (hash(seed * 31 + i) - 0.5) * t.r;
        let up = 0.3 + 0.5 * hash(seed * 37 + i);
        let top = v.project([t.x + t.lean * up + side * t.r * 0.4, up, t.z]);
        let foot = v.project([t.x + side * reach, 0.0, t.z + dz]);
        let col = if side < 0.0 {
            ink::BARK_LIT
        } else {
            ink::BARK_DARK
        };
        p.line(top, foot, r * 0.42, soft + r * 0.15, ink::BARK);
        p.line(
            [top[0] - r * 0.15, top[1]],
            [foot[0] - r * 0.1, foot[1]],
            r * 0.12,
            r * 0.12 + soft,
            col,
        );
    }
    p.disc(
        [base[0], base[1] - r * 0.5],
        r * 1.5,
        soft + r * 0.3,
        ink::BARK,
    );
}

/// A trunk's long shadow across the sand (to the right and away, the sun being low on our left).
pub fn trunk_shadow(p: &mut Painter, v: &View, t: &Trunk) {
    let a = v.project([t.x, 0.0, t.z]);
    let h = 6.0;
    let b = v.shadow([t.x + t.lean * h, h, t.z]);
    let r = t.r * v.scale(t.z) * 1.1;
    p.line(a, b, r, r * 0.6 + v.k, ink::SHADE);
}

/// One rounded mass of a tamarind's crown, `r` metres across: deep in shade below, lit on its top and
/// its left, and at its edge the fine leaves standing out against the sky.
pub fn clump(p: &mut Painter, v: &View, c: [f32; 3], r: f32, seed: u32) {
    let s = v.scale(c[2]);
    let pc = v.project(c);
    let rp = r * s;
    if pc[1] + 1.3 * rp < 0.0 || pc[0] + 1.3 * rp < 0.0 || pc[0] - 1.3 * rp > v.w {
        return;
    }
    let soft = v.k;
    if rp > 0.16 * v.w {
        // a near tree's crown is above the picture: only its lowest leaves hang into it
        fringe(p, v, c, r, seed);
        return;
    }
    for i in 0..11u32 {
        let a = hash(seed * 7 + i) * std::f32::consts::TAU;
        let d = hash(seed * 13 + i * 5).sqrt() * 0.62;
        let q = [pc[0] + a.cos() * d * rp, pc[1] + a.sin() * d * rp * 0.6];
        let rr = (0.32 + 0.2 * hash(seed * 29 + i)) * rp;
        let col = if a.sin() > 0.3 {
            ink::LEAF_DEEP
        } else {
            ink::LEAF
        };
        p.disc(q, rr, rr * 0.35 + soft, col);
    }
    for i in 0..4u32 {
        let a = 3.3 + 1.3 * hash(seed * 31 + i);
        let q = [pc[0] + a.cos() * 0.38 * rp, pc[1] + a.sin() * 0.3 * rp];
        let rr = (0.16 + 0.1 * hash(seed * 37 + i)) * rp;
        p.disc(q, rr, rr * 0.6 + soft, ink::LEAF_LIT);
    }
    // the feathery edge: sprays of small paired leaflets, against the sky above and at the sides
    let len = 0.42 * rp;
    if len < 5.0 * v.k {
        return;
    }
    for i in 0..10u32 {
        let a = std::f32::consts::TAU * (i as f32 + hash(seed * 41 + i)) / 10.0;
        let base = [pc[0] + a.cos() * 0.72 * rp, pc[1] + a.sin() * 0.5 * rp];
        // below the crown the sprays hang
        let a = if a.sin() > 0.2 {
            1.57 + 0.5 * (a.cos())
        } else {
            a
        };
        spray(
            p,
            base,
            a + 0.4 * (hash(seed * 43 + i) - 0.5),
            len,
            soft,
            ink::LEAF,
        );
    }
}

/// The underside of a crown too near to see whole: sprays hanging from along its lower edge.
fn fringe(p: &mut Painter, v: &View, c: [f32; 3], r: f32, seed: u32) {
    let s = v.scale(c[2]);
    for i in 0..12u32 {
        let x = c[0] + (hash(seed * 83 + i) - 0.5) * 1.8 * r;
        let y = c[1] - 0.6 * r * (1.0 - 0.7 * hash(seed * 89 + i));
        let at = v.project([x, y, c[2]]);
        let len = (0.35 + 0.35 * hash(seed * 97 + i)) * s;
        if at[1] + len < 0.0 || at[0] < -len || at[0] > v.w + len {
            continue;
        }
        let a = 1.57 + (hash(seed * 101 + i) - 0.5) * 1.2;
        spray(p, at, a, len, v.k, ink::LEAF_DEEP);
    }
}

/// One spray of tamarind leaves: a stalk and its pairs of small leaflets, `len` pixels long, shorter toward
/// the tip; the larger (nearer) a spray, the further out of the lens's focus and the softer its edges.
pub fn spray(p: &mut Painter, base: [f32; 2], a: f32, len: f32, soft: f32, col: [f32; 4]) {
    let d = [a.cos(), a.sin() * 0.85];
    let tip = [base[0] + d[0] * len, base[1] + d[1] * len];
    let soft = soft + 0.025 * len;
    p.line(base, tip, (0.02 * len).max(0.5 * soft), soft, col);
    let n = 9;
    for j in 1..=n {
        let f = j as f32 / (n as f32 + 0.5);
        let leaf = 0.2 * len * (1.0 - 0.45 * f);
        let at = [base[0] + d[0] * len * f, base[1] + d[1] * len * f];
        for sgn in [-1.0f32, 1.0] {
            let b = a + sgn * (1.0 - 0.3 * f);
            let q = [at[0] + b.cos() * leaf, at[1] + b.sin() * leaf];
            p.line(at, q, 0.035 * len * (1.0 - 0.3 * f), soft, col);
        }
    }
}

/// The still part of the picture, drawn once a size: every trunk's shadow on the sand, the trees that
/// stand back with their crowns, and the near canopy's boughs hanging into the top of the picture.
pub fn still(p: &mut Painter, v: &View) {
    // shadows first: they lie on the ground under everything
    for (i, &(x, z, r)) in STANDING.iter().enumerate() {
        trunk_shadow(p, v, &standing(i, x, z, r));
    }
    for lane in 0..N {
        for side in 0..2 {
            trunk_shadow(p, v, &lane_trunk(lane, side));
        }
    }
    let mut order: Vec<usize> = (0..STANDING.len()).collect();
    order.sort_by(|&a, &b| STANDING[b].1.total_cmp(&STANDING[a].1));
    for i in order {
        let (x, z, r) = STANDING[i];
        tree(p, v, &standing(i, x, z, r), i as u32 + 40);
    }
    canopy(p, v);
}

fn standing(i: usize, x: f32, z: f32, r: f32) -> Trunk {
    Trunk {
        x,
        z,
        r,
        lean: 0.4 * (hash(i as u32 * 5) - 0.5),
    }
}

/// Boughs of the trees behind us reaching over the camera: dark lace hanging into the top of the sky.
fn canopy(p: &mut Painter, v: &View) {
    for (i, &(x0, x1, z)) in [
        (-3.6f32, -0.9f32, 3.2f32),
        (3.4, 1.2, 4.0),
        (-1.0, 0.6, 5.5),
    ]
    .iter()
    .enumerate()
    {
        let i = i as u32;
        let a = v.project([x0, 6.4, z]);
        let b = v.project([x1, 5.0 + 0.6 * hash(i + 5), z]);
        let s = v.scale(z);
        p.line(a, b, 0.07 * s, v.k, ink::BARK_DARK);
        for j in 0..14u32 {
            let f = (j as f32 + 0.5) / 14.0;
            let at = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f];
            let dir = if x1 > x0 {
                0.4
            } else {
                std::f32::consts::PI - 0.4
            };
            let droop = dir + (hash(i * 31 + j) - 0.5) * 1.2 + if j % 2 == 0 { 0.6 } else { -0.2 };
            let len = (0.35 + 0.3 * hash(i * 37 + j)) * s;
            spray(p, at, droop, len, v.k, ink::LEAF_DEEP);
        }
    }
}
