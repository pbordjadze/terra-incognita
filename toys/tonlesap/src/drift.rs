//! What moves on the river, and so blurs on the plate: rafts of floating plants carried by the current
//! (they show which way it runs), sampans rowed across it, the long racing boats of the Water Festival in
//! November, and a woman walking the veranda of the near house. The houses, their stilts, the man sitting
//! still and the far bank are fixed (`scene.wgsl`); only these come in the uniform.
//!
//! The world is metres: `x` across the view (positive to the right, downstream toward Phnom Penh and the
//! Mekong), `z` away from the camera, elevations above the dry season's low water. The camera stands on a
//! house's platform (`EYE` up, over the highest flood), looking across the water at the village opposite.

/// The camera's elevation (metres above the dry season's low water).
pub const EYE: f32 = 11.5;
/// The horizon's height on the plate (a share of its height from the top) and the lens's focal length in
/// plate heights.
pub const HORIZON: f32 = 0.38;
pub const FOCAL: f32 = 1.5;

/// Rafts of floating plants.
pub const CLUMPS: usize = 20;
/// Sampans.
pub const BOATS: usize = 2;
/// Slots in the uniform: the clumps, the sampans, the racing boat, the walker.
pub const SLOTS: usize = CLUMPS + BOATS + 2;
/// Where the racing boat and the walker sit among them.
pub const RACER: usize = CLUMPS + BOATS;
pub const WALKER: usize = RACER + 1;

/// The Water Festival's days of the year (early to mid November, round the full moon of Kadeuk; the moon's
/// date moves each year, so this is a typical span).
const FESTIVAL: (f64, f64) = (306.0, 320.0);
/// The racing boat's speed (m/s) and length (m).
const RACE_SPEED: f32 = 5.5;
pub const RACE_LENGTH: f32 = 24.0;
const RACE_Z: f32 = 40.0;
/// The nearest and farthest a raft drifts (metres away).
const NEAR: f32 = 5.0;
const FAR: f32 = 78.0;
/// The shown current (m/s) below which the river counts as near its turn, and how far past the plate's edge
/// a raft is kept then (metres).
const SLACK: f32 = 1.0;
const LINGER: f32 = 10.0;
/// The middle distance the rafts keep to (metres away): none close enough to fill the plate's foot.
const MIDDLE: f32 = 7.0;
const DISTANT: f32 = 45.0;
/// How far a raft reaches from its middle, for its size (metres): it is out of sight past this.
const REACH: f32 = 1.9;
/// How much quicker than the water the drift is shown (the year runs a month in seven and a half seconds;
/// at the water's own pace a raft would barely cross the plate before the river turned).
const SHOWN: f32 = 1.6;
/// The carried distance wraps here (metres; the scattered plants jump once in about an hour).
const CARRIED: f64 = 4096.0;

/// A small deterministic random stream (no clock, no global state: the same seed, the same river).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// Half the plate's width at distance `z`, in metres, for a plate `aspect` wide over high.
pub fn half_width(z: f32, aspect: f32) -> f32 {
    0.5 * aspect * z / FOCAL
}

/// Where a point of the plate (`u` across from the centre, `v` down from the top, both in plate heights)
/// meets the water at level `level`: (x, z), or None above the horizon.
pub fn on_water(u: f32, v: f32, level: f32) -> Option<[f32; 2]> {
    let t = (v - HORIZON) / FOCAL;
    if t <= 1e-3 {
        return None;
    }
    let z = (EYE - level).max(0.5) / t;
    Some([u * z / FOCAL, z])
}

/// The nearest water the plate shows at level `level` (metres away): where its foot meets the water.
pub fn nearest(level: f32) -> f32 {
    ((EYE - level).max(0.5) * FOCAL / (1.0 - HORIZON)).max(NEAR)
}

/// The current at distance `z` for a current `c` mid-river: slower near the banks.
pub fn current_at(z: f32, c: f32) -> f32 {
    let mid = ((z - NEAR) / (FAR - NEAR)).clamp(0.0, 1.0);
    c * (0.55 + 0.45 * (std::f32::consts::PI * mid).sin())
}

#[derive(Clone, Copy, Default)]
struct Raft {
    x: f32,
    z: f32,
    size: f32,
    seed: f32,
}

#[derive(Clone, Copy, Default)]
struct Boat {
    x: f32,
    z: f32,
    /// which way it is rowed across (+1 right, -1 left)
    way: f32,
    /// the stroke's phase (turns)
    stroke: f32,
    seed: f32,
}

pub struct Drift {
    rafts: [Raft; CLUMPS],
    boats: [Boat; BOATS],
    racer: Option<f32>,
    raced: i64,
    walker: f32,
    /// how far the current has carried the water mid-river (metres, wrapped): the small plants scattered
    /// on it (`scene.wgsl`) ride it
    carried: f64,
    rng: Rng,
    /// a raft the reader dropped, waiting for its splash to be heard (pan -1..1)
    pub dropped: Option<f32>,
    /// a stroke of an oar that has just bitten (pan), for the sound
    pub strokes: Vec<f32>,
}

impl Drift {
    pub fn new(seed: u64, aspect: f32) -> Drift {
        let mut rng = Rng::new(seed);
        let mut rafts = [Raft::default(); CLUMPS];
        for (i, r) in rafts.iter_mut().enumerate() {
            let band = (i as f32 + rng.unit()) / CLUMPS as f32;
            let near = (nearest(9.0) + 1.0).max(MIDDLE);
            let z = near + (DISTANT - near) * band.powf(1.5);
            *r = Raft {
                x: rng.range(-1.0, 1.0) * half_width(z, aspect),
                z,
                size: rng.range(0.35, 0.8),
                seed: rng.unit(),
            };
        }
        let mut boats = [Boat::default(); BOATS];
        for (i, b) in boats.iter_mut().enumerate() {
            let z = [26.0, 52.0][i];
            *b = Boat {
                x: [-0.35, 0.5][i] * half_width(z, aspect),
                z,
                way: [1.0, -1.0][i],
                stroke: rng.unit(),
                seed: rng.unit(),
            };
        }
        Drift {
            rafts,
            boats,
            racer: None,
            raced: -1,
            walker: 0.3,
            carried: 0.0,
            rng,
            dropped: None,
            strokes: Vec::with_capacity(4),
        }
    }

    /// A distance for raft `i`'s next raft: each raft keeps to its own band of the water, more bands near
    /// than far (the near water is the plate's lower half; a near raft crosses it quickly, so the bands,
    /// not chance, keep it full), never nearer than the plate's foot meets the water at level `level` (it
    /// drops in the dry season).
    fn nearish(&mut self, i: usize, level: f32) -> f32 {
        let near = (nearest(level) + 1.0).max(MIDDLE);
        let band = (i as f32 + self.rng.unit()) / CLUMPS as f32;
        near + (DISTANT - near) * band.powf(1.5)
    }

    /// Drops a raft of plants on the water at (x, z).
    pub fn drop(&mut self, at: [f32; 2], aspect: f32) {
        // the raft farthest off the plate (or the oldest) is the one moved
        let mut worst = 0;
        let mut score = f32::MIN;
        for (i, r) in self.rafts.iter().enumerate() {
            let s = r.x.abs() / half_width(r.z, aspect).max(1.0);
            if s > score {
                score = s;
                worst = i;
            }
        }
        let z = at[1].clamp(NEAR * 0.8, FAR * 1.2);
        self.rafts[worst] = Raft {
            x: at[0],
            z,
            size: self.rng.range(0.6, 1.0),
            seed: self.rng.unit(),
        };
        self.dropped = Some((at[0] / half_width(z, aspect).max(1.0)).clamp(-1.0, 1.0));
    }

    /// Moves everything on by `dt` seconds in a current of `current` m/s (positive backward, up into the
    /// lake, which runs left on the plate) on year-day `day`.
    pub fn step(&mut self, dt: f32, current: f32, day: f64, aspect: f32, level: f32) {
        // the plate's x runs downstream; the year runs fast, so the drift is shown quicker than the water
        let c = -current * SHOWN;
        self.carried = (self.carried + c as f64 * dt as f64).rem_euclid(CARRIED);
        for i in 0..CLUMPS {
            let r = self.rafts[i];
            let x = r.x + current_at(r.z, c) * dt;
            self.rafts[i].x = x;
            // near the turn the current is weak: a raft just gone past the edge is kept, to come back past
            // the same houses once the river turns, and a new one comes in already inside the plate
            let slow = 1.0 - (c.abs() / SLACK).min(1.0);
            if x.abs() > half_width(r.z, aspect) + REACH * r.size + LINGER * slow
                || r.z < nearest(level) - REACH * r.size
            {
                // off the plate (or below its foot, the water having fallen): a new raft comes in from
                // upstream, just out of sight
                let z = self.nearish(i, level);
                // small rafts of hyacinth, broken off and drifting
                let size = self.rng.range(0.35, 0.8);
                let w = half_width(z, aspect) + REACH * size
                    - slow * (REACH * size + 0.3 * half_width(z, aspect));
                self.rafts[i] = Raft {
                    x: if c >= 0.0 { -w } else { w },
                    z,
                    size,
                    seed: self.rng.unit(),
                };
            }
        }
        for b in self.boats.iter_mut() {
            let before = b.stroke;
            // rowed across at a walking pace, carried by the current as well
            b.stroke = (b.stroke + dt * 0.55).fract();
            if b.stroke < before {
                self.strokes
                    .push((b.x / half_width(b.z, aspect)).clamp(-1.0, 1.0));
            }
            let pull = 0.6 + 0.6 * (std::f32::consts::TAU * b.stroke).sin().max(0.0);
            b.x += (b.way * pull * 0.5 + current_at(b.z, c)) * dt;
            let w = half_width(b.z, aspect) + 6.0;
            if b.x.abs() > w {
                b.way = -b.x.signum();
                b.x = b.x.signum() * w;
                b.z = self.rng.range(22.0, 62.0);
                b.seed = self.rng.unit();
            }
        }
        self.strokes.truncate(4);
        self.race(dt, day, aspect);
        // the woman on the veranda walks to and fro
        self.walker = (self.walker + dt * 0.045).fract();
    }

    fn race(&mut self, dt: f32, day: f64, aspect: f32) {
        let z = RACE_Z;
        let w = half_width(z, aspect) + RACE_LENGTH;
        let year_day = day.rem_euclid(365.0);
        let round = day.div_euclid(365.0) as i64 * 400 + (year_day / 3.0) as i64;
        if self.racer.is_none()
            && (FESTIVAL.0..FESTIVAL.1).contains(&year_day)
            && round != self.raced
        {
            // a boat each three days of the festival, rowed down to the palace
            self.racer = Some(-w);
            self.raced = round;
        }
        if let Some(x) = self.racer.as_mut() {
            *x += RACE_SPEED * dt;
            if *x > w {
                self.racer = None;
            }
        }
    }

    /// Whether a racing boat is passing (for the drum).
    pub fn racing(&self) -> bool {
        self.racer.is_some()
    }

    /// The uniform's slots: each raft (x, z, size, seed), each sampan (x, z, way * stroke phase, seed), the
    /// racing boat (x, z, length, 1 if passing) and the walker (her place along the veranda 0..1).
    pub fn slots(&self) -> [[f32; 4]; SLOTS] {
        let mut out = [[0.0; 4]; SLOTS];
        for (o, r) in out.iter_mut().zip(self.rafts.iter()) {
            *o = [r.x, r.z, r.size, r.seed];
        }
        for (i, b) in self.boats.iter().enumerate() {
            out[CLUMPS + i] = [b.x, b.z, b.way * (1.0 + b.stroke), b.seed];
        }
        out[RACER] = match self.racer {
            Some(x) => [x, RACE_Z, RACE_LENGTH, 1.0],
            None => [0.0, RACE_Z, RACE_LENGTH, 0.0],
        };
        // to and fro: a triangle wave, eased at the turns
        let s = self.walker * 2.0;
        let along = if s < 1.0 { s } else { 2.0 - s };
        out[WALKER] = [
            along * along * (3.0 - 2.0 * along),
            self.carried as f32,
            0.0,
            0.0,
        ];
        out
    }

    /// Back to the start for a restore, keeping the stream going.
    pub fn sanitise(&mut self, aspect: f32) {
        for r in self.rafts.iter_mut() {
            if !r.x.is_finite() || !r.z.is_finite() {
                r.z = NEAR;
                r.x = 0.0;
            }
            if !self.carried.is_finite() {
                self.carried = 0.0;
            }
            r.x = r.x.clamp(
                -half_width(r.z, aspect) - 4.0,
                half_width(r.z, aspect) + 4.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rafts_drift_left_when_the_river_runs_backward() {
        let mut d = Drift::new(3, 0.46);
        let before: f32 = d.slots()[..CLUMPS].iter().map(|s| s[0]).sum();
        for _ in 0..10 {
            d.step(0.1, 1.0, 200.0, 0.46, 8.0);
        }
        let after: f32 = d.slots()[..CLUMPS].iter().map(|s| s[0]).sum();
        assert!(after < before);
    }

    #[test]
    fn a_tap_meets_the_water_below_the_horizon() {
        assert!(on_water(0.0, HORIZON - 0.1, 2.0).is_none());
        let [x, z] = on_water(0.1, 0.6, 2.0).unwrap();
        assert!(x > 0.0 && z > 5.0 && z < 80.0, "{x} {z}");
    }
}
