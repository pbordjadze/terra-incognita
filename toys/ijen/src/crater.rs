//! The crater floor of Kawah Ijen at night, as a grid over the picture: the rock falling from the crater's
//! rim to the acid lake's shore, the vents on it, the sulfur that runs from them and sets, the gas and its
//! blue fire.
//!
//! The rules (SOURCES.md has each one's source):
//! - Gas leaves the vents hot (up to 600 °C) and its sulfur burns blue where it meets the air: a flame
//!   standing over each vent, leaning in the wind (`Lick`s).
//! - Sulfur condenses and runs down the rock as a liquid, dark red above 200 °C. Above about 260 °C it burns
//!   as it runs, so the blue fire runs downhill on it. It is thick between about 160 and 195 °C (its rings
//!   open into chains, ten thousand times the viscosity) and runny again below, and it sets lemon yellow at
//!   about 115 °C. Set sulfur raises the rock, so later flows turn aside round it.
//! - The gas, burnt or not, rises and the wind carries it across the crater.
//! - A tap on the rock opens a vent; a tap on set sulfur breaks it, as the miners do.
//!
//! Time runs faster than life: a flow that would take minutes to set sets in seconds.

mod flow;
mod hands;

/// The grid: columns across the picture, rows down it.
pub const NX: usize = 60;
pub const NY: usize = 128;

/// Sulfur sets (°C), burns in air above (°C), the vents give it at (°C), the air.
pub const SETS: f32 = 115.0;
pub const BURNS: f32 = 260.0;
pub const VENT_T: f32 = 340.0;
const AIR_T: f32 = 15.0;

/// The rules a switch can turn off: the fire, the setting, the wind.
pub const RULES: [&str; 3] = [
    "Sulfur burns in the air",
    "Molten sulfur sets as it cools",
    "Wind carries the gas",
];

const MAX_VENTS: usize = 9;
const MAX_LICKS: usize = 1400;
const MAX_CHIPS: usize = 160;
/// The simulation's step (s).
pub const STEP: f32 = 1.0 / 30.0;

/// The crater's rim (fraction of the picture's height from the top) at `u` across.
pub fn rim(u: f32) -> f32 {
    0.165 + 0.03 * (u * 7.0 + 1.0).sin() + 0.015 * (u * 17.0).sin()
}

/// The lake's near shore (fraction down) at `u` across.
pub fn shore(u: f32) -> f32 {
    0.80 + 0.022 * (u * 5.0 + 0.4).sin() + 0.009 * (u * 13.0).sin()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    Sky,
    Rock,
    Lake,
}

pub fn region(u: f32, v: f32) -> Region {
    if v < rim(u) {
        Region::Sky
    } else if v > shore(u) {
        Region::Lake
    } else {
        Region::Rock
    }
}

/// How freely molten sulfur runs at `t` °C (0..1 of a cell's liquid moved a step): thick when hottest
/// and burning, thickest between 160 and 195 °C, runny below.
pub fn runs(t: f32) -> f32 {
    if t < SETS {
        0.0
    } else if t < 160.0 {
        0.55
    } else if t < 195.0 {
        0.04
    } else {
        0.06 + 0.10 * ((t - 195.0) / 150.0).min(1.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Vent {
    /// where (cells)
    pub x: f32,
    pub y: f32,
    /// its ordinary strength and a burst after it opens (both 0..), its seconds open, and 0..1 as it
    /// opens and closes
    pub rate: f32,
    pub burst: f32,
    pub age: f32,
    pub open: f32,
    pub closing: bool,
    /// opened by a finger
    pub new: bool,
    /// its own slow breathing: each vent flares and gutters out of step with the others
    pub phase: f32,
}

impl Vent {
    pub fn strength(&self) -> f32 {
        let a = (self.age * 0.29 + self.phase).sin() * 0.6
            + (self.age * 0.71 + self.phase * 2.3).sin() * 0.4;
        let breath = 0.2 + 0.9 * (0.5 + 0.5 * a);
        (self.rate * breath + self.burst) * self.open
    }
}

/// A tongue of blue flame: where it is and goes (cells, cells/s), its age and life (s), its size and heat.
#[derive(Clone, Copy, Debug)]
pub struct Lick {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    /// from a vent's jet (1) or the burning flow (0)
    pub jet: f32,
}

/// A piece of broken sulfur thrown up.
#[derive(Clone, Copy, Debug)]
pub struct Chip {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
}

/// What the sound hears since it last listened.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    pub opened: u32,
    pub broke: u32,
    pub quenched: f32,
    pub set: f32,
    /// vents that flared up by themselves
    pub flared: u32,
}

#[derive(Clone)]
pub struct Crater {
    pub ground: Vec<f32>,
    pub liquid: Vec<f32>,
    pub temp: Vec<f32>,
    pub crust: Vec<f32>,
    /// seconds since the crust there set (it crackles while young)
    pub crust_age: Vec<f32>,
    pub plume: Vec<f32>,
    /// the flame's light on the rock and the gas, blurred
    pub light: Vec<f32>,
    scratch: Vec<f32>,
    flow: Vec<f32>,
    flow_t: Vec<f32>,
    /// where each cell's liquid mostly goes (a cell's index, or u16::MAX: nowhere)
    pub down: Vec<u16>,
    /// the cells burning now
    fire: Vec<u16>,
    pub vents: Vec<Vent>,
    pub licks: Vec<Lick>,
    pub chips: Vec<Chip>,
    /// the wind (cells/s, + to the right) and where the finger last set it
    pub wind: f32,
    pub wind_aim: f32,
    pub on: [bool; 3],
    pub heard: Heard,
    /// sulfur quenched along the shore lately, by column: it bleeds into the lake's dye
    pub bleed: Vec<f32>,
    /// how much is burning and how much gas leaves, now (for the sound)
    pub burning: f32,
    pub gas: f32,
    pub young: f32,
    seed: u32,
    pub t: f32,
    acc: f32,
    /// which half of a step the next frame runs
    second_half: bool,
    /// the opening's steps run so far
    spun: u32,
}

pub fn idx(i: usize, j: usize) -> usize {
    j * NX + i
}

/// The cell's centre as fractions of the picture.
pub fn uv(i: usize, j: usize) -> (f32, f32) {
    ((i as f32 + 0.5) / NX as f32, (j as f32 + 0.5) / NY as f32)
}

fn hash(i: usize, j: usize, k: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (j as u32).wrapping_mul(0x85EB_CA77) ^ k;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

fn smooth(x: f32, y: f32, k: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (xi as i32 as usize, yi as i32 as usize);
    let a = hash(i, j, k) * (1.0 - wx) + hash(i + 1, j, k) * wx;
    let b = hash(i, j + 1, k) * (1.0 - wx) + hash(i + 1, j + 1, k) * wx;
    a * (1.0 - wy) + b * wy
}

/// The rock's height (cells' own units): falling toward the lake, steeper under the rim, in ribs and
/// gullies that wander so the flows braid.
fn height(i: usize, j: usize) -> f32 {
    let (u, v) = uv(i, j);
    let fall = -v * 44.0 - 18.0 * (-(v - rim(u)).max(0.0) * 9.0).exp();
    let gully = 0.9 * (u * 19.0 + v * 6.0).sin() + 0.5 * (u * 37.0 - v * 11.0).sin();
    let rough = smooth(i as f32 * 0.35 + 3.0, j as f32 * 0.35 + 5.0, 7) * 1.6;
    fall + gully + rough
}

impl Default for Crater {
    fn default() -> Self {
        Self::new()
    }
}

impl Crater {
    pub fn new() -> Crater {
        let n = NX * NY;
        let mut ground = vec![0.0; n];
        for j in 0..NY {
            for i in 0..NX {
                ground[idx(i, j)] = height(i, j);
            }
        }
        let vent = |u: f32, v: f32, rate: f32| Vent {
            x: u * NX as f32,
            y: v * NY as f32,
            rate,
            burst: 0.0,
            age: 30.0,
            open: 1.0,
            closing: false,
            new: false,
            phase: u * 11.3 + v * 5.1,
        };
        Crater {
            ground,
            liquid: vec![0.0; n],
            temp: vec![AIR_T; n],
            crust: vec![0.0; n],
            crust_age: vec![99.0; n],
            plume: vec![0.0; n],
            light: vec![0.0; n],
            scratch: vec![0.0; n],
            flow: vec![0.0; n],
            flow_t: vec![0.0; n],
            down: vec![u16::MAX; n],
            fire: Vec::with_capacity(1024),
            vents: vec![
                vent(0.27, 0.44, 1.3),
                vent(0.33, 0.55, 0.6),
                vent(0.56, 0.38, 0.8),
                vent(0.70, 0.52, 1.0),
                vent(0.10, 0.60, 0.8),
                vent(0.50, 0.71, 1.1),
                vent(0.89, 0.64, 0.6),
            ],
            licks: Vec::with_capacity(MAX_LICKS),
            chips: Vec::with_capacity(MAX_CHIPS),
            wind: 2.0,
            wind_aim: 2.0,
            on: [true; 3],
            heard: Heard::default(),
            bleed: vec![0.0; NX],
            burning: 0.0,
            gas: 0.0,
            young: 0.0,
            seed: 0x1fe5_2a11,
            t: 0.0,
            acc: 0.0,
            second_half: false,
            spun: 0,
        }
    }

    pub fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// Runs `seconds` at once (the opening: the fire already running).
    pub fn spin_up(&mut self, seconds: f32) {
        while !self.spin_some((seconds / STEP) as u32, u32::MAX) {}
    }

    /// Runs at most `n` more steps of the opening's `total`; true once it has run them all.
    pub fn spin_some(&mut self, total: u32, n: u32) -> bool {
        let mut k = 0;
        while self.spun < total && k < n {
            // (the fire's light is only seen at the end)
            self.step_lit(STEP, self.spun + 8 >= total);
            self.spun += 1;
            k += 1;
        }
        if self.spun >= total {
            self.heard = Heard::default();
            return true;
        }
        false
    }

    pub fn advance(&mut self, dt: f32) {
        // half a step a frame (the flows, then the gas, the flames and their light), so no one frame does
        // a whole step; a slow frame slows the crater rather than making the next one slower
        let half = STEP * 0.5;
        self.acc = (self.acc + dt.clamp(0.0, 0.25)).min(1.5 * half);
        if self.acc >= half - 1e-6 {
            self.acc = (self.acc - half).max(0.0);
            if self.second_half {
                self.step_air(STEP, true);
            } else {
                self.step_ground(STEP);
            }
            self.second_half = !self.second_half;
        }
    }

    fn step_lit(&mut self, dt: f32, lit: bool) {
        self.step_ground(dt);
        self.step_air(dt, lit);
    }

    /// The first half of a step: the wind, the vents and the molten sulfur.
    fn step_ground(&mut self, dt: f32) {
        self.t += dt;
        let base = 2.0 + 1.5 * (self.t * 0.13).sin();
        let aim = if self.on[2] { self.wind_aim } else { 0.0 };
        // a finger's wind dies back to the night's breeze over some seconds
        self.wind_aim += (base - self.wind_aim) * (dt / 9.0);
        self.wind += (aim - self.wind) * (dt * 2.5).min(1.0);
        self.vents_step(dt);
        self.flow_step(dt);
    }

    /// The second: the gas, the flames, the pieces thrown and the fire's light.
    fn step_air(&mut self, dt: f32, lit: bool) {
        self.plume_step(dt);
        self.licks_step(dt);
        self.chips_step(dt);
        if lit {
            self.light_step();
        }
    }

    /// The gas: carried by the wind (more of it higher up), rising, spreading and thinning.
    fn plume_step(&mut self, dt: f32) {
        let wind = self.wind;
        self.scratch.copy_from_slice(&self.plume);
        let mut gas = 0.0;
        let decay = (-dt * 0.12).exp();
        for j in 0..NY {
            // the whole row moves alike: where it comes from is worked out once
            let (_, v) = uv(0, j);
            let lift = 1.0 - v;
            let vx = wind * (0.45 + 0.9 * lift);
            let vy = -7.0 - 4.0 * lift;
            let y = (j as f32 - vy * dt).clamp(0.0, NY as f32 - 1.001);
            let y0 = y.floor() as usize;
            let fy = y - y0 as f32;
            let y1 = (y0 + 1).min(NY - 1);
            for i in 0..NX {
                let x = (i as f32 - vx * dt).clamp(0.0, NX as f32 - 1.001);
                let x0 = x.floor() as usize;
                let fx = x - x0 as f32;
                let x1 = (x0 + 1).min(NX - 1);
                let s = &self.scratch;
                let a = s[idx(x0, y0)] * (1.0 - fx) + s[idx(x1, y0)] * fx;
                let b = s[idx(x0, y1)] * (1.0 - fx) + s[idx(x1, y1)] * fx;
                let p = (a * (1.0 - fy) + b * fy) * decay;
                self.plume[idx(i, j)] = p.min(6.0);
                gas += p;
            }
        }
        // and spreads a little into its neighbours
        self.scratch.copy_from_slice(&self.plume);
        for j in 1..NY - 1 {
            for i in 1..NX - 1 {
                let s = &self.scratch;
                let n = s[idx(i - 1, j)] + s[idx(i + 1, j)] + s[idx(i, j - 1)] + s[idx(i, j + 1)];
                self.plume[idx(i, j)] = s[idx(i, j)] * 0.8 + n * 0.05;
            }
        }
        // the edges let it go
        for j in 0..NY {
            self.plume[idx(0, j)] *= 0.8;
            self.plume[idx(NX - 1, j)] *= 0.8;
        }
        self.gas = gas;
    }

    fn licks_step(&mut self, dt: f32) {
        let wind = self.wind;
        for l in &mut self.licks {
            l.age += dt;
            l.vx += (wind * 1.4 - l.vx) * (dt * 4.0).min(1.0);
            // a flame speeds up as it rises (it is lighter than the air) and flickers
            l.vy *= 1.0 + dt * 0.8;
            l.x += l.vx * dt;
            l.y += l.vy * dt;
        }
        self.licks.retain(|l| l.age < l.life);
        if !self.on[0] {
            self.licks.clear();
        }
    }

    fn chips_step(&mut self, dt: f32) {
        for c in &mut self.chips {
            c.age += dt;
            c.vy += 60.0 * dt;
            c.x += c.vx * dt;
            c.y += c.vy * dt;
        }
        self.chips.retain(|c| c.age < c.life);
    }

    /// The fire's light, spread a few cells (what lights the gas and the rock around it).
    fn light_step(&mut self) {
        self.scratch.iter_mut().for_each(|x| *x = 0.0);
        for l in &self.licks {
            let (i, j) = (l.x as i32, l.y as i32);
            if i >= 0 && j >= 0 && (i as usize) < NX && (j as usize) < NY {
                self.scratch[idx(i as usize, j as usize)] += 0.05 * l.size;
            }
        }
        // a box blur seven cells wide, across then down (into `flow`, free between steps)
        // (running sums: each cell adds the one entering the window and drops the one leaving it)
        let r = 3i32;
        for j in 0..NY {
            let at = |i: i32| idx(i.clamp(0, NX as i32 - 1) as usize, j);
            let mut sum: f32 = (-r..=r).map(|d| self.scratch[at(d)]).sum();
            for i in 0..NX as i32 {
                self.flow[idx(i as usize, j)] = sum;
                sum += self.scratch[at(i + r + 1)] - self.scratch[at(i - r)];
            }
        }
        let mut young = 0.0;
        for i in 0..NX {
            let at = |j: i32| idx(i, j.clamp(0, NY as i32 - 1) as usize);
            let mut sum: f32 = (-r..=r).map(|d| self.flow[at(d)]).sum();
            for j in 0..NY {
                let c = idx(i, j);
                let jj = j as i32;
                let here = sum;
                sum += self.flow[at(jj + r + 1)] - self.flow[at(jj - r)];
                let sum = here;
                let target = (sum / 49.0 * 9.0).min(1.5);
                self.light[c] += (target - self.light[c]) * 0.35;
                if self.crust_age[c] < 4.0 {
                    young += self.crust[c].min(1.0);
                }
            }
        }
        self.young = young;
    }

    /// Back to the vents' opening state (a garbage restore, or the save's wind only).
    pub fn sane(&mut self) {
        for x in self
            .liquid
            .iter_mut()
            .chain(self.crust.iter_mut())
            .chain(self.plume.iter_mut())
        {
            if !x.is_finite() {
                *x = 0.0;
            }
        }
        if !self.wind.is_finite() {
            self.wind = 0.0;
        }
        if !self.wind_aim.is_finite() {
            self.wind_aim = 0.0;
        }
    }
}
