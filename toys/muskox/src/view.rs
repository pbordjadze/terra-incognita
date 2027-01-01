//! The camera on the set: a fixed 35 mm camera on a low stand close to the snow, looking down across the ring
//! toward the painted fjell. Points on the set (x right, y up, z away, metres) to the screen (pixels from
//! the top left) and back, and a part's ellipsoid to the ellipse it shows.

/// Where the camera stands and what it looks at (m).
const EYE: [f64; 3] = [0.0, 4.0, -7.2];
const AT: [f64; 3] = [0.0, 0.0, 1.0];
/// The lens: half the picture's width at a metre away (m), and where on the screen it looks (part of the height).
pub const WIDE: f64 = 0.56;
pub const LOOK: f64 = 0.70;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
    pub ppp: f64,
    eye: [f64; 3],
    fwd: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    /// The lens's focal length in pixels.
    pub f: f64,
    cx: f64,
    cy: f64,
}

pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-9);
    mul(a, 1.0 / l)
}

/// An ellipse on the screen: its centre, half-axes (px) and the turn of the first (rad, screen).
#[derive(Clone, Copy, Debug)]
pub struct Ellipse {
    pub c: [f64; 2],
    pub r: [f64; 2],
    pub rot: f64,
    pub depth: f64,
}

impl View {
    pub fn new(w: f64, h: f64, ppp: f64) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        let fwd = norm(sub(AT, EYE));
        let right = norm(cross([0.0, 1.0, 0.0], fwd));
        let up = cross(fwd, right);
        // close, and tilted up: the ring sits in the lower half of a phone held upright, the wolves at its
        // sides just in and their near path in the bottom fifth, under the thumb; on a wider screen as tall
        let f = (w / (2.0 * WIDE)).min(h / (2.0 * WIDE * 1.875));
        View {
            w,
            h,
            ppp,
            eye: EYE,
            fwd,
            right,
            up,
            f,
            cx: w * 0.5,
            cy: h * LOOK,
        }
    }

    /// A point on the set to the screen, and its distance in front of the lens (None behind it).
    pub fn project(&self, p: [f64; 3]) -> Option<([f64; 2], f64)> {
        let d = sub(p, self.eye);
        let z = dot(d, self.fwd);
        if z < 0.2 {
            return None;
        }
        let x = dot(d, self.right);
        let y = dot(d, self.up);
        Some(([self.cx + self.f * x / z, self.cy - self.f * y / z], z))
    }

    /// A point on the snow (x, z) seen at the screen point `s` (px), if the ray meets the snow.
    pub fn ground(&self, s: [f64; 2]) -> Option<[f64; 2]> {
        let x = (s[0] - self.cx) / self.f;
        let y = -(s[1] - self.cy) / self.f;
        let dir = add(add(self.fwd, mul(self.right, x)), mul(self.up, y));
        if dir[1] > -1e-4 {
            return None;
        }
        let t = -self.eye[1] / dir[1];
        let p = add(self.eye, mul(dir, t));
        (p[0].is_finite() && p[2].is_finite()).then_some([p[0], p[2]])
    }

    /// An ellipsoid (centre, three half-axes as vectors) as the ellipse it shows, to first order.
    pub fn ellipse(&self, c: [f64; 3], axes: &[[f64; 3]; 3]) -> Option<Ellipse> {
        let (s, z) = self.project(c)?;
        // the projection's Jacobian at the centre, applied to each axis
        let d = sub(c, self.eye);
        let x = dot(d, self.right);
        let y = dot(d, self.up);
        let j = |a: [f64; 3]| {
            let az = dot(a, self.fwd);
            let ax = dot(a, self.right);
            let ay = dot(a, self.up);
            [
                self.f * (ax * z - x * az) / (z * z),
                -self.f * (ay * z - y * az) / (z * z),
            ]
        };
        let (mut a, mut b, mut cc) = (0.0, 0.0, 0.0);
        for ax in axes {
            let v = j(*ax);
            a += v[0] * v[0];
            b += v[0] * v[1];
            cc += v[1] * v[1];
        }
        let tr = 0.5 * (a + cc);
        let disc = (0.25 * (a - cc) * (a - cc) + b * b).sqrt();
        let l1 = (tr + disc).max(1e-6);
        let l2 = (tr - disc).max(1e-6);
        let rot = 0.5 * (2.0 * b).atan2(a - cc);
        Some(Ellipse {
            c: s,
            r: [l1.sqrt(), l2.sqrt()],
            rot,
            depth: z,
        })
    }

    /// The light's direction in the screen's frame (x right, y down, z toward the reader), for shading.
    pub fn light(&self, l: [f64; 3]) -> [f64; 3] {
        let l = norm(l);
        [dot(l, self.right), -dot(l, self.up), -dot(l, self.fwd)]
    }

    /// Pixels a metre at the distance `z`.
    pub fn scale(&self, z: f64) -> f64 {
        self.f / z.max(0.2)
    }

    /// The camera and lens, for the set's shader: eye, forward, right, up, focal and centre.
    pub fn basis(&self) -> [[f32; 4]; 4] {
        let v = |a: [f64; 3], w: f64| [a[0] as f32, a[1] as f32, a[2] as f32, w as f32];
        [
            v(self.eye, self.f),
            v(self.fwd, self.cx),
            v(self.right, self.cy),
            v(self.up, 0.0),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snow_comes_back_where_it_was() {
        let v = View::new(1179.0, 2556.0, 3.0);
        for p in [[0.0, 0.0], [2.6, -1.0], [-4.0, 5.0], [1.0, -7.0]] {
            let (s, _) = v.project([p[0], 0.0, p[1]]).unwrap();
            let g = v.ground(s).unwrap();
            assert!((g[0] - p[0]).abs() < 1e-6 && (g[1] - p[1]).abs() < 1e-6);
        }
        // the ring is on screen, and the front ox nearer the bottom
        let (front, _) = v.project([0.0, 0.0, -2.6]).unwrap();
        let (back, _) = v.project([0.0, 0.0, 2.6]).unwrap();
        assert!(front[1] > back[1] && back[1] > 0.0 && front[1] < 2556.0);
    }
}
