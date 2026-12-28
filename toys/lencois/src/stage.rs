//! The stage: one hollow between two dunes of the Lençóis Maranhenses, cut through as a section so you see
//! the lagoon in it from the side, the sand it lies in and the clay under the sand. The world is in drawn
//! units (about a metre a unit across, the depth drawn three times larger, as a cutaway would be): x to
//! the right from the hollow's lowest point, y up from its floor.
//!
//! On the left a tall dune; on the right a low saddle of sand, beyond it the narrow channel of a river that
//! runs between the dunes (`SILL`, `CHANNEL`), and another tall dune: at the height of the rains the river
//! and the lagoon both stand over the saddle and join.

/// The saddle between the lagoon and the river's channel (its top, world y).
pub const SILL: f64 = 6.2;
/// Where the saddle's top is across.
pub const SILL_X: f64 = 2.2;
/// The channel's bed beyond it, and the river's levels: high at the peak of the rains, low at the end of
/// the dry season.
pub const CHANNEL_X: f64 = 2.95;
pub const RIVER_HIGH: f64 = 6.75;
pub const RIVER_LOW: f64 = 3.6;
/// The clay's lowest top (under the hollow's floor), the floor of the water in the sand.
pub const CLAY_TOP: f64 = -0.45;
/// Where the clay's bed lies flat under the dunes.
pub const CLAY_BED: f64 = 0.3;
/// The left dune's crest.
pub const CREST: [f64; 2] = [-3.0, 10.0];
/// Where the cut-away world sits on a phone: x `HALF_W` either side of `MID_X`, y from `BOTTOM` (the
/// screen's foot, in the clay) to `TOP`; a taller screen shows more sky.
pub const HALF_W: f64 = 4.0;
pub const MID_X: f64 = 0.6;
pub const BOTTOM: f64 = -1.9;
pub const TOP: f64 = 15.5;

/// The clay's top at x: a bed lying flat under the dunes that dips under the hollow as a lining under its
/// floor, the sand between them thin (the lagoons lie where the wind has dug the sand down near the clay).
pub fn clay_top(x: f64) -> f64 {
    let a = ground(x) - 0.45;
    let b = CLAY_BED;
    let k = 0.6;
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// The ground's profile: the sand's top at x (world). Smooth through the dunes' key points (a monotone
/// cubic, so no overshoot makes a dimple), the slip face on the left dune's lagoon side steeper.
pub fn ground(x: f64) -> f64 {
    const K: [[f64; 2]; 18] = [
        [-12.0, 6.0],
        [-6.0, 7.4],
        [-4.2, 8.6],
        [-3.0, 10.0],
        [-2.5, 8.6],
        [-1.9, 4.6],
        [-1.15, 1.0],
        [0.0, 0.0],
        [1.0, 0.5],
        [1.7, 3.6],
        [2.2, 6.2],
        [2.6, 4.4],
        [2.95, 2.7],
        [3.3, 3.4],
        [3.85, 8.0],
        [4.3, 9.6],
        [5.0, 9.2],
        [12.0, 8.0],
    ];
    if x <= K[0][0] {
        return K[0][1];
    }
    if x >= K[K.len() - 1][0] {
        return K[K.len() - 1][1];
    }
    let i = K
        .windows(2)
        .position(|w| x <= w[1][0])
        .unwrap_or(K.len() - 2);
    let slope = |j: usize| -> f64 {
        if j == 0 || j == K.len() - 1 {
            return 0.0;
        }
        let a = (K[j][1] - K[j - 1][1]) / (K[j][0] - K[j - 1][0]);
        let b = (K[j + 1][1] - K[j][1]) / (K[j + 1][0] - K[j][0]);
        if a * b <= 0.0 {
            0.0
        } else {
            2.0 / (1.0 / a + 1.0 / b)
        }
    };
    let (a, b) = (K[i], K[i + 1]);
    let h = b[0] - a[0];
    let t = (x - a[0]) / h;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * a[1]
        + (t3 - 2.0 * t2 + t) * h * slope(i)
        + (-2.0 * t3 + 3.0 * t2) * b[1]
        + (t3 - t2) * h * slope(i + 1)
}

/// The lagoon's shores at water level `h`: where the water meets the sand left and right of the hollow
/// (the lagoon side of the saddle; the river's water beyond it is the channel's).
pub fn shores(h: f64) -> (f64, f64) {
    let find = |mut lo: f64, mut hi: f64, rising_right: bool| {
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            let above = ground(m) > h;
            if above == rising_right {
                hi = m;
            } else {
                lo = m;
            }
        }
        0.5 * (lo + hi)
    };
    let left = find(CREST[0], 0.0, false);
    let right = if h >= SILL {
        find(SILL_X, CHANNEL_X, true).max(SILL_X)
    } else {
        find(0.0, SILL_X, true)
    };
    (left, right)
}

/// The world on the screen: pixels a unit, and where the world's origin is in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub s: f64,
    pub origin: [f64; 2],
    pub size: [f64; 2],
    pub ppp: f64,
}

impl Stage {
    /// Fits the cut-away to a screen: the whole width of the hollow, the sky above and the clay at its foot;
    /// a wider screen shows more of the dunes either side, a taller one more sky.
    pub fn fit(size: [u32; 2], ppp: f64) -> Stage {
        let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
        let s = (w / (2.0 * HALF_W)).min(h / (TOP - BOTTOM));
        Stage {
            s,
            origin: [w * 0.5 - MID_X * s, h + BOTTOM * s],
            size: [w, h],
            ppp,
        }
    }
    pub fn px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.s,
            self.origin[1] - p[1] * self.s,
        ]
    }
    pub fn world(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.s,
            (self.origin[1] - px[1]) / self.s,
        ]
    }
    /// The world's x at the screen's left and right edges.
    pub fn x_range(&self) -> (f64, f64) {
        (
            self.world([0.0, 0.0])[0],
            self.world([self.size[0], 0.0])[0],
        )
    }
    /// The world's y at the screen's top and bottom.
    pub fn y_range(&self) -> (f64, f64) {
        (
            self.world([0.0, self.size[1]])[1],
            self.world([0.0, 0.0])[1],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hollow_holds_water_up_to_the_sill() {
        assert!(ground(0.0).abs() < 1e-9);
        assert!((ground(SILL_X) - SILL).abs() < 1e-9);
        let (l, r) = shores(3.0);
        assert!(l < 0.0 && r > 0.0 && r < SILL_X, "{l} {r}");
        assert!((ground(l) - 3.0).abs() < 1e-3 && (ground(r) - 3.0).abs() < 1e-3);
        // the saddle is the lowest point of the rim between the crest and the channel
        let mut x = CREST[0];
        while x < SILL_X {
            assert!(ground(x) <= CREST[1] + 1e-9);
            x += 0.01;
        }
        assert!(ground(CHANNEL_X) < RIVER_LOW);
    }
}
