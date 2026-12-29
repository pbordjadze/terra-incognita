//! Where the camera stands: at the edge of the open sand at Berenty, about a metre up, looking along the
//! strip between the gallery forest's trees in the late afternoon, the sun low on the left behind us. A
//! long lens (Anschütz worked with the camera far from his horses): the near crossings fill the picture.
//!
//! Everything here is drawn in the scene's natural colours; the plate (`plate.wgsl`) turns them into what a
//! blue-sensitive dry plate of 1887 saw.

use crate::troop::{lane_trunk, Trunk, LANES, N, SHADOW};
use toy_kit::paint::Painter;

/// The camera's height (metres).
pub const EYE: f32 = 2.4;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    /// pixels a point
    pub k: f32,
    /// the lens: pixels a metre at one metre
    pub f: f32,
    /// the horizon's height on the screen and the centre's x
    pub hor: f32,
    pub cx: f32,
}

impl View {
    pub fn new(w: f32, h: f32, k: f32) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        View {
            w,
            h,
            k: k.max(0.25),
            f: 1.12 * w.min(h * 0.62),
            hor: h * 0.20,
            cx: w * 0.5,
        }
    }

    pub fn project(&self, p: [f32; 3]) -> [f32; 2] {
        let z = p[2].max(0.3);
        [
            self.cx + self.f * p[0] / z,
            self.hor + self.f * (EYE - p[1]) / z,
        ]
    }

    /// Pixels a metre at depth `z`.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.3)
    }

    /// The ground under a screen point (x, z), when it is below the horizon and near enough.
    pub fn ground(&self, px: [f32; 2]) -> Option<[f32; 2]> {
        let dy = px[1] - self.hor;
        if dy < self.f * EYE / 40.0 {
            return None;
        }
        let z = self.f * EYE / dy;
        Some([(px[0] - self.cx) * z / self.f, z])
    }

    /// The lane whose line a screen point is nearest (by its ground, or by height on the screen).
    pub fn lane_near(&self, px: [f32; 2]) -> usize {
        let z = self.ground(px).map(|g| g[1]).unwrap_or(LANES[N - 1]);
        let mut best = 0;
        for (i, l) in LANES.iter().enumerate() {
            if (l - z).abs() < (LANES[best] - z).abs() {
                best = i;
            }
        }
        best
    }

    /// A shadow's place on the ground for a point at height.
    pub fn shadow(&self, p: [f32; 3]) -> [f32; 2] {
        self.project([p[0] + SHADOW[0] * p[1], 0.0, p[2] + SHADOW[1] * p[1]])
    }
}

/// The scene's natural colours (straight RGB).
pub mod ink {
    pub const BARK: [f32; 4] = [0.24, 0.21, 0.19, 1.0];
    pub const BARK_LIT: [f32; 4] = [0.37, 0.34, 0.32, 1.0];
    pub const BARK_DARK: [f32; 4] = [0.10, 0.09, 0.08, 1.0];
    pub const LEAF: [f32; 4] = [0.13, 0.20, 0.09, 1.0];
    pub const LEAF_LIT: [f32; 4] = [0.33, 0.45, 0.20, 1.0];
    pub const SHADE: [f32; 4] = [0.20, 0.11, 0.08, 0.58];
}

/// The trees that are not anybody's: further back, and two close to us framing the picture. (x, z, r).
const STANDING: [(f32, f32, f32); 8] = [
    (-0.95, 1.7, 0.16),
    (1.05, 2.1, 0.12),
    (-4.9, 12.5, 0.46),
    (7.1, 14.5, 0.52),
    (-9.8, 10.0, 0.55),
    (9.6, 9.5, 0.48),
    (3.4, 18.0, 0.40),
    (-1.4, 21.5, 0.36),
];

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One tamarind: a short, thick, crooked trunk, dark and rough, buttressed at its foot and lit on its left
/// by the low sun, parting at three or four metres into heavy limbs that climb out of the picture.
pub fn trunk(p: &mut Painter, v: &View, t: &Trunk, seed: u32) {
    let s = v.scale(t.z);
    let r = t.r * s;
    let soft = 0.8 * v.k;
    let fork = 2.6 + 1.6 * hash(seed * 3 + 1);
    // a crooked line from the foot to the fork: three bends of its own
    let mut spine = [[0.0f32; 2]; 4];
    let mut wide = [0.0f32; 4];
    for (i, q) in spine.iter_mut().enumerate() {
        let a = i as f32 / 3.0;
        let y = fork * a;
        let kink = if i == 0 {
            0.0
        } else {
            (hash(seed * 19 + i as u32) - 0.5) * 0.7 * t.r
        };
        *q = v.project([t.x + t.lean * y + kink, y, t.z]);
        wide[i] = r * (1.25 - 0.35 * a) * (0.92 + 0.16 * hash(seed * 23 + i as u32));
    }
    buttresses(p, v, t, seed, spine[0], r, soft);
    // the body, then its light and its dark side, each one stroke from foot to fork (no rings)
    for i in 0..3 {
        p.line(
            spine[i],
            spine[i + 1],
            wide[i].max(wide[i + 1]),
            soft,
            ink::BARK,
        );
    }
    for (off, w, col) in [
        (-0.52f32, 0.36f32, ink::BARK_LIT),
        (0.55, 0.34, ink::BARK_DARK),
    ] {
        for i in 0..3 {
            let pa = [spine[i][0] + off * wide[i], spine[i][1]];
            let pb = [spine[i + 1][0] + off * wide[i + 1], spine[i + 1][1]];
            p.line(pa, pb, w * wide[i], wide[i] * 0.35 + soft, col);
        }
    }
    // the bark's furrows: long dark cracks running the trunk's length
    let n = 2 + (r / (10.0 * v.k)).min(5.0) as u32;
    for i in 0..n {
        let u = (hash(seed * 97 + i) - 0.5) * 1.3;
        let a = 0.25 * hash(seed * 131 + i * 7);
        let b = 0.6 + 0.4 * hash(seed * 17 + i * 3);
        let at = |f: f32| {
            let k = (f * 3.0).min(2.999);
            let j = k as usize;
            let g = k - j as f32;
            let x = spine[j][0] + (spine[j + 1][0] - spine[j][0]) * g;
            let y = spine[j][1] + (spine[j + 1][1] - spine[j][1]) * g;
            [x + u * (wide[j] + (wide[j + 1] - wide[j]) * g), y]
        };
        p.line(
            at(a),
            at(b),
            (0.06 * r).max(0.6 * v.k),
            soft,
            [0.07, 0.06, 0.05, 0.55],
        );
    }
    // the limbs, heavy and spreading, out of the picture
    let mid = spine[3];
    let limbs = 2 + (hash(seed * 7) * 2.0) as u32;
    let top_x = mid[0];
    for i in 0..limbs {
        let ang = (hash(seed * 11 + i) - 0.5) * 0.7 + if i % 2 == 0 { -0.95 } else { 0.85 };
        let len = 1.3 + 0.9 * hash(seed * 13 + i);
        let elbow = v.project([
            t.x + t.lean * fork + ang.sin() * len * 0.45 + (hash(seed * 41 + i) - 0.5) * 0.6,
            fork + ang.cos() * len * 0.45,
            t.z,
        ]);
        let top = v.project([
            t.x + t.lean * fork + ang.sin() * len * 1.2,
            fork + ang.cos() * len,
            t.z,
        ]);
        let rl = wide[3] * (0.55 + 0.2 * hash(seed * 17 + i));
        p.line([top_x, mid[1]], elbow, rl, soft, ink::BARK);
        p.line(elbow, top, rl * 0.7, soft, ink::BARK);
        p.line(
            [top_x - rl * 0.45, mid[1]],
            [elbow[0] - rl * 0.4, elbow[1]],
            rl * 0.3,
            rl * 0.3 + soft,
            ink::BARK_LIT,
        );
    }
}

/// The buttresses: three or four roots flaring out from a metre up the trunk into the sand.
fn buttresses(p: &mut Painter, v: &View, t: &Trunk, seed: u32, base: [f32; 2], r: f32, soft: f32) {
    let n = 3 + (hash(seed * 5 + 2) * 2.0) as u32;
    for i in 0..n {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let reach = t.r * (1.4 + 0.8 * hash(seed * 29 + i));
        let dz = (hash(seed * 31 + i) - 0.5) * t.r;
        let up = 0.35 + 0.45 * hash(seed * 37 + i);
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
    let h = 9.0;
    let b = v.shadow([t.x + t.lean * h, h, t.z]);
    let r = t.r * v.scale(t.z) * 1.1;
    p.line(a, b, r, r * 0.6 + v.k, ink::SHADE);
}

/// A crown of feathery tamarind leaves: clusters of small leaf masses with the sky through them.
pub fn crown(p: &mut Painter, v: &View, c: [f32; 3], spread: f32, seed: u32) {
    let s = v.scale(c[2]);
    let n = (28.0 * spread) as u32;
    for i in 0..n {
        let a = hash(seed * 7 + i) * std::f32::consts::TAU;
        let d = hash(seed * 13 + i * 5).sqrt() * spread;
        let q = [c[0] + a.cos() * d, c[1] + a.sin() * d * 0.45, c[2]];
        let pq = v.project(q);
        let r = (0.12 + 0.22 * hash(seed * 29 + i)) * s;
        let lit = hash(seed * 3 + i * 11) < 0.35 && a.cos() < 0.2;
        let col = if lit { ink::LEAF_LIT } else { ink::LEAF };
        p.disc(pq, r, r * 0.5 + v.k, col);
    }
}

/// The still part of the picture, drawn once a size: the trees that stand back, their crowns, every
/// trunk's shadow on the sand, the two close trunks framing it all.
pub fn still(p: &mut Painter, v: &View) {
    // shadows first: they lie on the ground under everything
    for (i, &(x, z, r)) in STANDING.iter().enumerate() {
        trunk_shadow(
            p,
            v,
            &Trunk {
                x,
                z,
                r,
                lean: 0.02 * (hash(i as u32) - 0.5),
            },
        );
    }
    for lane in 0..N {
        for side in 0..2 {
            trunk_shadow(p, v, &lane_trunk(lane, side));
        }
    }
    // the trees further back, far to near
    let mut order: Vec<usize> = (2..STANDING.len()).collect();
    order.sort_by(|&a, &b| STANDING[b].1.total_cmp(&STANDING[a].1));
    for i in order {
        let (x, z, r) = STANDING[i];
        let t = Trunk {
            x,
            z,
            r,
            lean: 0.04 * (hash(i as u32 * 5) - 0.5),
        };
        trunk(p, v, &t, i as u32 + 40);
        crown(
            p,
            v,
            [
                x + 1.5 * (hash(i as u32) - 0.5),
                4.6 + 1.4 * hash(i as u32 + 9),
                z,
            ],
            3.4 + 1.6 * hash(i as u32 + 21),
            i as u32,
        );
    }
}

/// The two trunks closest to us, in front of everything (drawn last each picture).
pub fn framing(p: &mut Painter, v: &View) {
    for (i, &(x, z, r)) in STANDING.iter().take(2).enumerate() {
        let t = Trunk {
            x,
            z,
            r,
            lean: if i == 0 { 0.05 } else { -0.03 },
        };
        trunk(p, v, &t, i as u32 + 77);
    }
    // the near canopy overhead: leaves hanging into the top of the picture
    for i in 0..120u32 {
        let x = (hash(i * 3 + 1) - 0.5) * 7.0;
        let y = 4.6 + 1.6 * hash(i * 5 + 2);
        let z = 3.0 + 3.0 * hash(i * 7 + 3);
        let q = v.project([x, y, z]);
        if q[1] > v.h * 0.12 {
            continue;
        }
        let r = (0.08 + 0.14 * hash(i * 11 + 4)) * v.scale(z);
        let col = if hash(i * 13) < 0.25 {
            ink::LEAF_LIT
        } else {
            ink::LEAF
        };
        p.disc(q, r, r * 0.6 + v.k, col);
    }
}
