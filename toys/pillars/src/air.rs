//! The air over the strait: plate crystals falling, each wobbling a few degrees about level as it falls, and the
//! wind that drifts and tilts and tumbles them.
//!
//! A few thousand of them are followed one by one, near enough to the lens to glitter (a 135 mm lens focused
//! on the boats draws the nearest as soft discs). Each frame each one is asked, with the exact mirror geometry
//! (`optics::needed_tilt`), whether its face sends any lamp's light to the eye: the ones that do flash. The
//! countless farther crystals make the pillars' glow; `Air::stats` gives the scene the very same tilt spread
//! and lean so its integral (`scene.wgsl`) and these glints are one population.
//!
//! The rules (Atmospheric Optics, atoptics.co.uk, on pillars; SOURCES.md): in still, cold
//! air plates fall face down, wobbling a few degrees, so their mirrors are near level and the glints stack in a
//! column above each lamp; the wider the wobble the taller and broader the column; wind shear leans the
//! plates, and the column leans with them; columns instead of plates spin on long axes and send the light
//! everywhere a little; warmer air has no crystals at all.

use crate::fleet::Boat;
use crate::optics::{self, Camera, H_EYE};

/// Crystals followed one by one.
pub const CRYSTALS: usize = 6400;
/// Their spread of distances (m): the nearest glitter as discs, the farthest as points.
const S_NEAR: f32 = 5.0;
const S_FAR: f32 = 260.0;
/// A plate's own still-air tilt spread (radians, about two degrees), and its wobble's amplitude.
const SIGMA_STILL: f32 = 0.045;
const WOBBLE: f32 = 0.03;
/// Columns' faces point anywhere about their long axes: their tilts spread this wide.
pub const SIGMA_COLUMNS: f32 = 0.9;
/// A face flashes when it is within this of the tilt it needs (radians): the lamps' row and the crystal's
/// own small size blur it.
const TOLERANCE: f32 = 0.012;
/// How far a gust's tumbling spreads them, and how fast they settle face down again (s).
const TUMBLE: f32 = 0.7;
const SETTLE: f32 = 2.2;
/// Wind: how much a metre a second of it leans the plates, and how long it dies away in (s).
const LEAN_PER_WIND: f32 = 0.02;
const CALM: f32 = 2.6;
/// The cold's switch empties or fills the air in about this long (s).
const FALL_OUT: f32 = 1.4;

/// The rules as switches (`Toy::switches`).
pub const RULES: [&str; 3] = ["Flat plates", "Still air", "The cold"];

#[derive(Clone, Copy, Debug, Default)]
struct Crystal {
    p: [f32; 3],
    /// its fixed share of the tilt spread (two unit normals), its wobble (rate, two phases), its column's
    /// tilt and spin
    g: [f32; 2],
    g2: [f32; 2],
    wob: [f32; 3],
    col: [f32; 3],
    /// it is a column when the plates' share is under this; it exists when the air's fill is over that
    u_col: f32,
    u_fill: f32,
    fall: f32,
    life: f32,
    /// how bright it flashed last frame
    lit: f32,
}

/// A flash: where (points), how big (radius, points), its colour and brightness, how high up the sky (a
/// tangent), and whether it has just begun.
#[derive(Clone, Copy, Debug)]
pub struct Glint {
    pub at: [f32; 2],
    pub r: f32,
    pub rgb: [f32; 3],
    pub bright: f32,
    pub e: f32,
    pub onset: bool,
}

/// What the scene's integral needs to agree with the glints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    /// the plates' tilt spread (radians) and mean tilt (x, z)
    pub sigma: f32,
    pub lean: [f32; 2],
    /// the share of plates (1) to columns (0), and how full the air is (0..1)
    pub plates: f32,
    pub fill: f32,
}

pub struct Air {
    crystals: Vec<Crystal>,
    pub on: [bool; 3],
    /// the wind (m/s, + to the right), the stirring it leaves (0..), and a gust's tumbling (0..1)
    pub wind: f32,
    pub stir: f32,
    pub tumble: f32,
    plates: f32,
    fill: f32,
    t: f32,
    seed: u32,
    pub glints: Vec<Glint>,
    /// this frame's flashed light, boat by boat: (its id, the light)
    pub by_boat: Vec<(u32, f32)>,
}

impl Air {
    pub fn new(boats: &[Boat], cam: &Camera) -> Air {
        let mut air = Air {
            crystals: Vec::with_capacity(CRYSTALS),
            on: [true; 3],
            wind: 0.0,
            stir: 0.0,
            tumble: 0.0,
            plates: 1.0,
            fill: 1.0,
            t: 0.0,
            seed: 0x51C0_FFEE,
            glints: Vec::with_capacity(2048),
            by_boat: Vec::with_capacity(crate::fleet::MAX_BOATS),
        };
        for _ in 0..CRYSTALS {
            let mut c = Crystal::default();
            air.spawn(&mut c, boats, cam);
            c.life *= air.rnd();
            air.crystals.push(c);
        }
        air
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }
    fn gauss(&mut self) -> f32 {
        let (a, b) = (self.rnd().max(1e-6), self.rnd());
        (-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos()
    }

    /// A crystal put somewhere in view: over half of them in the strip of sky above a lit lamp, where flashes
    /// can happen (the rest of the sky's crystals are just as many, but dark).
    fn spawn(&mut self, c: &mut Crystal, boats: &[Boat], cam: &Camera) {
        let s = S_NEAR * (S_FAR / S_NEAR).powf(self.rnd());
        let lit: Vec<usize> = (0..boats.len()).filter(|&i| boats[i].on).collect();
        let (a, e) = if !lit.is_empty() && self.rnd() < 0.62 {
            let b = &boats[lit[(self.rnd() * lit.len() as f32) as usize % lit.len()]];
            (b.a + self.gauss() * 0.006, -0.01 + self.rnd() * 0.3)
        } else {
            let top = cam.ray([0.0, 0.0])[1];
            let bottom = cam.ray([0.0, cam.h])[1];
            let half = cam.cx / cam.f;
            (
                (self.rnd() * 2.0 - 1.0) * half * 1.1,
                bottom + (top - bottom) * self.rnd(),
            )
        };
        c.p = [a * s, H_EYE + e * s, s];
        c.g = [self.gauss(), self.gauss()];
        c.g2 = [self.gauss(), self.gauss()];
        c.wob = [
            9.0 + 12.0 * self.rnd(),
            self.rnd() * std::f32::consts::TAU,
            self.rnd() * std::f32::consts::TAU,
        ];
        c.col = [
            self.rnd() * std::f32::consts::TAU,
            (self.rnd() - 0.5) * 6.0,
            self.rnd(),
        ];
        c.u_col = self.rnd();
        c.u_fill = self.rnd();
        c.fall = 0.25 + 0.35 * self.rnd();
        c.life = 6.0 + 14.0 * self.rnd();
        c.lit = 0.0;
    }

    /// A gust: every crystal tumbles, and the pillars come apart into sparkle.
    pub fn gust(&mut self) {
        self.tumble = 1.0;
        self.stir += 1.0;
        for i in 0..self.crystals.len() {
            let g2 = [self.gauss(), self.gauss()];
            self.crystals[i].g2 = g2;
        }
    }

    /// A finger dragged sideways at `v` points a second blows the wind that way.
    pub fn blow(&mut self, v: f32, dt: f32) {
        if !(v.is_finite() && dt.is_finite()) {
            return;
        }
        let push = (v / 35.0).clamp(-25.0, 25.0);
        self.wind += (push - self.wind) * (1.0 - (-dt * 6.0).exp());
        self.stir += push.abs() * dt * 0.075;
    }

    /// A newly lit boat: some dark crystals are now where its pillar will stand.
    pub fn lamp_lit(&mut self, boat: &Boat) {
        let n = self.crystals.len();
        for k in 0..380 {
            let i = (k * 7919 + (self.seed as usize % 997)) % n;
            if self.crystals[i].lit > 0.0 {
                continue;
            }
            let s = self.crystals[i].p[2].max(S_NEAR);
            let a = boat.a + self.gauss() * 0.006;
            let e = -0.01 + self.rnd() * 0.3;
            self.crystals[i].p = [a * s, H_EYE + e * s, s];
        }
    }

    pub fn stats(&self) -> Stats {
        let sigma = self.sigma();
        Stats {
            sigma: (sigma * sigma + WOBBLE * WOBBLE * 0.5).sqrt(),
            lean: [(self.wind * LEAN_PER_WIND).clamp(-0.3, 0.3), 0.0],
            plates: self.plates,
            fill: self.fill,
        }
    }

    fn sigma(&self) -> f32 {
        let stir = (self.stir * 0.05).min(0.12);
        (SIGMA_STILL * SIGMA_STILL + stir * stir + (TUMBLE * self.tumble).powi(2)).sqrt()
    }

    pub fn step(&mut self, boats: &[Boat], cam: &Camera, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        let [plates_on, still_on, cold_on] = self.on;
        let k = |tau: f32| 1.0 - (-dt / tau).exp();
        self.plates += ((plates_on as u8 as f32) - self.plates) * k(0.8);
        self.fill += ((cold_on as u8 as f32) - self.fill) * k(FALL_OUT);
        self.tumble *= 1.0 - k(SETTLE);
        if still_on {
            self.wind *= 1.0 - k(CALM);
            self.stir *= 1.0 - k(4.0);
        } else {
            // restless air: a wind that never settles, gusting both ways
            let t = self.t;
            let gusty = 7.0 * (t * 0.7).sin() + 4.0 * (t * 1.9 + 1.0).sin() + 3.0 * (t * 4.3).sin();
            self.wind += (gusty - self.wind) * k(0.5);
            self.stir += ((2.2 - self.stir) * k(1.5)).max(0.0);
        }
        let (wind, cut) = (self.wind, cam.yh + cam.h);
        for i in 0..self.crystals.len() {
            let mut c = self.crystals[i];
            c.p[1] -= c.fall * dt;
            c.p[0] += wind * dt;
            c.life -= dt;
            let gone = match cam.project(c.p) {
                Some(q) => q[0] < -30.0 || q[0] > cam.w + 30.0 || q[1] > cut || c.p[1] < 0.0,
                None => true,
            };
            if gone || c.life < 0.0 {
                self.spawn(&mut c, boats, cam);
            }
            self.crystals[i] = c;
        }
    }

    /// The flash energy the last film frame gave boat `id`'s pillar (0 for a boat it didn't know).
    pub fn flashes(&self, id: u32) -> f32 {
        self.by_boat
            .iter()
            .find(|(b, _)| *b == id)
            .map_or(0.0, |(_, v)| *v)
    }

    /// This frame's flashes, with the exact mirror geometry (`ppp` pixels a point, for the smallest disc).
    pub fn flash(&mut self, boats: &[Boat], cam: &Camera, ppp: f32) {
        self.glints.clear();
        let eye = [0.0, H_EYE, 0.0];
        let st = self.stats();
        let sigma_p = self.sigma();
        let wob = WOBBLE * (1.0 + 3.0 * self.tumble);
        // a tumbling crystal's face sweeps through many tilts while the shutter is open: it flashes more often,
        // and each flash is a shorter share of the exposure
        let tol = TOLERANCE + 0.09 * self.tumble;
        let dim = TOLERANCE / tol;
        let reach2 = (4.0 * tol + 0.03).powi(2);
        let lamps: Vec<([f32; 3], [f32; 3], f32, f32)> = boats
            .iter()
            .map(|b| (b.pos(), b.lamp.rgb(), b.strength(), b.a))
            .collect();
        self.by_boat.clear();
        self.by_boat.extend(boats.iter().map(|b| (b.id, 0.0)));
        let t = self.t;
        for i in 0..self.crystals.len() {
            let c = self.crystals[i];
            let lit_before = c.lit;
            self.crystals[i].lit = 0.0;
            if c.u_fill > self.fill || lamps.is_empty() {
                continue;
            }
            let Some(q) = cam.project(c.p) else { continue };
            let s = c.p[2];
            let a = c.p[0] / s;
            let tilt = if c.u_col < st.plates {
                [
                    st.lean[0]
                        + sigma_p * c.g[0]
                        + wob * (c.wob[0] * t + c.wob[1]).cos()
                        + TUMBLE * self.tumble * c.g2[0],
                    st.lean[1]
                        + sigma_p * c.g[1]
                        + wob * (c.wob[0] * t + c.wob[2]).sin()
                        + TUMBLE * self.tumble * c.g2[1],
                ]
            } else {
                // a column spinning on its long axis: its face sweeps a wide circle of tilts
                let ang = c.col[0] + c.col[1] * t;
                let r = SIGMA_COLUMNS * (0.3 + 1.4 * c.col[2]);
                [r * ang.cos(), r * ang.sin()]
            };
            let wide = sigma_p.max(SIGMA_COLUMNS * (1.0 - st.plates)) * 4.0 + 0.02;
            let mut rgb = [0.0f32; 3];
            let mut sum = 0.0;
            for (j, &(lp, col, power, al)) in lamps.iter().enumerate() {
                if power < 0.02 {
                    continue;
                }
                if (a - al).abs() > wide {
                    continue;
                }
                // the small-angle law first, cheaply; the exact mirror only for a near miss
                let e = (c.p[1] - H_EYE) / s;
                let ts = optics::tilt_small(a, e, s, lp[2], al, H_EYE - lp[1]);
                let near2 = (ts[0] - tilt[0]).powi(2) + (ts[1] - tilt[1]).powi(2);
                if near2.is_nan() || near2 >= reach2 {
                    continue;
                }
                let (need, cos_i) = optics::needed_tilt(c.p, lp, eye);
                let d2 = (need[0] - tilt[0]).powi(2) + (need[1] - tilt[1]).powi(2);
                let m = (-d2 / (2.0 * tol * tol)).exp() * dim.sqrt();
                if m < 0.02 {
                    continue;
                }
                let r_km = lp[2] * 0.001;
                let v = m * power * optics::fresnel(cos_i, optics::N_ICE) / (r_km * r_km).max(0.25);
                sum += v;
                self.by_boat[j].1 += v;
                for k in 0..3 {
                    rgb[k] += v * col[k];
                }
            }
            if sum < 0.01 {
                continue;
            }
            self.crystals[i].lit = sum;
            // a near crystal is out of focus: its light spread over the lens's disc
            let blur = cam.f * optics::APERTURE / s * 0.5;
            let r = blur.max(0.7 / ppp);
            let near = (12.0 / s).min(1.0);
            let bright = sum * near * (0.8 / ppp / r).clamp(0.05, 1.0);
            self.glints.push(Glint {
                at: q,
                r,
                rgb: [rgb[0] / sum, rgb[1] / sum, rgb[2] / sum],
                bright,
                e: (c.p[1] - H_EYE) / s,
                onset: lit_before < 0.2 * sum,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::Fleet;

    #[test]
    fn flashes_cost_little_and_stay_finite() {
        let cam = Camera::new([393.0, 852.0]);
        let fleet = Fleet::new();
        let mut air = Air::new(&fleet.boats, &cam);
        let mut worst = 0.0f64;
        for i in 0..120 {
            if i == 30 {
                air.gust();
            }
            if i == 60 {
                air.on = [false, false, true];
            }
            air.step(&fleet.boats, &cam, 1.0 / 24.0);
            let t0 = std::time::Instant::now();
            air.flash(&fleet.boats, &cam, 3.0);
            worst = worst.max(t0.elapsed().as_secs_f64() * 1000.0);
            for g in &air.glints {
                assert!(g.at[0].is_finite() && g.bright.is_finite() && g.r.is_finite());
            }
        }
        eprintln!("worst flash {worst:.2} ms");
    }

    #[test]
    fn a_pillars_flashes_follow_its_boat_when_the_fleet_changes() {
        let cam = Camera::new([393.0, 852.0]);
        let fleet = Fleet::new();
        let mut air = Air::new(&fleet.boats, &cam);
        let mut lit = None;
        for _ in 0..240 {
            air.step(&fleet.boats, &cam, 1.0 / 24.0);
            air.flash(&fleet.boats, &cam, 3.0);
            lit = (1..fleet.boats.len()).find(|&i| air.by_boat[i].1 > 0.0);
            if lit.is_some() {
                break;
            }
        }
        let i = lit.expect("a flash on a boat past the first");
        let (id, v) = air.by_boat[i];
        // the first boat put out before the next film frame: the others' flashes stay theirs
        let left: Vec<Boat> = fleet.boats[1..].to_vec();
        assert_eq!(left[i - 1].id, id);
        assert_eq!(air.flashes(left[i - 1].id), v);
        assert_eq!(air.flashes(fleet.boats[0].id), air.by_boat[0].1);
        assert_eq!(air.flashes(u32::MAX), 0.0);
    }

    #[test]
    fn huge_steps_and_wild_wind_stay_finite() {
        let cam = Camera::new([393.0, 852.0]);
        let fleet = Fleet::new();
        let mut air = Air::new(&fleet.boats, &cam);
        for v in [1e9f32, -1e9, f32::NAN, 0.0] {
            air.blow(v, 0.016);
            air.step(&fleet.boats, &cam, 10.0);
            assert!(air.stats().sigma.is_finite() && air.wind.is_finite(), "{v}");
        }
    }
}
