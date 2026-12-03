//! The place, the eye and the evening: The Neck on Bruny Island seen from the boardwalk on the dune, looking
//! east over the beach to Adventure Bay, and the light as it goes from sunset to night, through the small
//! hours to dawn and back (`light`). Distances are metres: X across (right positive), D away from the eye,
//! H above the beach.

/// Where it is: the Neck, Bruny Island, Tasmania (lon, lat).
pub const PLACE: (f64, f64) = (147.349, -43.262);

/// The eye on the boardwalk, above the beach (m).
pub const CAMH: f64 = 4.0;
/// The horizon, as a fraction of the screen's height from the top.
pub const YH: f64 = 0.47;
/// The lens: pixels a metre at a metre away, as a fraction of the screen's height.
pub const F: f64 = 0.95;
/// Where the beach meets the water at rest, and the foot of the dunes (m away).
pub const SHORE: f64 = 26.0;
pub const DUNE: f64 = 10.0;

/// One turn of the evening (s): sunset to night, the small hours, dawn, a short day, and round again.
pub const CYCLE: f64 = 150.0;
/// Where the toy opens in it: a while after sunset, the shearwaters already coming in.
pub const OPEN: f64 = 26.0;

/// The light, 1 bright day to 0 dark night, at `tau` seconds into the cycle.
pub fn light(tau: f64) -> f64 {
    const KEYS: [(f64, f64); 6] = [
        (0.0, 0.66),
        (55.0, 0.12),
        (95.0, 0.10),
        (125.0, 0.62),
        (140.0, 0.80),
        (CYCLE, 0.66),
    ];
    let tau = tau.rem_euclid(CYCLE);
    for w in KEYS.windows(2) {
        let ((t0, a), (t1, b)) = (w[0], w[1]);
        if tau <= t1 {
            let u = ((tau - t0) / (t1 - t0)).clamp(0.0, 1.0);
            return a + (b - a) * u * u * (3.0 - 2.0 * u);
        }
    }
    KEYS[0].1
}

/// Whether the birds are coming home (sunset to the small hours) or going out (dawn and day).
pub fn evening(tau: f64) -> bool {
    tau.rem_euclid(CYCLE) < 95.0
}

/// The Earth's shadow on the eastern sky: how far its edge has risen above the horizon (screen heights),
/// and how strong the pink band above it is.
pub fn twilight(l: f64) -> (f64, f64) {
    // the sun just down: the shadow low and the band bright; deep dusk: the shadow high and the band gone
    let edge = (0.66 - l).max(0.0) * 0.55;
    let band = ((l - 0.12) / 0.3).clamp(0.0, 1.0) * ((0.86 - l) / 0.2).clamp(0.0, 1.0);
    (edge, band)
}

/// The sand's height at a distance: the beach flat, the dune rising toward the eye.
pub fn ground(d: f64) -> f64 {
    if d >= DUNE {
        0.0
    } else {
        (DUNE - d) * 0.34
    }
}

/// How far up the beach the wash reaches now (m nearer than `SHORE`), at `x` across: a wave every eight
/// seconds runs up fast and slides back slowly. The screen's shader runs the same.
pub fn wash(t: f64, x: f64) -> f64 {
    let ph = (t / 8.0 + 0.04 * (x * 0.37).sin()).rem_euclid(1.0);
    let up = if ph < 0.18 {
        let u = ph / 0.18;
        u * (2.0 - u)
    } else {
        let u = (ph - 0.18) / 0.82;
        (1.0 - u) * (1.0 - u)
    };
    2.6 * up
}

/// The screen: where a point in the world falls (pixels), and pixels a metre there.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
}

impl View {
    pub fn px(&self, p: [f64; 3]) -> ([f64; 2], f64) {
        let d = p[1].max(0.4);
        let s = F * self.h / d;
        (
            [self.w * 0.5 + s * p[0], self.h * YH + s * (CAMH - p[2])],
            s,
        )
    }
    /// The point on the sand under a pixel (X, D), if it looks down at the ground.
    pub fn ground_at(&self, q: [f64; 2]) -> Option<[f64; 2]> {
        let dy = q[1] / self.h - YH;
        if dy <= 0.002 {
            return None;
        }
        // on the flat first; nearer than the dune's foot, walk in to where the ray meets the slope
        let mut d = F * CAMH / dy;
        if d < DUNE {
            // y = YH + F (CAMH - (DUNE - d) k) / d  =>  d = F (CAMH - DUNE k) / (dy - F k)
            let k = 0.34;
            let den = dy - F * k;
            d = if den > 1e-3 {
                (F * (CAMH - DUNE * k) / den).clamp(0.6, DUNE)
            } else {
                0.6
            };
        }
        let s = F * self.h / d;
        Some([(q[0] - self.w * 0.5) / s, d])
    }
    /// How far across the screen reaches at a distance, either side (m).
    pub fn half_width(&self, d: f64) -> f64 {
        self.w * 0.5 * d / (F * self.h)
    }
}

/// A small deterministic random source.
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn bits(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// 0..1
    pub fn f(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// -1..1
    pub fn s(&mut self) -> f64 {
        self.f() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_round_trips() {
        let v = View { w: 390.0, h: 844.0 };
        for &(x, d) in &[(0.0, 25.0), (2.0, 12.0), (-1.0, 6.0), (0.5, 3.0)] {
            let (q, _) = v.px([x, d, ground(d)]);
            let g = v.ground_at(q).unwrap();
            assert!((g[0] - x).abs() < 1e-6 && (g[1] - d).abs() < 1e-6, "{g:?}");
        }
    }

    #[test]
    fn light_is_continuous() {
        let mut last = light(0.0);
        for i in 1..3000 {
            let l = light(i as f64 * 0.1);
            assert!((l - last).abs() < 0.01);
            last = l;
        }
    }
}
