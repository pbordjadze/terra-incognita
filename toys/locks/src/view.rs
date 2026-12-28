//! Where the flight sits on the sheet: the picture's projection, the same here as in `cut.wgsl`.
//!
//! The flight is drawn as a print's view of a construction: from below and in front, looking up the
//! staircase, heights drawn larger than lengths so that each step shows (the real flight is 300 m long
//! and 21.5 m high). A point `x` metres across, `s` along from the bottom gate and `z` high lands at
//! `(x XS, Y0 + s KA + z KZ)` in sheet units, the sheet 10.4 units across a phone.

use crate::flight::{h, GATES, PITCH, STEP};

pub const XS: f64 = 0.55;
pub const KA: f64 = 0.0354;
pub const KZ: f64 = 0.177;
pub const Y0: f64 = -7.4;
/// The sheet's height in units (the picture fits it, top to bottom).
pub const TALL: f64 = 21.6;
pub const WIDE: f64 = 10.4;

#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// pixels a unit
    pub scale: f64,
    /// the target's size in pixels
    pub size: [f64; 2],
    pub ppp: f64,
}

impl Sheet {
    pub fn new(size: [u32; 2], ppp: f64) -> Sheet {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        Sheet {
            scale: (w / WIDE).min(h / TALL),
            size: [w, h],
            ppp,
        }
    }

    /// A point in points (from the top left) as sheet units (y up).
    pub fn unit(&self, pt: [f64; 2]) -> [f64; 2] {
        let px = [pt[0] * self.ppp, pt[1] * self.ppp];
        [
            (px[0] - self.size[0] * 0.5) / self.scale,
            -(px[1] - self.size[1] * 0.5) / self.scale,
        ]
    }

    /// Sheet units as points.
    pub fn point(&self, u: [f64; 2]) -> [f64; 2] {
        [
            (u[0] * self.scale + self.size[0] * 0.5) / self.ppp,
            (-u[1] * self.scale + self.size[1] * 0.5) / self.ppp,
        ]
    }
}

/// The sheet height of a point `s` along and `z` high.
pub fn y(s: f64, z: f64) -> f64 {
    Y0 + s * KA + z * KZ
}

/// Where gate `g`'s face shows (its middle), in sheet units.
pub fn gate_at(g: usize) -> [f64; 2] {
    [0.0, y(PITCH * g as f64, h(g) + 0.4 * STEP)]
}

/// The gate a finger at sheet height `yy` means: the nearest face.
pub fn gate_near(yy: f64) -> usize {
    (0..GATES)
        .min_by(|&a, &b| {
            (gate_at(a)[1] - yy)
                .abs()
                .total_cmp(&(gate_at(b)[1] - yy).abs())
        })
        .unwrap_or(0)
}
