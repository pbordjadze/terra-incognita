//! The camera: a person on MAGNET's roof at the crossing's north-east corner (the roof deck people climb
//! to photograph the scramble), looking down across it to the station side. A plain pinhole: what a
//! 1968 program would have done with three coordinates, a division by depth.

use crate::site::{Site, V2};

pub type V3 = [f32; 3];

fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot3(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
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
const NEAR: f32 = 1.0;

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

impl View {
    /// The camera on the roof, looking at a point a little beyond the crossing's middle, its width filled
    /// by the crossing's corners on a screen of `size` points, the crossing low on the screen.
    pub fn new(site: &Site, size: [f32; 2]) -> View {
        let eye = site.camera;
        let m = site.middle();
        let toward = [m[0] - eye[0], m[1] - eye[1]];
        let l = toward[0].hypot(toward[1]).max(1.0);
        // look a little past the middle and below the horizon, so the crossing sits low and the
        // buildings over it fill the top
        let look = [
            m[0] + toward[0] / l * 14.0,
            m[1] + toward[1] / l * 14.0,
            0.0,
        ];
        let fwd = norm3(sub3(look, eye));
        let right = norm3(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        let mut v = View {
            eye,
            fwd,
            right,
            up,
            f: 1.0,
            c: [size[0] * 0.5, size[1] * 0.5],
        };
        // fill the width with the corners (and a margin), whatever the screen
        let mut widest = 0.0f32;
        for c in &site.corners {
            let q = sub3([c.at[0], c.at[1], 0.0], eye);
            let z = dot3(q, fwd);
            widest = widest.max((dot3(q, right) / z).abs());
        }
        v.f = size[0] * 0.5 * 1.0 / widest.max(1e-3);
        // the look point drawn a little below the screen's middle
        v.c[1] = size[1] * 0.53;
        v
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
        let za = dot3(sub3(a, self.eye), self.fwd);
        let zb = dot3(sub3(b, self.eye), self.fwd);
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
        let (a, b) = if za < NEAR {
            (cut(a, b, za, zb), b)
        } else if zb < NEAR {
            (a, cut(b, a, zb, za))
        } else {
            (a, b)
        };
        Some((self.project(a)?.0, self.project(b)?.0))
    }

    /// Where on the ground (z = 0) a point of the screen looks, if at the ground at all.
    pub fn ground(&self, s: V2) -> Option<V2> {
        let x = (s[0] - self.c[0]) / self.f;
        let y = (self.c[1] - s[1]) / self.f;
        let d = [
            self.fwd[0] + self.right[0] * x + self.up[0] * y,
            self.fwd[1] + self.right[1] * x + self.up[1] * y,
            self.fwd[2] + self.right[2] * x + self.up[2] * y,
        ];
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
