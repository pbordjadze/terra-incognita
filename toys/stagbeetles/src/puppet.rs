//! The puppets, posed for one exposure. Starewicz's beetles were real ones, dried, their legs and jaws
//! taken off and put back on wire with sealing wax; between exposures he moved each by hand. So here a
//! body never bends (its shell is one hard thing), its jaws turn only at their base, and each leg is the
//! beetle's own (thigh, shin with its teeth, foot and claw) threaded back on a wire bent at the knee, the
//! wire showing at the hip and, on some legs, at the knee, set in a few positions the hand finds again and
//! again: the walk steps from one to the next, not through them. Each exposure the hand leaves every puppet a hair off where it meant to,
//! so a beetle standing still still trembles a little from frame to frame.
//!
//! Every part is a shape the camera's shader finds exactly (`prims.wgsl`): an ellipsoid for each piece of
//! shell and each flat leg segment, a capsule for each wire, jaw blade, tooth and antenna joint.

use crate::beetle::{rotate, Act, Beetle, Frame, Sex};
use crate::view::View;
use crate::wood::{branch, Rng, SAP_X};

/// One shape under the camera (`prims.wgsl`'s `P`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct Prim {
    /// centre (ellipsoid) or one end (capsule); w: 0 ellipsoid, 1 capsule
    pub c: [f32; 4],
    /// the ellipsoid's inverse axes as rows; for a capsule m0 is the other end and its radius
    pub m0: [f32; 4],
    pub m1: [f32; 4],
    pub m2: [f32; 4],
    /// the screen box it can cover (px: centre, half size), and its shadow's on the bark
    pub quad: [f32; 4],
    pub shade: [f32; 4],
    /// albedo (linear RGB), and the gloss's sharpness
    pub mat: [f32; 4],
    /// the gloss's strength, the surface (0 shell, 1 wire, 2 wax, 3 wing, 4 wet), a seed, and 1 to cast
    /// no shadow
    pub look: [f32; 4],
}

/// What a surface is.
#[derive(Clone, Copy)]
pub struct Mat {
    pub rgb: [f32; 3],
    pub gloss: f32,
    pub spec: f32,
    pub kind: f32,
}

/// Wing cases: chestnut, satin rather than polished (a dried shell).
const CHESTNUT: Mat = Mat {
    rgb: [0.2, 0.065, 0.03],
    gloss: 26.0,
    spec: 0.42,
    kind: 5.0,
};
/// The antlers: the same chestnut, pitted chitin.
const JAW: Mat = Mat {
    rgb: [0.19, 0.06, 0.03],
    gloss: 30.0,
    spec: 0.4,
    kind: 6.0,
};
/// Head and thorax: near black, granulate and dull.
const BLACK: Mat = Mat {
    rgb: [0.045, 0.03, 0.025],
    gloss: 22.0,
    spec: 0.32,
    kind: 0.0,
};
/// Legs and antennae: dark brown chitin, pitted, the legs furred at their edges.
const LEG: Mat = Mat {
    rgb: [0.06, 0.035, 0.025],
    gloss: 30.0,
    spec: 0.38,
    kind: 6.0,
};
const FEMALE: Mat = Mat {
    rgb: [0.07, 0.04, 0.025],
    gloss: 24.0,
    spec: 0.4,
    kind: 5.0,
};
/// The iron wire the legs were put back on with: grey, and bright where it catches the lamp.
const WIRE: Mat = Mat {
    rgb: [0.26, 0.25, 0.23],
    gloss: 70.0,
    spec: 0.8,
    kind: 1.0,
};
/// Sealing wax: a bright red stick melted on, which the film's emulsion barely sees.
const WAX: Mat = Mat {
    rgb: [0.42, 0.035, 0.03],
    gloss: 45.0,
    spec: 0.4,
    kind: 2.0,
};
const WING: Mat = Mat {
    rgb: [0.16, 0.12, 0.08],
    gloss: 20.0,
    spec: 0.25,
    kind: 3.0,
};
const SAP: Mat = Mat {
    rgb: [0.35, 0.2, 0.08],
    gloss: 120.0,
    spec: 1.0,
    kind: 4.0,
};
/// The thread a flying puppet hangs from.
const THREAD: Mat = Mat {
    rgb: [0.55, 0.55, 0.5],
    gloss: 8.0,
    spec: 0.1,
    kind: 1.0,
};

/// The lamp's direction (toward it): high, in front and to the left. Mirrored in the shaders' uniforms.
pub const LIGHT: [f64; 3] = [-0.42, -0.5, 0.76];

pub fn light() -> [f64; 3] {
    norm(LIGHT)
}

fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn len(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    add(a, scale(sub(b, a), t))
}

/// The part of `v` square to the unit vector `u`, made unit (or any square direction if `v` lies along `u`).
fn square_to(v: [f64; 3], u: [f64; 3]) -> [f64; 3] {
    let w = sub(v, scale(u, dot(v, u)));
    if len(w) > 1e-6 {
        return norm(w);
    }
    let any = if u[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    norm(cross(u, any))
}

/// The shapes of one exposure.
pub struct Stage {
    pub prims: Vec<Prim>,
    view: View,
    seed: f32,
}

impl Stage {
    pub fn new(view: View) -> Stage {
        Stage {
            prims: Vec::with_capacity(400),
            view,
            seed: 0.0,
        }
    }

    pub fn begin(&mut self, view: View) {
        self.prims.clear();
        self.view = view;
    }

    /// The box on screen a shape of bounding radius `r` round `c` covers, and its shadow's on the bark.
    fn boxes(&self, lo: [f64; 3], hi: [f64; 3], r: f64, casts: bool) -> ([f32; 4], [f32; 4]) {
        let v = &self.view;
        let (a, b) = (v.px(lo), v.px(hi));
        let pad = r * v.s + 2.0 * v.ppp;
        let quad = [
            ((a[0] + b[0]) * 0.5) as f32,
            ((a[1] + b[1]) * 0.5) as f32,
            ((a[0] - b[0]).abs() * 0.5 + pad) as f32,
            ((a[1] - b[1]).abs() * 0.5 + pad) as f32,
        ];
        let c = scale(add(lo, hi), 0.5);
        let (zc, rad) = branch(c[0]);
        let above = c[2] - zc - rad;
        if !casts || above > 14.0 || c[2] < zc - rad {
            return (quad, [0.0; 4]);
        }
        // along the lamp's rays down onto the bark's top
        let l = light();
        let k = above.max(0.0) / l[2];
        let fall = [c[0] - l[0] * k, c[1] - l[1] * k, c[2] - l[2] * k];
        let p = v.px(fall);
        let reach =
            (r + 0.5 * len([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]])) * (1.0 + 0.6 / l[2]);
        let half = (reach * v.s + 3.0 * v.ppp) as f32;
        (quad, [p[0] as f32, p[1] as f32, half * 1.2, half])
    }

    /// An ellipsoid at `c` with orthogonal semi-axes `a` (each a vector in the wood).
    pub fn ellipsoid(&mut self, c: [f64; 3], a: [[f64; 3]; 3], m: Mat) {
        let mut rows = [[0f32; 4]; 3];
        let mut r = 0.0f64;
        for k in 0..3 {
            let l2 = a[k][0] * a[k][0] + a[k][1] * a[k][1] + a[k][2] * a[k][2];
            if l2.is_nan() || l2 <= 1e-10 || !l2.is_finite() {
                return;
            }
            r = r.max(l2.sqrt());
            rows[k] = [
                (a[k][0] / l2) as f32,
                (a[k][1] / l2) as f32,
                (a[k][2] / l2) as f32,
                0.0,
            ];
        }
        if !c.iter().all(|v| v.is_finite()) {
            return;
        }
        let (quad, shade) = self.boxes(c, c, r, true);
        self.seed += 1.0;
        self.prims.push(Prim {
            c: [c[0] as f32, c[1] as f32, c[2] as f32, 0.0],
            m0: rows[0],
            m1: rows[1],
            m2: rows[2],
            quad,
            shade,
            mat: [m.rgb[0], m.rgb[1], m.rgb[2], m.gloss],
            look: [m.spec, m.kind, self.seed, 0.0],
        });
    }

    /// A capsule from `a` to `b` of radius `r`.
    pub fn capsule(&mut self, a: [f64; 3], b: [f64; 3], r: f64, m: Mat) {
        if !a.iter().chain(b.iter()).all(|v| v.is_finite()) || r.is_nan() || r <= 0.0 {
            return;
        }
        let casts = m.kind != THREAD.kind || m.rgb != THREAD.rgb;
        let (quad, shade) = self.boxes(a, b, r, casts);
        self.seed += 1.0;
        self.prims.push(Prim {
            c: [a[0] as f32, a[1] as f32, a[2] as f32, 1.0],
            m0: [b[0] as f32, b[1] as f32, b[2] as f32, r as f32],
            m1: [0.0; 4],
            m2: [0.0; 4],
            quad,
            shade,
            mat: [m.rgb[0], m.rgb[1], m.rgb[2], m.gloss],
            look: [m.spec, m.kind, self.seed, if casts { 0.0 } else { 1.0 }],
        });
    }

    /// A flattened piece from `a` to `b` (a leg's segment, a jaw's): an ellipsoid a little longer than the
    /// span, so pieces in a chain overlap at their joints, `w` wide and `t` thick, its flat face toward `face`.
    fn segment(&mut self, a: [f64; 3], b: [f64; 3], w: f64, t: f64, face: [f64; 3], m: Mat) {
        let d = sub(b, a);
        let l = len(d);
        if l.is_nan() || l < 1e-6 {
            return;
        }
        let u = scale(d, 1.0 / l);
        let n = square_to(face, u);
        let across = cross(u, n);
        self.ellipsoid(
            lerp(a, b, 0.5),
            [scale(u, l * 0.56), scale(across, w), scale(n, t)],
            m,
        );
    }

    /// The sap's froth at the wound: bubbles that swell and burst, a few new each exposure.
    pub fn froth(&mut self, t: f64) {
        for k in 0..9 {
            let life = 1.3 + 0.37 * k as f64;
            let age = (t + k as f64 * 0.61) % life / life;
            let cycle = ((t + k as f64 * 0.61) / life).floor();
            let mut rng = Rng::new(k as u64 * 977 + cycle as u64);
            let x = SAP_X + rng.signed() * 0.7;
            // on the bark's face toward the camera, just down from the top where the wound weeps
            let ang = 0.45 + 0.4 * rng.unit();
            let (zc, rad) = branch(x);
            let r = 0.08 + 0.12 * age.sqrt() * rng.range(0.6, 1.0);
            let c = [
                x,
                -(rad + r * 0.3) * ang.sin(),
                zc + (rad + r * 0.3) * ang.cos(),
            ];
            self.ellipsoid(c, [[r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r * 0.8]], SAP);
        }
    }

    /// One beetle, posed for exposure `frame` (jittered by the hand unless `still`).
    pub fn beetle(&mut self, b: &Beetle, frame: i64, still: bool) {
        if matches!(b.act, Act::Away { .. }) {
            return;
        }
        let mut f = b.frame();
        let mut rng = Rng::new((frame as u64).wrapping_mul(131) ^ (b.id as u64 * 7919));
        if !still {
            let j = if matches!(b.act, Act::Fly { .. } | Act::Fall { .. }) {
                0.12
            } else {
                0.035
            };
            f.o = add(
                f.o,
                [rng.signed() * j, rng.signed() * j, rng.signed() * j * 0.5],
            );
            let turn = rng.signed() * 0.012;
            f.fwd = rotate(f.fwd, f.up, turn);
            f.left = rotate(f.left, f.up, turn);
        }
        let s = b.size;
        let male = b.sex == Sex::Male;
        let flying = matches!(b.act, Act::Fly { .. });
        let shell = if male { CHESTNUT } else { FEMALE };
        let dark = if male {
            BLACK
        } else {
            Mat {
                kind: 0.0,
                ..FEMALE
            }
        };
        self.body(&f, s, flying, frame + b.id as i64, shell, dark);
        if male {
            let m = (s / 1.0).powf(2.2).clamp(0.5, 1.6);
            self.jaws(&f, s, m, b.open);
        } else {
            self.small_jaws(&f, s);
        }
        self.antennae(&f, s);
        self.legs(b, &f, s, frame, &mut rng);
        if flying {
            // hung on a thread from the rig above the set, as a flying puppet must be
            let top = f.at([0.6 * s, 0.0, 1.4 * s]);
            self.capsule(top, add(top, [0.4, 4.0, 90.0]), 0.012, THREAD);
        }
    }

    /// The shell: wing cases (open in flight), pronotum, head and eyes.
    fn body(&mut self, f: &Frame, s: f64, flying: bool, pose: i64, shell: Mat, dark: Mat) {
        for side in [-1.0, 1.0] {
            let hinge = f.at([0.55 * s, side * 0.32 * s, 1.25 * s]);
            let mut ax = [
                f.dir([1.45 * s, 0.0, 0.0]),
                f.dir([0.0, 0.5 * s, 0.0]),
                f.dir([0.0, 0.0, 0.42 * s]),
            ];
            // flat, as a stag beetle's back is
            let mut c = f.at([-0.8 * s, side * 0.46 * s, 1.0 * s]);
            if flying {
                // the cases raised and swung out, the wings beating under them
                let axis = norm(f.dir([0.3, side, 0.0]));
                let lift = -side * 1.05;
                for a in ax.iter_mut() {
                    *a = rotate(*a, axis, lift);
                }
                let arm = [c[0] - hinge[0], c[1] - hinge[1], c[2] - hinge[2]];
                c = add(hinge, rotate(arm, axis, lift));
                self.wing(f, s, side, pose);
            }
            self.ellipsoid(c, ax, shell);
        }
        let pro = f.at([0.7 * s, 0.0, 1.0 * s]);
        self.ellipsoid(
            pro,
            [
                f.dir([0.55 * s, 0.0, 0.0]),
                f.dir([0.0, 0.86 * s, 0.0]),
                f.dir([0.0, 0.0, 0.32 * s]),
            ],
            dark,
        );
        // the head: a male's broader than his thorax, with a raised ridge along its front edge
        let wide = if shell.rgb == CHESTNUT.rgb { 1.0 } else { 0.78 };
        let head = f.at([1.42 * s, 0.0, 0.98 * s]);
        self.ellipsoid(
            head,
            [
                f.dir([0.42 * s, 0.0, 0.0]),
                f.dir([0.0, wide * s, 0.0]),
                f.dir([0.0, 0.0, 0.26 * s]),
            ],
            dark,
        );
        self.ellipsoid(
            f.at([1.66 * s, 0.0, 1.12 * s]),
            [
                f.dir([0.1 * s, 0.0, 0.0]),
                f.dir([0.0, wide * 0.72 * s, 0.0]),
                f.dir([0.0, 0.0, 0.07 * s]),
            ],
            dark,
        );
        for side in [-1.0, 1.0] {
            let e = f.at([1.55 * s, side * 0.86 * s, 1.02 * s]);
            let r = 0.13 * s;
            self.ellipsoid(e, [[r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r]], BLACK);
        }
    }

    /// A hind wing, out under its case, at one of the three positions the hand sets it in.
    fn wing(&mut self, f: &Frame, s: f64, side: f64, pose: i64) {
        let stroke = [-0.5, 0.35, 1.0][pose.rem_euclid(3) as usize];
        let root = f.at([0.4 * s, side * 0.45 * s, 1.2 * s]);
        let out = norm(f.dir([0.15, side, stroke]));
        let b0 = norm(f.dir([-1.0, 0.0, 0.1]));
        // square to the wing's length, so the ellipsoid's axes stay orthogonal
        let d = b0[0] * out[0] + b0[1] * out[1] + b0[2] * out[2];
        let back = norm([b0[0] - out[0] * d, b0[1] - out[1] * d, b0[2] - out[2] * d]);
        let n = [
            out[1] * back[2] - out[2] * back[1],
            out[2] * back[0] - out[0] * back[2],
            out[0] * back[1] - out[1] * back[0],
        ];
        let c = add(root, scale(out, 1.5 * s));
        self.ellipsoid(
            add(c, scale(back, 0.5 * s)),
            [
                scale(out, 1.55 * s),
                scale(back, 0.55 * s),
                scale(norm(n), 0.03 * s),
            ],
            WING,
        );
    }

    /// A male's antlers: each a curved, flattened jaw of four pieces, two small teeth near the base, the
    /// big inner tooth two thirds along and a forked tip, turned open at its base by `open`.
    fn jaws(&mut self, f: &Frame, s: f64, m: f64, open: f64) {
        // (forward, outward, up) along the jaw, at a length of 1
        const SPINE: [[f64; 3]; 5] = [
            [0.0, 0.0, 0.0],
            [0.55, 0.3, 0.1],
            [1.15, 0.32, 0.22],
            [1.6, 0.1, 0.3],
            [1.82, -0.16, 0.32],
        ];
        // (from, to) of each tooth: two small near the base, the big inner one, the fork's upper tine
        const TEETH: [([f64; 3], [f64; 3], f64); 4] = [
            ([0.45, 0.2, 0.08], [0.55, 0.06, 0.12], 0.45),
            ([0.8, 0.29, 0.15], [0.9, 0.15, 0.2], 0.4),
            ([1.15, 0.32, 0.22], [1.33, -0.05, 0.45], 1.0),
            ([1.62, 0.1, 0.3], [1.86, 0.06, 0.55], 0.9),
        ];
        let rm = s * m.sqrt();
        for side in [-1.0, 1.0] {
            let base = [1.75 * s, side * 0.45 * s, 0.95 * s];
            let swing = side * (open * 0.55 - 0.08);
            let pt = |q: [f64; 3]| {
                let l = [q[0] * m * s, side * q[1] * m * s, q[2] * m * s];
                let (sn, cs) = swing.sin_cos();
                let r = [l[0] * cs - l[1] * sn, l[0] * sn + l[1] * cs, l[2]];
                f.at([base[0] + r[0], base[1] + r[1], base[2] + r[2]])
            };
            // the blade: its spine, and its inner edge beside it, so it reads broad and flat from above
            for k in 0..4 {
                let r = (0.15 - 0.025 * k as f64) * rm;
                self.capsule(pt(SPINE[k]), pt(SPINE[k + 1]), r, JAW);
                let inner = |q: [f64; 3]| [q[0], q[1] - 0.09, q[2] - 0.03];
                let (a, b) = (inner(SPINE[k]), inner(SPINE[k + 1]));
                self.capsule(pt(a), pt(b), r * 0.8, JAW);
            }
            for (a, b, w) in TEETH {
                self.capsule(pt(a), pt(b), 0.055 * rm * w, JAW);
            }
        }
    }

    fn small_jaws(&mut self, f: &Frame, s: f64) {
        for side in [-1.0, 1.0] {
            let a = f.at([1.7 * s, side * 0.4 * s, 0.9 * s]);
            let b = f.at([2.05 * s, side * 0.12 * s, 0.86 * s]);
            self.segment(a, b, 0.11 * s, 0.06 * s, f.up, FEMALE);
        }
    }

    /// The elbowed antennae: a long first joint out from the head, the elbow, a short run of joints, and the
    /// comb of a club, its leaves fanned.
    fn antennae(&mut self, f: &Frame, s: f64) {
        for side in [-1.0, 1.0] {
            let a = f.at([1.62 * s, side * 0.62 * s, 1.1 * s]);
            let elbow = f.at([2.0 * s, side * 1.12 * s, 1.42 * s]);
            let c = f.at([2.42 * s, side * 1.2 * s, 1.2 * s]);
            self.capsule(a, elbow, 0.04 * s, LEG);
            self.capsule(elbow, c, 0.032 * s, LEG);
            let along = norm(sub(c, elbow));
            let comb = square_to(f.dir([0.6, side, 0.0]), along);
            for j in 0..3 {
                let root = add(c, scale(along, -0.07 * s * j as f64));
                let tip = add(root, scale(comb, 0.2 * s));
                self.segment(root, tip, 0.045 * s, 0.018 * s, f.up, LEG);
            }
        }
    }

    /// Six legs, each the beetle's own put back on a wire: fixed at the body with a blob of wax, the wire
    /// bare for a moment before the thigh takes it, bent at the knee (where on some legs the wire shows
    /// again), set in a few positions the hand finds again and again.
    fn legs(&mut self, b: &Beetle, f: &Frame, s: f64, frame: i64, rng: &mut Rng) {
        // (coxa, foot at rest) at size 1, the left side; and the walk's phase of each leg (a tripod gait)
        const LEGS: [([f64; 3], [f64; 3], f64); 3] = [
            ([0.55, 0.42, 0.62], [1.35, 1.35, 0.0], 0.0),
            ([-0.3, 0.5, 0.6], [-0.15, 1.62, 0.0], 0.5),
            ([-0.95, 0.55, 0.6], [-1.75, 1.45, 0.0], 0.0),
        ];
        let standing = b.on_bark();
        // the hand sets the walk in four poses a stride
        let gait = (b.gait * 4.0).floor() / 4.0;
        for (k, (hip, rest, ph)) in LEGS.iter().enumerate() {
            for side in [-1.0f64, 1.0] {
                let phase = gait + ph + if side < 0.0 { 0.5 } else { 0.0 };
                let w = std::f64::consts::TAU * phase;
                let foot = if standing {
                    [rest[0] + 0.32 * w.sin(), rest[1], (0.25 * w.cos()).max(0.0)]
                } else {
                    // in the air the legs are set about, a new pose each exposure or two
                    let pose = (frame / 2 + k as i64 * 3 + side as i64) as u64;
                    let mut r = Rng::new((pose * 2654435761) ^ b.id as u64);
                    [
                        rest[0] * 0.8 + r.signed() * 0.45,
                        rest[1] * 0.85,
                        -0.35 + r.signed() * 0.4,
                    ]
                };
                let hip_w = f.at([hip[0] * s, side * hip[1] * s, hip[2] * s]);
                let foot_w = f.at([foot[0] * s, side * foot[1] * s, foot[2] * s]);
                // the knee: up and out from the middle, where the wire is bent
                let knee_l = [
                    (hip[0] + foot[0]) * 0.5 * s,
                    side * (hip[1] + foot[1]) * 0.55 * s,
                    (hip[2] + foot[2]) * 0.5 * s + 0.55 * s,
                ];
                let knee = add(
                    f.at(knee_l),
                    [rng.signed() * 0.02, 0.0, rng.signed() * 0.02],
                );
                let bare = (b.id as usize + 2 * k + usize::from(side > 0.0)).is_multiple_of(3);
                self.leg(f, s, k, side, [hip_w, knee, foot_w], bare);
            }
        }
    }

    /// One leg through `j` (hip, knee, foot): `k` is which pair (0 the forelegs), `bare` whether the
    /// wire shows at its knee.
    fn leg(&mut self, f: &Frame, s: f64, k: usize, side: f64, j: [[f64; 3]; 3], bare: bool) {
        let [hip, knee, foot] = j;
        let wax = 0.13 * s;
        self.ellipsoid(
            hip,
            [
                f.dir([wax, 0.0, 0.0]),
                f.dir([0.0, wax * 0.85, 0.0]),
                f.dir([0.0, 0.0, wax * 0.8]),
            ],
            WAX,
        );
        let out = f.dir([0.0, side, 0.5]);
        // the wire out of the wax, then the thigh: broad and flat
        let tu = norm(sub(knee, hip));
        let fem0 = add(hip, scale(tu, 0.22 * s));
        self.capsule(hip, add(fem0, scale(tu, 0.05 * s)), 0.024 * s, WIRE);
        let fw = if k == 0 { 0.12 } else { 0.1 } * s;
        self.segment(fem0, knee, fw, 0.05 * s, out, LEG);
        // the shin, from the knee (or from a glint of bare wire past it)
        let su = norm(sub(foot, knee));
        let tib0 = if bare {
            let t = add(knee, scale(su, 0.12 * s));
            self.capsule(knee, t, 0.02 * s, WIRE);
            t
        } else {
            knee
        };
        let tw = if k == 0 { 0.09 } else { 0.07 } * s;
        self.segment(tib0, foot, tw, 0.035 * s, out, LEG);
        // teeth on the shin's outer edge: the foreleg's digging teeth, a spur on the others
        let edge = square_to(f.dir([0.0, side, 0.0]), su);
        let teeth: &[f64] = if k == 0 { &[0.4, 0.62, 0.85] } else { &[0.6] };
        for &at in teeth {
            let p = lerp(tib0, foot, at);
            let tip = add(p, add(scale(edge, 0.12 * s), scale(su, 0.05 * s)));
            self.capsule(p, tip, 0.02 * s, LEG);
        }
        // the foot: two beads of the tarsus toward the toe, and the claw
        let toe = norm(f.dir([if k == 0 { 1.0 } else { -0.4 }, side * 0.6, -0.15]));
        let a = add(foot, scale(toe, 0.15 * s));
        let b = add(a, scale(toe, 0.14 * s));
        self.capsule(foot, a, 0.033 * s, LEG);
        self.capsule(a, b, 0.027 * s, LEG);
        let claw = norm(add(toe, f.dir([0.0, 0.0, -0.9])));
        self.capsule(b, add(b, scale(claw, 0.09 * s)), 0.014 * s, LEG);
    }
}
