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
/// How fast a cloud's shadow drifts across the grove, and the softness of its edges (points a second,
/// points; drawn): its edge takes a few seconds to cross the beam, so the sun goes from one side.
pub const DRIFT: f32 = 30.0;
pub const SOFT: f32 = 90.0;
/// The shadow's edges lean as the beam does; positions across are taken at this height.
const LEAN: f32 = 0.35;
const MID_Y: f32 = 420.0;

/// A cloud: its shadow's coming over the beam and going (s), and where across the beam then was.
#[derive(Clone, Copy)]
struct Cloud {
    start: f64,
    until: f64,
    at: f32,
}

pub struct Sky {
    /// Where the beam's centre line crosses the frame's top (points).
    pub gap: f32,
    want: f64,
    /// 0 clear .. 1 a thick cloud over the sun, where the beam comes in.
    pub cover: f32,
    /// The next (or this) cloud, and the one before, whose shadow may still be crossing.
    cloud: Cloud,
    last: Cloud,
    /// A gust's strength, 1 as it comes, falling away, and which way it blows (+1 right).
    pub gust: f32,
    pub gust_dir: f32,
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
            cloud: Cloud {
                start: 13.0,
                until: 20.0,
                at: Sky::across(Sky::gap_for([258.0, 300.0])),
            },
            last: Cloud {
                start: -100.0,
                until: -99.0,
                at: 0.0,
            },
            gust: 0.0,
            gust_dir: -1.0,
            touched: -100.0,
            home: Sky::gap_for([250.0, 320.0]) as f64,
            t: 0.0,
        }
    }

    /// The gap that puts the beam's centre through `p`.
    pub fn gap_for(p: [f32; 2]) -> f32 {
        p[0] - p[1] * DIR[0] / DIR[1]
    }

    /// Where across (the shadow's measure) the beam's centre is, for a gap.
    fn across(gap: f32) -> f32 {
        gap + MID_Y * DIR[0] / DIR[1]
    }

    /// A finger pushes the clouds aside and lays the beam through `p`.
    pub fn push(&mut self, p: [f32; 2]) {
        self.want = Sky::gap_for(p) as f64;
        self.home = self.want;
        self.touched = self.t;
        let c = &mut self.cloud;
        if self.t >= c.start && self.t < c.until {
            // the cloud pushed off the sun: its shadow goes on past
            c.until = self.t;
        } else if c.start < self.t + 16.0 {
            let len = c.until - c.start;
            c.start = self.t + 16.0;
            c.until = c.start + len;
        }
    }

    /// A gust, from the other side to the last.
    pub fn shake(&mut self) {
        self.gust = 1.0;
        self.gust_dir = -self.gust_dir;
    }

    /// The air's temperature now, and how much faster the wind takes heat.
    pub fn air(&self) -> (f32, f32) {
        (AIR - GUST_CHILL * self.gust, 1.0 + 2.5 * self.gust)
    }

    pub fn step(&mut self, t: f64, dt: f32) {
        self.t = t;
        if t >= self.cloud.until {
            // a cloud for 6 to 11 s after 18 to 30 s of sun (drawn: the paper's lasted ten minutes)
            let h = crate::rng::hash((t * 1000.0) as u32);
            self.last = self.cloud;
            let start = t + 18.0 + ((h >> 9) % 1200) as f64 / 100.0;
            self.cloud = Cloud {
                start,
                until: start + 6.0 + (h % 500) as f64 / 100.0,
                at: Sky::across(self.home as f32),
            };
        }
        self.cover = self.shadow_at([self.gap, 60.0]);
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

    /// The two clouds' shadows on the grove, this one and the last: each its middle (across, points) and
    /// half its width, drifting left to right so that its leading edge is over the beam as the cloud
    /// comes and its trailing edge as it goes; it is on the frame a few seconds before.
    pub fn shadows(&self) -> [f32; 4] {
        let band = |c: Cloud| {
            let len = (c.until - c.start) as f32;
            let mid = (c.start + c.until) * 0.5;
            [c.at + DRIFT * (self.t - mid) as f32, DRIFT * len * 0.5]
        };
        let [c0, w0] = band(self.cloud);
        let [c1, w1] = band(self.last);
        [c0, w0, c1, w1]
    }

    /// How deep in a cloud's shadow `p` is (0..1), as `pencil.wgsl`'s `shadow` draws it.
    pub fn shadow_at(&self, p: [f32; 2]) -> f32 {
        let x = p[0] + LEAN * (p[1] - MID_Y);
        let b = self.shadows();
        let mut s = 0.0f32;
        for (c, hw) in [(b[0], b[1]), (b[2], b[3])] {
            if hw <= 0.0 {
                continue;
            }
            let a = smooth(c - hw - SOFT, c - hw + SOFT, x)
                * (1.0 - smooth(c + hw - SOFT, c + hw + SOFT, x));
            s = s.max(a);
        }
        s
    }

    /// Where the drawn cloud is in the sky (its middle's x at the frame's top, points) and half its width.
    pub fn clouds(&self) -> [[f32; 2]; 2] {
        let b = self.shadows();
        let top = LEAN * (MID_Y - 50.0);
        [[b[0] + top, b[1]], [b[2] + top, b[3]]]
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
        Sky::beam(self.gap, p).max(SHADE) * (1.0 - self.shadow_at(p) * (1.0 - UNDER_CLOUD))
    }
}

impl Default for Sky {
    fn default() -> Sky {
        Sky::new()
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
