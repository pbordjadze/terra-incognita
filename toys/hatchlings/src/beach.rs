//! The beach at Tortuguero at night, as the hatchlings see it and as the painter frames it.
//!
//! The world is in metres: `x` along the beach (to the screen's right), `y` seaward from the foot of the
//! camera, `z` up. The camera crouches at the foot of the dune, a metre up, and looks out to sea a little
//! down, sliding slowly along the beach (Schwizgebel's camera never cuts; it moves through one painted
//! space), and now and then turns round at the water's edge to look back up the beach (`Camera::landward`). The dune stands behind it, dark and high; ahead the sand runs down to the swash, the surf and the
//! open sea under a waning crescent rising in the east.
//!
//! What the hatchlings follow (Lohmann & Lohmann 1996, SOURCES.md): the horizon all round them, brighter
//! low over the sea, which reflects more moonlight and starlight than land, and dark and high where the dune
//! stands (`Beach::horizon`). Any light nearer and brighter outshines it: a finger's torch, the village's
//! windows when they are lit.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The camera's height (m) and how far it looks down (radians).
pub const EYE: f32 = 0.9;
pub const PITCH: f32 = 0.40;
/// Turned round, the camera stands at the water's edge (y, m) and looks down less, to see the dune's top.
pub const LAND_Y: f32 = 5.0;
pub const LAND_PITCH: f32 = 0.14;
/// The screen's height spans this angle (radians).
pub const VFOV: f32 = 1.2;
/// Where the dune's foot is (y, m), how high its silhouette stands (the dune and the thicket of sea grape
/// along its crest) and how far back its crest is.
pub const DUNE_Y: f32 = -0.6;
pub const DUNE_H: f32 = 3.0;
pub const DUNE_RUN: f32 = 2.0;
/// The swash's mean edge (y, m) and the line the waves break on.
pub const SHORE: f32 = 5.2;
pub const BREAK: f32 = 11.5;
/// The crescent's bearing from straight out to sea (radians, negative to the left) and height.
pub const MOON_AZ: f32 = -0.16;
pub const MOON_EL: f32 = 0.11;
/// The camera's slow sway along the beach (m) and its period (s): it never cuts and never rests.
pub const SWAY: f32 = 0.16;
pub const SWAY_S: f64 = 44.0;
/// Directions a hatchling's horizon is sampled in.
pub const BINS: usize = 48;

/// A small deterministic random source (xorshift).
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    /// -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// A hash of two numbers to 0..1 (a stroke's lasting randomness, tied to where it is).
pub fn hash(a: f32, b: f32) -> f32 {
    let v = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    v - v.floor()
}

/// The pinhole the scene is projected through: at `x`, `y` on the sand, `EYE` up, facing out to sea
/// (`face` 1) or back up the beach to the dune (`face` -1), looking down by `pitch`.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub face: f32,
    pub pitch: f32,
    /// pixels
    pub w: f32,
    pub h: f32,
    /// focal length, pixels
    pub f: f32,
}

impl Camera {
    /// At the foot of the dune, looking out to sea.
    pub fn new(x: f32, w: f32, h: f32) -> Camera {
        // the screen's height spans VFOV; a wide screen keeps the same height of view
        let f = (h * 0.5) / (VFOV * 0.5).tan();
        Camera {
            x,
            y: 0.0,
            face: 1.0,
            pitch: PITCH,
            w,
            h,
            f,
        }
    }
    /// At the water's edge, turned round to look back up the beach at the dune and the village.
    pub fn landward(x: f32, w: f32, h: f32) -> Camera {
        Camera {
            y: LAND_Y,
            face: -1.0,
            pitch: LAND_PITCH,
            ..Camera::new(x, w, h)
        }
    }
    /// A point of the world on screen (pixels) and its distance ahead (m); None behind the eye.
    pub fn project(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        let r = [
            (p[0] - self.x) * self.face,
            (p[1] - self.y) * self.face,
            p[2] - EYE,
        ];
        let (s, c) = self.pitch.sin_cos();
        let depth = r[1] * c - r[2] * s;
        if depth < 0.05 {
            return None;
        }
        let up = r[1] * s + r[2] * c;
        Some((
            [
                self.w * 0.5 + self.f * r[0] / depth,
                self.h * 0.5 - self.f * up / depth,
            ],
            depth,
        ))
    }
    /// A point on the sand (z = 0) on screen.
    pub fn ground(&self, x: f32, y: f32) -> Option<([f32; 2], f32)> {
        self.project([x, y, 0.0])
    }
    /// Pixels a metre measures at this depth.
    pub fn scale(&self, depth: f32) -> f32 {
        self.f / depth.max(0.05)
    }
    /// The horizon's height on screen (pixels from the top).
    pub fn horizon(&self) -> f32 {
        self.h * 0.5 - self.f * self.pitch.tan()
    }
    /// The sand under a point of the screen (pixels), if it looks down at it.
    pub fn unproject(&self, p: [f32; 2]) -> Option<[f32; 2]> {
        let (s, c) = self.pitch.sin_cos();
        let dx = (p[0] - self.w * 0.5) / self.f;
        let dy = -(p[1] - self.h * 0.5) / self.f;
        // the ray: forward (0, c, -s) + dx right + dy up (0, s, c)
        let ry = c + dy * s;
        let rz = -s + dy * c;
        if rz > -1e-3 {
            return None;
        }
        let k = EYE / -rz;
        Some([self.x + dx * k * self.face, self.y + ry * k * self.face])
    }
}

/// One wave: its bore comes in from the break and runs up the sand as swash.
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// when its swash begins at the mean edge (s)
    pub at: f64,
    /// how far up the sand it runs (m)
    pub reach: f32,
    /// its lobes along the beach
    pub phase: f32,
}

/// How long a swash lasts (up and back, s), and how fast a bore comes in (m/s).
pub const SWASH_S: f32 = 5.5;
pub const BORE_V: f32 = 2.2;

/// The surf: waves a few seconds apart, the last few kept.
pub struct Surf {
    pub waves: Vec<Wave>,
    rng: Rng,
    next: f64,
}

impl Surf {
    pub fn new(seed: u32) -> Surf {
        let mut s = Surf {
            waves: Vec::with_capacity(8),
            rng: Rng(seed),
            next: -12.0,
        };
        while s.next < 4.0 {
            s.add();
        }
        s
    }
    fn add(&mut self) {
        let reach = 0.7 + 1.1 * self.rng.f();
        let phase = self.rng.f() * TAU;
        self.waves.push(Wave {
            at: self.next,
            reach,
            phase,
        });
        self.next += 5.0 + 4.0 * self.rng.f() as f64;
        if self.waves.len() > 6 {
            self.waves.remove(0);
        }
    }
    /// Keeps a wave or two ready beyond `t`.
    pub fn step(&mut self, t: f64) {
        while self.next < t + 9.0 {
            self.add();
        }
    }
    /// The swash's edge at `x` (y, m) at `t`: the highest of the waves running up, lobed along the beach.
    pub fn edge(&self, x: f32, t: f64) -> f32 {
        let mut up = 0.0f32;
        for w in &self.waves {
            let tau = (t - w.at) as f32;
            if (0.0..SWASH_S).contains(&tau) {
                // fast up, slower back (a swash decelerates up the slope, then drains)
                let k = tau / SWASH_S;
                let shape = if k < 0.35 {
                    (k / 0.35 * FRAC_PI_2).sin()
                } else {
                    ((1.0 - k) / 0.65 * FRAC_PI_2).sin().powf(1.4)
                };
                let lobes =
                    1.0 + 0.18 * (x * 1.7 + w.phase).sin() + 0.1 * (x * 4.1 - w.phase).sin();
                up = up.max(w.reach * shape * lobes);
            }
        }
        SHORE + 0.5 - up
    }
    /// Whether the swash is running up now (a wave just arrived) or draining.
    pub fn rising(&self, t: f64) -> bool {
        self.waves.iter().any(|w| {
            let tau = (t - w.at) as f32;
            (0.0..SWASH_S * 0.35).contains(&tau)
        })
    }
    /// The bores on their way in at `t`: each one's line (y, m) and how far through its life it is (0..1).
    pub fn bores(&self, t: f64) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.waves.iter().filter_map(move |w| {
            let ahead = (w.at - t) as f32 * BORE_V;
            let y = SHORE + 0.5 + ahead;
            (ahead > -1.0 && y < BREAK + 6.0).then_some((y, 1.0 - ahead / (BREAK + 6.0 - SHORE)))
        })
    }
}

/// A light the hatchlings can see: where it is on the ground and how bright (a torch at 1 m is as
/// bright as the whole open sky over the sea).
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: [f32; 2],
    pub bright: f32,
}

/// What the hatchlings see all round them, and the rules the switches turn.
pub struct Beach {
    /// [the village keeps its lights off, they head for the lowest brightest sky, the dune stands dark]
    pub on: [bool; 3],
    pub lamps: Vec<Lamp>,
}

pub const RULES: [&str; 3] = [
    "The village keeps its lights off",
    "They head for the lowest, brightest sky",
    "The dune stands dark behind them",
];

/// A direction's bearing from straight out to sea, bin `i` (radians, -π..π).
pub fn bearing(i: usize) -> f32 {
    (i as f32 + 0.5) / BINS as f32 * 2.0 * PI - PI
}

impl Beach {
    pub fn new() -> Beach {
        Beach {
            on: [true; 3],
            lamps: Vec::with_capacity(8),
        }
    }

    /// The horizon's brightness all round a hatchling at `p` (x, y): open sky low over the sea, the dune's
    /// dark silhouette landward (higher the nearer it is), the crescent, and any lamp, falling off with its
    /// distance squared.
    pub fn horizon(&self, p: [f32; 2], out: &mut [f32; BINS]) {
        let back = (p[1] - DUNE_Y).max(0.05) + DUNE_RUN;
        for (i, b) in out.iter_mut().enumerate() {
            let a = bearing(i);
            let c = a.cos();
            // the sea reflects more of the sky's light than land does
            let sea = 1.0 + 0.3 * c.max(0.0);
            let land = if self.on[2] {
                let d = back / (-c).max(0.08);
                let elev = (DUNE_H / d).atan();
                0.7 * (-elev / 0.16).exp()
            } else {
                // flat, the landward sky comes down nearly to the sand: nearly as bright as the sea's
                0.95
            };
            let k = ((c + 0.2) / 0.4).clamp(0.0, 1.0);
            let moon = 0.35 * (-((a - MOON_AZ) / 0.35).powi(2)).exp();
            *b = land + (sea - land) * k * k * (3.0 - 2.0 * k) + moon;
        }
        for l in &self.lamps {
            let (dx, dy) = (l.at[0] - p[0], l.at[1] - p[1]);
            let d2 = dx * dx + dy * dy;
            let a = dx.atan2(dy);
            let lux = l.bright / (d2 + 0.04);
            // a near lamp fills more of the field
            let spread = (0.25 / d2.sqrt().max(0.05)).clamp(0.09, 0.9);
            for (i, b) in out.iter_mut().enumerate() {
                let mut da = bearing(i) - a;
                if da > PI {
                    da -= 2.0 * PI;
                }
                if da < -PI {
                    da += 2.0 * PI;
                }
                *b += lux * (-(da / spread).powi(2)).exp();
            }
        }
    }
}

impl Default for Beach {
    fn default() -> Self {
        Beach::new()
    }
}

/// The village's houses behind the dune, along the beach (x, m; they stand at y = WINDOW_Y).
pub const WINDOW_Y: f32 = -7.0;
pub const WINDOW_EVERY: f32 = 4.5;
/// Where the village's `k`th house stands along the beach (x, m).
pub fn house_x(k: i32) -> f32 {
    k as f32 * WINDOW_EVERY + 1.3 + 1.2 * (hash(k as f32, 0.5) - 0.5)
}
/// A lit window's brightness as the hatchlings see it, and the torch's.
pub const WINDOW_BRIGHT: f32 = 3000.0;
pub const TORCH_BRIGHT: f32 = 60.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sea_is_the_brightest_horizon() {
        let b = Beach::new();
        let mut h = [0.0; BINS];
        b.horizon([0.0, 2.0], &mut h);
        let best = (0..BINS).max_by(|&i, &j| h[i].total_cmp(&h[j])).unwrap();
        assert!(bearing(best).cos() > 0.6, "brightest at {}", bearing(best));
    }

    #[test]
    fn a_point_on_the_sand_comes_back() {
        for c in [
            Camera::new(0.3, 1179.0, 2556.0),
            Camera::landward(0.3, 1179.0, 2556.0),
        ] {
            let (p, _) = c.ground(0.8, 3.0).unwrap();
            let g = c.unproject(p).unwrap();
            assert!(
                (g[0] - 0.8).abs() < 1e-3 && (g[1] - 3.0).abs() < 1e-3,
                "{g:?}"
            );
        }
    }
}
