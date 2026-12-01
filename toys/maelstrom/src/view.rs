//! Where the eye is: on the Saltstraumen Bridge, 41 m over the sea (its greatest clearance), standing
//! right above the jet's near edge and looking down the strait the way the water goes. The world is in
//! metres: `x` across the strait (0 its middle, the jet between ±`jet::half_width`), `y` down the stream
//! from the narrows under the bridge, `z` up from the sea.

/// The bridge's clearance over the sea, metres (Wikipedia, Saltstraumen Bridge).
pub const EYE_HEIGHT: f64 = 41.0;
/// Where on the bridge we stand: over the jet's near (left) edge, a little inside it.
pub const EYE_X: f64 = -62.0;
/// The bridge is just up the stream of where the jet leaves the narrows.
pub const EYE_Y: f64 = -12.0;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// the screen, points
    pub size: [f64; 2],
    /// focal length, points
    pub f: f64,
    /// how far the eye looks down (radians)
    pub pitch: f64,
    cp: f64,
    sp: f64,
}

impl Camera {
    /// A camera for a screen of `size` points: a tall phone sees about 41° above and below the middle
    /// and the horizon lies a tenth of the way down; a wide screen sees no more than 40° to either side.
    pub fn new(size: [f64; 2]) -> Camera {
        let w = size[0].max(1.0);
        let h = size[1].max(1.0);
        let f = (h / (2.0 * 41f64.to_radians().tan())).max(w / (2.0 * 40f64.to_radians().tan()));
        let pitch = ((h * 0.4) / f).atan();
        Camera {
            size: [w, h],
            f,
            pitch,
            cp: pitch.cos(),
            sp: pitch.sin(),
        }
    }

    /// The horizon's height on screen (points from the top).
    pub fn horizon(&self) -> f64 {
        self.size[1] * 0.5 - self.f * self.sp / self.cp
    }

    /// A point of the world (m) on screen (points), and how many points a metre is there; None behind
    /// the eye.
    pub fn project(&self, p: [f64; 3]) -> Option<([f64; 2], f64)> {
        let rx = p[0] - EYE_X;
        let ry = p[1] - EYE_Y;
        let rz = p[2] - EYE_HEIGHT;
        let d = ry * self.cp - rz * self.sp;
        if d < 0.5 {
            return None;
        }
        let up = ry * self.sp + rz * self.cp;
        let k = self.f / d;
        Some((
            [self.size[0] * 0.5 + rx * k, self.size[1] * 0.5 - up * k],
            k,
        ))
    }

    /// A point on the sea (z = 0) on screen.
    pub fn sea(&self, x: f64, y: f64) -> Option<([f64; 2], f64)> {
        self.project([x, y, 0.0])
    }

    /// Where on the sea a point of the screen looks (m), if it looks down at it at all (not at the sky)
    /// and no farther than `far` metres.
    pub fn unproject(&self, s: [f64; 2], far: f64) -> Option<[f64; 2]> {
        let fx = (s[0] - self.size[0] * 0.5) / self.f;
        let fy = (self.size[1] * 0.5 - s[1]) / self.f;
        // the ray: forward (0, cp, -sp) + fy up (0, sp, cp) + fx right
        let dy = self.cp + fy * self.sp;
        let dz = -self.sp + fy * self.cp;
        if dz > -1e-4 {
            return None;
        }
        let t = EYE_HEIGHT / -dz;
        let y = EYE_Y + t * dy;
        let x = EYE_X + t * fx;
        (y - EYE_Y <= far && x.is_finite() && y.is_finite()).then_some([x, y])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_goes_to_the_screen_and_back() {
        let c = Camera::new([393.0, 852.0]);
        for (x, y) in [(-62.0, 20.0), (0.0, 80.0), (-120.0, 300.0)] {
            let (s, k) = c.sea(x, y).unwrap();
            assert!(k > 0.0);
            let back = c.unproject(s, 1e5).unwrap();
            assert!(
                (back[0] - x).abs() < 1e-6 && (back[1] - y).abs() < 1e-6,
                "{back:?}"
            );
        }
        // the horizon a tenth of the way down a tall screen
        assert!((c.horizon() - 85.2).abs() < 1.0, "{}", c.horizon());
        assert!(c.unproject([200.0, 40.0], 1e5).is_none());
    }
}
