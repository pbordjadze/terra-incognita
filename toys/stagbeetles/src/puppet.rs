//! The puppets, posed for one exposure. Starewicz's beetles were real ones, dried, their legs and jaws
//! taken off and put back on wire with sealing wax; between exposures he moved each by hand. So here each
//! puppet is a real beetle's photograph cut into its pieces (`specimen.rs`): a body that never bends, antlers
//! that turn only at their base, legs swung from the hip, where a blob of wax and a glint of wire hold them,
//! set in a few positions the hand finds again and again: the walk steps from one to the next, not through
//! them. Each exposure the hand leaves every puppet a hair off where it meant to, so a beetle standing still
//! still trembles a little from frame to frame.
//!
//! What isn't cut from the photograph is a shape the camera's shader finds exactly (`prims.wgsl`): the wax,
//! the wire, the hind wings in flight, the thread a flying puppet hangs from, the sap's froth, and the
//! shapes under the cut pieces that cast their shadows on the bark.

use crate::beetle::{rotate, Act, Beetle};
use crate::pieces::{ELYTRON, JAWS};
use crate::specimen::{local, Side, Sprite, HIGH};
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
    /// no shadow, 2 to cast only a shadow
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
    /// the cut pieces of the photographed beetle (`specimen.rs`)
    pub sprites: Vec<Sprite>,
    pub(crate) view: View,
    seed: f32,
}

impl Stage {
    pub fn new(view: View) -> Stage {
        Stage {
            prims: Vec::with_capacity(400),
            sprites: Vec::with_capacity(128),
            view,
            seed: 0.0,
        }
    }

    pub fn begin(&mut self, view: View) {
        self.prims.clear();
        self.sprites.clear();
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

    /// The sap's froth at the wound: bubbles that swell and burst, a few new each exposure.
    pub fn froth(&mut self, t: f64) {
        for k in 0..6 {
            let life = 1.3 + 0.37 * k as f64;
            let age = (t + k as f64 * 0.61) % life / life;
            let cycle = ((t + k as f64 * 0.61) / life).floor();
            let mut rng = Rng::new(k as u64 * 977 + cycle as u64);
            let x = SAP_X + rng.signed() * 0.4;
            // on the bark's face toward the camera, just down from the top where the wound weeps
            let ang = 0.25 + 0.15 * rng.unit();
            let (zc, rad) = branch(x);
            let r = 0.04 + 0.05 * age.sqrt() * rng.range(0.6, 1.0);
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
        let sd = self.specimen(b, &f, frame);
        // what the cut pieces cast on the bark: the body, and the antlers
        let (hl, ht) = (local(ELYTRON.b), local(JAWS.b));
        let back = sd.world([hl[0], HIGH + 0.55], 0.0);
        let front = sd.world([1.6, HIGH + 0.7], 0.0);
        self.caster(back, front, 0.75 * s, 0.45 * s);
        let base = sd.world(local(JAWS.a), 0.0);
        let tip = sd.world(ht, 0.0);
        self.caster(base, tip, 0.4 * s, 0.1 * s);
        if matches!(b.act, Act::Fly { .. }) {
            let hinge = local(ELYTRON.a);
            for side in [-1.0, 1.0] {
                self.wing(&sd, hinge, side, frame + b.id as i64, s);
            }
            // hung on a thread from the rig above the set, as a flying puppet must be
            let top = sd.world([hinge[0], hinge[1] + 0.3], 0.0);
            self.capsule(top, add(top, [0.4, 4.0, 90.0]), 0.012, THREAD);
        }
    }

    /// A shape that only casts a shadow: an ellipsoid along `a`..`b`, `w` across and `t` thick.
    fn caster(&mut self, a: [f64; 3], b: [f64; 3], w: f64, t: f64) {
        let d = sub(b, a);
        let l = len(d);
        if l.is_nan() || l < 1e-6 {
            return;
        }
        let u = scale(d, 1.0 / l);
        let n = square_to([0.0, 0.0, 1.0], u);
        let across = cross(u, n);
        let c = scale(add(a, b), 0.5);
        self.ellipsoid(c, [scale(u, l * 0.55), scale(across, w), scale(n, t)], WING);
        if let Some(p) = self.prims.last_mut() {
            p.look[3] = 2.0;
        }
    }

    /// The wax at a near leg's hip and the wire out of it, along the leg as it's set toward `tip` (px).
    pub(crate) fn hip(&mut self, hip: [f64; 3], tip: [f64; 2], s: f64) {
        let y = hip[1] - 0.35 * s;
        let at = [hip[0], y, hip[2]];
        let to = self.view.at(tip, y);
        let dir = norm(sub(to, at));
        let wax = 0.11 * s;
        self.ellipsoid(
            at,
            [
                [wax, 0.0, 0.0],
                [0.0, wax * 0.8, 0.0],
                [0.0, 0.0, wax * 0.85],
            ],
            WAX,
        );
        self.capsule(at, add(at, scale(dir, 0.32 * s)), 0.02 * s, WIRE);
    }

    /// A hind wing, out from under its case at the hinge, at one of the three positions the hand sets it in.
    fn wing(&mut self, sd: &Side, hinge: [f64; 2], side: f64, pose: i64, s: f64) {
        let stroke: f64 = [0.35, 0.8, 1.25][pose.rem_euclid(3) as usize];
        let root = sd.world(hinge, side * 0.4);
        // back along the body and raised by the stroke, and out across it
        let (sn, cs) = stroke.sin_cos();
        let back = sd.world([hinge[0] - cs, hinge[1] + sn], side * 0.4);
        let along = norm(sub(back, root));
        let out = norm(add(along, [0.0, side * 0.6, 0.0]));
        let wide = square_to([0.0, 0.0, 1.0], out);
        let n = cross(out, wide);
        self.ellipsoid(
            add(root, scale(out, 1.0 * s)),
            [
                scale(out, 1.05 * s),
                scale(wide, 0.4 * s),
                scale(n, 0.02 * s),
            ],
            WING,
        );
    }
}
