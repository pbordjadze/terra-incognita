//! Where the camera stands: at the edge of the open sand at Berenty, a metre and a half up, looking along
//! the strip between the gallery forest's trees in the late afternoon, the sun low on the left behind us,
//! the tamarinds' crowns against the sky above. The nearest crossing passes just in front of the camera.
//!
//! Everything here is drawn in the scene's natural colours; the plate (`plate.wgsl`) turns them into what a
//! blue-sensitive dry plate of 1887 saw.

use crate::troop::{LANES, N, SHADOW};

/// The camera's height (metres).
pub const EYE: f32 = 1.6;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    /// pixels a point
    pub k: f32,
    /// the lens: pixels a metre at one metre
    pub f: f32,
    /// the horizon's height on the screen and the centre's x
    pub hor: f32,
    pub cx: f32,
}

impl View {
    pub fn new(w: f32, h: f32, k: f32) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        View {
            w,
            h,
            k: k.max(0.25),
            f: 1.12 * w.min(h * 0.62),
            hor: h * 0.30,
            cx: w * 0.5,
        }
    }

    pub fn project(&self, p: [f32; 3]) -> [f32; 2] {
        let z = p[2].max(0.3);
        [
            self.cx + self.f * p[0] / z,
            self.hor + self.f * (EYE - p[1]) / z,
        ]
    }

    /// Pixels a metre at depth `z`.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.3)
    }

    /// The ground under a screen point (x, z), when it is below the horizon and near enough.
    pub fn ground(&self, px: [f32; 2]) -> Option<[f32; 2]> {
        let dy = px[1] - self.hor;
        if dy < self.f * EYE / 40.0 {
            return None;
        }
        let z = self.f * EYE / dy;
        Some([(px[0] - self.cx) * z / self.f, z])
    }

    /// The lane whose line a screen point is nearest (by its ground, or by height on the screen).
    pub fn lane_near(&self, px: [f32; 2]) -> usize {
        let z = self.ground(px).map(|g| g[1]).unwrap_or(LANES[N - 1]);
        let mut best = 0;
        for (i, l) in LANES.iter().enumerate() {
            if (l - z).abs() < (LANES[best] - z).abs() {
                best = i;
            }
        }
        best
    }

    /// A shadow's place on the ground for a point at height.
    pub fn shadow(&self, p: [f32; 3]) -> [f32; 2] {
        self.project([p[0] + SHADOW[0] * p[1], 0.0, p[2] + SHADOW[1] * p[1]])
    }
}

/// The scene's natural colours (straight RGB).
pub mod ink {
    pub const BARK: [f32; 4] = [0.24, 0.21, 0.19, 1.0];
    pub const BARK_LIT: [f32; 4] = [0.37, 0.34, 0.32, 1.0];
    pub const BARK_DARK: [f32; 4] = [0.10, 0.09, 0.08, 1.0];
    pub const LEAF: [f32; 4] = [0.13, 0.20, 0.09, 1.0];
    pub const LEAF_LIT: [f32; 4] = [0.33, 0.45, 0.20, 1.0];
    pub const SHADE: [f32; 4] = [0.20, 0.11, 0.08, 0.58];
    pub const LEAF_DEEP: [f32; 4] = [0.07, 0.10, 0.05, 1.0];
    pub const LIMB: [f32; 4] = [0.13, 0.12, 0.11, 1.0];
}
