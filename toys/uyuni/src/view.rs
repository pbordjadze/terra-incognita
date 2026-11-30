//! The walker's eye: where they stand on the flat, which way they face, and how a point of the screen becomes
//! a ray (the same arithmetic as `ray` in frame.wgsl).

/// The eye's height over the salt (metres).
pub const EYE_M: f32 = 1.6;
/// Looking a little down, so the mirror fills the lower part of the screen (radians).
pub const PITCH: f32 = -0.16;
/// The tangent of half the vertical field of view (40 degrees).
pub const TAN_HALF: f32 = 0.839;

#[derive(Clone, Copy)]
pub struct View {
    pub at: [f32; 2],
    pub yaw: f32,
    /// the screen's width over its height
    pub aspect: f32,
}

impl View {
    pub fn forward(&self) -> [f32; 2] {
        [self.yaw.sin(), self.yaw.cos()]
    }
    pub fn right(&self) -> [f32; 2] {
        [self.yaw.cos(), -self.yaw.sin()]
    }

    /// The ray through a point of the screen given as 0..1 across and down.
    pub fn ray(&self, s: [f32; 2]) -> [f32; 3] {
        let ndc = [s[0] * 2.0 - 1.0, 1.0 - s[1] * 2.0];
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), PITCH.sin(), PITCH.cos());
        let f = [sy * cp, sp, cy * cp];
        let r = [cy, 0.0, -sy];
        // up = f × r
        let up = [
            f[1] * r[2] - f[2] * r[1],
            f[2] * r[0] - f[0] * r[2],
            f[0] * r[1] - f[1] * r[0],
        ];
        let (x, y) = (ndc[0] * TAN_HALF * self.aspect, ndc[1] * TAN_HALF);
        let d = [
            f[0] + r[0] * x + up[0] * y,
            f[1] + r[1] * x + up[1] * y,
            f[2] + r[2] * x + up[2] * y,
        ];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
        [d[0] / l, d[1] / l, d[2] / l]
    }

    /// Where on the flat a point of the screen is: the ground the ray meets, or, for a point of the sky, the
    /// place on the mirror where that piece of sky is reflected. None at the horizon itself or past `far`.
    pub fn ground(&self, s: [f32; 2], far: f32) -> Option<[f32; 2]> {
        let d = self.ray(s);
        let down = d[1].abs();
        if down < 1e-3 {
            return None;
        }
        let t = EYE_M / down;
        if t > far {
            return None;
        }
        Some([self.at[0] + d[0] * t, self.at[1] + d[2] * t])
    }

    /// Where a place on the flat is on the screen (0..1 across and down), if in front.
    pub fn screen(&self, p: [f32; 2]) -> Option<[f32; 2]> {
        let (f, r) = (self.forward(), self.right());
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let z = d[0] * f[0] + d[1] * f[1];
        let x = d[0] * r[0] + d[1] * r[1];
        if z < 0.05 {
            return None;
        }
        // in the camera's frame before its pitch: forward z, right x, down EYE_M
        let (sp, cp) = (PITCH.sin(), PITCH.cos());
        let (cy, cz) = (-EYE_M, z);
        let zz = cz * cp + cy * sp;
        let yy = -cz * sp + cy * cp;
        if zz < 0.05 {
            return None;
        }
        Some([
            0.5 + x / zz / (TAN_HALF * self.aspect) * 0.5,
            0.5 - yy / zz / TAN_HALF * 0.5,
        ])
    }

    /// How far down the screen (0..1) the horizon is.
    pub fn horizon(&self) -> f32 {
        0.5 - (-PITCH).tan() / TAN_HALF * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_and_ground_agree() {
        let v = View {
            at: [3.0, -2.0],
            yaw: 0.7,
            aspect: 0.46,
        };
        let s = [0.3, 0.8];
        let g = v.ground(s, 100.0).unwrap();
        let back = v.screen(g).unwrap();
        assert!(
            (back[0] - s[0]).abs() < 1e-3 && (back[1] - s[1]).abs() < 1e-3,
            "{back:?}"
        );
    }
}
