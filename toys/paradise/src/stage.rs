//! The tabletop and the lens: a court of bare earth on a forest floor modelled in clay, a sapling across
//! above it where the females sit, the trunks and tree ferns of the montane forest behind, and the camera
//! low in front, as an animator shoots a puppet set (`Stage::project`). Metres in the world: x to the right,
//! y up, z toward the camera, the court's middle at the origin.

use crate::clay::Piece;

/// The camera: where it stands (m) and how far it looks down (rad).
pub const CAM: [f32; 3] = [0.0, 0.55, 1.0];
pub const PITCH: f32 = 0.33;

/// The court: bare earth, an oval this wide and deep (half-axes, m), its middle at the origin.
pub const COURT: [f32; 2] = [0.46, 0.3];
/// The display perch above it: its height (m), its depth, its ends.
pub const PERCH_Y: f32 = 0.5;
pub const PERCH_Z: f32 = -0.12;
pub const PERCH_X: [f32; 2] = [-0.62, 0.62];

/// The sapling's top at x: a stem leaning up from the left, bowed a little under its own weight.
pub fn branch_y(x: f32) -> f32 {
    let u = (x - PERCH_X[0]) / (PERCH_X[1] - PERCH_X[0]);
    PERCH_Y - 0.045 + 0.09 * u - 0.035 * (u * std::f32::consts::PI).sin() + 0.006 * (x * 23.0).sin()
}

/// A small, steady random stream (for the set and the birds' marks).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Where a world point lands in the G-buffer: its pixel, pixels a metre there, and its depth (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub px: [f32; 2],
    pub ppm: f32,
    pub depth: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Stage {
    /// pixels a metre at a metre's distance
    pub f: f32,
    /// the principal point (px)
    pub c: [f32; 2],
    pub size: [f32; 2],
}

pub fn depth01(d: f32) -> f32 {
    ((d - 0.25) / 5.0).clamp(0.002, 0.998)
}

impl Stage {
    /// The lens for a G-buffer this size (px).
    pub fn new(size: [f32; 2]) -> Stage {
        let (w, h) = (size[0].max(1.0), size[1].max(1.0));
        // the court and its perch fill a phone's width; on a wide screen the height decides
        let f = (w * 1.65).min(h * 0.76);
        Stage {
            f,
            c: [w * 0.5, h * 0.66],
            size: [w, h],
        }
    }

    /// The camera's view of a point: (right, up, distance ahead).
    fn cam(p: [f32; 3]) -> [f32; 3] {
        let r = [p[0] - CAM[0], p[1] - CAM[1], p[2] - CAM[2]];
        let (s, c) = PITCH.sin_cos();
        let d = -r[1] * s - r[2] * c;
        let up = r[1] * c - r[2] * s;
        [r[0], up, d]
    }

    pub fn project(&self, p: [f32; 3]) -> Seen {
        let v = Stage::cam(p);
        let d = v[2].max(0.05);
        let ppm = self.f / d;
        Seen {
            px: [self.c[0] + v[0] * ppm, self.c[1] - v[1] * ppm],
            ppm,
            depth: depth01(d),
        }
    }

    /// The point on the plane y = `y` under a pixel (for a finger), if the ray meets it ahead.
    pub fn on_plane(&self, px: [f32; 2], y: f32) -> Option<[f32; 3]> {
        let x = (px[0] - self.c[0]) / self.f;
        let u = -(px[1] - self.c[1]) / self.f;
        let (s, c) = PITCH.sin_cos();
        // the ray's direction in the world: right x, up u, ahead 1
        let dir = [x, u * c - s, -u * s - c];
        if dir[1].abs() < 1e-5 {
            return None;
        }
        let t = (y - CAM[1]) / dir[1];
        (t > 0.0).then(|| [CAM[0] + dir[0] * t, y, CAM[2] + dir[2] * t])
    }

    /// The point at depth z (m) under a pixel, on the vertical plane there.
    pub fn on_wall(&self, px: [f32; 2], z: f32) -> [f32; 3] {
        let x = (px[0] - self.c[0]) / self.f;
        let u = -(px[1] - self.c[1]) / self.f;
        let (s, c) = PITCH.sin_cos();
        let dir = [x, u * c - s, -u * s - c];
        let t = (z - CAM[2]) / dir[2].min(-1e-4);
        [CAM[0] + dir[0] * t, CAM[1] + dir[1] * t, z]
    }
}

/// What a modeller does with the clay: rolls a piece between two points of the world.
pub struct Hands<'a> {
    pub stage: &'a Stage,
    pub out: &'a mut Vec<Piece>,
}

/// How a piece is made: which clay, its profile, its depth toward the lens, its marks.
#[derive(Clone, Copy)]
pub struct Make {
    pub mat: f32,
    pub flat: f32,
    pub thick: f32,
    pub seed: f32,
    pub score: f32,
    pub bias: [f32; 2],
}

impl Make {
    pub fn clay(mat: f32, seed: f32) -> Make {
        Make {
            mat,
            flat: 0.5,
            thick: 0.9,
            seed,
            score: 0.0,
            bias: [0.0, 0.0],
        }
    }
    pub fn flat(mut self, flat: f32, thick: f32) -> Make {
        self.flat = flat;
        self.thick = thick;
        self
    }
    pub fn scored(mut self) -> Make {
        self.score = 1.0;
        self
    }
    pub fn bias(mut self, b: [f32; 2]) -> Make {
        self.bias = b;
        self
    }
    pub fn seed(mut self, s: f32) -> Make {
        self.seed = s;
        self
    }
}

impl Hands<'_> {
    /// A tapered roll of clay from `a` to `b` (m), its radius `ra` at a and `rb` at b (m).
    pub fn roll(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, m: Make) {
        let (sa, sb) = (self.stage.project(a), self.stage.project(b));
        self.out.push(Piece {
            a: sa.px,
            b: sb.px,
            ra: (ra * sa.ppm).max(0.6),
            rb: (rb * sb.ppm).max(0.6),
            depth: 0.5 * (sa.depth + sb.depth),
            thick: m.thick,
            mat: m.mat,
            seed: m.seed,
            flat: m.flat,
            score: m.score,
            bias: m.bias,
            _pad: [0.0; 2],
        });
    }
    /// A ball of clay at `p`, radius `r` (m).
    pub fn ball(&mut self, p: [f32; 3], r: f32, m: Make) {
        self.roll(p, p, r, r, m);
    }
    /// A piece lying flat on the ground (a leaf, a pad of moss): drawn foreshortened, facing up.
    /// A fallen leaf lying at p: a stalk, a blade broadest a little above its base and drawn to a point,
    /// a darker midrib down it; one in four curls, its tip lifted off the ground.
    pub fn lying(&mut self, p: [f32; 3], len: f32, wide: f32, turn: f32, m: Make) {
        let (s, c) = turn.sin_cos();
        let pick = ((turn * 91.7 + m.seed * 0.37).sin() * 43_758.547)
            .fract()
            .abs();
        let curl = if pick > 0.75 { 0.3 * len } else { 0.0 };
        let along = |k: f32, up: f32| {
            [
                p[0] + c * len * (k - 0.5),
                p[1] + up,
                p[2] + s * len * (k - 0.5),
            ]
        };
        // seen from low, a flat thing is thinner the more it runs away from the lens
        let squash = (0.35 + 0.35 * c.abs()) * if curl > 0.0 { 0.75 } else { 1.0 };
        let w = wide * squash;
        let flat = m.bias([0.0, -1.4]);
        let base = along(0.0, 0.0);
        let broad = along(0.38, curl * 0.15);
        let tip = along(1.0, curl);
        self.roll(along(-0.12, 0.0), base, w * 0.12, w * 0.12, flat);
        self.roll(base, broad, w * 0.55, w, flat);
        self.roll(broad, tip, w, w * 0.08, flat.seed(m.seed + 0.5));
        let rib = Make { mat: 22.0, ..flat };
        // (a hair toward the lens, so the blade's dome doesn't swallow it)
        let near = |q: [f32; 3]| [q[0], q[1] + 0.001, q[2] + 0.004];
        self.roll(
            near(base),
            near(along(0.92, curl * 0.9)),
            w * 0.1,
            w * 0.06,
            rib,
        );
    }
}

/// The set: everything that doesn't move. Its pieces are the same every exposure (no hand touches them).
pub fn set(h: &mut Hands) {
    floor(h);
    forest(h);
    perch(h);
    foreground(h);
}

/// The litter on the forest floor round the court (the floor itself, and the court's swept earth, are a
/// sheet of clay the lamp pass lays under everything: `light.wgsl`).
fn floor(h: &mut Hands) {
    // the litter: fallen leaves and twigs everywhere the bird doesn't sweep
    let mut rng = Rng::new(7);
    for i in 0..460 {
        let x = rng.range(-1.3, 1.3);
        let z = if i < 380 {
            rng.range(-0.9, 0.85)
        } else {
            rng.range(-2.6, -0.9)
        };
        let e = (x / (COURT[0] + 0.06)).powi(2) + (z / (COURT[1] + 0.05)).powi(2);
        if e < 1.0 || z > 0.8 {
            continue;
        }
        let mat = 20.0 + (rng.f() * 4.0).floor();
        let len = rng.range(0.025, 0.09);
        h.lying(
            [x, 0.006, z],
            len,
            len * rng.range(0.34, 0.5),
            rng.range(0.0, std::f32::consts::PI),
            Make::clay(mat, 100.0 + i as f32).flat(0.2, 0.3),
        );
        if rng.f() < 0.15 {
            // a twig
            let tw = rng.range(-1.0, 1.0);
            h.roll(
                [x, 0.008, z],
                [x + 0.12 * tw.cos(), 0.008, z + 0.06 * tw.sin()],
                0.004,
                0.003,
                Make::clay(11.0, 300.0 + i as f32),
            );
        }
    }
}

/// The trunks, the moss on them and the tree ferns, back into the mist.
fn forest(h: &mut Hands) {
    let mut rng = Rng::new(19);
    let trunks: [(f32, f32, f32); 8] = [
        (-1.2, -1.4, 0.085),
        (1.0, -1.25, 0.07),
        (-0.35, -2.4, 0.22),
        (0.55, -2.0, 0.15),
        (-2.0, -2.9, 0.3),
        (1.9, -2.6, 0.26),
        (0.0, -4.0, 0.35),
        (-1.0, -3.6, 0.2),
    ];
    for (i, &(x, z, r)) in trunks.iter().enumerate() {
        let lean = rng.range(-0.08, 0.08);
        let s = i as f32 * 10.0;
        h.roll(
            [x, -0.4, z],
            [x + lean, 3.5, z],
            r * 1.15,
            r * 0.8,
            Make::clay(11.0, 500.0 + s).scored(),
        );
        // moss in pads up the near trunks and hanging from them
        let pads = if z > -1.5 { 7 } else { 0 };
        for k in 0..pads {
            let y = rng.range(0.1, 2.6);
            let side = if rng.f() < 0.5 { -1.0 } else { 1.0 };
            let at = [x + lean * y / 3.5 + side * r * 0.7, y, z + r * 0.5];
            for j in 0..5 {
                let o = [rng.range(-0.6, 0.6) * r, rng.range(-0.15, 0.15), 0.0];
                h.ball(
                    [at[0] + o[0], at[1] + o[1], at[2]],
                    r * rng.range(0.12, 0.22),
                    Make::clay(10.0, 600.0 + s + k as f32 * 7.0 + j as f32).flat(0.3, 0.4),
                );
            }
            if rng.f() < 0.5 {
                let long = rng.range(0.15, 0.4);
                h.roll(
                    at,
                    [at[0] + rng.range(-0.03, 0.03), at[1] - long, at[2] + 0.02],
                    r * 0.18,
                    0.006,
                    Make::clay(13.0, 700.0 + s + k as f32).scored(),
                );
            }
        }
    }
    tree_fern(h, [-0.85, 0.0, -1.6], 1.45, 1.0);
    tree_fern(h, [1.25, 0.0, -2.2], 1.8, 2.0);
    tree_fern(h, [0.15, 0.0, -3.0], 2.2, 3.0);
}

/// A tree fern: a mossy stem and fronds arching from its crown, each a spine with leaflets either side.
fn tree_fern(h: &mut Hands, foot: [f32; 3], tall: f32, seed: f32) {
    let crown = [foot[0], foot[1] + tall, foot[2]];
    h.roll(
        [foot[0], foot[1] - 0.3, foot[2]],
        crown,
        0.07,
        0.06,
        Make::clay(11.0, 800.0 + seed).scored(),
    );
    let fronds = 9;
    for f in 0..fronds {
        let ang = (f as f32 + 0.5) / fronds as f32 * std::f32::consts::TAU + seed;
        let (s, c) = ang.sin_cos();
        let reach = 0.75;
        let mut prev = crown;
        let segs = 9;
        for k in 1..=segs {
            let t = k as f32 / segs as f32;
            // out and up, then drooping
            let p = [
                crown[0] + c * reach * t,
                crown[1] + 0.35 * t - 0.75 * t * t,
                crown[2] + s * reach * t * 0.6,
            ];
            let m = Make::clay(14.0, 900.0 + seed * 50.0 + f as f32 * 9.0 + k as f32);
            h.roll(prev, p, 0.008, 0.006, m);
            let leaf = 0.11 * (1.0 - t * 0.7);
            for side in [-1.0f32, 1.0] {
                let tip = [
                    p[0] - s * leaf * side * 0.9,
                    p[1] - leaf * 0.35,
                    p[2] + c * leaf * side * 0.6,
                ];
                h.roll(p, tip, 0.018 * (1.0 - t * 0.5), 0.006, m.flat(0.25, 0.5));
            }
            prev = p;
        }
    }
}

/// The display perch: a sapling across the court, held by two upright stems, moss on it.
fn perch(h: &mut Hands) {
    let m = Make::clay(11.0, 1200.0).scored();
    // the sapling: one stem rising from the litter on the left, leaning across, thinning as it goes
    let n = 9;
    let x_at =
        |i: usize| PERCH_X[0] - 0.14 + (PERCH_X[1] - PERCH_X[0] + 0.28) * i as f32 / n as f32;
    for i in 0..n {
        let (x0, x1) = (x_at(i), x_at(i + 1));
        let k = i as f32 / n as f32;
        h.roll(
            [x0, branch_y(x0), PERCH_Z],
            [x1, branch_y(x1), PERCH_Z],
            0.016 - 0.007 * k,
            0.016 - 0.007 * (k + 1.0 / n as f32),
            m.seed(1200.0 + i as f32),
        );
    }
    // its foot, bending up out of the ground behind the court
    let x0 = x_at(0);
    h.roll(
        [x0 - 0.16, -0.2, PERCH_Z - 0.06],
        [x0, branch_y(x0), PERCH_Z],
        0.02,
        0.016,
        m.seed(1290.0),
    );
    // a fork: a thinner stem parting upward from the middle, and a twig off the right
    for (x, dx, dy, r, s) in [
        (-0.12f32, 0.1f32, 0.16f32, 0.008f32, 1291.0f32),
        (0.34, 0.12, 0.1, 0.006, 1292.0),
    ] {
        let a = [x, branch_y(x), PERCH_Z];
        let mid = [x + dx * 0.5, a[1] + dy * 0.55, PERCH_Z - 0.02];
        let tip = [x + dx, a[1] + dy, PERCH_Z - 0.05];
        h.roll(a, mid, r, r * 0.8, m.seed(s));
        h.roll(mid, tip, r * 0.8, r * 0.45, m.seed(s + 0.5));
        for (k, dz) in [(0.0f32, 0.03f32), (1.0, -0.025)] {
            let leaf = [tip[0] + 0.035 * (k - 0.3), tip[1] + 0.012, tip[2] + dz];
            h.roll(
                tip,
                leaf,
                0.012,
                0.004,
                Make::clay(14.0, s + 0.7 + k).flat(0.25, 0.4),
            );
        }
    }
    // moss in cushions along it
    let mut rng = Rng::new(5);
    for k in 0..5 {
        let x = rng.range(-0.55, 0.55);
        h.ball(
            [x, branch_y(x) + 0.01, PERCH_Z + 0.005],
            rng.range(0.01, 0.016),
            Make::clay(13.0, 1400.0 + k as f32).flat(0.2, 0.3),
        );
    }
}

/// Near the lens: fern fronds rising at the corners, dark and large, framing the court.
fn foreground(h: &mut Hands) {
    // the near edge of the court: litter heaped where he sweeps it, and roots across it
    let mut rng = Rng::new(31);
    for i in 0..90 {
        let x = rng.range(-0.45, 0.45);
        let z = rng.range(0.3, 0.5);
        let e = (x / (COURT[0] + 0.02)).powi(2) + (z / (COURT[1] + 0.02)).powi(2);
        if e < 1.0 {
            continue;
        }
        let len = rng.range(0.025, 0.08);
        h.lying(
            [x, 0.006, z],
            len,
            len * rng.range(0.34, 0.5),
            rng.range(0.0, std::f32::consts::PI),
            Make::clay(20.0 + (rng.f() * 4.0).floor(), 2400.0 + i as f32).flat(0.2, 0.3),
        );
    }
    for (x0, z0, dx, dz, r, s) in [
        (-0.5f32, 0.36f32, 0.42f32, 0.07f32, 0.013f32, 1.0f32),
        (0.48, 0.42, -0.36, -0.03, 0.011, 2.0),
    ] {
        let n = 6;
        let mut prev = [x0, 0.004, z0];
        for k in 1..=n {
            let u = k as f32 / n as f32;
            let p = [
                x0 + dx * u,
                0.004 + 0.006 * (u * 7.0 + s).sin().max(0.0),
                z0 + dz * u + 0.015 * (u * 5.0 + s).sin(),
            ];
            h.roll(
                prev,
                p,
                r * (1.0 - 0.4 * u + 0.4 / n as f32),
                r * (1.0 - 0.4 * u),
                Make::clay(12.0, 2600.0 + s * 10.0 + k as f32),
            );
            prev = p;
        }
    }
    for (x, z, dir, seed) in [(-0.56, 0.42, 1.0f32, 1.0), (0.6, 0.38, -1.0, 2.0)] {
        let mut prev = [x, -0.1, z];
        let segs = 8;
        for k in 1..=segs {
            let t = k as f32 / segs as f32;
            let p = [x + dir * 0.22 * t, 0.55 * t - 0.18 * t * t, z + 0.05 * t];
            let m = Make::clay(15.0, 2000.0 + seed * 20.0 + k as f32);
            h.roll(prev, p, 0.006, 0.005, m);
            let leaf = 0.1 * (1.0 - t * 0.6);
            for side in [-1.0f32, 1.0] {
                let tip = [p[0] + side * leaf, p[1] + leaf * 0.2 - 0.02, p[2] + 0.01];
                h.roll(p, tip, 0.016 * (1.0 - t * 0.4), 0.005, m.flat(0.25, 0.4));
            }
            prev = p;
        }
    }
}
