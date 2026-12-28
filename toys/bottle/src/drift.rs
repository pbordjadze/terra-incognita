//! Where a bottle goes: the North Atlantic's surface currents month by month, the eddies that scatter bottles
//! thrown together, and the coast where it washes up.
//!
//! The currents are the NOAA Global Drifter Program's monthly climatology (`OceanCurrents.png`, its layout in
//! tools/ocean/build.py's docstring): half-degree cells, each month's mean placed at mid-month and blended
//! between months by the date, sampled bilinearly, stepped by the midpoint rule every three hours. The eddies are
//! a random flight on top (each component of the eddy velocity an Ornstein-Uhlenbeck process): a Lagrangian
//! integral time of 2 days and a diffusivity of about 2,000 m²/s, Colin de Verdière's from surface drifters in
//! the eastern North Atlantic (1983), seeded by the bottle's own throw so every reader's bottle goes the same way.
//! No wind: like Albert I's floats ("weighted in a manner to prevent any part of their bulk emerging from the
//! water and catching the wind"), and the climatology is already the water a drogued drifter followed.
//! The coast is the globe's (`geo.png`'s signed distance, land positive): a step that ends on land ends there.
//!
//! Only the North Atlantic is kept (`WEST..EAST`, `SOUTH..NORTH`); a bottle that leaves it stops at its edge.

/// The chart: longitudes and latitudes kept (degrees).
pub const WEST: f64 = -100.0;
pub const EAST: f64 = 20.0;
pub const SOUTH: f64 = -5.0;
pub const NORTH: f64 = 80.0;

/// The coast is kept further east and north, for the background's far shore (Europe, Africa, the Arctic).
const COAST_EAST: f64 = 70.0;
const COAST_NORTH: f64 = 85.0;

/// A step of the drift (seconds), and steps a day.
pub const STEP: f64 = 3.0 * 3600.0;
pub const PER_DAY: u32 = 8;
/// The longest a bottle drifts (days): about three years, as Albert I's longest-drifting floats came back after
/// four and five.
pub const MOST_DAYS: u32 = 1096;
pub const MOST_STEPS: u32 = MOST_DAYS * PER_DAY;

/// The eddies: velocity spread (m/s) and Lagrangian time (s); sigma² T is the diffusivity (~2,100 m²/s).
const EDDY_SIGMA: f64 = 0.11;
const EDDY_T: f64 = 2.0 * 86_400.0;
const M_PER_DEG: f64 = 111_195.0;

// the currents' sheet (tools/ocean/build.py)
const SHEET_TILE: [usize; 2] = [722, 362];
const CELL: f64 = 0.5;
// the coast's sheet (tools/globe/build.py), 4096 x 2048 from 180 W, 90 N
const GEO_W: usize = 4096;
const GEO_PX: f64 = 360.0 / GEO_W as f64;

/// What the rules are now (the switches).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    pub currents: bool,
    pub eddies: bool,
    pub ashore: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            currents: true,
            eddies: true,
            ashore: true,
        }
    }
}

/// The North Atlantic's currents and coast, cut from the globe's sheets.
pub struct Sea {
    /// cells across and down, from `WEST`, `NORTH` (cell centres at +0.25°)
    nx: usize,
    ny: usize,
    /// east and north velocity (m/s), month-major
    u: Vec<f32>,
    v: Vec<f32>,
    /// the coast's signed distance in eighths of a pixel of geo.png (land positive), from `WEST`, `NORTH`
    gw: usize,
    gh: usize,
    coast: Vec<i16>,
    g0: [usize; 2],
}

fn decode_speed(c: u8) -> f32 {
    let s = (c as f32 - 128.0) / 127.0;
    s.signum() * 2.0 * s * s
}

impl Sea {
    /// From the two sheets as decoded RGB(A) pixels: `currents` OceanCurrents.png, `geo` geo.png.
    pub fn new(
        currents: &[u8],
        cw: usize,
        cch: usize,
        geo: &[u8],
        gw_all: usize,
        gch: usize,
    ) -> anyhow::Result<Sea> {
        anyhow::ensure!(
            cw == SHEET_TILE[0] * 4 && currents.len() >= cw * SHEET_TILE[1] * 3 * cch,
            "the currents' sheet is not 4 x 3 months"
        );
        anyhow::ensure!(
            gw_all == GEO_W && geo.len() >= GEO_W * GEO_W / 2 * gch,
            "the coast's sheet is not 4096 x 2048"
        );
        let i0 = ((WEST + 180.0) / CELL) as usize;
        let j0 = ((90.0 - NORTH) / CELL) as usize;
        let nx = ((EAST - WEST) / CELL) as usize;
        let ny = ((NORTH - SOUTH) / CELL) as usize;
        let mut u = Vec::with_capacity(12 * nx * ny);
        let mut v = Vec::with_capacity(12 * nx * ny);
        for m in 0..12 {
            let (tx, ty) = ((m % 4) * SHEET_TILE[0], (m / 4) * SHEET_TILE[1]);
            for j in 0..ny {
                for i in 0..nx {
                    let p = ((ty + j0 + j + 1) * cw + tx + i0 + i + 1) * cch;
                    u.push(decode_speed(currents[p]));
                    v.push(decode_speed(currents[p + 1]));
                }
            }
        }
        let gx0 = ((WEST + 180.0) / GEO_PX) as usize;
        let gy0 = ((90.0 - COAST_NORTH) / GEO_PX) as usize;
        let gw = ((COAST_EAST - WEST) / GEO_PX).ceil() as usize + 2;
        let gh = ((COAST_NORTH - SOUTH) / GEO_PX).ceil() as usize + 2;
        let mut coast = Vec::with_capacity(gw * gh);
        for y in 0..gh {
            for x in 0..gw {
                let p = ((gy0 + y).min(GEO_W / 2 - 1) * GEO_W + (gx0 + x) % GEO_W) * gch;
                let (fine, coarse) = (geo[p], geo[p + 1]);
                // the fine distance where it is not saturated, else the coarse one (both in pixels)
                let d = if fine > 0 && fine < 255 {
                    (fine as f32 - 128.0) / 8.0
                } else {
                    (coarse as f32 - 128.0) * 2.0
                };
                coast.push((d * 8.0).round() as i16);
            }
        }
        Ok(Sea {
            nx,
            ny,
            u,
            v,
            gw,
            gh,
            coast,
            g0: [gx0, gy0],
        })
    }

    /// The coast's cut, for the background's painting: the signed distance (pixels of geo.png, land positive),
    /// its size, and where it starts (lon, lat of its first pixel's corner).
    pub fn coast(&self) -> (&[i16], [usize; 2], [f64; 2]) {
        (
            &self.coast,
            [self.gw, self.gh],
            [
                self.g0[0] as f64 * GEO_PX - 180.0,
                90.0 - self.g0[1] as f64 * GEO_PX,
            ],
        )
    }

    /// The current (m/s east, north) at a place in a month (`m` in 0..12).
    fn month(&self, m: usize, lon: f64, lat: f64) -> [f64; 2] {
        let x = ((lon - WEST) / CELL - 0.5).clamp(0.0, (self.nx - 1) as f64);
        let y = ((NORTH - lat) / CELL - 0.5).clamp(0.0, (self.ny - 1) as f64);
        let (i, j) = (x.floor() as usize, y.floor() as usize);
        let (i1, j1) = ((i + 1).min(self.nx - 1), (j + 1).min(self.ny - 1));
        let (fx, fy) = (x - i as f64, y - j as f64);
        let base = m * self.nx * self.ny;
        let at = |f: &[f32], i: usize, j: usize| f[base + j * self.nx + i] as f64;
        let mix = |f: &[f32]| {
            let a = at(f, i, j) * (1.0 - fx) + at(f, i1, j) * fx;
            let b = at(f, i, j1) * (1.0 - fx) + at(f, i1, j1) * fx;
            a * (1.0 - fy) + b * fy
        };
        [mix(&self.u), mix(&self.v)]
    }

    /// The current at a place and a time (seconds since 1970), the months blended by the date.
    pub fn current(&self, lon: f64, lat: f64, t: f64) -> [f64; 2] {
        let m = month_of(t);
        let a = m.floor();
        let f = m - a;
        let m0 = (a as i64).rem_euclid(12) as usize;
        let m1 = (m0 + 1) % 12;
        let (c0, c1) = (self.month(m0, lon, lat), self.month(m1, lon, lat));
        [c0[0] * (1.0 - f) + c1[0] * f, c0[1] * (1.0 - f) + c1[1] * f]
    }

    /// The coast's signed distance at a place, in pixels of geo.png (about 9.8 km at the equator; land positive).
    pub fn shore(&self, lon: f64, lat: f64) -> f64 {
        let x = ((lon + 180.0) / GEO_PX - self.g0[0] as f64 - 0.5).clamp(0.0, (self.gw - 2) as f64);
        let y = ((90.0 - lat) / GEO_PX - self.g0[1] as f64 - 0.5).clamp(0.0, (self.gh - 2) as f64);
        let (i, j) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        let at = |i: usize, j: usize| self.coast[j * self.gw + i] as f64 / 8.0;
        let a = at(i, j) * (1.0 - fx) + at(i + 1, j) * fx;
        let b = at(i, j + 1) * (1.0 - fx) + at(i + 1, j + 1) * fx;
        a * (1.0 - fy) + b * fy
    }

    pub fn is_land(&self, lon: f64, lat: f64) -> bool {
        self.shore(lon, lat) > 0.0
    }

    /// The nearest sea to a place, within about `reach` km, or None: a throw from a beach goes in off it.
    pub fn seaward(&self, lon: f64, lat: f64, reach: f64) -> Option<(f64, f64)> {
        if !self.is_land(lon, lat) && self.shore(lon, lat) < -1.0 {
            return Some((lon, lat));
        }
        let rings = (reach / 10.0).ceil().max(1.0) as i32;
        for r in 1..=rings {
            let d = r as f64 * 10_000.0 / M_PER_DEG;
            let mut best: Option<(f64, f64, f64)> = None;
            for k in 0..24 {
                let a = k as f64 * std::f64::consts::TAU / 24.0;
                let (la, lo) = (
                    lat + d * a.sin(),
                    lon + d * a.cos() / lat.to_radians().cos().max(0.2),
                );
                let s = self.shore(lo, la);
                if s < -1.0 && best.is_none_or(|b| s < b.2) {
                    best = Some((lo, la, s));
                }
            }
            if let Some((lo, la, _)) = best {
                return Some((lo, la));
            }
        }
        None
    }
}

/// The month at a time as a number (0.0 the middle of January … 11.0 the middle of December, 11.5 to 12.0
/// blending December into January), from a mean Gregorian year.
pub fn month_of(t: f64) -> f64 {
    let year = 365.2425 * 86_400.0;
    let frac = (t / year).rem_euclid(1.0);
    frac * 12.0 - 0.5
}

/// A small deterministic random stream (splitmix64).
#[derive(Clone, Copy, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn unit(&mut self) -> f64 {
        (self.draw() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Two independent normal numbers (Box-Muller).
    pub fn normal2(&mut self) -> [f64; 2] {
        let a = self.unit().max(1e-12);
        let b = self.unit();
        let r = (-2.0 * a.ln()).sqrt();
        let t = std::f64::consts::TAU * b;
        [r * t.cos(), r * t.sin()]
    }
}

/// How a bottle's drift ended, if it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// still afloat
    Afloat,
    /// on the shore after this many steps
    Ashore(u32),
    /// out of the chart after this many steps
    Away(u32),
}

/// One bottle drifting from where and when it was thrown: its place each step, the track a point a day.
#[derive(Clone, Debug)]
pub struct Drift {
    pub start: (f64, f64),
    pub t0: f64,
    seed: u64,
    rng: Rng,
    /// steps taken, where it is and where it was a step before
    pub steps: u32,
    pub at: (f64, f64),
    pub was: (f64, f64),
    eddy: [f64; 2],
    pub end: End,
    /// a point a day, from the throw (lon, lat as f32)
    pub track: Vec<[f32; 2]>,
    rules: Rules,
}

impl Drift {
    pub fn new(lon: f64, lat: f64, t0: f64, seed: u64, rules: Rules) -> Drift {
        let mut rng = Rng(seed ^ 0x0005_EAB0_771E);
        let [a, b] = rng.normal2();
        Drift {
            start: (lon, lat),
            t0,
            seed,
            rng,
            steps: 0,
            at: (lon, lat),
            was: (lon, lat),
            eddy: [a * EDDY_SIGMA, b * EDDY_SIGMA],
            end: End::Afloat,
            track: vec![[lon as f32, lat as f32]],
            rules,
        }
    }

    /// The same throw drifted again under other rules (from the start: a switch changes the whole history).
    pub fn again(&self, rules: Rules) -> Drift {
        Drift::new(self.start.0, self.start.1, self.t0, self.seed, rules)
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The velocity of the water at a place and time under the rules (m/s), without the eddy.
    fn water(&self, sea: &Sea, lon: f64, lat: f64, t: f64) -> [f64; 2] {
        if self.rules.currents {
            sea.current(lon, lat, t)
        } else {
            [0.0, 0.0]
        }
    }

    /// One step of three hours.
    pub fn step(&mut self, sea: &Sea) {
        if self.end != End::Afloat {
            return;
        }
        let t = self.t0 + self.steps as f64 * STEP;
        let (lon, lat) = self.at;
        // the eddy's velocity: an Ornstein-Uhlenbeck process, kept for days
        let keep = (-STEP / EDDY_T).exp();
        let kick = EDDY_SIGMA * (1.0 - keep * keep).sqrt();
        let n = self.rng.normal2();
        self.eddy = [
            self.eddy[0] * keep + kick * n[0],
            self.eddy[1] * keep + kick * n[1],
        ];
        let eddy = if self.rules.eddies {
            self.eddy
        } else {
            [0.0, 0.0]
        };
        let to_deg = |v: [f64; 2], lat: f64, dt: f64| {
            (
                v[0] * dt / (M_PER_DEG * lat.to_radians().cos().max(0.05)),
                v[1] * dt / M_PER_DEG,
            )
        };
        // the midpoint rule for the mean flow
        let w0 = self.water(sea, lon, lat, t);
        let (hx, hy) = to_deg(w0, lat, STEP * 0.5);
        let w1 = self.water(sea, lon + hx, lat + hy, t + STEP * 0.5);
        let v = [w1[0] + eddy[0], w1[1] + eddy[1]];
        let (dx, dy) = to_deg(v, lat + hy, STEP);
        let next = (lon + dx, lat + dy);
        self.steps += 1;
        self.was = self.at;
        if !(WEST..EAST).contains(&next.0) || !(SOUTH..NORTH).contains(&next.1) {
            self.at = (next.0.clamp(WEST, EAST), next.1.clamp(SOUTH, NORTH));
            self.end = End::Away(self.steps);
        } else if sea.is_land(next.0, next.1) {
            if self.rules.ashore {
                self.at = landfall(sea, self.at, next);
                self.end = End::Ashore(self.steps);
            } else {
                // kept off the shore: it stays where it was and the eddy turns it back
                self.eddy = [-self.eddy[0], -self.eddy[1]];
            }
        } else {
            self.at = next;
        }
        if self.steps.is_multiple_of(PER_DAY) || self.end != End::Afloat {
            self.track.push([self.at.0 as f32, self.at.1 as f32]);
        }
    }

    /// Steps it on toward `steps` (capped at `MOST_STEPS`), at most `budget` of them; how many it took.
    pub fn advance(&mut self, sea: &Sea, steps: u32, budget: u32) -> u32 {
        let goal = steps.min(MOST_STEPS);
        let mut n = 0;
        while self.steps < goal && n < budget && self.end == End::Afloat {
            self.step(sea);
            n += 1;
        }
        n
    }

    /// The steps from the throw to a time (0 before it).
    pub fn steps_to(&self, t: f64) -> u32 {
        (((t - self.t0) / STEP).max(0.0).floor() as u64).min(MOST_STEPS as u64) as u32
    }

    /// Whether it has been stepped as far as a time asks (or has ended).
    pub fn done_to(&self, t: f64) -> bool {
        self.end != End::Afloat || self.steps >= self.steps_to(t)
    }

    /// Where it is at a time between its last two steps (a smooth place, not a jump each three hours).
    pub fn place(&self, t: f64) -> (f64, f64) {
        if self.end != End::Afloat || self.steps == 0 {
            return self.at;
        }
        let f = ((t - self.t0) / STEP - (self.steps - 1) as f64).clamp(0.0, 1.0);
        (
            self.was.0 + (self.at.0 - self.was.0) * f,
            self.was.1 + (self.at.1 - self.was.1) * f,
        )
    }

    /// Days afloat (to the landfall, if it beached).
    pub fn days(&self) -> f64 {
        self.steps as f64 / PER_DAY as f64
    }
}

/// Where the coast is between a place at sea and one on land (bisection on the coast's distance).
fn landfall(sea: &Sea, wet: (f64, f64), dry: (f64, f64)) -> (f64, f64) {
    let (mut a, mut b) = (wet, dry);
    for _ in 0..12 {
        let m = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        if sea.is_land(m.0, m.1) {
            b = m;
        } else {
            a = m;
        }
    }
    b
}

/// The great-circle distance between two places (km).
pub fn km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, la2) = (a.1.to_radians(), b.1.to_radians());
    let dl = (b.0 - a.0).to_radians();
    let h = ((la2 - la1) * 0.5).sin().powi(2) + la1.cos() * la2.cos() * (dl * 0.5).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().min(1.0).asin()
}

#[cfg(test)]
#[path = "drift_tests.rs"]
mod tests;
