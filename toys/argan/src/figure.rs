//! A goat as a shadow-theatre figure: a zinc plate for its body and neck, one for its head (with its
//! horns, ears and beard cut in the same piece), and two pieces for each leg, pinned at hip and knee as
//! articulated shadow figures were, so a goat can stand on a sloping branch, rear for fruit above it,
//! tuck its legs in a leap and fold them to lie down. Shapes are in metres for a goat of size 1, x
//! forward, y up; `View` puts them on the screen.

use crate::herd::{Act, At, Goat};
use crate::tree::Tree;
use crate::zinc::{Plane, Zinc};

/// Where the world is on the screen: pixels a metre and the trunk's foot, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub s: f64,
    pub o: [f64; 2],
}

impl View {
    pub fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (self.o[0] + p[0] * self.s) as f32,
            (self.o[1] - p[1] * self.s) as f32,
        ]
    }
    pub fn world(&self, q: [f64; 2]) -> [f64; 2] {
        [(q[0] - self.o[0]) / self.s, (self.o[1] - q[1]) / self.s]
    }
}

const TORSO: [[f64; 2]; 17] = [
    [-0.50, 0.10],
    [-0.40, 0.155],
    [-0.15, 0.15],
    [0.10, 0.14],
    [0.24, 0.18],
    [0.33, 0.30],
    [0.40, 0.42],
    [0.47, 0.43],
    [0.50, 0.33],
    [0.43, 0.16],
    [0.37, 0.0],
    [0.30, -0.12],
    [0.10, -0.17],
    [-0.20, -0.165],
    [-0.38, -0.12],
    [-0.50, -0.04],
    [-0.53, 0.04],
];
/// Where the head is pinned to the neck.
const POLL: [f64; 2] = [0.45, 0.40];
const HEAD: [[f64; 2]; 13] = [
    [-0.06, 0.05],
    [0.02, 0.085],
    [0.11, 0.06],
    [0.23, -0.02],
    [0.32, -0.065],
    [0.335, -0.1],
    [0.29, -0.125],
    [0.2, -0.12],
    [0.175, -0.2],
    [0.145, -0.215],
    [0.12, -0.125],
    [0.03, -0.1],
    [-0.06, -0.05],
];
const LONG_HORN: [[f64; 2]; 7] = [
    [-0.01, 0.06],
    [-0.05, 0.17],
    [-0.14, 0.27],
    [-0.27, 0.30],
    [-0.18, 0.245],
    [-0.09, 0.155],
    [-0.045, 0.05],
];
const SHORT_HORN: [[f64; 2]; 5] = [
    [-0.01, 0.06],
    [-0.05, 0.135],
    [-0.12, 0.175],
    [-0.075, 0.11],
    [-0.035, 0.05],
];
const EAR: [[f64; 2]; 4] = [
    [-0.02, 0.03],
    [-0.13, 0.0],
    [-0.175, -0.055],
    [-0.05, -0.035],
];
/// The legs' hips (front far, front near, hind far, hind near), and their two lengths.
const HIPS: [[f64; 2]; 4] = [[0.20, -0.09], [0.27, -0.08], [-0.32, -0.05], [-0.38, -0.03]];
const L1: f64 = 0.21;
const L2: f64 = 0.23;

/// A goat's pose: its body's pin (m), how far its front is tipped up, its head's angle from level.
struct Pose {
    c: [f64; 2],
    tilt: f64,
    head: f64,
    /// the line its feet stand on: a point and its direction
    foot: [f64; 2],
    dir: [f64; 2],
}

fn rot(v: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

/// The slope of the branch at node `n` (rad, rising to the right).
fn slope(tree: &Tree, n: usize) -> f64 {
    let node = &tree.nodes[n];
    let Some(p) = node.parent else { return 0.0 };
    let (a, b) = (tree.at(p), tree.at(n));
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let s = if dx.abs() < 1e-6 {
        0.0
    } else {
        (dy / dx).atan()
    };
    s.clamp(-0.4, 0.4)
}

pub struct Figure<'a> {
    pub g: &'a Goat,
    pub tree: &'a Tree,
    pub t: f64,
}

impl Figure<'_> {
    /// A point of the goat's body frame (m, size 1) in the world.
    fn body(&self, p: &Pose, l: [f64; 2]) -> [f64; 2] {
        let f = self.g.face;
        let v = rot([l[0] * f * self.g.size, l[1] * self.g.size], p.tilt * f);
        [p.c[0] + v[0], p.c[1] + v[1]]
    }

    fn head_pt(&self, p: &Pose, l: [f64; 2]) -> [f64; 2] {
        let f = self.g.face;
        let pin = self.body(p, POLL);
        let v = rot(
            [l[0] * f * self.g.size, l[1] * self.g.size],
            (p.tilt + p.head) * f,
        );
        [pin[0] + v[0], pin[1] + v[1]]
    }

    fn pose(&self) -> Pose {
        let g = self.g;
        let s = g.size;
        let ground_dir = [1.0, 0.0];
        let (slope, dir) = match g.at {
            At::Node(n) if !matches!(g.act, Act::Hop { .. }) => {
                let a = slope(self.tree, n);
                (a, [a.cos(), a.sin()])
            }
            _ => (0.0, ground_dir),
        };
        let lift = |tilt: f64| -> [f64; 2] { rot([0.0, 0.41 * s], tilt) };
        let rear = g.reach.is_some_and(|r| r[1] - g.pos[1] > 0.95 * s);
        let mut tilt = slope * g.face;
        let idle = (self.t * 0.7 + g.gait * 9.0).sin() * 0.12;
        let mut head = -0.45 + idle;
        let mut c = {
            let l = lift(slope);
            [g.pos[0] + l[0], g.pos[1] + l[1]]
        };
        match g.act {
            Act::Hop {
                from, t: t0, dur, ..
            } => {
                let k = ((self.t - t0) / dur).clamp(0.0, 1.0);
                let up = g.pos[1] - from[1];
                tilt = (0.6 - 1.2 * k) * up.signum().max(-0.5) * 0.8;
                head = -0.2;
                c = [g.pos[0], g.pos[1] + 0.38 * s];
            }
            Act::Lie { .. } => {
                tilt = 0.0;
                c = [g.pos[0], g.pos[1] + 0.19 * s];
                // chewing the cud: the jaw works, the head bobs
                head = -0.3 + 0.05 * (self.t * 7.0).sin();
            }
            Act::Graze { .. } => head = -1.35 + 0.05 * (self.t * 5.0).sin(),
            _ => {}
        }
        if rear {
            // up on its hind legs, the hind feet where they were
            tilt = 0.5;
            let hip = rot([-0.36 * g.face * s, -0.04 * s], tilt * g.face);
            c = [g.pos[0] - hip[0], g.pos[1] + 0.37 * s - hip[1]];
        }
        let mut p = Pose {
            c,
            tilt,
            head,
            foot: g.pos,
            dir,
        };
        if let Some(r) = g.reach {
            // the head turns to what it reaches for
            let pin = self.body(&p, POLL);
            let to = [(r[0] - pin[0]) * g.face, r[1] - pin[1]];
            let want = to[1].atan2(to[0].max(0.05)) - tilt - 0.35;
            // a goat's neck stretches up, its nose never past three o'clock and a half
            p.head = want.clamp(-1.5, 0.75 - tilt) + 0.06 * (self.t * 9.0).sin();
        }
        p
    }

    /// Where leg `k`'s hoof goes in this pose.
    fn hoof(&self, p: &Pose, k: usize, hip: [f64; 2]) -> [f64; 2] {
        let g = self.g;
        let s = g.size;
        let front = k < 2;
        let rear = g.reach.is_some_and(|r| r[1] - g.pos[1] > 0.95 * s);
        let tuck = |dx: f64, dy: f64| self.body(p, [HIPS[k][0] + dx, HIPS[k][1] + dy]);
        match g.act {
            Act::Hop { .. } => return tuck(if front { 0.12 } else { -0.12 }, -0.3),
            Act::Lie { .. } => return tuck(if front { 0.2 } else { -0.05 }, -0.17),
            _ => {}
        }
        if rear && front {
            return tuck(0.16, -0.22);
        }
        // on its line: below the hip, along the branch
        let rel = [hip[0] - p.foot[0], hip[1] - p.foot[1]];
        let along = rel[0] * p.dir[0] + rel[1] * p.dir[1];
        let mut f = [p.foot[0] + p.dir[0] * along, p.foot[1] + p.dir[1] * along];
        if matches!(g.act, Act::Walk { .. }) {
            let ph = g.gait * std::f64::consts::TAU + [0.0, 3.1, 1.6, 4.7][k];
            f[0] += ph.sin() * 0.11 * s * g.face;
            f[1] += ph.cos().max(0.0) * 0.07 * s;
        }
        f
    }

    pub fn draw(&self, z: &mut Zinc, v: &View, plane: Plane, feather: f32) {
        let g = self.g;
        let p = self.pose();
        let s = g.size;
        let px = |w: [f64; 2]| v.px(w);
        // the far legs, the body, the head, the near legs
        for k in [0, 2] {
            self.leg(z, v, &p, k, plane, feather);
        }
        let mut pts = [[0.0f32; 2]; 17];
        for (o, l) in pts.iter_mut().zip(TORSO.iter()) {
            *o = px(self.body(&p, *l));
        }
        z.plate(&pts, plane, feather, 1.0);
        let tail = [self.body(&p, [-0.5, 0.11]), self.body(&p, [-0.59, 0.23])];
        let w = (v.s * s) as f32;
        z.strip(
            px(tail[0]),
            px(tail[1]),
            0.06 * w,
            0.025 * w,
            plane,
            feather,
        );
        let mut head = [[0.0f32; 2]; 13];
        for (o, l) in head.iter_mut().zip(HEAD.iter()) {
            *o = px(self.head_pt(&p, *l));
        }
        z.plate(&head, plane, feather, 1.0);
        let horn: &[[f64; 2]] = match g.horns {
            2 => &LONG_HORN,
            1 => &SHORT_HORN,
            _ => &[],
        };
        if !horn.is_empty() {
            let mut h = [[0.0f32; 2]; 7];
            for (o, l) in h.iter_mut().zip(horn.iter()) {
                *o = px(self.head_pt(&p, *l));
            }
            z.plate(&h[..horn.len()], plane, feather, 1.0);
        }
        let mut ear = [[0.0f32; 2]; 4];
        for (o, l) in ear.iter_mut().zip(EAR.iter()) {
            *o = px(self.head_pt(&p, *l));
        }
        z.plate(&ear, plane, feather, 1.0);
        for k in [1, 3] {
            self.leg(z, v, &p, k, plane, feather);
        }
        // a pinprick cut for the eye, with the gel's light in it
        let r = (0.017 * s * v.s) as f32;
        if r > 1.0 && plane == Plane::Near {
            z.disc(px(self.head_pt(&p, [0.1, 0.0])), r, Plane::Gel, 0.8);
        }
    }

    fn leg(&self, z: &mut Zinc, v: &View, p: &Pose, k: usize, plane: Plane, feather: f32) {
        let s = self.g.size;
        let hip = self.body(p, HIPS[k]);
        let hoof = self.hoof(p, k, hip);
        let (l1, l2) = (L1 * s, L2 * s);
        let d = [hoof[0] - hip[0], hoof[1] - hip[1]];
        let len = (d[0] * d[0] + d[1] * d[1])
            .sqrt()
            .clamp(0.05 * s, l1 + l2 - 1e-4);
        let dir = d[1].atan2(d[0]);
        // the knee: the law of cosines; a front knee bends forward, a hind hock back
        let cos = ((l1 * l1 + len * len - l2 * l2) / (2.0 * l1 * len)).clamp(-1.0, 1.0);
        let bend = if k < 2 { 1.0 } else { -1.0 } * self.g.face;
        let a = dir + bend * cos.acos();
        let knee = [hip[0] + l1 * a.cos(), hip[1] + l1 * a.sin()];
        let hoof = [knee[0] + (hoof[0] - knee[0]), knee[1] + (hoof[1] - knee[1])];
        let foot = {
            let e = [hoof[0] - knee[0], hoof[1] - knee[1]];
            let el = (e[0] * e[0] + e[1] * e[1]).sqrt().max(1e-6);
            [knee[0] + e[0] / el * l2, knee[1] + e[1] / el * l2]
        };
        let w = (v.s * s) as f32;
        let thigh = if k < 2 { 0.075 } else { 0.11 };
        z.strip(v.px(hip), v.px(knee), thigh * w, 0.045 * w, plane, feather);
        z.strip(v.px(knee), v.px(foot), 0.04 * w, 0.034 * w, plane, feather);
        z.disc(v.px(knee), 0.022 * w, plane, feather);
    }
}
