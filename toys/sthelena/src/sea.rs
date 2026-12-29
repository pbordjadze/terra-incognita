//! The sea off Jamestown and the whale sharks in it: where each one swims, how deep, whether it feeds,
//! and the skipjack tuna's spawn that it feeds on (Perry et al. 2020: sharks on the island's leeward side,
//! males and females, most of them grown; feeding is rare there, and was seen on fish eggs at the surface
//! where skipjack tuna spawned). Positions are on the painted cloth: `x` along it (in cloth heights, so
//! the cloth's scroll moves everything as one picture, as a panorama has no parallax) and `z`, metres out
//! from the viewer, which gives each piece its place below the horizon and its size.

use crate::stage::Layout;

/// The three rules a finger can switch off: come to the eggs, males follow females, keep to the lee.
pub const RULES: [&str; 3] = [
    "Come to the eggs",
    "Males follow females",
    "Keep to the lee",
];

/// The sharks in the whole length of the cloth (about a hundred are round the island at once; a few
/// figures, each one clear, tell it better than a crowd).
pub const SHARKS: usize = 10;
/// Patches of spawn alive at once.
pub const PATCHES: usize = 4;
/// The cloth's length in cloth heights, and the stretch the sharks keep to.
pub const CLOTH: f32 = 1.7;
const LEE: (f32, f32) = (0.08, 1.62);
/// How much of a shark's swimming carries it out or in, against along its track (a figure on a
/// panorama runs along the cloth).
const ACROSS: f32 = 0.4;
/// Metres out: the nearest water painted and the band the sharks keep to.
pub const Z_NEAR: f32 = 15.0;
const Z_BAND: (f32, f32) = (19.0, 120.0);
/// How far a shark notices spawn (m), and how fast the slick is eaten (density a second for each mouth).
const SMELL: f32 = 85.0;
const EAT: f32 = 0.022;

/// A small seeded random stream (the plans must play the same each time).
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

#[derive(Clone, Copy, Default)]
pub struct Shark {
    pub x: f32,
    pub z: f32,
    /// heading on the sea: 0 along the cloth to the right, π/2 straight out to sea
    pub heading: f32,
    pub speed: f32,
    /// metres below the surface
    pub depth: f32,
    pub length: f32,
    pub tail: f32,
    pub mouth: f32,
    /// 0 swimming level, 1 hanging head up at the surface to feed
    pub tilt: f32,
    pub female: bool,
    /// the female a male follows
    pub follows: Option<usize>,
    pub seed: f32,
    wander: f32,
    deep_aim: f32,
    feeding: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Patch {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub density: f32,
    /// the tuna still spawning at the surface (1 at first, then gone)
    pub boil: f32,
    pub age: f32,
    pub seed: f32,
    pub alive: bool,
}

/// What the sound hears from one step.
#[derive(Default, Clone, Copy)]
pub struct Heard {
    pub gulps: u32,
    pub gulp_pan: f32,
    pub feeding: f32,
    pub boil: f32,
    pub near: f32,
}

pub struct Sea {
    pub sharks: [Shark; SHARKS],
    pub patches: [Patch; PATCHES],
    pub on: [bool; 3],
    rng: Rng,
    quiet: f32,
    pub heard: Heard,
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + std::f32::consts::PI).rem_euclid(t) - std::f32::consts::PI
}

/// Metres of sea one cloth height spans across at `z` metres out.
pub fn metres_per_x(l: &Layout, z: f32) -> f32 {
    l.hc * z / l.f
}

impl Sea {
    pub fn new(home: f32) -> Sea {
        let mut rng = Rng::new(0x057E_1E4A);
        let mut sharks = [Shark::default(); SHARKS];
        for (i, s) in sharks.iter_mut().enumerate() {
            let female = i % 2 == 0;
            *s = Shark {
                x: LEE.0 + (LEE.1 - LEE.0) * ((i as f32 + rng.range(0.1, 0.9)) / SHARKS as f32),
                z: rng.range(Z_BAND.0 + 6.0, 80.0),
                heading: rng.range(-3.1, 3.1),
                speed: rng.range(0.6, 0.95),
                depth: rng.range(0.4, 2.2),
                length: if female {
                    rng.range(7.0, 11.0)
                } else {
                    rng.range(5.5, 9.5)
                },
                tail: rng.range(0.0, 6.0),
                female,
                follows: None,
                seed: rng.f(),
                wander: rng.range(-1.0, 1.0),
                deep_aim: rng.range(0.4, 2.5),
                ..Shark::default()
            };
        }
        // the males courting: each follows the female beside it
        for i in [5usize, 9] {
            sharks[i].follows = Some(i - 1);
        }
        let mut sea = Sea {
            sharks,
            patches: [Patch::default(); PATCHES],
            on: [true; 3],
            rng,
            quiet: 0.0,
            heard: Heard::default(),
        };
        sea.opening(home);
        sea
    }

    /// The opening: the tuna already spawning off the town, two sharks already there with mouths open,
    /// a courting pair close by.
    fn opening(&mut self, home: f32) {
        let (px, pz) = (home - 0.05, 34.0);
        self.spawn(px, pz);
        if let Some(p) = self.patches.iter_mut().find(|p| p.alive) {
            p.age = 2.5;
            p.radius = 6.0;
            p.boil = 0.9;
        }
        // two at the eggs, well apart
        for (i, dx, z, h) in [(0, -0.09, 38.0, 0.3), (2, 0.12, 30.0, 2.9)] {
            let s = &mut self.sharks[i];
            s.x = px + dx;
            s.z = z;
            s.heading = h;
            s.depth = 0.2;
        }
        // the courting pair crossing the near water
        let (f, m) = (4, 5);
        self.sharks[f].x = home + 0.2;
        self.sharks[f].z = 22.0;
        self.sharks[f].heading = 2.9;
        self.sharks[f].depth = 0.5;
        self.sharks[m].x = home + 0.36;
        self.sharks[m].z = 23.0;
        self.sharks[m].heading = 3.0;
        self.sharks[m].depth = 0.8;
        self.sharks[1].follows = None;
        self.sharks[3].follows = None;
        self.sharks[5].follows = Some(4);
        // the two on their own, out along the coast
        for (i, x, z, h) in [(1, 0.7, 60.0, 0.2), (3, 1.45, 55.0, 3.0)] {
            let s = &mut self.sharks[i];
            s.x = x;
            s.z = z;
            s.heading = h;
        }
        // and along the coast, for the crank to find: the tuna spawning off Sugarloaf with sharks at it,
        // and a pair under Ladder Hill
        let (sx, sz) = (0.43, 44.0);
        self.spawn(sx, sz);
        if let Some(p) = self.patches.iter_mut().find(|p| p.alive && p.x == sx) {
            p.age = 4.0;
            p.radius = 7.0;
            p.boil = 0.6;
        }
        for (i, dx, z, h) in [(6, -0.05, 46.0, 0.2), (7, 0.08, 34.0, 3.0)] {
            let s = &mut self.sharks[i];
            s.x = sx + dx;
            s.z = z;
            s.heading = h;
            s.depth = 0.15;
        }
        for (i, x, z) in [(8, 1.2, 28.0), (9, 1.3, 30.0)] {
            let s = &mut self.sharks[i];
            s.x = x;
            s.z = z;
            s.heading = 0.1;
            s.depth = 0.4;
        }
        self.sharks[9].follows = Some(8);
    }

    /// Skipjack tuna spawn at a place on the sea: a boil of fish, and their eggs spreading on the surface.
    pub fn spawn(&mut self, x: f32, z: f32) {
        let seed = self.rng.f();
        let slot = self
            .patches
            .iter()
            .position(|p| !p.alive)
            .unwrap_or_else(|| {
                let mut oldest = 0;
                for (i, p) in self.patches.iter().enumerate() {
                    if p.age > self.patches[oldest].age {
                        oldest = i;
                    }
                }
                oldest
            });
        self.patches[slot] = Patch {
            x,
            z: z.clamp(Z_NEAR + 2.0, 400.0),
            radius: 2.0,
            density: 1.0,
            boil: 1.0,
            age: 0.0,
            seed,
            alive: true,
        };
        self.quiet = 0.0;
    }

    pub fn step(&mut self, l: &Layout, scroll: f32, dt: f32) {
        self.heard.gulps = 0;
        self.age_patches(dt);
        for i in 0..SHARKS {
            self.steer(l, i, dt);
        }
        self.feed(l, dt);
        self.idle_spawn(scroll, dt);
        let mut feeding = 0.0f32;
        let mut near = 0.0f32;
        for s in &self.sharks {
            feeding += s.mouth;
            if (s.x - scroll).abs() < 0.35 && s.z < 80.0 {
                near += 1.0;
            }
        }
        self.heard.feeding = (feeding / 4.0).min(1.0);
        self.heard.near = (near / 5.0).min(1.0);
        self.heard.boil = self
            .patches
            .iter()
            .filter(|p| p.alive && (p.x - scroll).abs() < 0.5)
            .map(|p| p.boil)
            .fold(0.0, f32::max);
    }

    fn age_patches(&mut self, dt: f32) {
        for p in &mut self.patches {
            if !p.alive {
                continue;
            }
            p.age += dt;
            // the eggs spread on the surface and drift; the tuna's boil is over in a few seconds
            p.radius = (p.radius + dt * 2.2 / (1.0 + p.age * 0.12)).min(16.0);
            p.boil = (p.boil - dt / 7.0).max(0.0);
            p.density -= dt / 95.0;
            if p.density <= 0.02 {
                p.alive = false;
            }
        }
    }

    /// When the sea has been quiet a while, tuna spawn somewhere in sight.
    fn idle_spawn(&mut self, scroll: f32, dt: f32) {
        if self.patches.iter().any(|p| p.alive && p.density > 0.3) {
            self.quiet = 0.0;
            return;
        }
        self.quiet += dt;
        if self.quiet > 14.0 {
            let x = scroll + self.rng.range(-0.18, 0.18);
            let z = self.rng.range(28.0, 70.0);
            self.spawn(x, z);
        }
    }

    /// The nearest spawn a shark can smell, as (patch, metres away, bearing).
    fn smell(&self, l: &Layout, s: &Shark) -> Option<(usize, f32, f32)> {
        if !self.on[0] {
            return None;
        }
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, p) in self.patches.iter().enumerate() {
            if !p.alive || p.density < 0.05 || p.age < 0.6 {
                continue;
            }
            let dx = (p.x - s.x) * metres_per_x(l, 0.5 * (p.z + s.z));
            let dz = p.z - s.z;
            let d = dx.hypot(dz);
            if d < SMELL && best.is_none_or(|b| d < b.1) {
                best = Some((i, d, dz.atan2(dx)));
            }
        }
        best
    }

    /// Where a shark wants to head: to the spawn, behind its female, back into the lee, or wandering.
    fn aim(&mut self, l: &Layout, i: usize, dt: f32) -> (f32, f32, bool) {
        let s = self.sharks[i];
        let w = self.sharks[i].wander + self.rng.range(-1.0, 1.0) * dt * 0.6;
        self.sharks[i].wander = w.clamp(-1.0, 1.0);
        if !self.on[2] {
            // the lee forgotten: down, out to sea, and away
            self.sharks[i].deep_aim = 3.0;
            return (std::f32::consts::FRAC_PI_2 + 0.3 * s.wander, 2.6, false);
        }
        if s.deep_aim > 2.8 {
            self.sharks[i].deep_aim = 0.8 + s.seed;
        }
        if let Some((pi, d, bearing)) = self.smell(l, &s) {
            let r = self.patches[pi].radius;
            let slow = if d < r { 0.35 } else { 0.95 };
            return (bearing, slow, d < r + 0.5 * s.length);
        }
        if let (true, Some(f)) = (self.on[1], s.follows) {
            let her = self.sharks[f];
            let behind = 0.75 * her.length;
            let tx = her.x - her.heading.cos() * behind / metres_per_x(l, her.z);
            let tz = her.z - her.heading.sin() * behind;
            let dx = (tx - s.x) * metres_per_x(l, s.z);
            let dz = tz - s.z;
            let fast = (dx.hypot(dz) / 6.0).clamp(0.6, 1.6);
            return (dz.atan2(dx), her.speed * fast, false);
        }
        let mut h = s.heading + s.wander * 0.5;
        // the lee: turn back from the cloth's ends and from the open sea and the cliffs
        let lee = |a: f32, want: f32, k: f32| -> f32 { a + wrap(want - a) * k };
        if s.x < LEE.0 + 0.1 {
            h = lee(h, 0.0, 0.8);
        } else if s.x > LEE.1 - 0.1 {
            h = lee(h, std::f32::consts::PI, 0.8);
        }
        if s.z > Z_BAND.1 {
            h = lee(h, -std::f32::consts::FRAC_PI_2, 0.7);
        } else if s.z < Z_BAND.0 {
            h = lee(h, std::f32::consts::FRAC_PI_2, 0.9);
        }
        (h, 0.8 + 0.2 * s.seed, false)
    }

    /// The bearing away from the nearest shark that is too close, and how close (0..1): too close in the
    /// sea, or on the screen, where a far shark's body seen down through the water would lie over a nearer
    /// one's (then away along the cloth, so the two figures stand clear of each other).
    fn crowd(&self, l: &Layout, i: usize) -> Option<(f32, f32)> {
        let s = &self.sharks[i];
        let mut best: Option<(f32, f32)> = None;
        let mut take = |b: f32, close: f32| {
            if best.is_none_or(|o: (f32, f32)| close > o.1) {
                best = Some((b, close));
            }
        };
        for (j, o) in self.sharks.iter().enumerate() {
            if j == i || s.follows == Some(j) || o.follows == Some(i) {
                continue;
            }
            let dx = (o.x - s.x) * metres_per_x(l, s.z);
            let dz = o.z - s.z;
            let room = 0.55 * (s.length + o.length);
            let d = dx.hypot(dz);
            if d < room {
                take((-dz).atan2(-dx), 1.0 - d / room);
            }
            let (ls, lo) = (s.length * l.f / s.z, o.length * l.f / o.z);
            let dxp = (o.x - s.x) * l.hc;
            let dyp = l.f * crate::stage::EYE * (1.0 / o.z - 1.0 / s.z);
            let wide = 0.6 * (ls + lo);
            if dxp.abs() < wide && dyp.abs() < 0.3 * (ls + lo) {
                let away = if dxp > 0.0 { std::f32::consts::PI } else { 0.0 };
                take(away, 1.0 - dxp.abs() / wide);
            }
        }
        best
    }

    fn steer(&mut self, l: &Layout, i: usize, dt: f32) {
        let (mut want, pace, at_eggs) = self.aim(l, i, dt);
        if let Some((away, close)) = self.crowd(l, i) {
            want += wrap(away - want) * (0.4 + 0.5 * close).min(0.85);
        }
        let s = &mut self.sharks[i];
        let turn = if at_eggs { 0.5 } else { 0.28 };
        s.heading = wrap(s.heading + wrap(want - s.heading).clamp(-turn * dt, turn * dt));
        let aim_speed = pace * (0.75 + 0.3 * s.seed);
        s.speed += (aim_speed - s.speed) * (dt * 0.6).min(1.0);
        let m = s.speed * dt;
        s.x += s.heading.cos() * m / metres_per_x(l, s.z);
        s.z = (s.z + s.heading.sin() * m * ACROSS).clamp(Z_NEAR + 2.5, 900.0);
        s.x = s.x.clamp(-0.3, CLOTH + 0.3);
        s.tail += dt * (0.9 + s.speed * 1.1);
        let was = s.feeding;
        s.feeding = at_eggs;
        let (depth_aim, mouth_aim, tilt_aim) = if at_eggs {
            (0.0, 1.0, if s.speed < 0.45 { 0.8 } else { 0.0 })
        } else {
            (s.deep_aim, 0.0, 0.0)
        };
        s.depth += (depth_aim - s.depth) * (dt * 0.5).min(1.0);
        s.mouth += (mouth_aim - s.mouth) * (dt * 1.6).min(1.0);
        s.tilt += (tilt_aim - s.tilt) * (dt * 0.4).min(1.0);
        if at_eggs && !was {
            self.heard.gulps += 1;
            self.heard.gulp_pan = s.x;
        }
        // a new depth to settle at, now and then
        if self.on[2] && self.rng.f() < dt * 0.05 {
            let d = self.rng.range(0.2, 2.6);
            self.sharks[i].deep_aim = d;
        }
    }

    /// Mouths at the surface eat the eggs they swim through.
    fn feed(&mut self, l: &Layout, dt: f32) {
        for s in &self.sharks {
            if s.mouth < 0.5 {
                continue;
            }
            for p in self.patches.iter_mut().filter(|p| p.alive) {
                let d = ((p.x - s.x) * metres_per_x(l, s.z)).hypot(p.z - s.z);
                if d < p.radius + s.length * 0.3 {
                    p.density -= EAT * s.mouth * dt;
                }
            }
        }
    }

    pub fn save(&self) -> String {
        format!(
            "{} {} {}",
            self.on[0] as u8, self.on[1] as u8, self.on[2] as u8
        )
    }
}
