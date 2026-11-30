//! The sun through the canopy and the clouds across it. The sun falls through a gap as one slanting beam
//! (where the finger puts it); clouds come over the sun now and then and cut it to a fifth (Calvert, Brower
//! and Lawton 1992 measured 745 W/m² in sun and 143 under the cloud that set the colony flying), and a
//! shake is a cold gust. Light is 0..1, 1 the full sun of a clear day.

use crate::grove::H;

/// The beam's slant (down and to the left, unit) and half its width (points).
pub const DIR: [f32; 2] = [-0.389, 0.921];
pub const BEAM: f32 = 56.0;
/// The light in the canopy's shade, beside the beam, on a clear day (drawn).
pub const SHADE: f32 = 0.06;
/// What a thick cloud leaves of the sun: 143 / 745 W/m² (Calvert et al. 1992, Table 1).
pub const UNDER_CLOUD: f32 = 0.19;
/// The air under the canopy (°C): the shade's, where Masters et al. (1988) chilled basking monarchs.
pub const AIR: f32 = 11.3;
/// A gust's chill at its height (°C, drawn).
pub const GUST_CHILL: f32 = 7.0;

pub struct Sky {
    /// Where the beam's centre line crosses the frame's top (points).
    pub gap: f32,
    want: f64,
    /// 0 clear .. 1 a thick cloud over the sun.
    pub cover: f32,
    /// The next (or this) cloud's coming and going (s), and where the cloud is drawn (its centre's x, points).
    start: f64,
    until: f64,
    /// The cloud before (its coming and going), whose shadow may still be crossing.
    last: (f64, f64),
    pub cloud_x: f32,
    /// A gust's strength, 1 as it comes, falling away.
    pub gust: f32,
    /// When a finger last moved the sun (s), and where it left it.
    touched: f64,
    home: f64,
    t: f64,
}

impl Sky {
    pub fn new() -> Sky {
        Sky {
            gap: Sky::gap_for([258.0, 300.0]),
            want: Sky::gap_for([258.0, 300.0]) as f64,
            cover: 0.0,
            start: 12.0,
            until: 19.0,
            last: (-100.0, -99.0),
            cloud_x: -200.0,
            gust: 0.0,
            touched: -100.0,
            home: Sky::gap_for([250.0, 320.0]) as f64,
            t: 0.0,
        }
    }

    /// The gap that puts the beam's centre through `p`.
    pub fn gap_for(p: [f32; 2]) -> f32 {
        p[0] - p[1] * DIR[0] / DIR[1]
    }

    /// A finger pushes the clouds aside and lays the beam through `p`.
    pub fn push(&mut self, p: [f32; 2]) {
        self.want = Sky::gap_for(p) as f64;
        self.home = self.want;
        self.touched = self.t;
        if self.t >= self.start && self.t < self.until {
            // the cloud pushed off the sun
            self.until = self.t;
        } else if self.start < self.t + 16.0 {
            let len = self.until - self.start;
            self.start = self.t + 16.0;
            self.until = self.start + len;
        }
    }

    pub fn shake(&mut self) {
        self.gust = 1.0;
    }

    /// The air's temperature now, and how much faster the wind takes heat.
    pub fn air(&self) -> (f32, f32) {
        (AIR - GUST_CHILL * self.gust, 1.0 + 2.5 * self.gust)
    }

    pub fn step(&mut self, t: f64, dt: f32) {
        self.t = t;
        if t >= self.until {
            // a cloud for 6 to 11 s after 18 to 30 s of sun (drawn: the paper's lasted ten minutes)
            let h = crate::rng::hash((t * 1000.0) as u32);
            self.last = (self.start, self.until);
            self.start = t + 18.0 + ((h >> 9) % 1200) as f64 / 100.0;
            self.until = self.start + 6.0 + (h % 500) as f64 / 100.0;
        }
        let over = t >= self.start && t < self.until;
        self.cover += (over as u8 as f32 - self.cover) * (dt / 1.2).min(1.0);
        // the cloud drawn crossing the sky, over the sun while it covers it
        self.cloud_x = 250.0 + 60.0 * (t - (self.start + self.until) * 0.5) as f32;
        if t - self.touched > 6.0 {
            // left alone the beam wanders a little, as the sun moves and the boughs stir
            let u = t - self.touched - 6.0;
            let ease = (u / 8.0).min(1.0);
            self.want = self.home + ease * (38.0 * (u * 0.11).sin() + 14.0 * (u * 0.37).sin());
        }
        let k = if t - self.touched < 0.2 { 10.0 } else { 1.5 };
        self.gap += ((self.want - self.gap as f64) as f32) * (dt * k).min(1.0);
        self.gust *= (-dt / 3.0).exp();
    }

    /// The two clouds' shadows on the grove, this one and the last: each its middle (x, points) and half
    /// its width, drifting across at 60 points a second so the shadow's edge comes over the beam as the
    /// cloud does (and is seen coming: it is on the frame a few seconds before).
    pub fn shadows(&self) -> [f32; 4] {
        let band = |(a, b): (f64, f64)| {
            let len = (b - a) as f32;
            let c = 195.0 + 60.0 * (self.t - (a + b) * 0.5) as f32;
            [c, 30.0 * len + 40.0]
        };
        let [c0, w0] = band((self.start, self.until));
        let [c1, w1] = band(self.last);
        [c0, w0, c1, w1]
    }

    /// The sun's strength now (the cloud's cut).
    pub fn sun(&self) -> f32 {
        1.0 - self.cover * (1.0 - UNDER_CLOUD)
    }

    /// How far into the beam `p` is: 1 in its middle, 0 beside it.
    pub fn beam(gap: f32, p: [f32; 2]) -> f32 {
        let q = [p[0] - gap, p[1]];
        let d = (q[0] * DIR[1] - q[1] * DIR[0]).abs();
        let u = ((d - BEAM * 0.55) / (BEAM * 0.8)).clamp(0.0, 1.0);
        let fall = 1.0 - u * u * (3.0 - 2.0 * u);
        // a little less low down, where more of the canopy is above
        fall * (1.0 - 0.25 * (p[1] / H).clamp(0.0, 1.0))
    }

    /// The light at `p` (0..1).
    pub fn light(&self, p: [f32; 2]) -> f32 {
        Sky::beam(self.gap, p).max(SHADE) * self.sun()
    }
}

impl Default for Sky {
    fn default() -> Sky {
        Sky::new()
    }
}
