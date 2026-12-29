//! The camera: low behind the reader's kite, looking along the fire toward the haze, as a painter on a
//! glass under a camera would lay a landscape: the ground in perspective down to the horizon, the sky
//! above it. Points in pixels from the top left; the world in metres (`x` across, `y` up, `z` forward).

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
    pub horizon: f64,
    /// focal length (px)
    pub f: f64,
    /// the camera's height (m), how far behind the kite it is (m), and where it is forward (m)
    pub up: f64,
    pub back: f64,
    pub z: f64,
}

/// How high the camera is, and how far behind the kite.
const UP: f64 = 7.5;
const BACK: f64 = 15.0;

impl View {
    /// The view for a screen of `w`×`h` px, the kite at `kite_z`.
    pub fn new(w: f64, h: f64, kite_z: f64) -> View {
        let (w, h) = (w.max(1.0), h.max(1.0));
        let tall = h >= w;
        let horizon = h * if tall { 0.25 } else { 0.3 };
        // the ground under the kite sits at about three quarters down: the bottom quarter is the thumb's
        let ground = h * 0.76;
        let f = (ground - horizon) * BACK / UP;
        View {
            w,
            h,
            horizon,
            f,
            up: UP,
            back: BACK,
            z: kite_z - BACK,
        }
    }

    /// A world point on the screen, if it is in front of the camera.
    pub fn project(&self, x: f64, y: f64, z: f64) -> Option<[f64; 2]> {
        let d = z - self.z;
        if d < 0.6 {
            return None;
        }
        Some([
            self.w * 0.5 + self.f * x / d,
            self.horizon + self.f * (self.up - y) / d,
        ])
    }

    /// Pixels a metre at the depth of `z`.
    pub fn scale(&self, z: f64) -> f64 {
        self.f / (z - self.z).max(0.6)
    }

    /// Across (m) at the kite's depth, for a point `px` across the screen.
    pub fn across(&self, px: f64) -> f64 {
        (px - self.w * 0.5) * self.back / self.f
    }

    /// How far either side the kite may fly: most of the screen's width at its depth.
    pub fn half_width(&self) -> f64 {
        (self.w * 0.5 * self.back / self.f * 0.86).clamp(3.0, 14.0)
    }

    /// The ground's depth (m from the camera) at screen row `py`, if it is below the horizon.
    pub fn depth_at(&self, py: f64) -> Option<f64> {
        let below = py - self.horizon;
        (below > 0.5).then(|| self.f * self.up / below)
    }
}
