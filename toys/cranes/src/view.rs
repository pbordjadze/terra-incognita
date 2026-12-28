//! Where the river is on the screen: the view from a blind on the south bank, a little above the water,
//! looking north across the channels. A point `x` across, `y` up and `z` out (m) is drawn at
//! `(w/2 + f x / z, horizon + f (eye - y) / z)`.

use crate::roost::ME_AT;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    /// pixels a metre at a metre away
    pub f: f32,
    pub horizon: f32,
    /// the eye's height over the water (m)
    pub eye: f32,
    pub ppp: f32,
}

impl View {
    pub fn new(size: [u32; 2], ppp: f64) -> View {
        let (w, h) = (size[0].max(1) as f32, size[1].max(1) as f32);
        let horizon = 0.34 * h;
        let f = (1.47 * w).min(0.68 * h);
        // the reader's crane stands with its feet at four fifths of the way down
        let eye = (0.8 * h - horizon) * ME_AT[1] / f;
        View {
            w,
            h,
            f,
            horizon,
            eye,
            ppp: ppp.max(1.0) as f32,
        }
    }

    /// A point of the world on the screen (px).
    pub fn at(&self, x: f32, y: f32, z: f32) -> [f32; 2] {
        let z = z.max(0.05);
        [
            self.w * 0.5 + self.f * x / z,
            self.horizon + self.f * (self.eye - y) / z,
        ]
    }

    /// Pixels a metre at depth `z`.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / z.max(0.05)
    }

    /// The depth of the water at screen height `y` (px), below the horizon.
    pub fn depth_at(&self, y: f32) -> f32 {
        self.f * self.eye / (y - self.horizon).max(0.5)
    }

    /// The point in points (for plans and the demo).
    pub fn pt(&self, p: [f32; 2]) -> [f64; 2] {
        [(p[0] / self.ppp) as f64, (p[1] / self.ppp) as f64]
    }
}
