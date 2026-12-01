//! The air over the bottleneck: thermals, the clouds that cap them, and their shadows. A thermal is a
//! column of air warmed by sunlit land, rising; birds climb in it as fast as it rises, less their own sink.
//! The stronger it is, the higher birds can climb in it before it gives out: honey buzzards tracked by GPS
//! left their thermals at about 248 m + 305 s × their climb rate (Vansteelant et al. 2017). The sea doesn't
//! warm enough to raise one. A cloud's shadow cools the ground under it, and the thermal fed from there
//! dies. A light north wind carries the thermals, the clouds and the birds' streams south.

use crate::view::{land_at, View, EYE};

/// The north wind (m/s): toward -x.
pub const WIND: f64 = 2.5;
/// The kettle's corkscrew: how far round it turns per metre climbed (four turns in 850 m).
pub const TWIST: f64 = 4.0 * std::f64::consts::TAU / 850.0;
/// Where cumulus forms: the condensation level (m).
pub const CLOUD_BASE: f64 = 850.0;
/// How far nearer us a cloud's shadow falls, per metre of its height: a sun about 70 degrees up.
pub const SUN: f64 = 0.3;

#[derive(Clone, Debug)]
pub struct Thermal {
    pub id: u32,
    /// its foot on the ground (m) and the ground's height there
    pub x: f64,
    pub z: f64,
    pub ground: f64,
    /// how fast it rises now (m/s), and toward what
    pub w: f64,
    pub want: f64,
    /// how high it reaches now (m)
    pub top: f64,
    /// which way birds circle in it (+1 counter-clockwise seen from above)
    pub turn: f64,
    pub age: f64,
    pub life: f64,
    /// a finger warming its ground (its id), and for how long
    pub finger: Option<u64>,
    pub held: f64,
    /// the cloud that grew on it
    pub cloud: Option<u32>,
    /// where the kettle in it has turned to (rad): its birds keep their places round a corkscrew that turns
    pub phase: f64,
}

impl Thermal {
    /// Where its core is at height `y`: it leans downwind as it rises.
    pub fn core(&self, y: f64) -> [f64; 2] {
        let rise = ((y - self.ground) / self.w.max(0.6)).max(0.0);
        [self.x - WIND * rise * 0.07, self.z]
    }
    /// How much lift a bird circling at height `y` finds.
    pub fn lift(&self, y: f64) -> f64 {
        if y > self.top {
            return 0.0;
        }
        let edge = ((self.top - y) / 70.0).clamp(0.0, 1.0);
        self.w * (0.35 + 0.65 * edge)
    }
    /// The kettle's radius at height `y`: wide and low over the ground, tightening as it climbs.
    pub fn radius(&self, y: f64) -> f64 {
        let h = ((y - self.ground) / (self.top - self.ground).max(50.0)).clamp(0.0, 1.0);
        (45.0 + 35.0 * self.w.min(3.0)) * (1.0 - 0.6 * h)
    }
    /// Where round the kettle a bird at height `y` circles: the kettle is drawn as one corkscrew, four turns
    /// from bottom to top, turning as a whole.
    pub fn slot(&self, y: f64) -> f64 {
        self.phase + self.turn * TWIST * (y - self.ground)
    }
    pub fn alive(&self) -> bool {
        self.w > 0.45 || self.age < 3.0 || self.finger.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub id: u32,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    /// its width (m) and how grown it is (0..1)
    pub size: f64,
    pub grown: f64,
    pub want: f64,
    pub look: usize,
    pub finger: Option<u64>,
}

impl Cloud {
    /// Its shadow's centre on the ground (x, z): the sun is high, ahead of us in the south-west, so a
    /// shadow falls nearly under its cloud, a little nearer us (the sun's height is drawn higher than an
    /// afternoon in September has it, so that a cloud laid over a kettle shades the kettle's own ground).
    pub fn shadow(&self) -> [f64; 2] {
        [self.x + 0.08 * self.y, self.z - SUN * self.y]
    }
    /// How far its shadow reaches (m).
    pub fn shade_r(&self) -> f64 {
        0.32 * self.size * self.grown
    }
}

pub struct Sky {
    pub thermals: Vec<Thermal>,
    pub clouds: Vec<Cloud>,
    next: u32,
    seed: u64,
    spawn: f64,
    cloud_spawn: f64,
    /// how many kettles the sun kept going a moment ago
    natural_was: usize,
    /// the rules (switches): warm air rises; shade stops it
    pub rises: bool,
    pub shade: bool,
}

pub fn rnd(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

impl Sky {
    pub fn new() -> Sky {
        Sky {
            thermals: Vec::new(),
            clouds: Vec::new(),
            next: 1,
            seed: 0x5A11_7A50,
            spawn: 90.0,
            cloud_spawn: 200.0,
            natural_was: 0,
            rises: true,
            shade: true,
        }
    }

    pub fn rnd(&mut self) -> f64 {
        rnd(&mut self.seed)
    }

    /// A thermal over land at (x, z), rising at `w`.
    pub fn add_thermal(&mut self, x: f64, z: f64, ground: f64, w: f64) -> u32 {
        let id = self.next;
        self.next += 1;
        let turn = if self.rnd() < 0.5 { 1.0 } else { -1.0 };
        let life = 160.0 + 200.0 * self.rnd();
        self.thermals.push(Thermal {
            id,
            x,
            z,
            ground,
            w: w * 0.5,
            want: w,
            top: ground + 150.0,
            turn,
            age: 0.0,
            life,
            finger: None,
            held: 0.0,
            cloud: None,
            phase: 0.0,
        });
        id
    }

    pub fn add_cloud(&mut self, x: f64, z: f64, size: f64, grown: f64) -> u32 {
        let id = self.next;
        self.next += 1;
        let look = (self.rnd() * 4.0) as usize % 4;
        let y = CLOUD_BASE + 120.0 * self.rnd();
        self.clouds.push(Cloud {
            id,
            x,
            z,
            y,
            size,
            grown,
            want: grown,
            look,
            finger: None,
        });
        id
    }

    pub fn thermal(&self, id: u32) -> Option<&Thermal> {
        self.thermals.iter().find(|t| t.id == id)
    }

    /// How shaded the ground at (x, z) is (0..1).
    pub fn shaded(&self, x: f64, z: f64) -> f64 {
        self.shaded_but(x, z, None)
    }

    /// How shaded the ground at (x, z) is, but for the cumulus `own` that a thermal there grew (its own
    /// cap doesn't stop it; the same cloud dragged by a finger does).
    pub fn shaded_but(&self, x: f64, z: f64, own: Option<u32>) -> f64 {
        let mut s: f64 = 0.0;
        for c in &self.clouds {
            if Some(c.id) == own && c.finger.is_none() {
                continue;
            }
            let r = c.shade_r();
            if r < 1.0 {
                continue;
            }
            let o = c.shadow();
            let d = ((x - o[0]).powi(2) + ((z - o[1]) * 0.8).powi(2)).sqrt() / r;
            s = s.max(1.0 - ((d - 0.85) / 0.3).clamp(0.0, 1.0));
        }
        s
    }

    /// The air, `dt` seconds of the sky's own time; `view` says where new thermals and clouds come in.
    pub fn run(&mut self, dt: f64, view: &View) {
        // thermals: warmed by a finger or the sun, killed by shade, carried by the wind
        for k in 0..self.thermals.len() {
            let (x, z, own) = (
                self.thermals[k].x,
                self.thermals[k].z,
                self.thermals[k].cloud,
            );
            let shade = if self.shade {
                self.shaded_but(x, z, own)
            } else {
                0.0
            };
            let t = &mut self.thermals[k];
            t.age += dt;
            if t.finger.is_some() {
                t.held += dt;
                t.want = 1.6 + 1.9 * (1.0 - (-t.held / 25.0).exp());
            }
            let mut want = t.want;
            if t.finger.is_none() && t.age > t.life {
                want = 0.0;
            }
            if shade > 0.5 || !self.rises {
                want = 0.0;
            }
            let rate = if want < t.w { 0.06 } else { 0.03 };
            t.w += (want - t.w) * (dt * rate).min(1.0);
            let reach = (248.0 + 305.0 * t.w).min(CLOUD_BASE - 40.0) + t.ground * 0.3;
            let grow = if reach > t.top {
                if t.finger.is_some() {
                    30.0
                } else {
                    14.0
                }
            } else {
                9.0
            };
            t.top += (reach - t.top).clamp(-grow * dt, grow * dt);
            t.x -= WIND * dt * 0.04;
            // the kettle turns at a circling bird's speed round a circle of 100 m
            t.phase += t.turn * crate::birds::CIRCLE_V / 100.0 * dt;
        }
        self.thermals.retain(|t| t.alive());
        self.cap(dt);
        self.drift(dt, view);
        self.weather(dt, view);
    }

    /// A strong thermal reaching the condensation level grows a cumulus on its top.
    fn cap(&mut self, dt: f64) {
        for k in 0..self.thermals.len() {
            let t = self.thermals[k].clone();
            let tall = t.top > CLOUD_BASE - 150.0 && t.w > 1.4;
            match t
                .cloud
                .and_then(|id| self.clouds.iter().position(|c| c.id == id))
            {
                Some(i) => {
                    let c = &mut self.clouds[i];
                    if c.finger.is_none() {
                        let core = t.core(c.y);
                        c.x += (core[0] - c.x) * (dt * 0.05).min(1.0);
                    }
                    c.want = if tall { 1.0 } else { c.want.min(0.7) };
                }
                None if tall => {
                    let core = t.core(CLOUD_BASE);
                    let size = 380.0 + 260.0 * self.rnd();
                    let id = self.add_cloud(core[0], t.z + 150.0, size, 0.05);
                    if let Some(c) = self.clouds.last_mut() {
                        c.want = 1.0;
                    }
                    self.thermals[k].cloud = Some(id);
                }
                None => {}
            }
        }
    }

    /// Clouds drift south with the wind, grow toward what they're becoming, and go when out of sight.
    fn drift(&mut self, dt: f64, view: &View) {
        let ha = view.half_a();
        // a cumulus on a living thermal goes with it (cap() keeps it over the core); the rest drift
        let caps: Vec<u32> = self.thermals.iter().filter_map(|t| t.cloud).collect();
        for c in &mut self.clouds {
            if c.finger.is_none() && !caps.contains(&c.id) {
                c.x -= WIND * dt;
            }
            c.grown += (c.want - c.grown) * (dt * 0.02).min(1.0);
        }
        self.clouds.retain(|c| {
            let a = c.x / c.z;
            a > -ha - 0.6 * c.size / c.z - 0.05 && c.grown > 0.02
        });
        // a held cloud keeps its own thermal from being shaded out: its shade still falls where it is
        let ids: Vec<u32> = self.clouds.iter().map(|c| c.id).collect();
        for t in &mut self.thermals {
            if t.cloud.is_some_and(|id| !ids.contains(&id)) {
                t.cloud = None;
            }
        }
    }

    /// The sun keeps warming the land: new thermals rise now and then, and fair-weather clouds drift in
    /// from the north.
    fn weather(&mut self, dt: f64, view: &View) {
        self.spawn -= dt;
        let natural = self
            .thermals
            .iter()
            .filter(|t| t.finger.is_none() && t.w > 0.8)
            .count();
        // a kettle broken: the sun is still on the land, and another soon starts rising somewhere else
        if natural < self.natural_was {
            self.spawn = self.spawn.min(10.0);
        }
        self.natural_was = natural;
        if self.spawn <= 0.0 && natural < 3 && self.rises {
            self.spawn = 40.0 + 60.0 * self.rnd();
            if let Some((x, z, g)) = self.sunny_spot(view) {
                let w = 1.6 + 1.4 * self.rnd();
                self.add_thermal(x, z, g, w);
            }
        }
        self.cloud_spawn -= dt;
        if self.cloud_spawn <= 0.0 {
            self.cloud_spawn = 70.0 + 90.0 * self.rnd();
            if self.clouds.len() < 4 {
                let z = 1800.0 + 2600.0 * self.rnd();
                let x = (view.half_a() + 0.25) * z;
                let size = 300.0 + 300.0 * self.rnd();
                self.add_cloud(x, z, size, 0.9);
            }
        }
    }

    /// A spot of sunlit land somewhere ahead and north of the middle, where a new thermal can rise.
    fn sunny_spot(&mut self, view: &View) -> Option<(f64, f64, f64)> {
        for _ in 0..8 {
            let a = (self.rnd() * 1.4 - 0.2) * view.half_a();
            let z = 1000.0 + 1400.0 * self.rnd();
            let b = (EYE - 10.0) / z;
            // clear of the thermals already rising, whose clouds would shade it (or it theirs)
            let clear = self
                .thermals
                .iter()
                .all(|t| (t.x - a * z).hypot(t.z - z) > 450.0);
            if land_at(a, b).is_some() && clear && self.shaded(a * z, z) < 0.3 {
                return Some((a * z, z, 10.0));
            }
        }
        None
    }
}

impl Default for Sky {
    fn default() -> Self {
        Sky::new()
    }
}
