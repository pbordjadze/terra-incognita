//! The stage: one hollow between two dunes of the Lençóis Maranhenses, cut through as a section so you see
//! the lagoon in it from the side, the sand it lies in and the clay under the sand. The world is in drawn
//! units (about twenty metres a unit across, the depth drawn some fifteen times deeper, as a cutaway would be): x to
//! the right from the hollow's lowest point, y up from its floor.
//!
//! On the left a broad low dune; the lagoon a wide shallow sheet on the hollow's flat floor; on the right a
//! low saddle of sand and beyond it the broad channel of a river that runs out between the dunes (`SILL`,
//! `CHANNEL_X`): at the height of the rains the river and the lagoon both stand over the saddle and join.

/// The saddle between the lagoon and the river's channel (its top, world y).
pub const SILL: f64 = 2.0;
/// Where the saddle's top is across.
pub const SILL_X: f64 = 3.3;
/// The channel's bed beyond it, and the river's levels: high at the peak of the rains, low at the end of
/// the dry season.
pub const CHANNEL_X: f64 = 4.6;
pub const RIVER_HIGH: f64 = 2.25;
pub const RIVER_LOW: f64 = 1.35;
/// The clay's lowest top (under the hollow's floor), the floor of the water in the sand.
pub const CLAY_TOP: f64 = -0.45;
/// Where the clay's bed lies flat under the dunes.
pub const CLAY_BED: f64 = 0.3;
/// The left dune's crest.
pub const CREST: [f64; 2] = [-3.4, 3.7];
/// Where the cut-away world sits on a phone: x `HALF_W` either side of `MID_X`, y from `BOTTOM` (the
/// screen's foot, in the clay) to `TOP`; a taller screen shows more sky.
pub const HALF_W: f64 = 4.4;
pub const MID_X: f64 = 0.7;
pub const BOTTOM: f64 = -1.35;
pub const TOP: f64 = 16.5;
/// How deep the hollow is against the one it replaced (6.2 deep): the water's rates are scaled by it.
pub const DEPTH: f64 = SILL / 6.2;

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
/// cubic, so no overshoot makes a dimple): a broad low dune on the left, the lagoon's wide flat floor, a low
/// saddle, and the river's broad channel running off the right of the screen.
pub fn ground(x: f64) -> f64 {
    const K: [[f64; 2]; 18] = [
        [-14.0, 3.0],
        [-7.5, 3.3],
        [-4.7, 3.55],
        [-3.4, 3.7],
        [-2.85, 3.4],
        [-2.3, 2.15],
        [-1.75, 0.85],
        [-1.0, 0.15],
        [0.0, 0.0],
        [1.5, 0.12],
        [2.3, 0.75],
        [2.85, 1.55],
        [3.3, 2.0],
        [3.9, 1.6],
        [4.6, 1.0],
        [5.5, 1.15],
        [6.6, 2.7],
        [14.0, 4.2],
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

/// The river's banks at level `lvl`: from where it meets the saddle's far side to where it meets the far
/// bank, or `edge` (the screen's right) if it runs off the screen first.
pub fn river_banks(lvl: f64, edge: f64) -> (f64, f64) {
    let mut l = SILL_X;
    while l < CHANNEL_X && ground(l) > lvl {
        l += 0.01;
    }
    let mut r = CHANNEL_X;
    while r < edge && ground(r) < lvl {
        r += 0.01;
    }
    (l, r)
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
        let (l, r) = shores(1.5);
        assert!(l < 0.0 && r > 0.0 && r < SILL_X, "{l} {r}");
        assert!((ground(l) - 1.5).abs() < 1e-3 && (ground(r) - 1.5).abs() < 1e-3);
        // the saddle is the lowest point of the rim between the crest and the channel
        let mut x = CREST[0];
        while x < SILL_X {
            assert!(ground(x) <= CREST[1] + 1e-9);
            x += 0.01;
        }
        assert!(ground(CHANNEL_X) < RIVER_LOW);
    }
}
