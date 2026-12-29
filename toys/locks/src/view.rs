//! Where the flight sits on the sheet: the picture's projection, the same here as in `cut.wgsl`.
//!
//! The flight is drawn as an engineer's plate draws a lock: cut through along its length, so each
//! chamber's water stands at its true height beside the next and two levels that meet are one line
//! through the gate. Heights are drawn far larger than lengths so each step shows (the real flight is
//! 300 m long and 21.5 m high). A point `s` metres along from the bottom gate and `z` high lands at
//! `(G0 + s CW / PITCH, ZY0 + z KZ)` in sheet units, the sheet 10.4 units across a phone.

use crate::flight::{coping, GATES, PITCH};

/// The bottom gate's place across the sheet, and the width a chamber takes.
pub const G0: f64 = -3.95;
pub const CW: f64 = 0.86;
/// The basin's level on the sheet, and units a metre of height.
pub const ZY0: f64 = -7.0;
pub const KZ: f64 = 0.56;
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

/// The sheet's place of a point `s` along and `z` high (within the flight).
pub fn at(s: f64, z: f64) -> [f64; 2] {
    [G0 + s * CW / PITCH, ZY0 + z * KZ]
}

/// Where gate `g` is worked, in sheet units: its balance beam over the coping, where its keeper stands
/// (the leaf below it counts too: `gate_hit`).
pub fn gate_at(g: usize) -> [f64; 2] {
    at(PITCH * g as f64 + 11.0, coping(g + 1) + 0.35)
}

/// The gate a finger at `u` (sheet units) means: the nearest, the climb's height counting for less than
/// its width, as the gates step up the sheet.
pub fn gate_near(u: [f64; 2]) -> usize {
    let d = |g: usize| {
        let a = gate_at(g);
        let (dx, dy) = (a[0] - u[0], (a[1] - u[1]) * 0.5);
        dx * dx + dy * dy
    };
    (0..GATES)
        .min_by(|&a, &b| d(a).total_cmp(&d(b)))
        .unwrap_or(0)
}

/// The gate a finger at `u` means, if it's near enough one to mean any (about a gate's pitch and a half).
pub fn gate_hit(u: [f64; 2]) -> Option<usize> {
    let g = gate_near(u);
    let a = gate_at(g);
    let (dx, dy) = (a[0] - u[0], (a[1] - u[1]) * 0.5);
    (dx * dx + dy * dy < 1.25 * 1.25).then_some(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_gate_is_its_own_nearest() {
        for g in 0..GATES {
            assert_eq!(gate_near(gate_at(g)), g);
            assert_eq!(gate_hit(gate_at(g)), Some(g));
        }
    }

    #[test]
    fn the_fields_are_no_gate() {
        assert_eq!(gate_hit([-4.0, 4.0]), None);
    }
}
