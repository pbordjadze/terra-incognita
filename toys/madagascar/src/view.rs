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
    pub const BARK: [f32; 4] = [0.27, 0.23, 0.20, 1.0];
    pub const BARK_LIT: [f32; 4] = [0.40, 0.35, 0.30, 1.0];
    pub const BARK_DARK: [f32; 4] = [0.14, 0.12, 0.11, 1.0];
    pub const LEAF: [f32; 4] = [0.13, 0.20, 0.09, 1.0];
    pub const LEAF_LIT: [f32; 4] = [0.33, 0.45, 0.20, 1.0];
    pub const SHADE: [f32; 4] = [0.20, 0.11, 0.08, 0.58];
}

/// The trees that are not anybody's: further back, and two close to us framing the picture. (x, z, r).
const STANDING: [(f32, f32, f32); 14] = [
    (-0.95, 1.7, 0.16),
    (1.05, 2.1, 0.12),
    (-5.6, 12.5, 0.30),
    (-3.9, 14.0, 0.22),
    (4.4, 12.0, 0.26),
    (6.3, 13.5, 0.34),
    (-7.5, 16.5, 0.30),
    (2.6, 17.0, 0.20),
    (-2.2, 18.5, 0.18),
    (8.0, 18.0, 0.32),
    (-9.5, 11.0, 0.40),
    (10.5, 10.5, 0.38),
    (0.8, 21.0, 0.24),
    (-12.0, 14.5, 0.34),
];

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One tamarind: a short thick trunk, dark and rough, flared at its foot and lit on its left by the low
/// sun, parting at three or four metres into limbs that climb out of the picture.
pub fn trunk(p: &mut Painter, v: &View, t: &Trunk, seed: u32) {
    let s = v.scale(t.z);
    let r = t.r * s;
    let soft = 0.8 * v.k;
    let fork = 3.0 + 1.5 * hash(seed * 3 + 1);
    let base = v.project([t.x, 0.0, t.z]);
    let mid = v.project([t.x + t.lean * fork, fork, t.z]);
    // the foot's flare and roots
    p.disc(
        [base[0], base[1] - r * 0.4],
        r * 1.6,
        soft + r * 0.2,
        ink::BARK,
    );
    for (i, d) in [-1.0f32, 1.0].iter().enumerate() {
        let a = [
            base[0] + d * r * (2.0 + hash(seed + i as u32)),
            base[1] + r * 0.15,
        ];
        p.line(
            [base[0], base[1] - r],
            a,
            r * 0.35,
            soft + r * 0.2,
            ink::BARK,
        );
    }
    // the trunk, tapering a little to the fork
    let steps = 4;
    for i in 0..steps {
        let a = i as f32 / steps as f32;
        let b = (i + 1) as f32 / steps as f32;
        let pa = [
            base[0] + (mid[0] - base[0]) * a,
            base[1] + (mid[1] - base[1]) * a,
        ];
        let pb = [
            base[0] + (mid[0] - base[0]) * b,
            base[1] + (mid[1] - base[1]) * b,
        ];
        let ri = r * (1.15 - 0.3 * a);
        p.line(pa, pb, ri, soft, ink::BARK);
        p.line(
            [pa[0] - ri * 0.5, pa[1]],
            [pb[0] - ri * 0.5, pb[1]],
            ri * 0.32,
            ri * 0.3 + soft,
            ink::BARK_LIT,
        );
        p.line(
            [pa[0] + ri * 0.55, pa[1]],
            [pb[0] + ri * 0.55, pb[1]],
            ri * 0.3,
            ri * 0.2 + soft,
            ink::BARK_DARK,
        );
    }
    // the limbs, leaning out and up out of the picture
    let limbs = 2 + (hash(seed * 7) * 2.0) as u32;
    for i in 0..limbs {
        let ang = (hash(seed * 11 + i) - 0.5) * 1.3 + if i == 0 { -0.35 } else { 0.35 };
        let len = 6.0 + 4.0 * hash(seed * 13 + i);
        let top = v.project([
            t.x + t.lean * fork + ang.sin() * len,
            fork + ang.cos() * len,
            t.z,
        ]);
        let rl = r * (0.55 + 0.15 * hash(seed * 17 + i));
        p.line(mid, top, rl, soft, ink::BARK);
        p.line(
            [mid[0] - rl * 0.45, mid[1]],
            [top[0] - rl * 0.45, top[1]],
            rl * 0.3,
            rl * 0.3 + soft,
            ink::BARK_LIT,
        );
    }
    // the bark's furrows: short dark runs up the trunk
    let n = 6 + (r / (6.0 * v.k)).min(10.0) as u32;
    for i in 0..n {
        let a = hash(seed * 97 + i);
        let b = hash(seed * 131 + i * 7);
        let y0 = a * (fork - 0.5);
        let len = 0.3 + 0.6 * b;
        let dx = (hash(seed * 17 + i * 3) - 0.5) * 1.4 * t.r;
        let p0 = v.project([t.x + dx + t.lean * y0, y0, t.z - t.r * 0.5]);
        let p1 = v.project([t.x + dx + t.lean * (y0 + len), y0 + len, t.z - t.r * 0.5]);
        p.line(
            p0,
            p1,
            (0.07 * r).max(0.6 * v.k),
            soft,
            [0.08, 0.07, 0.06, 0.6],
        );
    }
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
    let n = 70;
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
                5.2 + 1.5 * hash(i as u32 + 9),
                z,
            ],
            2.6,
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
