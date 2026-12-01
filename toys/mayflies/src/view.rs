//! The eye: low on the river's left bank, a metre over the water, looking across it. World metres: x along
//! the river (to the right is upstream), y up from the water, z away across it. The far bank is
//! `FAR_BANK` away.

use crate::evening::HEADING_DEG;

/// The eye's height over the water (m).
pub const EYE: f64 = 1.0;
/// How far the far bank is (m): the river's width there, as drawn.
pub const FAR_BANK: f64 = 160.0;
/// Nearest anything is drawn (m).
pub const NEAR: f64 = 0.22;

#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The screen in points.
    pub size: [f64; 2],
    /// Points a unit of x/z at unit distance.
    pub f: f64,
    pub cx: f64,
    /// The horizon's height on the screen (points from the top).
    pub cy: f64,
}

impl View {
    pub fn new(size: [f64; 2]) -> View {
        let w = size[0].max(1.0);
        let h = size[1].max(1.0);
        // a portrait phone shows about 61 degrees across; a wide screen keeps the same height of river
        let f = (w * 0.84).min(h * 0.4);
        View {
            size: [w, h],
            f,
            cx: w * 0.5,
            cy: h * 0.56,
        }
    }

    /// A world point on the screen (points), and its distance; None behind the eye.
    pub fn project(&self, p: [f64; 3]) -> Option<([f64; 2], f64)> {
        let z = p[2];
        if z.is_nan() || z <= NEAR || !z.is_finite() {
            return None;
        }
        let s = self.f / z;
        Some(([self.cx + p[0] * s, self.cy - (p[1] - EYE) * s], z))
    }

    /// Points a metre at this distance.
    pub fn scale(&self, z: f64) -> f64 {
        self.f / z.max(NEAR)
    }

    /// Where a point on the screen meets the water (x, z), or None above the horizon.
    pub fn water_at(&self, pt: [f64; 2]) -> Option<(f64, f64)> {
        let dy = pt[1] - self.cy;
        if dy < 0.5 {
            return None;
        }
        let z = (EYE * self.f / dy).min(FAR_BANK * 0.9);
        Some(((pt[0] - self.cx) * z / self.f, z))
    }

    /// A screen point at a given distance (x, y in the world at that z).
    pub fn at_depth(&self, pt: [f64; 2], z: f64) -> [f64; 3] {
        [
            (pt[0] - self.cx) * z / self.f,
            EYE - (pt[1] - self.cy) * z / self.f,
            z,
        ]
    }

    /// The sun's place on the screen from its elevation and azimuth (degrees).
    pub fn sky(&self, elev: f64, az: f64) -> [f64; 2] {
        let da = (az - HEADING_DEG).to_radians();
        [
            self.cx + self.f * da.tan(),
            self.cy - self.f * elev.to_radians().tan(),
        ]
    }

    pub fn on_screen(&self, p: [f64; 2], margin: f64) -> bool {
        p[0] > -margin
            && p[0] < self.size[0] + margin
            && p[1] > -margin
            && p[1] < self.size[1] + margin
    }
}
