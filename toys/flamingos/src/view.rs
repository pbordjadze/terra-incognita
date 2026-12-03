//! Where the lake lies on the screen: a person standing on the sinter mound at Loburu, eyes 3.2 m over
//! the water's edge, looking east across Lake Bogoria toward the Siracho escarpment, tipped a little down.
//! The lake is a plane (metres: `x` to the right, `z` away from the eye, `y` up); a pinhole projects it.

/// The eye's height over the water (m) and how far it is tipped down (radians).
pub const EYE: f32 = 3.2;
const PITCH: f32 = 0.47;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// the focal length (px), the centre (px)
    pub f: f32,
    pub c: [f32; 2],
    sp: f32,
    cp: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        View {
            w,
            h,
            ppp: ppp.max(0.5),
            f: w.min(h * 0.62).max(1.0),
            c: [w * 0.5, h * 0.5],
            sp: PITCH.sin(),
            cp: PITCH.cos(),
        }
    }

    /// The eye's depth of a world point (m along the view) and its height in the eye's frame.
    fn eye(&self, p: [f32; 3]) -> (f32, f32) {
        let dy = p[1] - EYE;
        (
            -dy * self.sp + p[2] * self.cp,
            dy * self.cp + p[2] * self.sp,
        )
    }

    /// A world point on the screen (px), or None behind the eye.
    pub fn px(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        let (zc, yc) = self.eye(p);
        if zc < 0.05 {
            return None;
        }
        Some([self.c[0] + self.f * p[0] / zc, self.c[1] - self.f * yc / zc])
    }

    /// Pixels a metre at a world point (for a figure's size).
    pub fn scale(&self, p: [f32; 3]) -> f32 {
        let (zc, _) = self.eye(p);
        self.f / zc.max(0.05)
    }

    /// The screen row of the horizon (px).
    pub fn horizon(&self) -> f32 {
        self.c[1] - self.f * self.sp / self.cp
    }

    /// Where a screen point (px) meets the water, clamped to `far` metres; None far above the horizon.
    pub fn ground(&self, s: [f32; 2], far: f32) -> Option<[f32; 2]> {
        let rx = (s[0] - self.c[0]) / self.f;
        let ry = -(s[1] - self.c[1]) / self.f;
        // the ray: forward (0, -sp, cp) + rx right + ry up (0, cp, sp)
        let d = [rx, -self.sp + ry * self.cp, self.cp + ry * self.sp];
        if !d.iter().all(|v| v.is_finite()) {
            return None;
        }
        let t = if d[1] < -1e-4 {
            EYE / -d[1]
        } else {
            f32::INFINITY
        };
        let flat = (d[0] * d[0] + d[2] * d[2]).sqrt().max(1e-6);
        let t = t.min(far / flat);
        if d[2] <= 0.0 {
            return None;
        }
        Some([d[0] * t, d[2] * t])
    }

    /// The half width of the view (m) at a distance `z` on the water.
    pub fn half_width(&self, z: f32) -> f32 {
        let (zc, _) = self.eye([0.0, 0.0, z]);
        zc * self.c[0] / self.f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_inverts_px() {
        let v = View::new(1179.0, 2556.0, 3.0);
        for &(x, z) in &[(0.0, 5.0), (-1.2, 3.0), (2.0, 9.0)] {
            let s = v.px([x, 0.0, z]).unwrap();
            let g = v.ground(s, 100.0).unwrap();
            assert!((g[0] - x).abs() < 1e-3 && (g[1] - z).abs() < 1e-3, "{g:?}");
        }
        assert!(
            v.horizon() > 500.0 && v.horizon() < 900.0,
            "{}",
            v.horizon()
        );
    }
}
