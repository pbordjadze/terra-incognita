//! Rain on the rock: storms crossing the plain, the rain they drop on Uluṟu, the water gathering on its top
//! and pouring off its face in falls down the gullies, the rock darkening as it wets and drying back red, the
//! claypans at its foot filling and the burrowing frogs waking when the water has soaked down to them.
//!
//! Everything here is across the screen (`x` 0..1 of its width) and in the toy's own time, compressed: a
//! storm passes in tens of seconds, not hours. What the sources say and what is our own: SOURCES.md.

/// Columns the screen's width is cut into for the rain and the rock's wetness.
pub const NX: usize = 160;
/// The gullies down the face the falls run in: where (0..1 from the rock's left end to its right) and how
/// deep a cleft (about 1 a gorge, 0.1..0.4 a runnel). The bigger ones sit at the notches and re-entrants
/// of the face traced from elevation data (`tools/toys/uluru/profile.py`); the runnels between are ours.
pub const GULLY_AT: [(f32, f32); 10] = [
    (0.10, 1.2),
    (0.20, 0.9),
    (0.30, 0.2),
    (0.37, 0.35),
    (0.58, 0.55),
    (0.615, 0.15),
    (0.68, 0.3),
    (0.73, 1.0),
    (0.76, 0.25),
    (0.885, 0.4),
];
/// How many gullies.
pub const GULLIES: usize = GULLY_AT.len();
/// The most clouds in the sky at once.
const MAX_CLOUDS: usize = 5;
/// Claypans on the plain below the rock: where (x 0..1 of the width, y 0..1 of the ground's depth below the
/// rock's foot) and how wide (of the width).
pub const PANS: [(f32, f32, f32); 3] = [(0.24, 0.34, 0.26), (0.70, 0.62, 0.36), (0.88, 0.18, 0.14)];
/// Frogs at each claypan's edge.
pub const FROGS_PER_PAN: usize = 4;

/// The rules a switch can turn off: the bare rock sheds what falls on it, wet rock darkens, the frogs
/// wake when the rain soaks down to them.
pub const RULES: [&str; 3] = [
    "Rock sheds rain",
    "Wet rock darkens",
    "Frogs wake in wet sand",
];

/// The rock's ends and the screen: from `X0` to `X1` of the width.
pub const X0: f32 = 0.03;
pub const X1: f32 = 0.97;

/// How much water a gully's catchment holds as a film before it spills (rain units × width).
const FILM: f32 = 0.004;
/// How fast a full catchment drains into its fall (per second): the falls stop a few seconds after the
/// rain does, as they stop within minutes in the real rain.
const DRAIN: f32 = 0.55;
/// A typical catchment's width: a fall's flow is its catchment's spill over this, so a gorge draining a
/// long stretch of the top pours many times what a runnel does.
const CLEFT: f32 = 0.06;
/// How dark rain alone makes the open rock between the channels (of the wet scale 0..1).
const RAIN_WET: f32 = 0.2;
/// Seconds for wet rock to dry back to half its darkness, and for its silver sheen to go.
const DRY_HALF: f32 = 9.0;
const SHEEN_HALF: f32 = 2.5;
/// A claypan's water seeping away and evaporating (per second), and how fast the sand under it soaks.
const PAN_LOSS: f32 = 0.022;
const SOAK: f32 = 0.06;
const SOAK_LOSS: f32 = 0.008;
/// Soaked this far, the frogs under a claypan wake; dried below `ASLEEP`, they dig back in.
const AWAKE: f32 = 0.35;
const ASLEEP: f32 = 0.12;

/// The rock's outline as seen from the sunset viewing area: its skyline's height above its foot at 97
/// even steps from its left end to its right, as a fraction of its greatest, traced from elevation data
/// (`tools/toys/uluru/profile.py`; SOURCES.md): a steep, flared western end, a long low dome highest near
/// its middle, and a long fall to a steep eastern end.
pub const PROFILE: [f32; 97] = [
    0.000, 0.128, 0.199, 0.251, 0.302, 0.356, 0.417, 0.497, 0.605, 0.684, 0.699, 0.695, 0.702,
    0.716, 0.729, 0.738, 0.749, 0.763, 0.780, 0.796, 0.808, 0.817, 0.827, 0.837, 0.844, 0.847,
    0.852, 0.861, 0.870, 0.875, 0.880, 0.890, 0.898, 0.901, 0.901, 0.900, 0.900, 0.902, 0.907,
    0.918, 0.934, 0.949, 0.960, 0.968, 0.974, 0.980, 0.988, 0.995, 0.999, 1.000, 1.000, 0.998,
    0.994, 0.989, 0.982, 0.976, 0.973, 0.970, 0.965, 0.961, 0.957, 0.952, 0.945, 0.937, 0.932,
    0.929, 0.925, 0.920, 0.916, 0.914, 0.905, 0.890, 0.880, 0.877, 0.873, 0.857, 0.832, 0.809,
    0.793, 0.781, 0.767, 0.750, 0.731, 0.710, 0.687, 0.673, 0.663, 0.647, 0.613, 0.556, 0.485,
    0.404, 0.319, 0.226, 0.154, 0.098, 0.000,
];

/// The rock's height above its foot at `x` (0..1 of the screen's width), as a fraction of its greatest.
pub fn profile(x: f32) -> f32 {
    let u = (x - X0) / (X1 - X0);
    if !(0.0..=1.0).contains(&u) {
        return 0.0;
    }
    let f = u * 96.0;
    let i = (f as usize).min(95);
    let t = f - i as f32;
    PROFILE[i] * (1.0 - t) + PROFILE[i + 1] * t
}

/// A storm cloud: where (x of the width, y of the sky's height), how big (of the width), the water it
/// holds (0..~2) and how hard it rains now (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub water: f32,
    pub rain: f32,
    /// a finger holding it (its id) and where it is led to
    pub held: Option<u64>,
    pub aim: [f32; 2],
    /// seconds since it formed (it swells into being)
    pub age: f32,
    /// a push from the west it is still riding as it arrives (width per second, dying away)
    pub push: f32,
    pub seed: u32,
}

/// A gully and its fall: where it runs down the face, the water on its catchment, the fall's flow.
#[derive(Clone, Copy, Debug)]
pub struct Gully {
    pub x: f32,
    /// its catchment on the top, from `a` to `b` of the width
    pub a: f32,
    pub b: f32,
    pub store: f32,
    pub flow: f32,
    /// how deep a cleft it is: a few big gorges (about 1) and many shallow runnels (0.1..0.4)
    pub size: f32,
    /// how far down the face (0..1) its water shows, and how far down it holds together before it is
    /// all spray: a big fall runs top to foot, a thread springs from a ledge and blows apart partway
    pub ledge: f32,
    pub reach: f32,
    /// how far the wet has spread out from its fall across the face (0..1): it widens while the fall runs
    pub spread: f32,
    /// which claypan it runs out to (or none: it soaks into the sand at the foot)
    pub pan: Option<usize>,
}

/// A burrowing frog: which claypan, where on its edge (0..1 round it), awake or not, and its call.
#[derive(Clone, Copy, Debug)]
pub struct Frog {
    pub pan: usize,
    pub at: f32,
    /// 0 trilling frog, 1 shoemaker frog, 2 sheep frog
    pub kind: u8,
    /// 0 buried .. 1 out
    pub out: f32,
    /// seconds to its next call, and how long its call has left (its throat is full while calling)
    pub wait: f32,
    pub calling: f32,
}

/// What the simulation tells the sound, taken each frame.
#[derive(Default, Clone, Copy, Debug)]
pub struct Heard {
    /// the rain falling, all over (0..1) and where (-1 left .. 1 right)
    pub rain: f32,
    pub rain_pan: f32,
    /// the falls running (0..1) and where
    pub falls: f32,
    pub falls_pan: f32,
    /// calls begun this step: trills, shoemakers' hammering, sheep frogs' bleats; and the frogs awake
    pub calls: [u32; 3],
    pub awake: f32,
    /// lightning struck this step, and where (-1 left .. 1 right)
    pub strikes: u32,
    pub strike_pan: f32,
}

/// A lightning stroke from a cloud's base to the ground: where (x of the width), from what height (y of
/// the screen's height), its age and the hand's seed for its zigzag.
#[derive(Clone, Copy, Debug)]
pub struct Bolt {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub seed: u32,
    /// whether it lights the sky: never twice within `FLASH_GAP`, so the screen never flickers
    pub flash: bool,
}

/// The least time between two flashes of the sky (seconds).
pub const FLASH_GAP: f32 = 0.7;

/// How long a stroke is drawn for (seconds): three or four drawings.
pub const BOLT_LIFE: f32 = 0.3;

pub struct Rock {
    pub clouds: Vec<Cloud>,
    pub gullies: Vec<Gully>,
    pub frogs: Vec<Frog>,
    /// at each column: the rain reaching the ground, the rock's wetness (0..1), its sheen
    pub rain: Vec<f32>,
    pub wet: Vec<f32>,
    pub sheen: Vec<f32>,
    /// each claypan's water (0..1) and the soak in the sand under it (0..1)
    pub pans: [f32; 3],
    pub soak: [f32; 3],
    /// the rules (`RULES`), on or off
    pub on: [bool; 3],
    /// seconds with no water in the sky (a new storm comes in after a while)
    calm: f32,
    seed: u32,
    pub heard: Heard,
    pub bolts: Vec<Bolt>,
    /// seconds to a stroke already on its way (the opening's first), if one is
    pending: Option<f32>,
    /// seconds since the sky last flashed
    since_flash: f32,
}

fn col_x(i: usize) -> f32 {
    (i as f32 + 0.5) / NX as f32
}

impl Default for Rock {
    fn default() -> Self {
        Rock::new()
    }
}

impl Rock {
    pub fn new() -> Rock {
        let mut r = Rock {
            clouds: Vec::with_capacity(MAX_CLOUDS),
            gullies: Vec::with_capacity(GULLIES),
            frogs: Vec::with_capacity(PANS.len() * FROGS_PER_PAN),
            rain: vec![0.0; NX],
            wet: vec![0.0; NX],
            sheen: vec![0.0; NX],
            pans: [0.0; 3],
            soak: [0.0; 3],
            on: [true; 3],
            calm: 0.0,
            seed: 0x0B1D_7A1E,
            heard: Heard::default(),
            bolts: Vec::with_capacity(4),
            pending: None,
            since_flash: FLASH_GAP,
        };
        r.lay_gullies();
        r.lay_frogs();
        r
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The gullies, unevenly spaced along the face with stretches of plain rock between: a few big gorges
    /// whose catchments reach far along the top, and many shallow runnels between them taking little;
    /// none on the steepest ends. Each runs out to the claypan below it, if one is near.
    fn lay_gullies(&mut self) {
        let xs: Vec<f32> = GULLY_AT.iter().map(|g| X0 + (X1 - X0) * g.0).collect();
        let size: Vec<f32> = GULLY_AT.iter().map(|g| g.1).collect();
        // a catchment's edge sits between two gullies, much nearer the shallower: a gorge drains most of the top
        let edge = |i: usize| {
            let (p, q) = (size[i].powf(1.5), size[i + 1].powf(1.5));
            xs[i] + (xs[i + 1] - xs[i]) * p / (p + q)
        };
        for i in 0..GULLIES {
            let a = if i == 0 { X0 } else { edge(i - 1) };
            let b = if i + 1 == GULLIES { X1 } else { edge(i) };
            let pan = PANS
                .iter()
                .enumerate()
                .filter(|(_, p)| (p.0 - xs[i]).abs() < p.2 * 0.75)
                .min_by(|p, q| (p.1 .0 - xs[i]).abs().total_cmp(&(q.1 .0 - xs[i]).abs()))
                .map(|(k, _)| k);
            let big = size[i] > 0.6;
            let ledge = if big {
                0.0
            } else {
                self.rand() * self.rand() * 0.45
            };
            let reach = if big { 1.0 } else { 0.45 + 0.55 * self.rand() };
            self.gullies.push(Gully {
                x: xs[i],
                a,
                b,
                store: 0.0,
                flow: 0.0,
                size: size[i],
                ledge,
                reach: reach.max(ledge + 0.25),
                spread: 0.0,
                pan,
            });
        }
    }

    fn lay_frogs(&mut self) {
        for pan in 0..PANS.len() {
            for k in 0..FROGS_PER_PAN {
                let at = (k as f32 + 0.2 + self.rand() * 0.6) / FROGS_PER_PAN as f32;
                let kind = ((pan + k) % 3) as u8;
                let wait = 0.5 + self.rand() * 3.0;
                self.frogs.push(Frog {
                    pan,
                    at,
                    kind,
                    out: 0.0,
                    wait,
                    calling: 0.0,
                });
            }
        }
    }

    /// A new storm cloud at (x, y), holding `water`.
    pub fn cloud(&mut self, x: f32, y: f32, water: f32) -> Option<usize> {
        if self.clouds.len() >= MAX_CLOUDS {
            // the driest goes, unless every one is held
            let i = self
                .clouds
                .iter()
                .enumerate()
                .filter(|(_, c)| c.held.is_none())
                .min_by(|a, b| a.1.water.total_cmp(&b.1.water))
                .map(|(i, _)| i)?;
            self.clouds.swap_remove(i);
        }
        let r = 0.42 + self.rand() * 0.16;
        let seed = (self.rand() * 65535.0) as u32;
        self.clouds.push(Cloud {
            x,
            y,
            r,
            water,
            rain: 0.0,
            held: None,
            aim: [x, y],
            age: 0.0,
            push: 0.0,
            seed,
        });
        Some(self.clouds.len() - 1)
    }

    /// A finger comes down at (x, y) in the sky: the nearest cloud is led to it, or a new one gathers there.
    pub fn take(&mut self, id: u64, x: f32, y: f32) {
        let y = y.clamp(0.08, 0.62);
        let near = self
            .clouds
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.held.is_none() && (c.x - x).abs() < c.r * 0.55 && (c.y - y).abs() < 0.12
            })
            .min_by(|a, b| (a.1.x - x).abs().total_cmp(&(b.1.x - x).abs()))
            .map(|(i, _)| i);
        let i = match near {
            Some(i) => Some(i),
            None => self.cloud(x, y, 0.5),
        };
        if let Some(c) = i.and_then(|i| self.clouds.get_mut(i)) {
            c.held = Some(id);
            c.aim = [x, y];
            // a finger's touch starts the rain at once: the cloud is already heavy enough to drop some
            c.water = c.water.max(0.6);
        }
        // the touch answers with a stroke of lightning under the cloud
        if let Some(c) = i.and_then(|i| self.clouds.get(i)).copied() {
            self.strike(c.x, c.y + c.r * 0.12);
        }
    }

    pub fn lead(&mut self, id: u64, x: f32, y: f32) {
        for c in self.clouds.iter_mut().filter(|c| c.held == Some(id)) {
            c.aim = [x, y.clamp(0.08, 0.62)];
        }
    }

    pub fn release(&mut self, id: u64) {
        for c in self.clouds.iter_mut().filter(|c| c.held == Some(id)) {
            c.held = None;
        }
    }

    pub fn release_all(&mut self) {
        for c in &mut self.clouds {
            c.held = None;
        }
    }

    /// The wind carries the clouds east (right); a held cloud follows its finger and keeps gathering water;
    /// a cloud rains as hard as its water allows, and empties, thins and goes.
    /// A stroke of lightning from (x, y) down to the ground, and its thunder.
    pub fn strike(&mut self, x: f32, y: f32) {
        if self.bolts.len() >= 4 {
            self.bolts.remove(0);
        }
        let seed = (self.rand() * 65535.0) as u32 + 1;
        let flash = self.since_flash >= FLASH_GAP;
        if flash {
            self.since_flash = 0.0;
        }
        self.bolts.push(Bolt {
            x,
            y,
            age: 0.0,
            seed,
            flash,
        });
        self.heard.strikes += 1;
        self.heard.strike_pan = x * 2.0 - 1.0;
    }

    fn sky(&mut self, dt: f32) {
        for b in &mut self.bolts {
            b.age += dt;
        }
        self.since_flash += dt;
        if let Some(t) = self.pending.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.pending = None;
                if let Some(c) = self
                    .clouds
                    .iter()
                    .max_by(|a, b| a.rain.total_cmp(&b.rain))
                    .copied()
                {
                    self.strike(c.x + 0.03, c.y + c.r * 0.12);
                }
            }
        }
        self.bolts.retain(|b| b.age < BOLT_LIFE);
        // a heavy storm strikes now and then by itself
        let heavy: Vec<(f32, f32)> = self
            .clouds
            .iter()
            .filter(|c| c.rain > 0.7)
            .map(|c| (c.x, c.y + c.r * 0.12))
            .collect();
        for (x, y) in heavy {
            if self.rand() < dt * 0.12 {
                let off = (self.rand() - 0.5) * 0.12;
                self.strike(x + off, y);
            }
        }
        const WIND: f32 = 0.018;
        for c in &mut self.clouds {
            c.age += dt;
            if c.held.is_some() {
                let k = 1.0 - (-dt * 5.0).exp();
                c.x += (c.aim[0] - c.x) * k;
                c.y += (c.aim[1] - c.y) * k;
                c.water = (c.water + dt * 0.3).min(1.6);
            } else {
                c.x += (WIND + c.push) * dt;
                c.push *= (-dt * 1.1).exp();
                // a young storm is still building
                if c.age < 7.0 {
                    c.water = (c.water + dt * 0.18).min(1.6);
                }
            }
            let aim = (c.water / 0.5).clamp(0.0, 1.0);
            let k = 1.0 - (-dt * 2.0).exp();
            c.rain += (aim - c.rain) * k;
            c.water = (c.water - c.rain * dt * 0.085).max(0.0);
        }
        self.clouds.retain(|c| {
            c.held.is_some() || (c.x - c.r < 1.15 && (c.water > 0.02 || c.rain > 0.02))
        });
        let water: f32 = self.clouds.iter().map(|c| c.water).sum();
        if water < 0.3 {
            self.calm += dt;
        } else {
            self.calm = 0.0;
        }
        if self.calm > 20.0 && self.clouds.len() < MAX_CLOUDS {
            // the next storm builds up over the plain, somewhere west of the rock's middle, and drifts east
            let y = 0.2 + self.rand() * 0.1;
            let x = 0.12 + self.rand() * 0.45;
            self.cloud(x, y, 1.7);
            self.calm = 0.0;
        }
    }

    /// Where the rain lands: under each cloud, a little downwind of it.
    fn rain_columns(&mut self) {
        self.rain.fill(0.0);
        for c in &self.clouds {
            let swell = (c.age / 1.2).clamp(0.45, 1.0);
            let w = c.r * 0.38 * swell.max(0.2);
            let lo = ((c.x - 2.5 * w) * NX as f32).floor().max(0.0) as usize;
            let hi = (((c.x + 2.5 * w) * NX as f32).ceil().max(0.0) as usize).min(NX);
            for i in lo..hi {
                let d = (col_x(i) - c.x - 0.02) / w;
                self.rain[i] += c.rain * (-d * d).exp();
            }
        }
        for v in &mut self.rain {
            *v = v.min(1.2);
        }
    }

    /// The water on the rock: each catchment gathers what falls on it and, once its film is full, pours
    /// it down its gully; wet rock darkens and dries back.
    fn water(&mut self, dt: f32) {
        let sheds = self.on[0];
        for g in &mut self.gullies {
            let lo = (g.a * NX as f32) as usize;
            let hi = ((g.b * NX as f32) as usize).min(NX);
            let caught: f32 = self.rain[lo.min(hi)..hi].iter().sum::<f32>() / NX as f32;
            if sheds {
                g.store += caught * dt;
                let over = (g.store - FILM).max(0.0);
                g.flow = over * DRAIN / CLEFT;
                g.store -= over * DRAIN * dt;
            } else {
                // a porous rock would drink it: nothing runs
                g.store = 0.0;
                g.flow = 0.0;
            }
        }
        let dry = (-dt * std::f32::consts::LN_2 / DRY_HALF).exp();
        let shine = (-dt * std::f32::consts::LN_2 / SHEEN_HALF).exp();
        for i in 0..NX {
            let on_rock = profile(col_x(i)) > 0.0;
            let r = if on_rock { self.rain[i] } else { 0.0 };
            // rain on open rock only dulls it; the dark comes down with the water in the channels
            let soak = (RAIN_WET - self.wet[i]).max(0.0);
            self.wet[i] = (self.wet[i] * dry + r * dt * 0.9 * soak).clamp(0.0, 1.0);
            self.sheen[i] = (self.sheen[i] * shine + r * dt * 1.6).clamp(0.0, 1.0);
        }
        // a running fall darkens the rock down its channel, the wet spreading out from it while it runs
        for g in &mut self.gullies {
            let on = (g.flow * 6.0).min(1.0);
            if on > 0.05 {
                g.spread = (g.spread + dt * on * 0.15).min(1.0);
            } else {
                g.spread = (g.spread - dt * 0.04).max(0.0);
            }
            let half = 0.6 + g.size * 1.0 + g.spread * (0.8 + g.size * 2.5);
            let c = g.x * NX as f32 - 0.5;
            let lo = (c - 2.0 * half).floor().max(0.0) as usize;
            let hi = ((c + 2.0 * half).ceil() as usize + 1).min(NX);
            for j in lo..hi {
                let d = (j as f32 - c) / half;
                // darkest in the channel, paler out to its edges
                let aim = (-d * d).exp() * on;
                let k = (dt * 2.5).min(1.0);
                if aim > self.wet[j] {
                    self.wet[j] += (aim - self.wet[j]) * k;
                }
                let gleam = aim * (-d * d * 2.0).exp();
                if gleam > self.sheen[j] {
                    self.sheen[j] += (gleam - self.sheen[j]) * k;
                }
            }
        }
    }

    /// The claypans fill from the falls and the rain, seep and dry; the sand under them soaks.
    fn pans(&mut self, dt: f32) {
        let mut inflow = [0.0f32; 3];
        for g in &self.gullies {
            if let Some(p) = g.pan {
                inflow[p] += g.flow * 0.9;
            }
        }
        for (p, pan) in PANS.iter().enumerate() {
            let i = ((pan.0 * NX as f32) as usize).min(NX - 1);
            inflow[p] += self.rain[i] * 0.05;
            let v = self.pans[p];
            self.pans[p] = (v + (inflow[p] * (1.0 - v) - PAN_LOSS * v) * dt).clamp(0.0, 1.0);
            let s = self.soak[p];
            self.soak[p] = (s + (SOAK * v * (1.0 - s) - SOAK_LOSS * s) * dt).clamp(0.0, 1.0);
        }
    }

    fn frogs(&mut self, dt: f32) {
        let mut calls = [0u32; 3];
        let mut awake = 0.0;
        let wakes = self.on[2];
        let mut seed = self.seed;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for f in &mut self.frogs {
            let soak = self.soak[f.pan];
            let up = wakes && (soak > AWAKE || (f.out > 0.5 && soak > ASLEEP));
            let aim = if up { 1.0 } else { 0.0 };
            f.out += (aim - f.out).clamp(-dt * 1.5, dt * 0.8);
            f.calling = (f.calling - dt).max(0.0);
            if f.out > 0.9 {
                awake += 1.0;
                f.wait -= dt;
                if f.wait <= 0.0 {
                    // a chorus: the more water, the more eager
                    let eager = 0.6 + self.pans[f.pan];
                    f.wait = (0.7 + rnd() * 2.0 + rnd() * rnd() * 6.0) / eager;
                    f.calling = [0.9, 1.0, 0.6][f.kind as usize];
                    calls[f.kind as usize] += 1;
                }
            } else {
                f.calling = 0.0;
            }
        }
        self.seed = seed;
        self.heard.calls = calls;
        self.heard.awake = awake / self.frogs.len().max(1) as f32;
    }

    fn listen(&mut self) {
        let (mut r, mut rp) = (0.0, 0.0);
        for (i, v) in self.rain.iter().enumerate() {
            r += v;
            rp += v * (col_x(i) * 2.0 - 1.0);
        }
        self.heard.rain = (r / NX as f32 * 2.2).min(1.0);
        self.heard.rain_pan = if r > 1e-4 { rp / r } else { 0.0 };
        let (mut f, mut fp) = (0.0, 0.0);
        for g in &self.gullies {
            f += g.flow;
            fp += g.flow * (g.x * 2.0 - 1.0);
        }
        self.heard.falls = (f * 0.9).min(1.0);
        self.heard.falls_pan = if f > 1e-4 { fp / f } else { 0.0 };
    }

    pub fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.heard.strikes = 0;
        self.sky(dt);
        self.rain_columns();
        self.water(dt);
        self.pans(dt);
        self.frogs(dt);
        self.listen();
    }

    /// The opening: the rock dry and red, a storm rolling in from the west over its western half, already
    /// raining as it comes, a second cloud building to the east, and the frogs still at the claypans from
    /// the last rain; its first stroke of lightning a second in.
    pub fn open(&mut self) {
        self.cloud(0.0, 0.23, 1.9);
        self.cloud(0.72, 0.29, 0.15);
        if let Some(c) = self.clouds.first_mut() {
            c.age = 1.0;
            c.rain = 0.55;
            c.push = 0.3;
        }
        self.pans = [0.5, 0.3, 0.45];
        self.soak = [0.5, 0.42, 0.3];
        self.pending = Some(0.9);
    }

    /// The sky cleared and the rock dry, as after a storm has long passed.
    pub fn clear(&mut self) {
        self.clouds.clear();
        for g in &mut self.gullies {
            g.store = 0.0;
            g.flow = 0.0;
            g.spread = 0.0;
        }
        for i in 0..NX {
            self.wet[i] = 0.0;
            self.sheen[i] = 0.0;
            self.rain[i] = 0.0;
        }
        self.calm = 0.0;
        self.bolts.clear();
        self.pending = None;
    }

    /// The falls' total flow, for tests and the plans.
    pub fn flowing(&self) -> f32 {
        self.gullies.iter().map(|g| g.flow).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_start_with_rain_and_stop_after() {
        let mut r = Rock::new();
        r.cloud(0.5, 0.25, 2.0);
        let mut t = 0.0;
        while r.flowing() < 0.05 && t < 10.0 {
            r.step(0.05);
            t += 0.05;
        }
        assert!(t < 6.0, "falls took {t} s");
        // let it pour a few seconds, then the sky clears
        for _ in 0..80 {
            r.step(0.05);
        }
        r.clouds.clear();
        for _ in 0..200 {
            r.step(0.05);
        }
        assert!(r.wet.iter().any(|w| *w > 0.2), "dried too fast");
        for _ in 0..200 {
            r.step(0.05);
        }
        assert!(r.flowing() < 0.005, "still {}", r.flowing());
    }

    #[test]
    fn no_runoff_no_falls() {
        let mut r = Rock::new();
        r.on[0] = false;
        r.cloud(0.5, 0.25, 2.0);
        for _ in 0..100 {
            r.step(0.05);
        }
        assert_eq!(r.flowing(), 0.0);
    }

    #[test]
    fn frogs_wake_when_soaked() {
        let mut r = Rock::new();
        r.open();
        for _ in 0..400 {
            r.step(0.05);
        }
        assert!(r.frogs.iter().any(|f| f.out > 0.9));
        r.on[2] = false;
        for _ in 0..60 {
            r.step(0.05);
        }
        assert!(r.frogs.iter().all(|f| f.out < 0.1));
    }

    #[test]
    fn profile_is_a_loaf() {
        assert_eq!(profile(0.0), 0.0);
        assert!(profile(0.5) > 0.9);
        assert!(profile(0.15) > 0.6, "{}", profile(0.15));
        assert!(profile(0.96) < 0.2, "{}", profile(0.96));
    }
}
