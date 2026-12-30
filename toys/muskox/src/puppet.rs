//! The puppets, modelled as Caprino's were, from round parts covered in fur and felt: each muskox a hairy
//! body hung with a skirt of long guard hair to the snow, a hump, a long head with a pale muzzle, the horn
//! boss across its brow and the horns sweeping down and up to dark tips, pale stockinged legs; each calf a
//! small one with no horns; each wolf a pale, long-legged one with a brush of a tail. A part is an ellipsoid
//! or a rod on the puppet's own frame (forward, side, up, metres), projected by the camera (`view.rs`) into
//! the frame's parts (`felt.rs`).

use crate::felt::{Part, Parts, FUR, KNIT, PUFF, ROD, SHADOW, SMOOTH, THREAD};
use crate::view::{add, mul, View};

pub const COAT: [f32; 3] = [0.17, 0.115, 0.085];
const SADDLE: [f32; 3] = [0.33, 0.27, 0.22];
const STOCK: [f32; 3] = [0.8, 0.74, 0.63];
const BOSS: [f32; 3] = [0.84, 0.79, 0.7];
const MUZZLE: [f32; 3] = [0.44, 0.38, 0.32];
const DARK: [f32; 3] = [0.04, 0.035, 0.03];
const PELT: [f32; 3] = [0.8, 0.76, 0.69];
const WOLF_BACK: [f32; 3] = [0.5, 0.46, 0.41];
const CALF: [f32; 3] = [0.36, 0.25, 0.17];
const AMBER: [f32; 3] = [0.75, 0.5, 0.12];

/// The players' yarn, seat by seat: madder red, indigo, ochre, green, each knitted with a white rose.
pub const YARN: [[f32; 3]; 4] = [
    [0.74, 0.13, 0.1],
    [0.13, 0.24, 0.62],
    [0.86, 0.62, 0.12],
    [0.16, 0.48, 0.3],
];

/// A puppet's own frame on the set: where it stands and which way its forward, side and up point.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: [f64; 3],
    pub f: [f64; 3],
    pub s: [f64; 3],
    pub u: [f64; 3],
}

impl Frame {
    /// Standing at `at` (x, z) on the snow, `lift` above it, facing `yaw`, leaning forward `pitch` and
    /// rolled `roll` (rad).
    pub fn stand(at: [f64; 2], lift: f64, yaw: f64, pitch: f64, roll: f64) -> Frame {
        let f0 = [yaw.cos(), 0.0, yaw.sin()];
        let s0 = [-yaw.sin(), 0.0, yaw.cos()];
        let u0 = [0.0, 1.0, 0.0];
        // pitch: forward dips toward the ground
        let (cp, sp) = (pitch.cos(), pitch.sin());
        let f1 = add(mul(f0, cp), mul(u0, -sp));
        let u1 = add(mul(u0, cp), mul(f0, sp));
        let (cr, sr) = (roll.cos(), roll.sin());
        let u2 = add(mul(u1, cr), mul(s0, sr));
        let s2 = add(mul(s0, cr), mul(u1, -sr));
        Frame {
            o: [at[0], lift, at[1]],
            f: f1,
            s: s2,
            u: u2,
        }
    }

    pub fn at(&self, l: [f64; 3]) -> [f64; 3] {
        add(
            self.o,
            add(mul(self.f, l[0]), add(mul(self.s, l[1]), mul(self.u, l[2]))),
        )
    }

    pub fn vec(&self, l: [f64; 3]) -> [f64; 3] {
        add(mul(self.f, l[0]), add(mul(self.s, l[1]), mul(self.u, l[2])))
    }

    /// The frame of a head turned `yaw` and nodded `nod` (rad, down) about `pivot` on this one.
    pub fn head(&self, pivot: [f64; 3], yaw: f64, nod: f64) -> Frame {
        let (cy, sy) = (yaw.cos(), yaw.sin());
        let f1 = add(mul(self.f, cy), mul(self.s, sy));
        let s1 = add(mul(self.s, cy), mul(self.f, -sy));
        let (cn, sn) = (nod.cos(), nod.sin());
        Frame {
            o: self.at(pivot),
            f: add(mul(f1, cn), mul(self.u, -sn)),
            s: s1,
            u: add(mul(self.u, cn), mul(f1, sn)),
        }
    }
}

pub fn rgba(c: [f32; 3], k: f32, a: f32) -> [f32; 4] {
    [c[0] * k, c[1] * k, c[2] * k, a]
}

/// The painter of puppets for one frame.
pub struct Maker<'a> {
    pub view: &'a View,
    pub parts: &'a mut Parts,
    /// The lamp's direction on the snow (where shadows fall) and how long they are a metre of height.
    pub shade: [f64; 2],
}

impl Maker<'_> {
    /// An ellipsoid at `c` on `fr` with half-axes `ax` along its forward, side and up.
    #[allow(clippy::too_many_arguments)] // a part is its frame, place, size, kind, colour, hair and seed
    pub fn blob(
        &mut self,
        fr: &Frame,
        c: [f64; 3],
        ax: [f64; 3],
        kind: f32,
        col: [f32; 4],
        hair: f32,
        seed: f32,
        bias: f64,
    ) {
        let axes = [
            fr.vec([ax[0], 0.0, 0.0]),
            fr.vec([0.0, ax[1], 0.0]),
            fr.vec([0.0, 0.0, ax[2]]),
        ];
        if let Some(e) = self.view.ellipse(fr.at(c), &axes) {
            self.parts.push(
                e.depth + bias,
                Part {
                    a: [e.c[0] as f32, e.c[1] as f32],
                    b: [0.0, 0.0],
                    r: [e.r[0] as f32, e.r[1] as f32],
                    rk: [e.rot as f32, kind],
                    col,
                    p: [hair, seed, 0.0, 0.0],
                },
            );
        }
    }

    /// A rod from `a` to `b` on the set (m), its radius `ra` to `rb` (m); `p` as `Part::p`.
    #[allow(clippy::too_many_arguments)] // a rod is its two ends, two radii, colour, the kind's own and a bias
    pub fn rod(
        &mut self,
        a: [f64; 3],
        b: [f64; 3],
        ra: f64,
        rb: f64,
        col: [f32; 4],
        p: [f32; 4],
        bias: f64,
    ) {
        let (Some((pa, za)), Some((pb, zb))) = (self.view.project(a), self.view.project(b)) else {
            return;
        };
        let z = 0.5 * (za + zb);
        self.parts.push(
            z + bias,
            Part {
                a: [pa[0] as f32, pa[1] as f32],
                b: [pb[0] as f32, pb[1] as f32],
                r: [
                    (ra * self.view.scale(za)) as f32,
                    (rb * self.view.scale(zb)) as f32,
                ],
                rk: [0.0, ROD],
                col,
                p,
            },
        );
    }

    /// A soft shadow on the snow under something `len` long and `wide` across, `high` tall, at `at`.
    pub fn shadow(&mut self, at: [f64; 2], yaw: f64, len: f64, wide: f64, high: f64, dark: f32) {
        let c = [
            at[0] + self.shade[0] * high * 0.35,
            0.0,
            at[1] + self.shade[1] * high * 0.35,
        ];
        let axes = [
            [len * yaw.cos(), 0.0, len * yaw.sin()],
            [-wide * yaw.sin(), 0.0, wide * yaw.cos()],
            [
                self.shade[0] * high * 0.3,
                0.001,
                self.shade[1] * high * 0.3,
            ],
        ];
        if let Some(e) = self.view.ellipse(c, &axes) {
            self.parts.under(Part {
                a: [e.c[0] as f32, e.c[1] as f32],
                b: [0.0, 0.0],
                r: [e.r[0] as f32, e.r[1] as f32],
                rk: [e.rot as f32, SHADOW],
                col: [0.05, 0.07, 0.16, dark],
                p: [0.0; 4],
            });
        }
    }

    /// The puppeteer's threads from a puppet's back up out of the picture, catching the lamp.
    pub fn threads(&mut self, fr: &Frame, points: &[[f64; 3]], alpha: f32) {
        for p in points {
            let a = fr.at(*p);
            let b = [a[0] + 0.05 * p[1], 14.0, a[2] + 0.4];
            let (Some((pa, za)), Some((pb, _))) = (self.view.project(a), self.view.project(b))
            else {
                continue;
            };
            let w = 0.45 * self.view.ppp;
            self.parts.push(
                za - 0.3,
                Part {
                    a: [pa[0] as f32, pa[1] as f32],
                    b: [pb[0] as f32, pb[1] as f32],
                    r: [w as f32, w as f32],
                    rk: [0.0, THREAD],
                    col: [0.95, 0.92, 0.84, alpha],
                    p: [0.0; 4],
                },
            );
        }
    }

    /// A puff of cotton wool (breath, kicked snow) at `c` (m), `r` across.
    pub fn puff(&mut self, c: [f64; 3], r: f64, alpha: f32, seed: f32, bias: f64) {
        if alpha <= 0.003 || r <= 0.0 {
            return;
        }
        let fr = Frame::stand([0.0, 0.0], 0.0, 0.0, 0.0, 0.0);
        self.blob(
            &fr,
            c,
            [r, r, r * 0.85],
            PUFF,
            [0.96, 0.96, 0.98, alpha],
            0.0,
            seed,
            bias,
        );
    }
}

/// How one ox looks this frame.
#[derive(Clone, Copy, Debug)]
pub struct OxPose {
    pub at: [f64; 2],
    pub body: f64,
    pub head: f64,
    pub graze: f64,
    pub hook: f64,
    /// Leaning into a charge, 0 .. 1.
    pub lean: f64,
    /// Its legs' cycle and how hard they move.
    pub gait: f64,
    pub stride: f64,
    /// A player's collar: their yarn, and how much of it is knitted on (0 .. 1).
    pub collar: Option<([f32; 3], f32)>,
    /// 1 for an adult, smaller for a calf.
    pub size: f64,
    pub seed: f32,
    /// The strings' tremble (s).
    pub t: f64,
}

pub fn ox(m: &mut Maker, p: &OxPose) {
    let k = p.size;
    let calf = k < 0.9;
    let bob = 0.012 * (p.t * 4.3 + p.seed as f64 * 7.0).sin() * k;
    let fr = Frame::stand(p.at, bob, p.body, 0.12 * p.lean, 0.0);
    let coat = if calf { CALF } else { COAT };
    let s = p.seed;
    let sc = |v: [f64; 3]| [v[0] * k, v[1] * k, v[2] * k];
    let hair = if calf { 0.12 } else { 1.0 };
    m.shadow(p.at, p.body, 1.15 * k, 0.75 * k, 1.3 * k, 0.62);
    legs(m, &fr, k, p, coat);
    let blob = |m: &mut Maker, c, ax, kind, col, h: f32, seed| {
        m.blob(&fr, sc(c), sc(ax), kind, col, h * hair, seed, 0.0)
    };
    blob(
        m,
        [-0.05, 0.0, 0.5],
        [1.0, 0.6, 0.44],
        FUR,
        rgba(coat, 0.85, 1.0),
        0.42,
        s,
    );
    blob(
        m,
        [-0.12, 0.0, 0.84],
        [0.95, 0.56, 0.4],
        FUR,
        rgba(coat, 1.0, 1.0),
        0.32,
        s + 0.1,
    );
    blob(
        m,
        [0.45, 0.0, 1.0],
        [0.5, 0.5, 0.4],
        FUR,
        rgba(coat, 1.08, 1.0),
        0.32,
        s + 0.2,
    );
    if !calf {
        blob(
            m,
            [-0.3, 0.0, 1.13],
            [0.5, 0.36, 0.1],
            FUR,
            rgba(SADDLE, 1.0, 1.0),
            0.3,
            s + 0.3,
        );
    }
    blob(
        m,
        [0.82, 0.0, 0.8],
        [0.32, 0.42, 0.36],
        FUR,
        rgba(coat, 0.95, 1.0),
        0.3,
        s + 0.4,
    );
    if let Some((yarn, knit)) = p.collar {
        let w = 0.2 + 0.8 * knit as f64;
        m.blob(
            &fr,
            sc([0.8, 0.0, 0.93]),
            sc([0.15, 0.47 * w, 0.19 * w]),
            KNIT,
            rgba(yarn, 1.0, knit.clamp(0.0, 1.0)),
            0.0,
            s,
            -0.02,
        );
    }
    head(m, &fr, k, p, coat);
    if !calf {
        m.threads(&fr, &[[0.5, 0.0, 1.35], [-0.5, 0.0, 1.2]], 0.16);
    }
}

fn legs(m: &mut Maker, fr: &Frame, k: f64, p: &OxPose, coat: [f32; 3]) {
    let tall = if k < 0.9 { 0.45 } else { 0.34 };
    for (i, (f, sd)) in [(0.55, 0.26), (0.55, -0.26), (-0.6, 0.27), (-0.6, -0.27)]
        .iter()
        .enumerate()
    {
        let ph = if i == 0 || i == 3 { 0.0 } else { 0.5 };
        let sw = (std::f64::consts::TAU * (p.gait + ph)).sin() * p.stride;
        let top = fr.at([f * k, sd * k, tall * k]);
        let foot = fr.at([(f + sw * 0.25) * k, sd * k, 0.0]);
        let foot = [foot[0], foot[1].max(0.0), foot[2]];
        let col = if k < 0.9 { coat } else { STOCK };
        m.rod(
            top,
            foot,
            0.075 * k,
            0.065 * k,
            rgba(col, 1.0, 1.0),
            [0.3, p.seed, 0.0, 0.0],
            0.45,
        );
    }
}

fn head(m: &mut Maker, fr: &Frame, k: f64, p: &OxPose, coat: [f32; 3]) {
    let yaw = crate::herd::turn(p.body, p.head).clamp(-0.9, 0.9);
    let nod = 0.95 * p.graze + 0.35 * p.lean - 0.45 * p.hook;
    let h = fr.head([0.86 * k, 0.0, 0.88 * k], yaw, nod);
    let sc = |v: [f64; 3]| [v[0] * k, v[1] * k, v[2] * k];
    let s = p.seed;
    m.blob(
        &h,
        sc([0.33, 0.0, -0.12]),
        sc([0.34, 0.21, 0.26]),
        FUR,
        rgba(coat, 0.95, 1.0),
        0.14,
        s + 0.5,
        0.0,
    );
    m.blob(
        &h,
        sc([0.6, 0.0, -0.24]),
        sc([0.15, 0.14, 0.13]),
        SMOOTH,
        rgba(MUZZLE, 1.0, 1.0),
        0.0,
        s,
        0.0,
    );
    m.blob(
        &h,
        sc([0.72, 0.0, -0.26]),
        sc([0.04, 0.09, 0.05]),
        SMOOTH,
        rgba(DARK, 1.0, 1.0),
        0.0,
        s,
        0.0,
    );
    for side in [-1.0, 1.0] {
        m.blob(
            &h,
            sc([0.4, 0.17 * side, -0.02]),
            sc([0.035, 0.02, 0.03]),
            SMOOTH,
            rgba(DARK, 1.0, 1.0),
            0.0,
            s,
            -0.01,
        );
    }
    if k < 0.9 {
        return;
    }
    m.blob(
        &h,
        [0.3, 0.0, 0.16],
        [0.15, 0.27, 0.08],
        SMOOTH,
        rgba(BOSS, 1.0, 1.0),
        0.0,
        s,
        -0.01,
    );
    for side in [-1.0f64, 1.0] {
        let pts = [
            [0.3, 0.2, 0.15],
            [0.34, 0.33, 0.02],
            [0.4, 0.36, -0.15],
            [0.5, 0.38, -0.14],
            [0.58, 0.43, 0.02],
        ];
        let r = [0.085, 0.07, 0.055, 0.04, 0.02];
        for i in 0..4 {
            let a = h.at([pts[i][0], pts[i][1] * side, pts[i][2]]);
            let b = h.at([pts[i + 1][0], pts[i + 1][1] * side, pts[i + 1][2]]);
            let u = i as f32 / 4.0;
            m.rod(
                a,
                b,
                r[i],
                r[i + 1],
                rgba(BOSS, 1.0, 1.0),
                [0.0, s, 1.0, u * 0.6],
                -0.02,
            );
        }
    }
}

/// How one wolf looks this frame.
#[derive(Clone, Copy, Debug)]
pub struct WolfPose {
    pub at: [f64; 2],
    pub head: f64,
    pub speed: f64,
    pub gait: f64,
    /// Head low and still (staring, running in).
    pub stalk: f64,
    pub tumble: f64,
    pub seed: f32,
}

pub fn wolf(m: &mut Maker, p: &WolfPose) {
    let tum = (p.tumble * std::f64::consts::PI).sin();
    let roll = tum * 1.7;
    let fr = Frame::stand(p.at, tum * 0.25, p.head, -0.05 * p.stalk, roll);
    let s = p.seed;
    m.shadow(p.at, p.head, 0.7, 0.3, 0.8, 0.55);
    wolf_legs(m, &fr, p);
    let b = |m: &mut Maker, c, ax, kind, col, hair, seed| {
        m.blob(&fr, c, ax, kind, col, hair, seed, 0.0)
    };
    b(
        m,
        [0.0, 0.0, 0.63],
        [0.52, 0.2, 0.19],
        FUR,
        rgba(PELT, 1.0, 1.0),
        0.14,
        s,
    );
    b(
        m,
        [-0.06, 0.0, 0.76],
        [0.44, 0.14, 0.08],
        FUR,
        rgba(WOLF_BACK, 1.0, 1.0),
        0.12,
        s + 0.1,
    );
    b(
        m,
        [0.36, 0.0, 0.6],
        [0.24, 0.19, 0.25],
        FUR,
        rgba(PELT, 1.08, 1.0),
        0.18,
        s + 0.2,
    );
    b(
        m,
        [0.54, 0.0, 0.73],
        [0.18, 0.15, 0.17],
        FUR,
        rgba(PELT, 1.0, 1.0),
        0.14,
        s + 0.3,
    );
    let up = 0.6 - 0.35 * p.stalk + 0.15 * (p.speed / 7.0).min(1.0);
    let tail = [
        fr.at([-0.48, 0.0, 0.66]),
        fr.at([-0.72, 0.0, 0.62 - 0.25 * (1.0 - up)]),
        fr.at([-0.9, 0.0, 0.55 - 0.4 * (1.0 - up)]),
    ];
    for i in 0..2 {
        let (ra, rb) = [(0.07, 0.085), (0.085, 0.05)][i];
        m.rod(
            tail[i],
            tail[i + 1],
            ra,
            rb,
            rgba(PELT, 0.95, 1.0),
            [0.5, s, 0.0, 0.0],
            0.0,
        );
    }
    wolf_head(m, &fr, p);
}

fn wolf_head(m: &mut Maker, fr: &Frame, p: &WolfPose) {
    let s = p.seed;
    let h = fr.head([0.62, 0.0, 0.8], 0.0, 0.5 * p.stalk);
    let hb = |m: &mut Maker, c, ax, kind, col| m.blob(&h, c, ax, kind, col, 0.08, s + 0.4, 0.0);
    hb(
        m,
        [0.1, 0.0, 0.0],
        [0.16, 0.13, 0.13],
        FUR,
        rgba(PELT, 1.02, 1.0),
    );
    hb(
        m,
        [0.27, 0.0, -0.05],
        [0.13, 0.055, 0.06],
        SMOOTH,
        rgba(PELT, 0.95, 1.0),
    );
    hb(
        m,
        [0.39, 0.0, -0.04],
        [0.025, 0.03, 0.025],
        SMOOTH,
        rgba(DARK, 1.0, 1.0),
    );
    for side in [-1.0, 1.0] {
        hb(
            m,
            [0.03, 0.075 * side, 0.14],
            [0.03, 0.035, 0.075],
            SMOOTH,
            rgba(WOLF_BACK, 1.0, 1.0),
        );
        hb(
            m,
            [0.17, 0.065 * side, 0.03],
            [0.022, 0.015, 0.018],
            SMOOTH,
            rgba(AMBER, 1.0, 1.0),
        );
    }
}

fn wolf_legs(m: &mut Maker, fr: &Frame, p: &WolfPose) {
    let stride = (p.speed * 0.06).min(0.34);
    let lift = (p.speed * 0.012).min(0.09);
    let legs = [
        (0.32, 0.1, 0.0),
        (0.32, -0.1, 0.5),
        (-0.32, 0.1, 0.5),
        (-0.32, -0.1, 0.0),
    ];
    for (f, sd, ph) in legs {
        let a = std::f64::consts::TAU * (p.gait + ph);
        let sw = a.sin() * stride;
        let up = a.cos().max(0.0) * lift;
        let hip = fr.at([f, sd, 0.52]);
        let knee = fr.at([
            f + sw * 0.5 + if f > 0.0 { 0.02 } else { -0.05 },
            sd,
            0.27 + up,
        ]);
        let foot = fr.at([f + sw, sd, up]);
        let col = rgba(PELT, 0.92, 1.0);
        m.rod(hip, knee, 0.055, 0.04, col, [0.0, p.seed, 0.0, 0.0], 0.2);
        m.rod(
            knee,
            [foot[0], foot[1].max(0.0), foot[2]],
            0.04,
            0.032,
            col,
            [0.0, p.seed, 0.0, 0.0],
            0.2,
        );
    }
}
