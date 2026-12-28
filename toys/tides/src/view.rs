//! Where the bay lies on the glass: seen from high over Genêts looking south-west to the Mount, as a painter
//! lays it out rather than as a lens would: the rows draw together toward the far shore (`P`), the near sand
//! no wider than the middle distance needs, the Mount standing up into the sky. The same numbers are in
//! `sands.wgsl`.

/// The far shore's row (share of the height), the near and far edges of the bay painted (km), how the rows
/// draw together, the width of a kilometre (share of the height) near and how it shrinks with distance, and
/// the view's centre line (km west).
pub const YH: f32 = 0.2;
pub const VN: f32 = 0.3;
pub const VF: f32 = 8.0;
pub const P: f32 = 1.3;
pub const SX: f32 = 0.16;
pub const SXV: f32 = 0.22;
pub const UC: f32 = 0.55;
/// Where the moon hangs (shares of the width and height) and its radius (of the height).
pub const MOON: [f32; 2] = [0.2, 0.085];
pub const MOON_R: f32 = 0.024;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
}

impl View {
    pub fn new(w: u32, h: u32, ppp: f64) -> View {
        View {
            w: w.max(1) as f32,
            h: h.max(1) as f32,
            ppp: (ppp as f32).max(0.5),
        }
    }

    /// Pixels a kilometre across, this far out.
    pub fn across(&self, v: f32) -> f32 {
        self.h * SX / (1.0 + SXV * v.max(-0.5))
    }

    /// The pixel a point of the bay is painted at, and its pixels a kilometre there.
    pub fn px(&self, p: [f32; 2]) -> ([f32; 2], f32) {
        let g = ((VF - p[1]) / (VF - VN)).max(0.0).powf(P);
        let y = self.h * (YH + (1.0 - YH) * g);
        let k = self.across(p[1]);
        ([self.w * 0.5 + (p[0] - UC) * k, y], k)
    }

    /// The point of the bay under a pixel (the far shore for anything at or above it).
    pub fn bay(&self, px: [f32; 2]) -> [f32; 2] {
        let y = ((px[1] / self.h - YH) / (1.0 - YH)).max(0.0);
        let v = (VF - y.powf(1.0 / P) * (VF - VN)).min(crate::bay::V1 - 0.3);
        let u = (px[0] - self.w * 0.5) / self.across(v) + UC;
        [u, v]
    }

    /// A walker's height in pixels where a kilometre is `k` pixels across (drawn larger than life, so a
    /// party reads across the bay).
    pub fn figure(&self, k: f32) -> f32 {
        k * 0.19
    }

    pub fn moon(&self) -> ([f32; 2], f32) {
        ([self.w * MOON[0], self.h * MOON[1]], self.h * MOON_R)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back() {
        let v = View::new(1179, 2556, 3.0);
        for p in [[0.0f32, 0.5], [1.5, 3.0], [-2.0, 6.0]] {
            let (px, _) = v.px(p);
            let q = v.bay(px);
            assert!(
                (q[0] - p[0]).abs() < 1e-3 && (q[1] - p[1]).abs() < 1e-3,
                "{p:?} {q:?}"
            );
        }
    }
}
