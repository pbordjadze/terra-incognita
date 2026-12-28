//! Where things are on the glass: the camera stands on the Kheta's south bank, a little above the water,
//! looking north across the river to the far slope the herd comes down. Ground is in metres: `x` east
//! (downstream, to the right), `z` north (away from the camera), `e` up from the water.
//!
//! Drawn as the 1928 film drew its distances: true perspective for where a thing is, but a figure larger
//! than true the farther off it is (`exag`), so a reindeer on the far slope is still a reindeer and not a
//! speck.

/// The camera's height above the water (m).
pub const CAM_H: f32 = 12.0;
/// The ground at the bottom of the glass (m north of the camera).
pub const Z_BOTTOM: f32 = 16.0;
/// The water's near edge and far edge (m north).
pub const NEAR_EDGE: f32 = 28.0;
pub const FAR_EDGE: f32 = 120.0;
/// The ridge the herd comes over, and its height (m).
pub const RIDGE: f32 = 190.0;
pub const RIDGE_E: f32 = 18.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// the focal length (px) and the horizon's height on the glass (px from the top)
    pub f: f32,
    pub yh: f32,
}

/// The ground's height at `z` (m): the near bank rising toward the camera, the water, the far slope.
pub fn elevation(z: f32) -> f32 {
    if z < NEAR_EDGE {
        (NEAR_EDGE - z) * 0.15
    } else if z <= FAR_EDGE {
        0.0
    } else {
        let s = ((z - FAR_EDGE) / (RIDGE - FAR_EDGE)).clamp(0.0, 1.0);
        let s = s * s * (3.0 - 2.0 * s);
        RIDGE_E * s + (z - RIDGE).max(0.0) * 0.02
    }
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        // a wide glass (an iPad on its side) puts the horizon a little lower, so the sky stays a band
        let yh = h * if w > h { 0.34 } else { 0.30 };
        let f = (h - yh) * Z_BOTTOM / (CAM_H - elevation(Z_BOTTOM));
        View {
            w,
            h,
            ppp: ppp.max(0.1),
            f,
            yh,
        }
    }

    /// The glass's point (px) of a ground point at height `e`.
    pub fn px(&self, x: f32, z: f32, e: f32) -> [f32; 2] {
        let z = z.max(1.0);
        [
            self.w * 0.5 + self.f * x / z,
            self.yh + self.f * (CAM_H - e) / z,
        ]
    }

    /// A figure's pixels a metre at `z`: true perspective, enlarged with distance as the film drew it.
    pub fn scale(&self, z: f32) -> f32 {
        let z = z.max(1.0);
        self.f / z * exag(z) * (self.w / self.h).clamp(0.4, 0.62) / 0.46
    }

    /// A figure's pixels a metre: `scale`, one smooth function of depth from the ridge to the glass's
    /// foot, so a reindeer swimming in, climbing out and trotting past grows without a step.
    pub fn figure(&self, z: f32) -> f32 {
        self.scale(z)
    }

    /// The half width of the view at `z` (m).
    pub fn half_width(&self, z: f32) -> f32 {
        z.max(1.0) * self.w * 0.5 / self.f
    }

    /// The ground under a point of the glass (px): its `(x, z)`, the far slope's height allowed for.
    pub fn ground(&self, p: [f32; 2]) -> (f32, f32) {
        // the glass's height of the ground falls steadily with distance, the slope's rise and all, so
        // halving finds it (a fixed point of the height swings on the steep slope and never settles)
        let y = |z: f32| self.yh + self.f * (CAM_H - elevation(z)) / z;
        let (mut lo, mut hi) = (Z_BOTTOM, RIDGE);
        let py = if p[1].is_finite() { p[1] } else { 0.0 };
        for _ in 0..32 {
            let mid = 0.5 * (lo + hi);
            if y(mid) > py {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let z = 0.5 * (lo + hi);
        let x = (p[0] - self.w * 0.5) * z / self.f;
        (if x.is_finite() { x } else { 0.0 }, z)
    }
}

/// How much larger than true a figure at `z` is drawn.
pub fn exag(z: f32) -> f32 {
    (z / 30.0).max(1.0).powf(0.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_is_where_it_is_drawn() {
        let v = View::new(1179.0, 2556.0, 3.0);
        for &(x, z) in &[(0.0, 40.0), (12.0, 100.0), (-30.0, 160.0)] {
            let p = v.px(x, z, elevation(z));
            let (gx, gz) = v.ground(p);
            assert!((gz - z).abs() < 2.0, "{z} came back {gz}");
            assert!((gx - x).abs() < 1.0, "{x} came back {gx}");
        }
        let bottom = v.px(0.0, Z_BOTTOM, elevation(Z_BOTTOM));
        assert!((bottom[1] - 2556.0).abs() < 1.0);
    }
}
