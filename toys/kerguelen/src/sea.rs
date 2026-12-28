//! The sea round Kerguelen: the Antarctic Circumpolar Current split by the plateau, eddies shed downstream,
//! and two things carried in the water, dissolved iron and the phytoplankton it lets grow.
//!
//! The map is the toy's own (tools/toys/kerguelen/build.py): a flat map of 1112 x 2004 km turned so the
//! current runs down the phone, x across (south on the left, north on the right), y down (east). The
//! simulation runs on 8 km cells, ten steps a second, a toy second being `DAYS_PER_S` days.
//!
//! The current is a streamfunction of three eastward jets whose paths follow the published circulation
//! (Park et al. 2008, as Mongin et al. 2008 summarise it): the Subantarctic Front north of the islands, the
//! Polar Front through the trough just south of them, turning north beyond the plateau, and a weaker jet
//! south of Heard Island; over the plateau itself the water is slow (2 to 8 cm/s measured), drifting north.
//! Eddies are drifting vortices, shed along the fronts downstream, and a finger's stroke makes a pair.
//!
//! The bloom: iron enters where glacial and river water reaches the coast (van der Merwe et al. 2015) and
//! where tides stir the plateau's floor (Park et al. 2008a); phytoplankton grow on it towards a ceiling, use
//! it up, and fall back to the open sea's low level where it is gone (the Southern Ocean's high-nutrient,
//! low-chlorophyll water). The rates are drawn to make the season's shape in a few minutes, not measured.

/// The fine map's cells (4 km) and the simulation's (8 km).
pub const FX: usize = 278;
pub const FY: usize = 501;
pub const SX: usize = 139;
pub const SY: usize = 250;
pub const CELL_KM: f32 = 8.0;
/// The map's size (km).
pub const W_KM: f32 = 1112.0;
pub const H_KM: f32 = 2004.0;
/// Days a toy second.
pub const DAYS_PER_S: f32 = 2.5;
/// Simulation steps a toy second, and the parts a step is done in.
pub const STEPS_HZ: f64 = 10.0;
pub const PARTS: u32 = 4;

/// The sea's rules, as switches.
pub const RULES: [&str; 3] = [
    "Iron from shore and shallows",
    "The current carries it",
    "Eddies stir it",
];
pub const IRON: usize = 0;
pub const CURRENT: usize = 1;
pub const EDDIES: usize = 2;

/// Chlorophyll (mg per m³) where there is no iron, and the most a bloom reaches.
pub const CHL0: f32 = 0.25;
const CHL_MAX: f32 = 4.0;
/// Phytoplankton's growth at plenty of iron (per day), the iron half-saturation, mortality (per day).
const MU: f32 = 0.7;
const KF: f32 = 0.12;
const MORT: f32 = 0.06;
/// Iron used per unit of chlorophyll grown, its loss (per day) and the open sea's level.
const USE: f32 = 0.16;
const LOSS: f32 = 0.025;
const FE0: f32 = 0.02;
/// With no iron coming in, what is left is used and sinks out this much faster (per day): drawn, so the
/// switch shows within seconds.
const LOSS_OFF: f32 = 0.8;
/// And with none coming in, the bloom is grazed and sinks faster too (per day): it fades in a few seconds.
const MORT_OFF: f32 = 0.3;
/// Iron from the shore (rate per day, within this many km) and from the plateau (above this depth, m).
const SHORE_RATE: f32 = 0.7;
const SHORE_KM: f32 = 22.0;
const SHELF_RATE: f32 = 0.035;
const SHELF_M: f32 = 1000.0;
/// The most eddies at once.
pub const MAX_EDDIES: usize = 26;

/// Where on the map (km) a latitude and longitude falls, and back.
pub fn km_of(lon: f32, lat: f32) -> [f32; 2] {
    [(lat + 55.0) * 111.2, (lon - 65.0) * 71.56]
}

#[derive(Clone, Copy, Debug)]
pub struct Eddy {
    pub p: [f32; 2],
    /// core radius (km), top swirl speed (km a day, + anticlockwise on the map), age and life (days)
    pub a: f32,
    pub s: f32,
    pub age: f32,
    pub life: f32,
}

impl Eddy {
    /// How strong it is now: grown in two days, faded over its last third.
    pub fn strength(&self) -> f32 {
        let grow = (self.age / 2.0).min(1.0);
        let fade = ((self.life - self.age) / (self.life * 0.33)).clamp(0.0, 1.0);
        grow * fade
    }

    /// Its swirl at offset `d` (km) from its centre: (u, v) km a day.
    fn at(&self, d: [f32; 2], k: f32) -> [f32; 2] {
        let r2 = d[0] * d[0] + d[1] * d[1];
        let a2 = self.a * self.a;
        let q = 1.0 + r2 / a2;
        // vθ = s·3.08·(r/a)/(1+(r/a)²)², at its top s at r = a/√3; as a vector, (-dy, dx)·vθ/r
        let g = k * self.s * 3.08 / (self.a * q * q);
        [-d[1] * g, d[0] * g]
    }
}

pub struct Sea {
    /// per simulation cell: depth (m; 0 on land), signed km to the coast (land positive)
    pub depth: Vec<f32>,
    pub coast: Vec<f32>,
    /// the fine map, for the drawing: depth (m) and signed km to the coast
    pub fine_depth: Vec<f32>,
    pub fine_coast: Vec<f32>,
    base: Vec<[f32; 2]>,
    shore: Vec<f32>,
    shelf: Vec<f32>,
    pub vel: Vec<[f32; 2]>,
    pub fe: Vec<f32>,
    pub chl: Vec<f32>,
    tmp: [Vec<f32>; 4],
    pub eddies: Vec<Eddy>,
    /// how freely the water moves by the coast (0 on land, 1 offshore)
    wet: Vec<f32>,
    /// the land's cells, from the coast inwards, each with the cells nearer the sea it takes its water's
    /// colour from: so the drawing's finer coast finds the bloom right up to it
    inland: Vec<(usize, Vec<usize>)>,
    pub on: [bool; 3],
    rng: u64,
    /// days simulated, time to the next shed eddy (days)
    pub days: f64,
    shed: f32,
    /// what the sound hears: growth this step (summed), the eddies' swirl
    pub growth: f32,
    pub swirl: f32,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A front's latitude at a longitude, from its control points (lon, lat), eased between them.
fn path(points: &[(f32, f32)], lon: f32) -> f32 {
    if lon <= points[0].0 {
        return points[0].1;
    }
    for w in points.windows(2) {
        if lon <= w[1].0 {
            let t = smooth((lon - w[0].0) / (w[1].0 - w[0].0));
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    points[points.len() - 1].1
}

/// The fronts: their paths (lon, lat), top speed (km a day) and half-width (km).
const SAF: [(f32, f32); 6] = [
    (65.0, -47.3),
    (70.0, -47.4),
    (75.0, -47.0),
    (80.0, -46.3),
    (86.0, -46.8),
    (93.0, -46.4),
];
const PF: [(f32, f32); 10] = [
    (65.0, -50.6),
    (67.0, -50.15),
    (68.3, -50.45),
    (69.5, -50.2),
    (70.8, -49.95),
    (72.6, -49.0),
    (75.0, -48.3),
    (79.0, -49.2),
    (84.0, -48.6),
    (93.0, -49.0),
];
const SOUTH: [(f32, f32); 5] = [
    (65.0, -54.2),
    (74.0, -54.6),
    (78.0, -53.6),
    (82.0, -52.2),
    (93.0, -51.8),
];
/// The current's eastward drift between its jets (km a day).
const BROAD: f32 = 6.0;
/// A front: its path (lon, lat), top speed (km a day) and half-width (km).
type Front = (&'static [(f32, f32)], f32, f32);
const FRONTS: [Front; 3] = [(&SAF, 38.0, 55.0), (&PF, 30.0, 42.0), (&SOUTH, 16.0, 60.0)];

/// The streamfunction at a point (km): u = ∂ψ/∂y, v = -∂ψ/∂x, each jet -V·w·tanh((x - xc(y))/w).
fn psi(x: f32, y: f32) -> f32 {
    let lon = 65.0 + y / 71.56;
    // the whole current's broad drift east between the jets
    let mut p = -BROAD * x;
    for (pts, v, w) in FRONTS {
        let xc = (path(pts, lon) + 55.0) * 111.2;
        p -= v * w * ((x - xc) / w).tanh();
    }
    p
}

fn bilinear(f: &[f32], x: f32, y: f32) -> f32 {
    let x = x.clamp(0.0, (SX - 1) as f32);
    let y = y.clamp(0.0, (SY - 1) as f32);
    let i = (x as usize).min(SX - 2);
    let j = (y as usize).min(SY - 2);
    let fx = x - i as f32;
    let fy = y - j as f32;
    let k = j * SX + i;
    let a = f[k] + (f[k + 1] - f[k]) * fx;
    let b = f[k + SX] + (f[k + SX + 1] - f[k + SX]) * fx;
    a + (b - a) * fy
}

/// The land's cells in rings from the coast inwards, each with its neighbours in earlier rings (or the sea).
fn inland(coast: &[f32]) -> Vec<(usize, Vec<usize>)> {
    let mut done: Vec<bool> = coast.iter().map(|&c| c <= 0.0).collect();
    let mut left: Vec<usize> = (0..SX * SY).filter(|&k| !done[k]).collect();
    let mut out = Vec::new();
    loop {
        let mut ring = Vec::new();
        for &k in &left {
            let (j, i) = (k / SX, k % SX);
            let mut from = Vec::new();
            for (dj, di) in [
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (-1, 1),
                (1, -1),
                (1, 1),
            ] {
                let (a, b) = (i as i32 + di, j as i32 + dj);
                if a >= 0 && b >= 0 && (a as usize) < SX && (b as usize) < SY {
                    let q = b as usize * SX + a as usize;
                    if done[q] {
                        from.push(q);
                    }
                }
            }
            if !from.is_empty() {
                ring.push((k, from));
            }
        }
        if ring.is_empty() {
            return out;
        }
        for (k, _) in &ring {
            done[*k] = true;
        }
        left.retain(|&k| !done[k]);
        out.extend(ring);
    }
}

impl Sea {
    pub fn new(data: &[u8]) -> Sea {
        let n = FX * FY;
        let ok = data.len() >= 2 * n;
        let fine_depth: Vec<f32> = (0..n)
            .map(|k| if ok { data[k] as f32 * 20.0 } else { 4000.0 })
            .collect();
        let fine_coast: Vec<f32> = (0..n)
            .map(|k| {
                if ok {
                    (data[n + k] as f32 - 128.0) / 4.0
                } else {
                    -31.0
                }
            })
            .collect();
        let m = SX * SY;
        let mut depth = vec![0.0; m];
        let mut coast = vec![0.0; m];
        for j in 0..SY {
            for i in 0..SX {
                let mut d = 0.0;
                let mut c = 0.0;
                for (dj, di) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let k = (2 * j + dj) * FX + 2 * i + di;
                    d += fine_depth[k] * 0.25;
                    c += fine_coast[k] * 0.25;
                }
                depth[j * SX + i] = d;
                coast[j * SX + i] = c;
            }
        }
        let mut sea = Sea {
            depth,
            coast,
            fine_depth,
            fine_coast,
            base: vec![[0.0; 2]; m],
            shore: vec![0.0; m],
            shelf: vec![0.0; m],
            vel: vec![[0.0; 2]; m],
            fe: vec![FE0; m],
            chl: vec![CHL0; m],
            tmp: [vec![0.0; m], vec![0.0; m], vec![0.0; m], vec![0.0; m]],
            eddies: Vec::with_capacity(MAX_EDDIES + 2),
            inland: Vec::new(),
            wet: Vec::new(),
            on: [true; 3],
            rng: 0x9E37_79B9_7F4A_7C15,
            days: 0.0,
            shed: 0.0,
            growth: 0.0,
            swirl: 0.0,
        };
        sea.lay();
        sea.inland = inland(&sea.coast);
        sea.wet = sea.coast.iter().map(|&c| smooth(-c / 14.0)).collect();
        sea
    }

    /// The land's cells take the mean of their neighbours nearer the sea (a closed coast's edge, for the
    /// drawing only: nothing grows or flows there).
    fn wet_land(&mut self) {
        for (k, from) in &self.inland {
            let n = from.len().max(1) as f32;
            self.chl[*k] = from.iter().map(|&q| self.chl[q]).sum::<f32>() / n;
            self.fe[*k] = from.iter().map(|&q| self.fe[q]).sum::<f32>() / n;
        }
    }

    /// The current, the shore's and the shelf's iron, once.
    fn lay(&mut self) {
        // the streamfunction at the cells' corners, once each
        let mut corner = vec![0.0f32; (SX + 1) * (SY + 1)];
        for j in 0..=SY {
            for i in 0..=SX {
                corner[j * (SX + 1) + i] = psi(i as f32 * CELL_KM, j as f32 * CELL_KM);
            }
        }
        for j in 0..SY {
            for i in 0..SX {
                let k = j * SX + i;
                let q = |di: usize, dj: usize| corner[(j + dj) * (SX + 1) + i + di];
                let u = (q(0, 1) + q(1, 1) - q(0, 0) - q(1, 0)) * 0.5 / CELL_KM;
                let v = -(q(1, 0) + q(1, 1) - q(0, 0) - q(0, 1)) * 0.5 / CELL_KM;
                let c = self.coast[k];
                let d = self.depth[k];
                // the land stops it, the shallows slow it, and over the plateau the water drifts north
                let land = smooth(-c / 14.0);
                let shallow = smooth((d - 300.0) / 1700.0);
                let slow = 0.45 + 0.55 * shallow;
                let drift = (1.0 - shallow) * land;
                self.base[k] = [
                    (u * slow + 4.0 * drift) * land,
                    (v * slow + 3.0 * drift) * land,
                ];
                self.shore[k] = if c < 0.0 && c > -SHORE_KM {
                    1.0 - smooth(-c / SHORE_KM)
                } else {
                    0.0
                };
                self.shelf[k] = if c < 0.0 {
                    smooth((SHELF_M - d) / 600.0)
                } else {
                    0.0
                };
                if c > 0.0 {
                    self.fe[k] = 0.0;
                    self.chl[k] = 0.0;
                }
            }
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The current (km a day) at a point of the map (km), eddies and all.
    pub fn flow(&self, p: [f32; 2]) -> [f32; 2] {
        let x = p[0] / CELL_KM - 0.5;
        let y = p[1] / CELL_KM - 0.5;
        let cl = |x: f32, y: f32| {
            let i = (x.round().clamp(0.0, (SX - 1) as f32)) as usize;
            let j = (y.round().clamp(0.0, (SY - 1) as f32)) as usize;
            self.vel[j * SX + i]
        };
        cl(x, y)
    }

    /// How fast the jets alone run at a point (km a day; 0 with the current off), eddies left out.
    pub fn jet(&self, p: [f32; 2]) -> f32 {
        if !self.on[CURRENT] {
            return 0.0;
        }
        let i = (p[0] / CELL_KM - 0.5).round().clamp(0.0, (SX - 1) as f32) as usize;
        let j = (p[1] / CELL_KM - 0.5).round().clamp(0.0, (SY - 1) as f32) as usize;
        let b = self.base[j * SX + i];
        b[0].hypot(b[1])
    }

    /// The front an eddy is shed from now: a place downstream of the plateau, on one of the fronts.
    fn shed_eddy(&mut self) {
        if self.eddies.len() >= MAX_EDDIES - 4 {
            return;
        }
        let r = self.rand();
        let lon = 68.0 + r * r * 22.0;
        let r = self.rand();
        let (pts, a): (&[(f32, f32)], f32) = if r < 0.55 {
            (&PF, 30.0)
        } else if r < 0.9 {
            (&SAF, 36.0)
        } else {
            (&SOUTH, 40.0)
        };
        let lat = path(pts, lon) + (self.rand() - 0.5) * 0.9;
        let s = (22.0 + 18.0 * self.rand()) * if self.rand() < 0.5 { -1.0 } else { 1.0 };
        let a = a * (0.8 + 0.5 * self.rand());
        let life = 22.0 + 22.0 * self.rand();
        self.eddies.push(Eddy {
            p: km_of(lon, lat),
            a,
            s,
            age: 0.0,
            life,
        });
    }

    /// A finger's stroke: a pair of eddies turning opposite ways either side of it, which carries itself
    /// along the stroke's direction `dir` (a unit vector on the map).
    pub fn stir(&mut self, p: [f32; 2], dir: [f32; 2], speed: f32) {
        while self.eddies.len() + 2 > MAX_EDDIES {
            self.eddies.remove(0);
        }
        let a = 34.0;
        let n = [-dir[1], dir[0]];
        let s = speed.clamp(14.0, 46.0);
        for (side, sign) in [(1.0f32, -1.0f32), (-1.0, 1.0)] {
            self.eddies.push(Eddy {
                p: [p[0] + n[0] * a * side, p[1] + n[1] * a * side],
                a,
                s: s * sign,
                age: 1.0,
                life: 16.0,
            });
        }
    }

    /// A finger's tap: iron put into the water round a point (km), as a fertilisation experiment does,
    /// and the water it fell in set moving: a pair of eddies either side of it, turning opposite ways, so
    /// even in the slow water between the jets the patch is carried off downstream on the jet between
    /// them and its edges are torn into ribbons round them.
    pub fn seed(&mut self, p: [f32; 2], amount: f32) {
        self.seed_r(p, amount, 34.0);
        while self.eddies.len() + 2 > MAX_EDDIES {
            self.eddies.remove(0);
        }
        // downstream, a little either way
        let b = {
            let i = (p[0] / CELL_KM - 0.5).round().clamp(0.0, (SX - 1) as f32) as usize;
            let j = (p[1] / CELL_KM - 0.5).round().clamp(0.0, (SY - 1) as f32) as usize;
            self.base[j * SX + i]
        };
        let along = b[1].atan2(b[0]);
        let along = if b[0].hypot(b[1]) > 1.0 {
            along
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let turn = along + (self.rand() - 0.5) * 1.2;
        let (sn, cs) = turn.sin_cos();
        let n = [-sn, cs];
        // close enough that each carries the other along at some 15 km a day
        let a = 24.0;
        for (side, sign) in [(1.0f32, 1.0f32), (-1.0, -1.0)] {
            self.eddies.push(Eddy {
                p: [p[0] + n[0] * a * 0.85 * side, p[1] + n[1] * a * 0.85 * side],
                a,
                s: 42.0 * sign,
                age: 1.5,
                life: 26.0,
            });
        }
    }

    /// Iron put in at `p` (km), spread over about `r` km.
    pub fn seed_r(&mut self, p: [f32; 2], amount: f32, r: f32) {
        let ci = p[0] / CELL_KM - 0.5;
        let cj = p[1] / CELL_KM - 0.5;
        let reach = (2.2 * r / CELL_KM).ceil() as i32;
        for dj in -reach..=reach {
            for di in -reach..=reach {
                let i = ci.round() as i32 + di;
                let j = cj.round() as i32 + dj;
                if i < 0 || j < 0 || i >= SX as i32 || j >= SY as i32 {
                    continue;
                }
                let k = j as usize * SX + i as usize;
                if self.coast[k] > 0.0 {
                    continue;
                }
                let dx = (i as f32 - ci) * CELL_KM;
                let dy = (j as f32 - cj) * CELL_KM;
                let w = (-(dx * dx + dy * dy) / (r * r)).exp();
                self.fe[k] = (self.fe[k] + amount * w).min(1.6);
                self.chl[k] += 0.12 * w;
            }
        }
    }

    /// The velocity at every cell: the jets (if the current is on) and every eddy's swirl (if on).
    fn velocity(&mut self) {
        let k_cur = if self.on[CURRENT] { 1.0 } else { 0.0 };
        for (v, b) in self.vel.iter_mut().zip(&self.base) {
            *v = [b[0] * k_cur, b[1] * k_cur];
        }
        self.swirl = 0.0;
        if !self.on[EDDIES] {
            return;
        }
        for e in &self.eddies {
            let k = e.strength();
            if k <= 0.0 {
                continue;
            }
            self.swirl += k * e.s.abs() * e.a;
            // out to 3.5 core radii (beyond, under a twentieth of its top swirl), eased off over the last one
            let far = 3.5 * e.a;
            let reach = (far / CELL_KM).ceil() as i32;
            let ci = (e.p[0] / CELL_KM - 0.5).round() as i32;
            let cj = (e.p[1] / CELL_KM - 0.5).round() as i32;
            for j in (cj - reach).max(0)..(cj + reach + 1).min(SY as i32) {
                let y = (j as f32 + 0.5) * CELL_KM - e.p[1];
                for i in (ci - reach).max(0)..(ci + reach + 1).min(SX as i32) {
                    let x = (i as f32 + 0.5) * CELL_KM - e.p[0];
                    let r2 = x * x + y * y;
                    if r2 >= far * far {
                        continue;
                    }
                    let c = j as usize * SX + i as usize;
                    let ease = smooth((far - r2.sqrt()) / e.a);
                    let w = e.at([x, y], k * ease * self.wet[c]);
                    self.vel[c][0] += w[0];
                    self.vel[c][1] += w[1];
                }
            }
        }
    }

    /// The eddies drift with the current and with each other, age, and the dead go.
    fn drift_eddies(&mut self, dt: f32) {
        let n = self.eddies.len();
        let k_cur = if self.on[CURRENT] { 1.0 } else { 0.0 };
        for a in 0..n {
            let e = self.eddies[a];
            let mut v = {
                let x = (e.p[0] / CELL_KM - 0.5).clamp(0.0, (SX - 1) as f32) as usize;
                let y = (e.p[1] / CELL_KM - 0.5).clamp(0.0, (SY - 1) as f32) as usize;
                let b = self.base[y * SX + x];
                [b[0] * 0.8 * k_cur, b[1] * 0.8 * k_cur]
            };
            if self.on[EDDIES] {
                for (b, o) in self.eddies.iter().enumerate() {
                    if b != a {
                        let w = o.at([e.p[0] - o.p[0], e.p[1] - o.p[1]], o.strength());
                        v[0] += w[0];
                        v[1] += w[1];
                    }
                }
            }
            let e = &mut self.eddies[a];
            e.p[0] += v[0] * dt;
            e.p[1] += v[1] * dt;
            e.age += dt;
        }
        self.eddies.retain(|e| {
            e.age < e.life
                && e.p[0] > -100.0
                && e.p[0] < W_KM + 100.0
                && e.p[1] > -100.0
                && e.p[1] < H_KM + 150.0
                && e.p.iter().all(|x| x.is_finite())
        });
    }

    /// Carries a field with the velocity (semi-Lagrangian, MacCormack corrected and limited, so the
    /// eddies' filaments stay thin), the field coming in at the top at `inflow`.
    fn carry(&mut self, which: usize, dt: f32, inflow: f32) {
        let s = dt / CELL_KM;
        let [a, b, ..] = &mut self.tmp;
        let f: &[f32] = if which == 0 { &self.fe } else { &self.chl };
        for j in 0..SY {
            for i in 0..SX {
                let k = j * SX + i;
                let v = self.vel[k];
                let x = i as f32 - v[0] * s;
                let y = j as f32 - v[1] * s;
                a[k] = if y < 0.0 { inflow } else { bilinear(f, x, y) };
            }
        }
        for j in 0..SY {
            for i in 0..SX {
                let k = j * SX + i;
                let v = self.vel[k];
                b[k] = bilinear(a, i as f32 + v[0] * s, j as f32 + v[1] * s);
            }
        }
        let f: &mut Vec<f32> = if which == 0 {
            &mut self.fe
        } else {
            &mut self.chl
        };
        for j in 0..SY {
            for i in 0..SX {
                let k = j * SX + i;
                let v = self.vel[k];
                let corrected = a[k] + 0.5 * (f[k] - b[k]);
                // limited to the four cells the departure point lies among
                let x = (i as f32 - v[0] * s).clamp(0.0, (SX - 1) as f32);
                let y = (j as f32 - v[1] * s).clamp(0.0, (SY - 1) as f32);
                let i0 = (x as usize).min(SX - 2);
                let j0 = (y as usize).min(SY - 2);
                let q = j0 * SX + i0;
                let (lo, hi) = if y <= 0.0 && j == 0 {
                    (inflow.min(f[k]), inflow.max(f[k]))
                } else {
                    let c = [f[q], f[q + 1], f[q + SX], f[q + SX + 1]];
                    (
                        c.iter().cloned().fold(f32::MAX, f32::min),
                        c.iter().cloned().fold(f32::MIN, f32::max),
                    )
                };
                b[k] = if corrected.is_finite() {
                    corrected.clamp(lo, hi)
                } else {
                    a[k]
                };
            }
        }
        f.copy_from_slice(b);
    }

    /// The plankton grow on the iron, the iron comes in from the shore and the shelf and is used up.
    fn live(&mut self, dt: f32) {
        let iron = self.on[IRON];
        let mut grown = 0.0;
        for k in 0..SX * SY {
            if self.coast[k] > 0.0 {
                continue;
            }
            let mut fe = self.fe[k];
            let mut c = self.chl[k];
            if iron {
                fe += dt * SHORE_RATE * self.shore[k] * (1.0 - fe).max(0.0);
                fe += dt * SHELF_RATE * self.shelf[k] * (0.4 - fe).max(0.0);
            }
            let g = MU * fe / (fe + KF) * c * (1.0 - c / CHL_MAX).max(0.0);
            let mort = if iron { MORT } else { MORT_OFF };
            c += dt * (g - mort * (c - CHL0));
            let loss = if iron { LOSS } else { LOSS_OFF };
            fe -= dt * (USE * g + loss * (fe - FE0));
            grown += g;
            self.fe[k] = fe.clamp(0.0, 2.0);
            self.chl[k] = if c.is_finite() {
                c.clamp(0.05, CHL_MAX)
            } else {
                CHL0
            };
        }
        self.growth = grown / (SX * SY) as f32;
        self.wet_land();
    }

    /// One step of `dt` days.
    pub fn step(&mut self, dt: f32) {
        for part in 0..PARTS {
            self.step_part(part, dt);
        }
    }

    /// One of a step's `PARTS` (a frame's share of it: the eddies and the current, the iron carried, the
    /// plankton carried, then grown), so no one frame carries a whole step.
    pub fn step_part(&mut self, part: u32, dt: f32) {
        match part {
            0 => {
                self.shed -= dt;
                if self.shed <= 0.0 {
                    self.shed = 1.0 + 1.6 * self.rand();
                    self.shed_eddy();
                }
                self.drift_eddies(dt);
                self.velocity();
            }
            1 => self.carry(0, dt, FE0),
            2 => self.carry(1, dt, CHL0),
            _ => {
                self.live(dt);
                self.days += dt as f64;
            }
        }
    }

    /// The chlorophyll at a point (km), for the drawing's floaters and the sound.
    pub fn chl_at(&self, p: [f32; 2]) -> f32 {
        bilinear(&self.chl, p[0] / CELL_KM - 0.5, p[1] / CELL_KM - 0.5)
    }

    /// Whether a point (km) is on land.
    pub fn land(&self, p: [f32; 2]) -> bool {
        let i = (p[0] / 4.0).clamp(0.0, (FX - 1) as f32) as usize;
        let j = (p[1] / 4.0).clamp(0.0, (FY - 1) as f32) as usize;
        self.fine_coast[j * FX + i] > 0.0
    }

    /// The simulation's four numbers a cell for the drawing (the sampler blends between them): chlorophyll,
    /// iron, depth (km) and signed distance to the coast (tens of km). `rows` of them only, so the work can
    /// be spread over the frames between drawings; `out` holds the whole map.
    pub fn texels(&self, out: &mut [[f32; 4]], rows: std::ops::Range<usize>) {
        if out.len() < SX * SY {
            return;
        }
        for j in rows.start.min(SY)..rows.end.min(SY) {
            for i in 0..SX {
                let k = j * SX + i;
                out[k] = [
                    self.chl[k],
                    self.fe[k],
                    self.depth[k] / 1000.0,
                    self.coast[k] / 10.0,
                ];
            }
        }
    }
}
