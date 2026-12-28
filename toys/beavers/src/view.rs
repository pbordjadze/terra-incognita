//! Where the world falls on the table: a low view up the stream from just below the dam, the dam's face
//! across the middle, the pond reaching back to the lodge and the alders above it, the stream running out
//! toward you at the foot. x is across the valley (m, 0 its middle), y height above the stream's bed (m),
//! z distance upstream of the dam's face (m; below the dam, toward you, it is negative).

use crate::sim::{COL_W, ROWS, ROW_H};

/// Heights drawn this much taller than widths: the table's view is a low one, close under the dam, so
/// what stands up (the dam's face, the lodge, the trees) fills more of the picture than the flat water.
pub const VEX: f64 = 1.8;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
    /// pixels a metre at the dam's face
    pub s0: f64,
    /// the depth (m) at which things are drawn at half that size
    d0: f64,
    /// the screen's y of the vanishing line and of the bed at the dam's foot
    hy: f64,
    by: f64,
}

impl View {
    pub fn new(w: f64, h: f64, cols: usize) -> View {
        let w = w.max(1.0);
        let h = h.max(1.0);
        let wide = cols as f64 * COL_W + 1.2;
        // the dam fills the width; on a screen wider than tall, its height sets the scale
        let s0 = (w / wide).min(h * 0.25 / (ROWS as f64 * ROW_H * VEX));
        let by = h * if w > h { 0.82 } else { 0.78 };
        View {
            w,
            h,
            s0,
            d0: 3.6,
            hy: by - h * 0.66,
            by,
        }
    }

    /// The share of the dam's size a thing at depth `z` is drawn at.
    pub fn f(&self, z: f64) -> f64 {
        1.0 / (1.0 + z.max(-0.85 * self.d0) / self.d0)
    }

    /// Pixels a metre at depth `z`.
    pub fn m(&self, z: f64) -> f64 {
        self.s0 * self.f(z)
    }

    /// The point on the screen (px) of a place in the world.
    pub fn at(&self, x: f64, y: f64, z: f64) -> [f32; 2] {
        let f = self.f(z);
        let base = self.hy + (self.by - self.hy) * f;
        [
            (self.w * 0.5 + x * self.s0 * f) as f32,
            (base - y * self.s0 * f * VEX) as f32,
        ]
    }

    /// The place on the dam's face (x, y in m) under a point on the screen.
    pub fn on_dam(&self, px: f64, py: f64) -> (f64, f64) {
        (
            (px - self.w * 0.5) / self.s0,
            (self.by - py) / (self.s0 * VEX),
        )
    }

    /// The depth (m) whose ground line falls at screen y `py` (for the far woods and the foreground).
    pub fn z_at(&self, py: f64) -> f64 {
        let f = ((py - self.hy) / (self.by - self.hy)).max(0.05);
        self.d0 * (1.0 / f - 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dam_face_maps_both_ways() {
        let v = View::new(1179.0, 2556.0, 9);
        let p = v.at(0.7, 0.5, 0.0);
        let (x, y) = v.on_dam(p[0] as f64, p[1] as f64);
        assert!((x - 0.7).abs() < 1e-3 && (y - 0.5).abs() < 1e-3);
        assert!(v.at(0.0, 0.0, 8.0)[1] < v.at(0.0, 1.0, 0.0)[1]);
        assert!((v.z_at(v.at(0.0, 0.0, 5.0)[1] as f64) - 5.0).abs() < 1e-2);
    }
}
