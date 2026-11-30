//! Where we stand and what we see: the count's hilltop above Sakhalvasho (about 320 m, 2.4 km from the
//! shore), looking south-west over the coastal lowland and the Black Sea, the Lesser Caucasus' forested
//! ridges coming down on the left to Batumi on its cape. World metres: `x` to the right (north-west, where
//! the birds come from), `y` up from the sea, `z` away from us. The land is laid out as the painter laid it
//! (`airbrush.rs`): contours in the picture's own angles, `a` across and `b` down from the horizon (a
//! distance over the lens's focal length), so a wider screen sees more of the same view.

/// The eye's height above the sea (m): the platform on the hilltop.
pub const EYE: f64 = 330.0;
/// The sea's horizon, a little under the eye's level (the dip from 330 m).
pub const HORIZON: f64 = 0.010;
/// How much bigger than true a bird is drawn: true to scale, a honey buzzard over the plain would be a
/// pixel or two; the film's birds are drawn to be seen.
pub const EXAG: f64 = 26.0;
/// How many times faster than the sky the scene runs.
pub const SPEED: f64 = 8.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub w: f64,
    pub h: f64,
    pub cx: f64,
    pub cy: f64,
    pub f: f64,
}

impl View {
    /// The lens for a screen of `w` × `h` points.
    pub fn of(w: f64, h: f64) -> View {
        View {
            w,
            h,
            cx: 0.5 * w,
            cy: 0.6 * h,
            f: (0.95 * h).max(1.25 * w),
        }
    }
    /// A world point on the screen (points) and its distance, if in front of us.
    pub fn project(&self, p: [f64; 3]) -> Option<[f64; 3]> {
        if p[2] < 30.0 {
            return None;
        }
        Some([
            self.cx + self.f * p[0] / p[2],
            self.cy - self.f * (p[1] - EYE) / p[2],
            p[2],
        ])
    }
    /// The picture's angles of a screen point.
    pub fn ab(&self, s: [f64; 2]) -> (f64, f64) {
        ((s[0] - self.cx) / self.f, (s[1] - self.cy) / self.f)
    }
    /// The screen point at angles `a`, `b`.
    pub fn at(&self, a: f64, b: f64) -> [f64; 2] {
        [self.cx + a * self.f, self.cy + b * self.f]
    }
    /// Half the screen's width as an angle.
    pub fn half_a(&self) -> f64 {
        0.5 * self.w / self.f
    }
    /// The angle of the screen's top (negative: above the horizon).
    pub fn top_b(&self) -> f64 {
        -self.cy / self.f
    }
    pub fn bottom_b(&self) -> f64 {
        (self.h - self.cy) / self.f
    }
    /// Where on the land a screen point looks (x, ground height, z), or None for the sea and the sky.
    pub fn ground(&self, s: [f64; 2]) -> Option<[f64; 3]> {
        let (a, b) = self.ab(s);
        let z = match land_at(a, b)? {
            Land::Hill => 700.0,
            Land::Plain => (EYE - 12.0) / b.max(0.05),
            Land::Ridge(z) => z,
        }
        .min(4200.0);
        let y = (EYE - b * z).clamp(5.0, 900.0);
        Some([a * z, y, z])
    }
}

/// What is under a picture point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Land {
    /// our own hilltop, in the foreground
    Hill,
    /// the coastal lowland between the hill and the shore
    Plain,
    /// a ridge of the Lesser Caucasus, this far off
    Ridge(f64),
}

/// The land at the picture's angles, nearest first (None: sea or sky).
pub fn land_at(a: f64, b: f64) -> Option<Land> {
    if b > fore(a) {
        Some(Land::Hill)
    } else if b > shore(a) {
        Some(Land::Plain)
    } else if b > near_ridge(a) {
        Some(Land::Ridge(3600.0))
    } else if b > mid_ridge(a) && b < sea_level(9000.0) {
        Some(Land::Ridge(9000.0))
    } else if b > far_ridge(a) && b < sea_level(20000.0) {
        Some(Land::Ridge(20000.0))
    } else {
        None
    }
}

/// Where the sea's surface is, seen this far off: land further away than its own foot on the sea is sea.
pub fn sea_level(z: f64) -> f64 {
    EYE / z
}

pub fn sm(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The far range behind Batumi (the Lesser Caucasus' crest), on the left above the horizon.
pub fn far_ridge(a: f64) -> f64 {
    -0.080
        + 0.115 * sm(-0.44, 0.04, a)
        + 0.007 * (a * 31.0 + 1.0).sin()
        + 0.004 * (a * 67.0).sin()
        + 0.002 * (a * 141.0 + 0.3).sin()
}

/// Mtirala's ridges, coming down to the sea behind Batumi.
pub fn mid_ridge(a: f64) -> f64 {
    -0.050
        + 0.110 * sm(-0.34, 0.0, a)
        + 0.009 * (a * 23.0 + 2.0).sin()
        + 0.004 * (a * 71.0 + 0.4).sin()
        + 0.002 * (a * 157.0).sin()
}

/// The near ridges, forested, falling to the lowland at the coast.
pub fn near_ridge(a: f64) -> f64 {
    -0.004
        + 0.150 * sm(-0.29, -0.02, a)
        + 0.010 * (a * 19.0 + 0.7).sin()
        + 0.004 * (a * 53.0).sin()
        + 0.0015 * (a * 210.0 + 1.1).sin()
}

/// The shore below us: the beach 2.4 km off, running away to the left toward Batumi.
pub fn shore(a: f64) -> f64 {
    (EYE - 2.0) * (1.0 + 0.55 * a) / 2600.0
}

/// Our own hilltop's edge across the foot of the picture.
pub fn fore(a: f64) -> f64 {
    0.305
        + 0.55 * (a + 0.05) * (a + 0.05)
        + 0.006 * (a * 40.0 + 0.5).sin()
        + 0.003 * (a * 97.0).sin()
}

/// Batumi on its cape, low on the far shore under Mtirala (its extent in `a`, and how high it stands).
pub const TOWN: (f64, f64) = (-0.25, -0.07);
