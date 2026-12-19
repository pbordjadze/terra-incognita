//! Where the camera stands: on the hillside above Hoedong's shore, looking down the road to Modo, 2.8 km off.
//! The same pinhole is in `cameras.wgsl` (its `ray`): a point of the world (x across, y out along the road,
//! z up, in metres) to a share of the picture (0..1 across, 0..1 down), and back.

/// The eye (m) and its turn and tilt (rad), and its focal length in picture heights.
pub const EYE: [f64; 3] = [0.0, -120.0, 95.0];
pub const PITCH: f64 = 0.218;
pub const FOCAL: f64 = 0.9;

/// The camera's three axes.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub right: [f64; 3],
    pub fwd: [f64; 3],
    pub up: [f64; 3],
    /// the picture's width over its height
    pub aspect: f64,
}

/// The turn that looks at Modo's end of the road.
pub fn yaw() -> f64 {
    let end = crate::tide::LENGTH;
    (crate::tide::centre(end) - EYE[0]).atan2(end - EYE[1])
}

impl View {
    pub fn new(aspect: f64) -> View {
        let (sy, cy) = yaw().sin_cos();
        let (sp, cp) = PITCH.sin_cos();
        let right = [cy, -sy, 0.0];
        let fwd = [sy * cp, cy * cp, -sp];
        // up = right x fwd
        let up = [
            right[1] * fwd[2] - right[2] * fwd[1],
            right[2] * fwd[0] - right[0] * fwd[2],
            right[0] * fwd[1] - right[1] * fwd[0],
        ];
        View {
            right,
            fwd,
            up,
            aspect: if aspect.is_finite() {
                aspect.clamp(0.2, 5.0)
            } else {
                0.46
            },
        }
    }

    /// A world point as a share of the picture (u across, v down) and its distance along the view, or None
    /// behind the eye.
    pub fn project(&self, p: [f64; 3]) -> Option<([f64; 2], f64)> {
        let d = [p[0] - EYE[0], p[1] - EYE[1], p[2] - EYE[2]];
        let z = dot(d, self.fwd);
        if z < 1.0 {
            return None;
        }
        let x = dot(d, self.right) / z;
        let y = dot(d, self.up) / z;
        Some(([0.5 + FOCAL * x / self.aspect, 0.5 - FOCAL * y], z))
    }

    /// The ray through a share of the picture.
    pub fn ray(&self, uv: [f64; 2]) -> [f64; 3] {
        let x = (uv[0] - 0.5) * self.aspect / FOCAL;
        let y = (0.5 - uv[1]) / FOCAL;
        let mut r = [0.0; 3];
        for i in 0..3 {
            r[i] = self.fwd[i] + x * self.right[i] + y * self.up[i];
        }
        r
    }

    /// Where a share of the picture meets the sea's level `z` (m), or None above the horizon.
    pub fn ground(&self, uv: [f64; 2], z: f64) -> Option<[f64; 2]> {
        let r = self.ray(uv);
        if r[2] > -1e-4 {
            return None;
        }
        let t = (z - EYE[2]) / r[2];
        Some([EYE[0] + r[0] * t, EYE[1] + r[1] * t])
    }

    /// How far down the picture the horizon is.
    pub fn horizon(&self) -> f64 {
        0.5 - FOCAL * PITCH.tan()
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_road_runs_from_the_foot_of_the_picture_to_the_horizon() {
        let v = View::new(1179.0 / 2556.0);
        let (near, _) = v.project([crate::tide::centre(0.0), 0.0, 1.0]).unwrap();
        let (far, _) = v
            .project([crate::tide::centre(2800.0), 2800.0, 0.0])
            .unwrap();
        assert!(near[1] > 0.6 && near[1] < 1.0, "{near:?}");
        assert!((far[0] - 0.5).abs() < 0.01 && far[1] > v.horizon() && far[1] < 0.36);
        let g = v.ground(near, 1.0).unwrap();
        assert!(g[1].abs() < 1.0 && (g[0] - crate::tide::centre(0.0)).abs() < 1.0);
    }
}
