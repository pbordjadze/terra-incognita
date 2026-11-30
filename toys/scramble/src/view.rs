//! The camera: high over the crossing's north-east side, near MAGNET (whose roof deck people climb to
//! photograph the scramble), looking steeply down across the crossing to the station side. A plain pinhole: what a
//! 1968 program would have done with three coordinates, a division by depth.

use crate::site::{Site, V2};

pub type V3 = [f32; 3];

pub fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot3(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm3(a: V3) -> V3 {
    let l = dot3(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// How near the camera a line may come before it is cut (m).
pub const NEAR: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: V3,
    fwd: V3,
    right: V3,
    up: V3,
    /// the focal length (points), and the screen's centre (points)
    pub f: f32,
    pub c: V2,
}

/// Where the camera stands (drawn, SOURCES.md): turned this far (radians, clockwise from above) from the
/// way MAGNET's roof looks at the crossing, this far from the crossing's middle and this high (m). From the
/// roof deck itself the crossing is too low and too near to hold on a phone; turned and raised, the
/// crossing's long way runs up the screen.
const TURN: f32 = -0.52;
const AWAY: f32 = 35.0;
const HIGH: f32 = 85.0;
/// How much of the screen's width the crossing's painted crosswalks take, and where (as a part of the
/// screen's height) their middle sits.
const FILL: f32 = 0.88;
const LOW: f32 = 0.57;

impl View {
    /// The camera over the corner, looking at the crossing's middle, the painted crosswalks (their whole
    /// width) fitted across a screen of `size` points with a margin, whatever the screen.
    pub fn new(site: &Site, size: [f32; 2]) -> View {
        let m = site.middle();
        let cam = site.camera;
        let az = (cam[1] - m[1]).atan2(cam[0] - m[0]) + TURN;
        let eye = [m[0] + az.cos() * AWAY, m[1] + az.sin() * AWAY, HIGH];
        let fwd = norm3(sub3([m[0], m[1], 0.0], eye));
        let right = norm3(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        let mut v = View {
            eye,
            fwd,
            right,
            up,
            f: 1.0,
            c: [0.0, 0.0],
        };
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for c in site.crosswalks.iter().filter(|c| c.marked) {
            let d = crate::site::unit(crate::site::sub(c.b, c.a));
            let t = [-d[1], d[0]];
            for e in [c.a, c.b] {
                for k in [-3.0, 3.0] {
                    let q = sub3([e[0] + t[0] * k, e[1] + t[1] * k, 0.0], eye);
                    let z = dot3(q, fwd);
                    let (x, y) = (dot3(q, right) / z, dot3(q, up) / z);
                    (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                }
            }
        }
        v.f = size[0] * FILL / (x1 - x0).max(1e-3);
        v.c = [
            size[0] * 0.5 - v.f * (x0 + x1) * 0.5,
            size[1] * LOW + v.f * (y0 + y1) * 0.5,
        ];
        v
    }

    /// Depth along the view (m).
    pub fn depth(&self, p: V3) -> f32 {
        dot3(sub3(p, self.eye), self.fwd)
    }

    /// The ray through a screen point, scaled so that its depth along the view grows by one a metre.
    pub fn ray(&self, s: V2) -> V3 {
        let x = (s[0] - self.c[0]) / self.f;
        let y = (self.c[1] - s[1]) / self.f;
        [
            self.fwd[0] + self.right[0] * x + self.up[0] * y,
            self.fwd[1] + self.right[1] * x + self.up[1] * y,
            self.fwd[2] + self.right[2] * x + self.up[2] * y,
        ]
    }

    /// The part of a line in front of the near plane.
    pub fn clip(&self, a: V3, b: V3) -> Option<(V3, V3)> {
        let (za, zb) = (self.depth(a), self.depth(b));
        if za < NEAR && zb < NEAR {
            return None;
        }
        let cut = |p: V3, q: V3, zp: f32, zq: f32| -> V3 {
            let k = (NEAR - zp) / (zq - zp);
            [
                p[0] + (q[0] - p[0]) * k,
                p[1] + (q[1] - p[1]) * k,
                p[2] + (q[2] - p[2]) * k,
            ]
        };
        Some(if za < NEAR {
            (cut(a, b, za, zb), b)
        } else if zb < NEAR {
            (a, cut(b, a, zb, za))
        } else {
            (a, b)
        })
    }

    /// A point (metres) to the screen (points) and its depth, if in front of the camera.
    pub fn project(&self, p: V3) -> Option<(V2, f32)> {
        let q = sub3(p, self.eye);
        let z = dot3(q, self.fwd);
        if z < NEAR {
            return None;
        }
        Some((
            [
                self.c[0] + self.f * dot3(q, self.right) / z,
                self.c[1] - self.f * dot3(q, self.up) / z,
            ],
            z,
        ))
    }

    /// A line (metres) to the screen, cut where it passes too near the camera.
    pub fn line(&self, a: V3, b: V3) -> Option<(V2, V2)> {
        let (a, b) = self.clip(a, b)?;
        Some((self.project(a)?.0, self.project(b)?.0))
    }

    /// Where on the ground (z = 0) a point of the screen looks, if at the ground at all.
    pub fn ground(&self, s: V2) -> Option<V2> {
        let d = self.ray(s);
        if d[2] > -1e-3 {
            return None;
        }
        let t = -self.eye[2] / d[2];
        Some([self.eye[0] + d[0] * t, self.eye[1] + d[1] * t])
    }

    /// Points a metre measures at a depth.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z
    }

    /// Whether a wall facing `n` (outward, horizontal) at `p` faces the camera.
    pub fn faces(&self, p: V3, n: V2) -> bool {
        (self.eye[0] - p[0]) * n[0] + (self.eye[1] - p[1]) * n[1] > 0.0
    }
}
