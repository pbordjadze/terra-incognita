//! Where the navigator stands and looks: up in the bow, eyes 3 m over the sea, facing the
//! way the phone faces. The pinhole from the sea and the ship to the stand's card, in its pixels.

use crate::geo::wrap;

/// The view across, degrees.
pub const FOV: f32 = 64.0;
/// The eye over the sea, m; where it stands on the ship (m forward of the mast): in the bow, by the stem.
pub const EYE: f32 = 3.0;
pub const STAND: f32 = 5.6;

pub struct Eye {
    pub size: [f32; 2],
    pub ppp: f32,
    /// The horizon's height on the card, px, and the focal length, px.
    pub hy: f32,
    pub f: f32,
    /// Where the eye faces and the ship heads, degrees.
    pub facing: f64,
    pub heading: f64,
    /// The ship's roll (radians) about the middle of the horizon.
    pub roll: f32,
}

impl Eye {
    pub fn new(size: [f32; 2], ppp: f32, facing: f64, heading: f64, bob: f32, roll: f32) -> Eye {
        let w = size[0].max(1.0);
        let f = 0.5 * w / (0.5 * FOV).to_radians().tan();
        Eye {
            size,
            ppp: ppp.max(0.5),
            hy: size[1] * 0.4 + bob,
            f,
            facing,
            heading,
            roll,
        }
    }

    fn turned(&self, p: [f32; 2]) -> [f32; 2] {
        let c = [self.size[0] * 0.5, self.hy];
        let (s, co) = self.roll.sin_cos();
        let d = [p[0] - c[0], p[1] - c[1]];
        [c[0] + d[0] * co - d[1] * s, c[1] + d[0] * s + d[1] * co]
    }

    /// Bearing relative to where the eye faces, degrees.
    pub fn rel(&self, bearing: f64) -> f32 {
        wrap(bearing - self.facing) as f32
    }

    /// Something far off at a bearing and an elevation (degrees), if it is in front.
    pub fn far(&self, bearing: f64, elev: f32) -> Option<[f32; 2]> {
        let rel = self.rel(bearing);
        if rel.abs() > 80.0 {
            return None;
        }
        let r = rel.to_radians();
        let x = self.size[0] * 0.5 + self.f * r.tan();
        let y = self.hy - self.f * elev.to_radians().tan() / r.cos();
        Some(self.turned([x, y]))
    }

    /// The camera's (forward, right, up) of a point east, north and up of the eye, m.
    pub fn cam(&self, east: f32, north: f32, up: f32) -> [f32; 3] {
        let (s, c) = (self.facing as f32).to_radians().sin_cos();
        [east * s + north * c, east * c - north * s, up]
    }

    /// A point of the ship (m forward of the mast, m to starboard, m over the sea) in the camera's terms.
    pub fn ship(&self, fwd: f32, star: f32, up: f32) -> [f32; 3] {
        let (s, c) = (self.heading as f32).to_radians().sin_cos();
        let dx = fwd - STAND;
        self.cam(dx * s + star * c, dx * c - star * s, up - EYE)
    }

    /// The card's point of a camera point (forward must be > 0).
    pub fn px(&self, q: [f32; 3]) -> [f32; 2] {
        let fw = q[0].max(1e-3);
        self.turned([
            self.size[0] * 0.5 + self.f * q[1] / fw,
            self.hy - self.f * q[2] / fw,
        ])
    }
}

/// A polygon of camera points clipped to forward ≥ `near` (Sutherland–Hodgman), into `out`.
pub fn clip_near(poly: &[[f32; 3]], near: f32, out: &mut Vec<[f32; 3]>) {
    out.clear();
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let (ia, ib) = (a[0] >= near, b[0] >= near);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let u = (near - a[0]) / (b[0] - a[0]);
            out.push([near, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u]);
        }
    }
}

/// A polygon clipped to a rectangle (x0, y0, x1, y1), into `out`.
pub fn clip_rect(poly: &[[f32; 2]], r: [f32; 4], out: &mut Vec<[f32; 2]>) {
    let mut a: Vec<[f32; 2]> = poly.to_vec();
    for edge in 0..4 {
        out.clear();
        let inside = |p: [f32; 2]| match edge {
            0 => p[0] >= r[0],
            1 => p[0] <= r[2],
            2 => p[1] >= r[1],
            _ => p[1] <= r[3],
        };
        let cross = |p: [f32; 2], q: [f32; 2]| {
            let u = match edge {
                0 => (r[0] - p[0]) / (q[0] - p[0]),
                1 => (r[2] - p[0]) / (q[0] - p[0]),
                2 => (r[1] - p[1]) / (q[1] - p[1]),
                _ => (r[3] - p[1]) / (q[1] - p[1]),
            };
            [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]
        };
        let n = a.len();
        for i in 0..n {
            let (p, q) = (a[i], a[(i + 1) % n]);
            let (ip, iq) = (inside(p), inside(q));
            if ip {
                out.push(p);
            }
            if ip != iq {
                out.push(cross(p, q));
            }
        }
        std::mem::swap(&mut a, out);
    }
    std::mem::swap(&mut a, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_ahead_is_the_middle_of_the_horizon() {
        let e = Eye::new([400.0, 800.0], 1.0, 270.0, 270.0, 0.0, 0.0);
        let p = e.far(270.0, 0.0).unwrap();
        assert!((p[0] - 200.0).abs() < 1e-3 && (p[1] - 320.0).abs() < 1e-3);
        let q = e.far(280.0, 0.0).unwrap();
        assert!(q[0] > 200.0, "a bearing to the right is to the right");
        // the bow is ahead and below the horizon
        let b = e.px(e.ship(8.0, 0.0, 1.6));
        assert!((b[0] - 200.0).abs() < 1e-2 && b[1] > 320.0);
    }

    #[test]
    fn a_square_clipped_to_half_keeps_half() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let mut out = Vec::new();
        clip_rect(&sq, [5.0, -1.0, 20.0, 20.0], &mut out);
        assert_eq!(out.len(), 4);
        assert!(out.iter().all(|p| p[0] >= 5.0 - 1e-4));
    }
}
