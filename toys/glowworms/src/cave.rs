//! The grotto and the eye in the boat. The Glowworm Grotto is a chamber about 30 m long and 10 m wide over the
//! Waitomo Stream (SOURCES.md); here it is a vault over still water, x across, y up from the water, z along the
//! stream into the chamber. Its rock is the planetarium's dome: the same surface the projector (`projector.rs`)
//! throws its points on, and the one `dome.wgsl` shades (the WGSL there repeats `vault` and `inside` exactly).
//!
//! The camera sits in the boat, a little above the water, and looks up and along the ceiling, so the field of
//! lights runs from overhead down to where the far end meets its own reflection.

/// How long the chamber is: past this the vault has closed on the water (m).
pub const END_Z: f32 = 30.0;

pub type V3 = [f32; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-9 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The vault's half-width and height above the water at `z` along the stream (m).
pub fn vault(z: f32) -> (f32, f32) {
    let w = 4.4 + 0.9 * (z * 0.23 + 0.7).sin() + 0.45 * (z * 0.61 + 2.0).sin();
    let h = (3.3 + 0.6 * (z * 0.17 + 1.3).sin() + 0.3 * (z * 0.53).sin())
        * (1.0 - 0.9 * smooth(16.0, END_Z, z))
        * (1.0 - 0.45 * smooth(-1.5, -7.0, z));
    (w, h.max(0.15))
}

/// The rock's lumps, a few centimetres (the same in dome.wgsl).
pub fn lumps(p: V3) -> f32 {
    (p[0] * 2.3 + p[2] * 0.7).sin() * (p[2] * 1.9 - p[1] * 1.3).sin() * 0.5
        + (p[0] * 5.1 - p[2] * 4.3 + p[1] * 3.0).sin() * 0.25
}

/// Less than zero inside the chamber, more than zero in the rock (a shape function, not a distance).
pub fn inside(p: V3) -> f32 {
    let (w, h) = vault(p[2]);
    let x = p[0] / w;
    let y = p[1] / h;
    x * x + y * y - 1.0 + lumps(p) * 0.07
}

/// Where a ray from inside the chamber meets the rock or the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Rock(V3),
    Water(V3),
    Nothing,
}

/// Marches a ray from `o` along unit `d` to the rock (or the water, if it comes down first).
pub fn cast(o: V3, d: V3) -> Hit {
    let mut t = 0.0f32;
    let mut prev = 0.0f32;
    for _ in 0..64 {
        let p = add(o, mul(d, t));
        if p[1] < 0.0 && d[1] < 0.0 {
            let tw = o[1] / -d[1];
            return Hit::Water(add(o, mul(d, tw)));
        }
        let v = inside(p);
        if v > 0.0 {
            let (mut a, mut b) = (prev, t);
            for _ in 0..8 {
                let m = 0.5 * (a + b);
                if inside(add(o, mul(d, m))) > 0.0 {
                    b = m;
                } else {
                    a = m;
                }
            }
            let p = add(o, mul(d, b));
            if p[1] < 0.0 {
                return Hit::Water(add(o, mul(d, o[1] / -d[1].min(-1e-4))));
            }
            return Hit::Rock(p);
        }
        prev = t;
        let (w, h) = vault(p[2]);
        t += (-v * 0.4 * w.min(h)).clamp(0.03, 1.5);
        if t > 60.0 {
            break;
        }
    }
    Hit::Nothing
}

/// The rock's outward normal at `p` (the gradient of `inside`).
pub fn normal(p: V3) -> V3 {
    let e = 0.01;
    let f = |q: V3| inside(q);
    norm([
        f(add(p, [e, 0.0, 0.0])) - f(sub(p, [e, 0.0, 0.0])),
        f(add(p, [0.0, e, 0.0])) - f(sub(p, [0.0, e, 0.0])),
        f(add(p, [0.0, 0.0, e])) - f(sub(p, [0.0, 0.0, e])),
    ])
}

/// The eye: where it is, which way it looks, and the lens (pixels).
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub at: V3,
    /// right, up and forward, the rows of the view's turn
    pub r: V3,
    pub u: V3,
    pub f: V3,
    /// focal length and centre, pixels
    pub focal: f32,
    pub cx: f32,
    pub cy: f32,
}

impl Camera {
    /// From the eye `at`, its yaw (to the right of upstream), pitch (up) and roll, radians, on a target of
    /// `w` by `h` pixels.
    pub fn new(at: V3, yaw: f32, pitch: f32, roll: f32, w: f32, h: f32) -> Camera {
        let f = [
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let r0 = norm(cross([0.0, 1.0, 0.0], f));
        let u0 = cross(f, r0);
        let (s, c) = roll.sin_cos();
        let r = add(mul(r0, c), mul(u0, s));
        let u = add(mul(u0, c), mul(r0, -s));
        // a tall screen sees 84 degrees from top to bottom; a wide one 72 across
        let focal = if h >= w {
            h * 0.5 / (42.0f32).to_radians().tan()
        } else {
            w * 0.5 / (36.0f32).to_radians().tan()
        };
        Camera {
            at,
            r,
            u,
            f,
            focal,
            cx: w * 0.5,
            cy: h * 0.5,
        }
    }

    /// A world point on the screen (pixels) and its depth, or None behind the eye.
    pub fn project(&self, p: V3) -> Option<([f32; 2], f32)> {
        let q = sub(p, self.at);
        let z = dot(q, self.f);
        if z < 0.05 {
            return None;
        }
        let x = dot(q, self.r);
        let y = dot(q, self.u);
        Some((
            [self.cx + self.focal * x / z, self.cy - self.focal * y / z],
            z,
        ))
    }

    /// The ray through a screen pixel.
    pub fn ray(&self, px: [f32; 2]) -> V3 {
        let x = (px[0] - self.cx) / self.focal;
        let y = -(px[1] - self.cy) / self.focal;
        norm(add(add(self.f, mul(self.r, x)), mul(self.u, y)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_from_the_boat_meets_the_rock() {
        match cast([0.0, 0.8, 2.0], [0.0, 1.0, 0.0]) {
            Hit::Rock(p) => assert!(p[1] > 2.0 && p[1] < 4.6, "{p:?}"),
            h => panic!("{h:?}"),
        }
    }

    #[test]
    fn down_meets_the_water() {
        assert!(matches!(
            cast([0.0, 0.8, 2.0], norm([0.0, -1.0, 1.0])),
            Hit::Water(_)
        ));
    }

    #[test]
    fn along_the_stream_meets_the_far_end() {
        match cast([0.0, 0.8, 2.0], norm([0.0, 0.08, 1.0])) {
            Hit::Rock(p) | Hit::Water(p) => assert!(p[2] > 12.0 && p[2] < 34.0, "{p:?}"),
            Hit::Nothing => panic!("nothing"),
        }
    }

    #[test]
    fn projects_back_what_it_casts() {
        let c = Camera::new([0.0, 0.8, 1.0], 0.1, 0.4, 0.05, 1179.0, 2556.0);
        let px = [300.0, 700.0];
        let p = add(c.at, mul(c.ray(px), 3.0));
        let (q, _) = c.project(p).unwrap();
        assert!((q[0] - px[0]).abs() < 0.05 && (q[1] - px[1]).abs() < 0.05);
    }
}
