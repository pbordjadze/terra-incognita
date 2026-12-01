//! The scene as Gardner built his: a list of ellipsoids, each a quadric surface with its own axes, size,
//! colour, texture weight and translucence thresholds (Gardner 1984, 1985; US 4,677,576's object lists).
//! The rolls are clusters of ellipsoids laid along the wave's crests, perturbed at random within the
//! cluster as his clustering algorithm did, with fewer and larger ones far off (the patent's levels of
//! detail); the glider is eight more, opaque.

use crate::wave::{self, Glider, AXIS_M, BASE_M, TRAIN, WRAP_V};

/// One ellipsoid, in the render frame: x toward the northeast (where the wave comes from), y along the
/// rolls (northwest), z up; metres. `axes` are its own axes (unit), `r` its radii along them.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub c: [f64; 3],
    pub axes: [[f32; 3]; 3],
    pub r: [f32; 3],
    /// What it is: 0 cloud (textured, translucent), 1 solid (the glider).
    pub kind: f32,
    /// The roll's axis it turns about (x, z), and its turn (rad).
    pub spin: [f64; 3],
    /// Colour and texture weight (Gardner's "percent texture weight").
    pub col: [f32; 4],
    /// Translucence: T1 (the threshold at the middle), T2 (at the limb), D (the range over which it goes
    /// from clear to solid), and a fade (the moist layer's and the train's switches).
    pub thr: [f32; 4],
}

const AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// One lobe of a roll's cross-section: ahead of the roll's middle (m, positive toward the southwest),
/// height (m), radii across and up (m), and its thresholds (T1, T2).
struct Lobe {
    ahead: f64,
    z: f64,
    ru: f32,
    rz: f32,
    t: [f32; 2],
    warm: f32,
}

const LOBES: [Lobe; 4] = [
    // the body
    Lobe {
        ahead: 0.0,
        z: AXIS_M,
        ru: 850.0,
        rz: 480.0,
        t: [-0.05, 0.42],
        warm: 0.0,
    },
    // its crown, where the rising front air piles up
    Lobe {
        ahead: 330.0,
        z: AXIS_M + 250.0,
        ru: 520.0,
        rz: 320.0,
        t: [-0.02, 0.44],
        warm: 0.6,
    },
    // the low leading arc
    Lobe {
        ahead: 400.0,
        z: BASE_M + 280.0,
        ru: 330.0,
        rz: 240.0,
        t: [0.0, 0.46],
        warm: 0.0,
    },
    // the back, evaporating as it sinks
    Lobe {
        ahead: -560.0,
        z: AXIS_M + 40.0,
        ru: 500.0,
        rz: 330.0,
        t: [0.10, 0.56],
        warm: 0.2,
    },
];

/// The levels of detail: spacing along the roll (m), how far from the camera each reaches (m), and
/// which lobes it keeps.
const LEVELS: [(f64, f64, &[usize]); 4] = [
    (650.0, 5_000.0, &[0, 1, 2, 3]),
    (1300.0, 14_000.0, &[0, 1, 3]),
    (2600.0, 34_000.0, &[0, 1]),
    (5200.0, 70_000.0, &[0]),
];

/// The roll's middle is this far ahead of its wave's crest (m): the cloud forms on the rising front.
const AHEAD_OF_CREST: f64 = 150.0;

fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(c.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

/// What the rolls look like now: how much of each is there (the moist layer and the train fading in
/// and out), their turn, and where the camera is along them and which way it looks (+1 / -1 along y).
pub struct Rolls {
    pub fade: [f32; 4],
    pub spin: f64,
    pub cam_v: f64,
    pub look: f64,
}

/// Lays the rolls' ellipsoids into `out` (wave frame: x = -u).
pub fn rolls(out: &mut Vec<Shape>, r: &Rolls) {
    for (k, share) in TRAIN.iter().enumerate() {
        let fade = r.fade[k];
        if fade <= 0.003 {
            continue;
        }
        let x_mid = -(wave::crest(k) + AHEAD_OF_CREST);
        let depth = (0.55 + 0.45 * share) as f32;
        // the later rolls are seen far off and over the first: coarser from the start
        let first_level = if k == 0 { 0 } else { 1 };
        let mut near = 0.0;
        for (level, &(step, reach, lobes)) in LEVELS.iter().enumerate().skip(first_level) {
            let j0 = ((r.cam_v - reach) / step).floor() as i64;
            let j1 = ((r.cam_v + reach) / step).ceil() as i64;
            for j in j0..=j1 {
                let v = j as f64 * step;
                let dv = v - r.cam_v;
                if dv.abs() < near || dv.abs() >= reach || dv * r.look < -2.0 * step {
                    continue;
                }
                let jj = (j.rem_euclid((WRAP_V / step) as i64)) as u32;
                for &li in lobes {
                    let lobe = &LOBES[li];
                    let h = |n: u32| hash(jj * 4 + li as u32, (k * 8 + level) as u32, n) - 0.5;
                    let grow = 1.0 + 0.16 * h(1) + 0.15 * level as f32;
                    let ru = lobe.ru * grow * (0.8 + 0.2 * depth);
                    let rz = lobe.rz * grow.min(1.25) * depth;
                    let z = BASE_M + (lobe.z - BASE_M) * depth as f64 + 40.0 * h(3) as f64;
                    out.push(Shape {
                        c: [
                            x_mid - lobe.ahead - 0.12 * ru as f64 * h(2) as f64,
                            v + step * 0.35 * h(4) as f64,
                            z.max(rz as f64 * 0.55 + 40.0),
                        ],
                        axes: AXES,
                        r: [ru, step as f32 * (1.1 + 0.25 * h(5)), rz],
                        kind: 0.0,
                        spin: [x_mid, BASE_M + (AXIS_M - BASE_M) * depth as f64, r.spin],
                        col: [1.0, 0.97 - 0.05 * lobe.warm, 0.93 - 0.08 * lobe.warm, 0.55],
                        thr: [lobe.t[0], lobe.t[1], 0.2, fade],
                    });
                }
            }
            near = reach;
        }
    }
}

/// How deep a point (u ahead of the first crest, z, m) is inside the leading roll's lobes: 0 outside or
/// on a surface .. 1 at a lobe's middle.
pub fn inside(u: f64, z: f64) -> f64 {
    let mid = wave::crest(0) + AHEAD_OF_CREST;
    LOBES[..3]
        .iter()
        .map(|l| {
            let du = (u - mid - l.ahead) / l.ru as f64;
            let dz = (z - l.z) / l.rz as f64;
            1.0 - (du * du + dz * dz)
        })
        .fold(0.0, f64::max)
}

/// The glider's frame in the render frame: forward, right, up (unit).
pub fn glider_axes(g: &Glider) -> [[f64; 3]; 3] {
    // heading: psi turns from +y toward +u, which is -x
    let f = [-g.psi.sin(), g.psi.cos(), 0.0];
    let r0 = [g.psi.cos(), g.psi.sin(), 0.0];
    let (s, c) = g.bank.sin_cos();
    // right wing down: right tips below, up leans toward the right
    let r = [r0[0] * c, r0[1] * c, -s];
    let u = [r0[0] * s, r0[1] * s, c];
    [f, r, u]
}

/// The glider: wingtips, fuselage, canopy, wing, tailplane, fin, rudder, as Gardner made aircraft of quadrics.
/// `min_r` is the thinnest radius drawn (m): about a raster pixel at the glider's distance, so the
/// wings and tail stay solid strokes however far off it is.
pub fn glider(out: &mut Vec<Shape>, g: &Glider, x: f64, min_r: f32) {
    let [f, r, u] = glider_axes(g);
    let at = |df: f64, dr: f64, du: f64| -> [f64; 3] {
        [
            x + f[0] * df + r[0] * dr + u[0] * du,
            g.v + f[1] * df + r[1] * dr + u[1] * du,
            g.z + f[2] * df + r[2] * dr + u[2] * du,
        ]
    };
    let axes = [f, r, u].map(|a| a.map(|v| v as f32));
    let white = [0.96, 0.96, 0.94, 0.05];
    // the day-glo orange of the period's gliders, on the wingtips, for other pilots to see
    let dayglo = [0.98, 0.40, 0.10, 0.0];
    let parts: [([f64; 3], [f32; 3], [f32; 4]); 8] = [
        ([0.35, 7.7, 0.3], [0.6, 1.2, 0.1], dayglo),
        ([0.35, -7.7, 0.3], [0.6, 1.2, 0.1], dayglo),
        ([0.0, 0.0, 0.0], [3.8, 0.42, 0.5], white),
        ([1.3, 0.0, 0.32], [0.95, 0.3, 0.3], [0.16, 0.2, 0.26, 0.0]),
        ([0.35, 0.0, 0.3], [0.55, 8.8, 0.07], white),
        ([-3.5, 0.0, 1.05], [0.32, 1.5, 0.04], white),
        ([-3.35, 0.0, 0.55], [0.55, 0.05, 0.62], white),
        (
            [-3.6, 0.0, 0.62],
            [0.28, 0.07, 0.3],
            [0.85, 0.18, 0.14, 0.0],
        ),
    ];
    for (o, rad, col) in parts {
        out.push(Shape {
            c: at(o[0], o[1], o[2]),
            axes,
            r: rad.map(|v| v.max(min_r)),
            kind: 1.0,
            spin: [0.0, 0.0, 0.0],
            col,
            thr: [-10.0, -10.0, 1.0, 1.0],
        });
    }
}
