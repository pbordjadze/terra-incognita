//! Where the beach is on the glass: a camera at a crouching watcher's eye at the top of the swash on Cabrillo
//! Beach, looking out to sea (south-east, past the breakwater to Angels Gate), pitched down so the swash fills
//! the lower half. The beach is a plane falling seaward at `SLOPE`; beyond the still-water line the sea is
//! flat. Metres on the beach: `x` along the shore (right +), `d` straight out to sea from the camera's foot,
//! `up` the distance up the beach from the still-water line (`d = SEA_D - up`).

/// The eye above the sand at the camera's foot, metres.
pub const EYE: f32 = 1.0;
/// The beach's fall seaward (a steep, coarse-sand grunion beach).
pub const SLOPE: f32 = 0.07;
/// The still-water line's distance out from the camera's foot, metres.
pub const SEA_D: f32 = 6.2;
/// Horizontal field of view, degrees, across the screen's width.
const FOV: f32 = 36.0;
/// The camera looks down by this much, degrees, so the horizon sits high.
const PITCH: f32 = 18.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// screen points
    pub w: f32,
    pub h: f32,
    /// focal length, points a unit of tangent
    pub f: f32,
    pub sin_p: f32,
    pub cos_p: f32,
}

impl View {
    pub fn new(size_pt: [f64; 2]) -> View {
        let w = size_pt[0].max(1.0) as f32;
        let h = size_pt[1].max(1.0) as f32;
        // the narrower of the two: a tall phone keeps its width's view, a wide screen its height's
        let f = (w * 0.5 / (FOV.to_radians() * 0.5).tan()).min(h * 0.8);
        let p = PITCH.to_radians();
        View {
            w,
            h,
            f,
            sin_p: p.sin(),
            cos_p: p.cos(),
        }
    }

    /// The sand's height at `d` (the sea's flat surface beyond the still-water line), metres from the
    /// camera's foot.
    pub fn ground_z(d: f32) -> f32 {
        -SLOPE * d.min(SEA_D)
    }

    /// A point on the beach (`x`, `d`) lifted `lift` metres, to the screen, points; None behind the eye.
    pub fn project(&self, x: f32, d: f32, lift: f32) -> Option<[f32; 2]> {
        let down = EYE - (View::ground_z(d) + lift);
        let cz = d * self.cos_p + down * self.sin_p;
        if cz < 0.05 {
            return None;
        }
        let cy = down * self.cos_p - d * self.sin_p;
        Some([
            self.w * 0.5 + self.f * x / cz,
            self.h * 0.5 + self.f * cy / cz,
        ])
    }

    /// As `project` from `up` (metres up the beach from the still-water line).
    pub fn beach(&self, x: f32, up: f32, lift: f32) -> Option<[f32; 2]> {
        self.project(x, SEA_D - up, lift)
    }

    /// Points a metre at a place on the beach (a fish's size there).
    pub fn scale_at(&self, d: f32) -> f32 {
        let down = EYE - View::ground_z(d);
        let cz = d * self.cos_p + down * self.sin_p;
        self.f / cz.max(0.05)
    }

    /// The beach point under a screen point (`x`, `up`), or None above the sand.
    pub fn unproject(&self, p: [f64; 2]) -> Option<(f32, f32)> {
        let sx = (p[0] as f32 - self.w * 0.5) / self.f;
        let sy = (p[1] as f32 - self.h * 0.5) / self.f;
        let dn = sy * self.cos_p + self.sin_p;
        let fw = self.cos_p - sy * self.sin_p;
        let k = dn - SLOPE * fw;
        if k <= 1e-4 || fw <= 0.0 {
            return None;
        }
        let t = EYE / k;
        let d = t * fw;
        Some((t * sx, SEA_D - d))
    }

    /// The horizon's height on the screen, points.
    pub fn horizon(&self) -> f32 {
        self.h * 0.5 - self.f * self.sin_p / self.cos_p
    }

    /// Half the beach's width in view at `d`, metres.
    pub fn half_width(&self, d: f32) -> f32 {
        self.w * 0.5 / self.scale_at(d)
    }

    /// The view's numbers for the scene's shader: focal length, pitch's sine and cosine, horizon (points).
    pub fn uniform(&self) -> [f32; 4] {
        [self.f, self.sin_p, self.cos_p, self.horizon()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beach_point_comes_back_from_the_glass() {
        let v = View::new([390.0, 844.0]);
        for (x, up) in [(0.3, 5.0), (-1.0, 2.0), (0.0, 6.2)] {
            let p = v.beach(x, up, 0.0).unwrap();
            let (x2, up2) = v.unproject([p[0] as f64, p[1] as f64]).unwrap();
            assert!(
                (x - x2).abs() < 1e-3 && (up - up2).abs() < 1e-3,
                "{x} {up} {x2} {up2}"
            );
        }
        let hz = v.horizon();
        assert!(hz > 844.0 * 0.2 && hz < 844.0 * 0.4, "horizon at {hz}");
        // the swash's top reaches the lower half
        let near = v.beach(0.0, 6.2, 0.0).unwrap();
        assert!(near[1] > 844.0 * 0.6, "{near:?}");
    }
}
