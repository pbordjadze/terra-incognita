//! The air over Pingxi on the night of the Lantern Festival, and the lanterns in it: real hot-air arithmetic
//! (SOURCES.md). A lantern is a paper bag over a burning wad of oil-soaked joss paper; the flame heats the air
//! inside, the air inside grows lighter than the night's (the ideal gas law), and the lantern lifts when that
//! difference, times its volume, outweighs its paper, bamboo and fuel (Archimedes). The paper leaks the heat
//! away, so the inside settles where the flame's heat and the paper's loss balance; the fuel burns down, and
//! the lantern cools and comes down. The wind is light in the valley and stronger above its ridges.
//!
//! Units are SI and seconds are real ones: the toy runs this air `PACE` times faster than life.

use crate::rng::Rng;

/// The toy's clock runs this many times faster than the air's.
pub const PACE: f32 = 5.0;

/// The night at Pingxi on the 15th of the first lunar month: about 15 °C at the valley floor.
pub const T0: f32 = 288.0;
/// The valley floor's air pressure (Pa): Shifen is about 200 m above the sea.
pub const P0: f32 = 99_000.0;
const G: f32 = 9.81;
/// air's molar mass (kg/mol) and the gas constant (J/mol K)
const M: f32 = 0.028_96;
const R: f32 = 8.314;
/// the troposphere's lapse rate (K/m)
const LAPSE: f32 = 0.0065;
/// air's heat capacity at constant pressure (J/kg K), and the paper's
const CP_AIR: f32 = 1005.0;
const CP_PAPER: f32 = 1340.0;
/// the fuel's heat (J/kg): kerosene and soybean oil (about 43 MJ/kg) soaked into joss paper (about 17)
const FUEL_HEAT: f32 = 33.0e6;
/// the share of the flame's heat that stays in the lantern's air (the rest leaves as light and in the plume)
const KEPT: f32 = 0.7;
/// the paper's skin: heat lost a square metre a kelvin (W/m² K), in still air and a metre a second faster
const SKIN_STILL: f32 = 6.0;
const SKIN_WIND: f32 = 3.0;
/// paper starts to char here; the lantern's crown can catch (K)
const CHAR: f32 = 470.0;
/// drag coefficient going up (the TU Delft model's) and coming down, mouth first
const CD_UP: f32 = 0.3;
const CD_DOWN: f32 = 0.6;
/// where the lantern is held: the ring raised above the heads (m)
pub const HELD_Z: f32 = 2.1;
/// the valley's ridges above the launch field (m), and the wind above them (m/s)
const RIDGE: f32 = 120.0;
const WIND_ALOFT: f32 = 4.0;
const WIND_FLOOR: f32 = 0.5;

/// The rules a reader can switch off (the sheet's lines, in order).
pub const RULES: [&str; 3] = [
    "Paper and fuel have weight",
    "The paper lets the heat out",
    "Wind grows with height",
];
pub const WEIGHT: usize = 0;
pub const LEAK: usize = 1;
pub const WIND: usize = 2;

/// The air outside at height `z` above the valley floor: (temperature K, pressure Pa, density kg/m³).
pub fn air(z: f32) -> (f32, f32, f32) {
    let z = z.max(0.0);
    let t = T0 - LAPSE * z;
    let p = P0 * (1.0 - LAPSE * z / T0).powf(G * M / (R * LAPSE));
    (t, p, p * M / (R * t))
}

/// The wind at height `z` (m/s along its heading): sheltered in the valley, a power law above the ridges.
pub fn wind_at(z: f32, gust: f32, on: bool) -> f32 {
    if !on {
        return 0.0;
    }
    let z = z.max(0.0);
    let aloft = WIND_ALOFT * (z.max(1.0) / RIDGE).powf(0.25) * gust;
    let s = ((z - 0.3 * RIDGE) / (0.9 * RIDGE)).clamp(0.0, 1.0);
    let s = s * s * (3.0 - 2.0 * s);
    WIND_FLOOR + (aloft - WIND_FLOOR) * s
}

/// The wind's heading over the ground (x across the view, y away from it): mostly to the right, a little away.
pub const HEADING: [f32; 2] = [0.82, 0.57];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    /// held at the ring, filling (by the crowd, or by a finger)
    Held { by_finger: bool },
    /// let go
    Free,
    /// the crown caught: burning, falling
    Burning,
    /// gone (landed, or out of sight)
    Gone,
}

/// A Pingxi lantern: about 1.35 m tall, its bamboo ring 65 cm across (New Taipei's rules: 130–140 cm, ring
/// 60–70 cm, at most 300 g), four sheets of paper.
#[derive(Clone, Debug)]
pub struct Lantern {
    pub stage: Stage,
    /// where (m): x across, y away from the watcher, z up from the valley floor
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// the air inside (K)
    pub inside: f32,
    /// fuel left and at lighting (kg)
    pub fuel: f32,
    pub fuel0: f32,
    /// paper, bamboo and wire (kg)
    pub dry: f32,
    /// the bag's volume (m³) and paper area (m²)
    pub volume: f32,
    pub area: f32,
    /// how long since it was lit (real s), and its fuel's burn time (s)
    pub age: f32,
    pub burn: f32,
    /// the paper filled out, 0 slack .. 1 taut (follows the lift)
    pub fill: f32,
    /// how long it has been pulling at the hands (s); the crowd lets go after `patience`
    pub pulling: f32,
    pub patience: f32,
    /// set when it sagged back after being let go too early (for the sound and the troupe)
    pub sagged: bool,
    /// it will catch fire at this inside temperature (K), or never
    pub catches: f32,
    /// time since the crown caught (s)
    pub burning: f32,
    pub seed: u32,
}

impl Lantern {
    /// A lantern just lit at `pos` (on the ground, held at the ring).
    pub fn lit(pos: [f32; 3], by_finger: bool, rng: &mut Rng) -> Lantern {
        let size = rng.range(0.95, 1.05);
        let volume = 0.60 * size * size * size;
        let area = 4.7 * size * size;
        // about 14 g a square metre of paper, 24 g of bamboo and wire, 45 g of fuel (a third of it all)
        let dry = area * 0.014 * rng.range(0.92, 1.1) + 0.024;
        let fuel = 0.045 * rng.range(0.85, 1.15);
        Lantern {
            stage: Stage::Held { by_finger },
            pos: [pos[0], pos[1], HELD_Z],
            vel: [0.0; 3],
            inside: air(0.0).0,
            fuel,
            fuel0: fuel,
            dry,
            volume,
            area,
            age: 0.0,
            burn: rng.range(170.0, 280.0),
            fill: 0.0,
            pulling: 0.0,
            patience: rng.range(1.0, 7.0),
            sagged: false,
            catches: if rng.f() < 0.07 {
                rng.range(380.0, 400.0)
            } else {
                f32::INFINITY
            },
            burning: 0.0,
            seed: rng.u(),
        }
    }

    /// Whole mass now (kg), without the air inside.
    pub fn mass(&self) -> f32 {
        self.dry + self.fuel
    }

    /// The flame's burning rate now, 0..1 of full: it takes a few seconds to catch all round, and gutters
    /// as the last of the fuel goes.
    pub fn flame(&self) -> f32 {
        if self.fuel <= 0.0 {
            return 0.0;
        }
        let catch = (self.age / 6.0).clamp(0.0, 1.0);
        let left = (self.fuel / self.fuel0).clamp(0.0, 1.0);
        catch * left.powf(0.25)
    }

    /// Lift less weight (N), positive when it pulls up. `weighs` is the weight rule's switch.
    pub fn pull(&self, weighs: bool) -> f32 {
        let (_, p, rho) = air(self.pos[2]);
        let inner = p * M / (R * self.inside);
        let lift = (rho - inner) * G * self.volume;
        let weight = if weighs { self.mass() * G } else { 0.0 };
        lift - weight
    }

    /// What it would need to lift: the inside temperature at which lift equals weight (K).
    pub fn needs(&self) -> f32 {
        let (t, _, rho) = air(self.pos[2]);
        let d = (self.mass() / self.volume / rho).min(0.9);
        t / (1.0 - d)
    }

    /// The heat balance: the flame in, the paper's skin out, over the air's and paper's heat capacity.
    fn heat(&mut self, dt: f32, leaks: bool, rel_speed: f32) {
        let (t_out, p, _) = air(self.pos[2]);
        let rate = self.flame() * self.fuel0 / self.burn;
        let burnt = (rate * dt).min(self.fuel);
        self.fuel -= burnt;
        let power = rate * FUEL_HEAT * KEPT;
        let skin = if leaks {
            (SKIN_STILL + SKIN_WIND * rel_speed) * self.area
        } else {
            0.0
        };
        let inner = p * M / (R * self.inside);
        let capacity = inner * self.volume * CP_AIR + self.area * 0.014 * CP_PAPER;
        // implicit in the loss, so a long step can't overshoot
        let k = skin / capacity;
        let target_rise = power / capacity;
        self.inside = (self.inside + dt * (target_rise + k * t_out)) / (1.0 + dt * k);
        // with the paper's loss off, nothing stops the heating but the paper charring
        self.inside = self.inside.min(CHAR + 60.0);
        if self.burning > 0.0 {
            // the crown is open: the hot air pours out
            self.inside += (t_out - self.inside) * (1.0 - (-dt / 1.2).exp());
        }
    }

    /// One step of `dt` real seconds in the wind `w` (m/s over the ground, x and y).
    pub fn step(&mut self, dt: f32, on: &[bool; 3], gust: f32, rng: &mut Rng) {
        if self.stage == Stage::Gone {
            return;
        }
        self.age += dt;
        let w = wind_at(self.pos[2], gust, on[WIND]);
        let wind = [w * HEADING[0], w * HEADING[1]];
        let rel = ((wind[0] - self.vel[0]).powi(2)
            + (wind[1] - self.vel[1]).powi(2)
            + self.vel[2].powi(2))
        .sqrt();
        self.heat(dt, on[LEAK], rel);
        let pull = self.pull(on[WEIGHT]);
        let taut = (pull / (self.mass() * G) + 1.0).clamp(0.0, 1.0);
        self.fill += (taut - self.fill) * (1.0 - (-dt / 1.5).exp());
        if self.burning <= 0.0 && self.inside > self.catches {
            self.stage = Stage::Burning;
            self.burning = 1e-3;
        }
        match self.stage {
            Stage::Held { by_finger } => {
                self.vel = [0.0; 3];
                if pull > 0.02 * self.mass() * G {
                    self.pulling += dt;
                    // the crowd lets go once it pulls (a finger lets go when it lifts); a weightless lantern
                    // slips out of any hands at once
                    if (!by_finger && self.pulling > self.patience) || !on[WEIGHT] {
                        self.stage = Stage::Free;
                    }
                } else {
                    self.pulling = 0.0;
                }
            }
            Stage::Free | Stage::Burning => self.fly(dt, pull, wind, rng),
            Stage::Gone => {}
        }
        if self.stage == Stage::Burning {
            self.burning += dt;
            self.fuel = (self.fuel - dt * 0.004).max(0.0);
        }
    }

    /// Newton's second law up (lift, weight, drag), and the wind's drag across.
    fn fly(&mut self, dt: f32, pull: f32, wind: [f32; 2], rng: &mut Rng) {
        let (_, p, rho) = air(self.pos[2]);
        let inner = p * M / (R * self.inside);
        // the air inside moves with it, and some of the air round it (added mass)
        let inertia = self.mass() + (inner + 0.5 * rho) * self.volume;
        let r = (3.0 * self.volume / (4.0 * std::f32::consts::PI)).cbrt();
        let a = std::f32::consts::PI * r * r;
        let vz = self.vel[2];
        let cd = if vz > 0.0 { CD_UP } else { CD_DOWN };
        let drag = 0.5 * rho * a * cd * vz * vz.abs();
        self.vel[2] += dt * (pull - drag) / inertia;
        // across: the side of the bag in the wind, bluff (cd ~1), and a little turbulence
        let side = 1.3 * self.volume.powf(2.0 / 3.0);
        for k in 0..2 {
            let du = wind[k] - self.vel[k];
            self.vel[k] += dt * 0.5 * rho * side * du * du.abs() / inertia;
            self.vel[k] += rng.gauss() * 0.25 * dt.sqrt();
        }
        for k in 0..3 {
            self.pos[k] += self.vel[k] * dt;
        }
        if self.pos[2] < HELD_Z && self.vel[2] < 0.0 {
            if self.stage == Stage::Free && self.fuel > 0.0 && self.age < self.burn * 0.8 {
                // let go too soon: it settles back into the hands, which hold it till it pulls
                self.pos[2] = HELD_Z;
                self.vel = [0.0; 3];
                self.stage = Stage::Held { by_finger: false };
                self.pulling = 0.0;
                self.patience = 2.0;
                self.sagged = true;
            } else if self.pos[2] <= 0.0 {
                self.stage = Stage::Gone;
            }
        }
    }

    /// The finger lets go.
    pub fn let_go(&mut self) {
        if let Stage::Held { by_finger: true } = self.stage {
            self.stage = Stage::Free;
            // the hands' last push up as the ring leaves them
            self.vel[2] = 0.15;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly_one(hold: f32) -> (f32, bool) {
        let mut rng = Rng::new(7);
        let mut l = Lantern::lit([0.0, 8.0, 0.0], true, &mut rng);
        l.catches = f32::INFINITY;
        let on = [true; 3];
        let mut t = 0.0;
        while t < hold {
            l.step(0.05, &on, 1.0, &mut rng);
            t += 0.05;
        }
        l.let_go();
        let mut top: f32 = 0.0;
        for _ in 0..(600.0 / 0.05) as usize {
            l.step(0.05, &on, 1.0, &mut rng);
            top = top.max(l.pos[2]);
            if l.stage == Stage::Gone {
                break;
            }
        }
        (top, l.sagged)
    }

    #[test]
    fn early_sags_and_full_rises_a_few_hundred_metres() {
        let (_, sagged) = fly_one(3.0);
        assert!(sagged, "let go after 3 s it should sag back");
        let (top, sagged) = fly_one(40.0);
        assert!(!sagged);
        assert!((100.0..900.0).contains(&top), "top {top}");
    }

    #[test]
    fn it_balances_near_a_hundred_degrees() {
        let mut rng = Rng::new(3);
        let l = Lantern::lit([0.0, 8.0, 0.0], true, &mut rng);
        let need = l.needs();
        assert!((340.0..420.0).contains(&need), "needs {need}");
    }
}
