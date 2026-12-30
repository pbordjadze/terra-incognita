//! The puppet's pieces, cut from a photograph of a real male stag beetle (`tools/toys/stagbeetles/cut.py`,
//! `pieces.rs`), as Starewicz's puppets were real beetles taken apart and put back on wire: the body, the
//! antlers, the antennae and the legs, each laid on the screen where the pose puts it. The beetle is seen
//! from its side, so each piece lies in the side's plane in the wood (mirrored when it faces the other way,
//! narrowed as it turns); the legs are swung and stretched from the hip to where the foot stands on the bark.

use crate::beetle::{Act, Beetle, Frame};
use crate::pieces::{
    ANTENNA, BODY, ELYTRON, FOREBODY, JAWS, LEG_FAR_FORE, LEG_FAR_HIND, LEG_FORE, LEG_HIND,
    LEG_MID, SHEET,
};
use crate::puppet::Stage;
use crate::wood::{top, Rng, SAP_X};

/// Where a piece is in the sheet (px: x, y, width, height), where that rectangle's corner was in the
/// photograph (px), and its anchors in the photograph: the hip and foot of a leg, the base and tip of the
/// antlers, the hinge of a wing case.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub at: [f32; 4],
    pub photo: [f32; 2],
    pub a: [f32; 2],
    pub b: [f32; 2],
}

/// One cut piece on the screen (`sprites.wgsl`'s `S`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct Sprite {
    /// the screen's pixel of the piece's first corner, its depth, its shade
    pub o: [f32; 4],
    /// its edges on the screen (px): along the sheet's x, then its y
    pub ax: [f32; 4],
    /// the sheet's rectangle (0..1)
    pub uv: [f32; 4],
}

/// The photograph's pixels a centimetre, for a beetle of size 1.
const K: f64 = 127.0;
/// The photograph's pixel under the beetle's middle (the middle legs' hips).
const MID: [f64; 2] = [525.0, 390.0];
/// How far the photographed beetle is turned nose up beyond how the puppet stands (rad).
const LEAN: f64 = 0.3;
/// How high the beetle's belly is above its feet (cm, size 1).
pub const HIGH: f64 = 0.75;

/// A point of the photograph in the beetle's side: (forward, up) in cm at size 1, from its feet below its
/// middle.
pub fn local(p: [f32; 2]) -> [f64; 2] {
    let (a, z) = ((MID[0] - p[0] as f64) / K, (MID[1] - p[1] as f64) / K);
    let (s, c) = LEAN.sin_cos();
    [a * c + z * s, -a * s + z * c + HIGH]
}

/// A map of the plane to itself: `m` as rows, then the shift.
#[derive(Clone, Copy, Debug)]
pub struct Aff {
    m: [f64; 4],
    t: [f64; 2],
}

impl Aff {
    pub const ID: Aff = Aff {
        m: [1.0, 0.0, 0.0, 1.0],
        t: [0.0, 0.0],
    };

    pub fn apply(&self, p: [f64; 2]) -> [f64; 2] {
        let v = self.lin(p);
        [v[0] + self.t[0], v[1] + self.t[1]]
    }

    fn lin(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.m[0] * p[0] + self.m[1] * p[1],
            self.m[2] * p[0] + self.m[3] * p[1],
        ]
    }

    /// The map that keeps `c` and puts `m` round it.
    fn about(c: [f64; 2], m: [f64; 4]) -> Aff {
        let mc = [m[0] * c[0] + m[1] * c[1], m[2] * c[0] + m[3] * c[1]];
        Aff {
            m,
            t: [c[0] - mc[0], c[1] - mc[1]],
        }
    }

    /// Turning by `ang` about `c`.
    pub fn turn(c: [f64; 2], ang: f64) -> Aff {
        let (s, k) = ang.sin_cos();
        Aff::about(c, [k, -s, s, k])
    }

    /// Swinging `from` about `c` onto `to`, stretched along that line only (by at most `lo`..`hi`).
    pub fn span(c: [f64; 2], from: [f64; 2], to: [f64; 2], lo: f64, hi: f64) -> Aff {
        let d0 = [from[0] - c[0], from[1] - c[1]];
        let d1 = [to[0] - c[0], to[1] - c[1]];
        let (l0, l1) = (d0[0].hypot(d0[1]), d1[0].hypot(d1[1]));
        if l0 < 1e-6 || l1 < 1e-6 {
            return Aff::ID;
        }
        let k = (l1 / l0).clamp(lo, hi);
        let (u0, u1) = ([d0[0] / l0, d0[1] / l0], [d1[0] / l1, d1[1] / l1]);
        // R(to) · diag(k, 1) · R(from)⁻¹, in the frame of `from`'s line
        let (c0, s0) = (u0[0], u0[1]);
        let (c1, s1) = (u1[0], u1[1]);
        // R(-from): [c0 s0; -s0 c0]; diag; R(to): [c1 -s1; s1 c1]
        let a = [k * c0, k * s0, -s0, c0];
        let m = [
            c1 * a[0] - s1 * a[2],
            c1 * a[1] - s1 * a[3],
            s1 * a[0] + c1 * a[2],
            s1 * a[1] + c1 * a[3],
        ];
        Aff::about(c, m)
    }
}

/// The beetle's side: the plane its pieces lie in, in the wood.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    o: [f64; 3],
    /// forward and up in the plane, as (x, z) in the wood; forward narrowed as it turns
    f: [f64; 2],
    u: [f64; 2],
    s: f64,
}

impl Side {
    pub fn of(fr: &Frame, s: f64) -> Side {
        let sgn = if fr.fwd[0] >= 0.0 { 1.0 } else { -1.0 };
        let fx = sgn * fr.fwd[0].abs().max(0.3);
        let l = fx.hypot(fr.fwd[2]).max(1e-6);
        let dir = [fx / l, fr.fwd[2] / l];
        let mut u = [-dir[1] * sgn, dir[0] * sgn];
        if u[0] * fr.up[0] + u[1] * fr.up[2] < 0.0 {
            u = [-u[0], -u[1]];
        }
        Side {
            o: fr.o,
            f: [fx, fr.fwd[2]],
            u,
            s,
        }
    }

    /// A point of the side (forward, up; cm at size 1) at `y` (size 1) across it, in the wood.
    pub fn world(&self, l: [f64; 2], y: f64) -> [f64; 3] {
        let s = self.s;
        [
            self.o[0] + (self.f[0] * l[0] + self.u[0] * l[1]) * s,
            self.o[1] + y * s,
            self.o[2] + (self.f[1] * l[0] + self.u[1] * l[1]) * s,
        ]
    }

    /// +1 if it faces along +x on the screen.
    pub fn facing(&self) -> f64 {
        self.f[0].signum()
    }
}

/// A piece to lay: which, its map in the side, how far across, its map on the screen, how far in front of
/// the body (cm, less is nearer), and how lit.
struct Lay {
    p: Piece,
    side: Aff,
    y: f64,
    screen: Aff,
    layer: f64,
    shade: f64,
}

/// The legs as cut: the piece, how far across it stands (hip, foot), and where its foot goes along the
/// bark from its hip (cm, size 1, forward).
const LEGS: [(Piece, [f64; 2], f64); 5] = [
    (LEG_FORE, [-0.5, -1.2], 2.0),
    (LEG_MID, [-0.5, -1.3], -1.3),
    (LEG_HIND, [-0.5, -1.2], -1.5),
    (LEG_FAR_FORE, [0.5, 1.1], 1.0),
    (LEG_FAR_HIND, [0.5, 1.1], -0.7),
];

impl Stage {
    /// The lamps' pool on a point (as `common.wgsl`'s `pool`).
    fn lit(p: [f64; 3]) -> f64 {
        let d = [p[0] - SAP_X + 0.5, p[2] - 4.5];
        0.55 + 0.75 * (-(d[0] * d[0] + d[1] * d[1]) / 128.0).exp()
    }

    fn lay(&mut self, sd: &Side, body: f64, l: Lay) {
        let v = self.view;
        let at = |q: [f64; 2]| {
            let w = sd.world(l.side.apply(local([q[0] as f32, q[1] as f32])), l.y);
            l.screen.apply(v.px(w))
        };
        let (p, ph) = (l.p.at, l.p.photo);
        let o = at([ph[0] as f64, ph[1] as f64]);
        let ex = at([(ph[0] + p[2]) as f64, ph[1] as f64]);
        let ey = at([ph[0] as f64, (ph[1] + p[3]) as f64]);
        if ![o, ex, ey].iter().flatten().all(|x| x.is_finite()) {
            return;
        }
        let depth = body + l.layer / 600.0;
        self.sprites.push(Sprite {
            o: [o[0] as f32, o[1] as f32, depth as f32, l.shade as f32],
            ax: [
                (ex[0] - o[0]) as f32,
                (ex[1] - o[1]) as f32,
                (ey[0] - o[0]) as f32,
                (ey[1] - o[1]) as f32,
            ],
            uv: [
                p[0] / SHEET[0],
                p[1] / SHEET[1],
                (p[0] + p[2]) / SHEET[0],
                (p[1] + p[3]) / SHEET[1],
            ],
        });
    }

    /// The beetle's cut pieces for one exposure, in the pose of `f`.
    pub(crate) fn specimen(&mut self, b: &Beetle, f: &Frame, frame: i64) -> Side {
        let s = b.size;
        let sd = Side::of(f, s);
        let mid = sd.world([0.0, HIGH + 0.5], 0.0);
        let body = (300.0 + self.view.depth(mid)) / 600.0;
        // the wet shell's glints are the photograph's own: a little down, so the beetle reads dark
        let shade = 0.82 * Stage::lit(mid);
        let flying = matches!(b.act, Act::Fly { .. });
        // the antlers turn at their base: up as they open
        let jaw = Aff::turn(local(JAWS.a), (b.open - 0.3) * 0.4);
        self.lay(&sd, body, lay(JAWS, jaw, 0.0, 0.2, shade));
        for (y, layer, k) in [(0.35, 0.6, 0.7), (-0.35, -0.3, 1.0)] {
            let turn = if y > 0.0 { 0.25 } else { 0.0 };
            let a = Aff::turn(local(ANTENNA.a), turn);
            self.lay(&sd, body, lay(ANTENNA, a, y, layer, shade * k));
        }
        if flying {
            // the wing cases up off the back, the hind wings beating out from under them at their hinge
            let hinge = local(ELYTRON.a);
            self.lay(&sd, body, lay(BODY, Aff::ID, 0.2, 0.3, shade * 0.55));
            self.lay(&sd, body, lay(FOREBODY, Aff::ID, 0.0, 0.0, shade));
            let far = Aff::turn(hinge, -0.75);
            self.lay(&sd, body, lay(ELYTRON, far, 0.45, 0.5, shade * 0.7));
            let near = Aff::turn(hinge, -1.0);
            self.lay(&sd, body, lay(ELYTRON, near, -0.45, -0.5, shade));
        } else {
            self.lay(&sd, body, lay(BODY, Aff::ID, 0.0, 0.0, shade));
        }
        self.legs(b, &sd, body, shade, frame);
        sd
    }

    /// The legs: on the bark each swung from its hip to where its foot stands (four poses a stride); in the
    /// air set about, a new pose every exposure or two.
    fn legs(&mut self, b: &Beetle, sd: &Side, body: f64, shade: f64, frame: i64) {
        let v = self.view;
        let standing = b.on_bark();
        let gait = (b.gait * 4.0).floor() / 4.0;
        for (k, (p, [yh, yf], reach)) in LEGS.iter().enumerate() {
            let far = *yh > 0.0;
            let hip_l = local(p.a);
            let hip_w = sd.world(hip_l, *yh);
            let hip = v.px(hip_w);
            let foot = v.px(sd.world(local(p.b), *yh));
            let screen = if standing {
                // a tripod gait: fore and hind with the far middle, the middle with the far fore and hind
                let ph = gait + if (k == 1) != far { 0.5 } else { 0.0 };
                let w = std::f64::consts::TAU * ph;
                let x = hip_w[0] + sd.facing() * (reach + 0.3 * w.sin()) * b.size;
                let lift = 0.2 * b.size * w.cos().max(0.0);
                let to = v.px([x, sd.o[1] + yf * b.size, top(x) + lift]);
                Aff::span(hip, foot, to, 0.55, 1.25)
            } else {
                let pose = (frame / 2 + k as i64 * 3) as u64;
                let mut r = Rng::new((pose * 2654435761) ^ b.id as u64);
                Aff::turn(hip, r.signed() * 0.6 * sd.facing())
            };
            let layer = if far { 0.9 } else { -0.8 };
            let k = if far { 0.7 } else { 1.0 };
            self.lay(
                sd,
                body,
                Lay {
                    p: *p,
                    side: Aff::ID,
                    y: *yh,
                    screen,
                    layer,
                    shade: shade * k,
                },
            );
            if !far {
                // the wire out of the wax at the hip, along the leg as it's set
                let tip = screen.apply(foot);
                self.hip(hip_w, tip, b.size);
            }
        }
    }
}

fn lay(p: Piece, side: Aff, y: f64, layer: f64, shade: f64) -> Lay {
    Lay {
        p,
        side,
        y,
        screen: Aff::ID,
        layer,
        shade,
    }
}
