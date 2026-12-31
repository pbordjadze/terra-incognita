//! The sound and its shores: Kvalsundet between the mainland and Kvaløya, about 600 m across where the
//! herds swim (NRK, 2009), its tidal current (2.5 m/s at most at the turbine under the bridge, Technology
//! Review, 2003) strongest in mid-channel and slack at the shores, and a go's wind.
//!
//! The world is in metres: `x` along the sound, `y` across it, the mainland's water line near `y = 0` and
//! Kvaløya's near `y = SOUND`. The clock runs twelve times the real one (a crossing of "just under ten
//! minutes" takes about a minute), so every speed here is the real one times `FAST`.

/// The sound's width where the herd swims (m).
pub const SOUND: f64 = 600.0;
/// The game's clock against the real one.
pub const FAST: f64 = 12.0;
/// A reindeer's swimming speed (m/s of the game): about 1 m/s, from 600 m in just under ten minutes.
pub const SWIM: f64 = 1.0 * FAST;
/// Walking on the shore, and trotting when pushed or milling.
pub const WALK: f64 = 0.7 * FAST;
pub const TROT: f64 = 1.5 * FAST;
/// The herders' small boat at its most.
pub const BOAT: f64 = 1.5 * FAST;
/// The current's greatest (m/s of the game): 2.5 m/s measured.
pub const TIDE_MAX: f64 = 2.5 * FAST;

/// One go's water: the current's strength and way, the shores' line, the landing and the wind.
#[derive(Clone, Copy, Debug)]
pub struct Water {
    /// the current in mid-channel (m/s, signed: + runs toward +x)
    pub tide: f64,
    /// the wind's push along the sound on what floats (m/s), and how gusty
    pub wind: f64,
    pub gust: f64,
    /// the landing beach on Kvaløya: its middle and half its width (m)
    pub beach: f64,
    pub half: f64,
    /// the shores' wiggles (phases)
    pub near_ph: f64,
    pub far_ph: f64,
    /// rules on: the tide runs
    pub runs: bool,
    /// how far the tide has turned since the go began at slack water: the current's share of its full
    /// run (it builds through a go, so the herd must be over before it runs hard)
    pub strength: f64,
}

impl Water {
    /// The mainland's water line at `x`.
    pub fn near(&self, x: f64) -> f64 {
        6.0 * (x / 53.0 + self.near_ph).sin() + 3.0 * (x / 17.0 + 2.0 * self.near_ph).sin()
    }

    /// Kvaløya's water line at `x`: a little cove at the beach.
    pub fn far(&self, x: f64) -> f64 {
        let d = (x - self.beach) / (self.half * 1.6);
        let cove = 22.0 * (-d * d).exp();
        SOUND + cove + 8.0 * (x / 61.0 + self.far_ph).sin() + 3.0 * (x / 19.0 + self.far_ph).sin()
    }

    /// Whether `x` on Kvaløya's shore is the landing.
    pub fn on_beach(&self, x: f64) -> bool {
        (x - self.beach).abs() <= self.half
    }

    /// The current at `p` at time `t` (m/s): slack at the shores, strongest in mid-channel, breathing a
    /// little as eddies pass.
    pub fn current(&self, p: [f64; 2], t: f64) -> [f64; 2] {
        if !self.runs {
            return [0.0, 0.0];
        }
        let u = ((p[1] - self.near(p[0])) / (self.far(p[0]) - self.near(p[0]))).clamp(0.0, 1.0);
        let across = (std::f64::consts::PI * u).sin().powf(0.6);
        let eddy = 1.0 + 0.12 * (p[0] / 90.0 - t * 0.21).sin() * (p[1] / 70.0 + t * 0.13).cos();
        [self.tide_now() * across * eddy, 0.0]
    }

    /// The current in mid-channel now (m/s, signed), as the tide has built.
    pub fn tide_now(&self) -> f64 {
        self.tide * self.strength
    }

    /// The wind's push now (m/s), gusting.
    pub fn wind_now(&self, t: f64) -> f64 {
        let g = 0.5 + 0.5 * (t * 0.37).sin() * (t * 0.91 + 1.3).sin();
        self.wind * (1.0 - self.gust + self.gust * 2.0 * g)
    }

    /// Whether `p` is in the water.
    pub fn wet(&self, p: [f64; 2]) -> bool {
        p[1] > self.near(p[0]) && p[1] < self.far(p[0])
    }
}
