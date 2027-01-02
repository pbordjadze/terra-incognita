//! The weather and the water: the year's rains, the clouds and their rain (and a finger's cloud), the
//! water table in the sand, the lagoon's level and the river beyond the saddle, the dry season's wind.
//!
//! What it follows (`SOURCES.md`): the lagoons fill from the January–June rains, both as rain falling
//! into the hollows and as the water table in the sand rising, held up by the clay and rock under the
//! sand; at their fullest, in early July, the rivers cut through and join them; from August the water table
//! falls and the levels drop by up to a metre a month; by December most are dry, and the north-easterly
//! wind drives the sand. A year here passes in `YEAR` seconds.

use crate::stage::{self, ground, CHANNEL_X, DEPTH, RIVER_HIGH, RIVER_LOW, SILL, SILL_X};

/// How high the clouds float (world y), and where the season's clouds sail in.
pub const CLOUD_LO: f64 = 13.0;
pub const CLOUD_HI: f64 = 15.8;

/// Seconds a year takes.
pub const YEAR: f64 = 80.0;
/// Where the year starts when the toy opens (0 is the first of January): early January, the hollow dry, the
/// first rains coming.
pub const OPENS: f64 = 0.01;
/// The lagoon's level when it opens: none.
pub const OPENS_LEVEL: f64 = 0.0;

/// The rules a switch can turn off.
pub const RULES: [&str; 3] = [
    "Clay holds the water",
    "Eggs wait in the sand",
    "Rivers join at the peak",
];
pub const CLAY: usize = 0;
pub const EGGS: usize = 1;
pub const RIVERS: usize = 2;

/// A small, fast, seeded random source.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// A rain cloud: where it is, how big, how much it rains (0..1), and whether a finger holds it.
#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub rain: f64,
    /// how far it has grown in (0..1) and whether it is going
    pub grown: f64,
    pub going: bool,
    pub held: Option<u64>,
    pub seed: u64,
    pub drift: f64,
}

/// A drop on its way down.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub p: [f64; 2],
    pub v: [f64; 2],
}

/// A ring on the water, or a splash on the sand.
#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f64,
    pub y: f64,
    pub age: f64,
    pub big: f64,
    pub on_water: bool,
}

/// Sand blown off a crest by the dry season's wind.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub age: f64,
}

/// What happened this step, for the music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// a drop struck the water (x)
    Drop(f64),
    /// the river reached the lagoon over the saddle, or fell away from it
    Joined,
    Parted,
    /// a finger began a cloud
    Gathered(f64),
}

const MAX_CLOUDS: usize = 6;
const MAX_DROPS: usize = 420;
const MAX_RIPPLES: usize = 90;
const MAX_GRAINS: usize = 160;

pub struct Weather {
    /// the year's phase (0..1)
    pub year: f64,
    /// the lagoon's level and the water table under the dunes (world y)
    pub level: f64,
    pub table: f64,
    pub river: f64,
    pub joined: bool,
    /// the highest the lagoon has stood this year (where its mud dries and cracks after)
    pub high: f64,
    /// how full the dune field's other pools stand (0..1), following the near one a little behind, and the
    /// fullest they have stood this year (the wet sand they leave as they fall)
    pub field: f64,
    pub field_high: f64,
    pub clouds: Vec<Cloud>,
    pub drops: Vec<Drop>,
    pub ripples: Vec<Ripple>,
    pub grains: Vec<Grain>,
    /// how much rain is falling into the hollow now (0..), and the wind (0..1)
    pub raining: f64,
    pub wind: f64,
    pub on: [bool; 3],
    pub events: Vec<Event>,
    rng: Rng,
    next_cloud: f64,
}

/// How rainy the season is at the year's phase `y` (0..1): the rains from January to June, heaviest in
/// March and April.
pub fn wet(y: f64) -> f64 {
    let m = y.rem_euclid(1.0) * 12.0;
    if m < 6.0 {
        let peak = 1.0 - ((m - 3.5) / 4.0).powi(2);
        peak.clamp(0.15, 1.0)
    } else {
        0.0
    }
}

/// The river's level at the year's phase: rising with the rains to its height in early July, falling to
/// its lowest at the end of the dry season.
pub fn river(y: f64) -> f64 {
    let m = y.rem_euclid(1.0) * 12.0;
    let u = if m < 6.3 {
        (m / 6.3).powf(3.0)
    } else {
        1.0 - ((m - 6.3) / 4.0).min(1.0)
    };
    RIVER_LOW + (RIVER_HIGH - RIVER_LOW) * u.clamp(0.0, 1.0)
}

impl Weather {
    pub fn new(seed: u64) -> Weather {
        let mut w = Weather {
            year: OPENS,
            level: OPENS_LEVEL,
            table: OPENS_LEVEL - 0.3 * DEPTH,
            river: river(OPENS),
            joined: false,
            high: OPENS_LEVEL,
            field: 0.0,
            field_high: 0.0,
            clouds: Vec::with_capacity(MAX_CLOUDS),
            drops: Vec::with_capacity(MAX_DROPS),
            ripples: Vec::with_capacity(MAX_RIPPLES),
            grains: Vec::with_capacity(MAX_GRAINS),
            raining: 0.0,
            wind: 0.0,
            on: [true; 3],
            events: Vec::with_capacity(64),
            rng: Rng::new(seed),
            next_cloud: 0.0,
        };
        // it opens in a shower: two clouds already raining over the hollow
        for (x, size) in [(-1.3, 3.4), (2.6, 2.8)] {
            let seed = (w.rng.unit() * 1e6) as u64;
            w.clouds.push(Cloud {
                x,
                y: 14.2 + w.rng.signed() * 0.4,
                size,
                rain: 0.85,
                grown: 1.0,
                going: false,
                held: None,
                seed,
                drift: -0.25,
            });
        }
        for _ in 0..60 {
            w.rain(1.0 / 30.0);
            w.fall(1.0 / 30.0);
        }
        w.events.clear();
        w
    }

    /// A finger begins a cloud at `p` (world), or takes hold of the one it touched.
    pub fn hold(&mut self, id: u64, p: [f64; 2]) {
        let y = p[1].clamp(CLOUD_LO, CLOUD_HI);
        if let Some(c) = self
            .clouds
            .iter_mut()
            .filter(|c| c.held.is_none())
            .find(|c| (c.x - p[0]).abs() < c.size * 0.8 && (c.y - y).abs() < 1.4)
        {
            c.held = Some(id);
            c.going = false;
            return;
        }
        if self.clouds.len() >= MAX_CLOUDS {
            // the oldest free cloud makes room
            if let Some(i) = self.clouds.iter().position(|c| c.held.is_none()) {
                self.clouds.remove(i);
            } else {
                return;
            }
        }
        let seed = (self.rng.unit() * 1e6) as u64;
        self.clouds.push(Cloud {
            x: p[0],
            y,
            size: 1.5,
            rain: 0.0,
            grown: 0.0,
            going: false,
            held: Some(id),
            seed,
            drift: -0.2,
        });
        self.events.push(Event::Gathered(p[0]));
    }

    pub fn drag(&mut self, id: u64, p: [f64; 2]) {
        if let Some(c) = self.clouds.iter_mut().find(|c| c.held == Some(id)) {
            c.x = p[0].clamp(-9.0, 9.0);
            c.y = p[1].clamp(CLOUD_LO, CLOUD_HI);
        }
    }

    pub fn release(&mut self, id: u64) {
        for c in self.clouds.iter_mut().filter(|c| c.held == Some(id)) {
            c.held = None;
            // it rains itself out over some seconds and goes
            c.drift = -0.3;
        }
    }

    pub fn run(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        let was = self.year;
        self.year = (self.year + dt / YEAR).rem_euclid(1.0);
        if self.year < was {
            // a new year: last year's mud is buried by the sand
            self.high = self.level;
            self.field_high = self.field;
        }
        self.weather(dt);
        self.rain(dt);
        self.fall(dt);
        self.water(dt);
        self.blow(dt);
    }

    /// The season's clouds come and go; a held cloud grows dark and rains harder the longer it is held.
    fn weather(&mut self, dt: f64) {
        let wet = wet(self.year);
        self.next_cloud -= dt;
        let free = self.clouds.iter().filter(|c| c.held.is_none()).count();
        if self.next_cloud <= 0.0 {
            self.next_cloud = 2.0 + self.rng.unit() * 5.0;
            if wet > 0.05 && free < 3 && self.rng.unit() < wet && self.clouds.len() < MAX_CLOUDS {
                let seed = (self.rng.unit() * 1e6) as u64;
                self.clouds.push(Cloud {
                    x: 6.5 + self.rng.unit() * 2.0,
                    y: CLOUD_LO + 0.6 + self.rng.unit() * 2.0,
                    size: 2.4 + self.rng.unit() * 1.2,
                    rain: 0.0,
                    grown: 0.0,
                    going: false,
                    held: None,
                    seed,
                    drift: -(0.3 + 0.3 * self.rng.unit()),
                });
            }
        }
        for c in &mut self.clouds {
            if c.held.is_some() {
                c.size = (c.size + dt * 0.8).min(3.6);
                c.grown = (c.grown + dt * 1.5).min(1.0);
                c.rain = (c.rain + dt * 0.9).min(1.0);
            } else {
                c.x += c.drift * dt;
                let wanted = if wet > 0.05 { 0.55 + 0.4 * wet } else { 0.25 };
                c.rain += (wanted - c.rain) * dt * 0.5;
                if c.x < -8.0 || (wet < 0.05 && c.rain < 0.3) {
                    c.going = true;
                }
                if c.going {
                    c.grown -= dt * 0.4;
                    c.rain *= 1.0 - dt;
                } else {
                    c.grown = (c.grown + dt * 0.5).min(1.0);
                }
            }
        }
        self.clouds.retain(|c| c.grown > 0.0 || c.held.is_some());
    }

    /// Drops leave the clouds' undersides.
    fn rain(&mut self, dt: f64) {
        self.raining = 0.0;
        for i in 0..self.clouds.len() {
            let c = self.clouds[i];
            let r = c.rain * c.grown;
            if r <= 0.01 {
                continue;
            }
            let over_hollow = if (-2.8..SILL_X + 0.5).contains(&c.x) {
                1.0
            } else {
                0.4
            };
            self.raining += r * c.size / 2.4 * over_hollow;
            let n = r * c.size * 55.0 * dt;
            let mut k = n.floor() as usize;
            if self.rng.unit() < n.fract() {
                k += 1;
            }
            for _ in 0..k {
                if self.drops.len() >= MAX_DROPS {
                    break;
                }
                let x = c.x + self.rng.signed() * c.size * 0.75;
                let y = c.y - 0.6 * c.size * 0.5 + self.rng.signed() * 0.2;
                self.drops.push(Drop {
                    p: [x, y],
                    v: [-1.3 - 1.4 * self.wind, -(15.0 + 3.0 * self.rng.unit())],
                });
            }
        }
    }

    /// The drops fall; where they land they ring the water or splash the sand.
    fn fall(&mut self, dt: f64) {
        let level = self.level;
        let river = self.river;
        let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i];
            d.p[0] += d.v[0] * dt;
            d.p[1] += d.v[1] * dt;
            let g = ground(d.p[0]);
            let water = if d.p[0] > CHANNEL_X - 0.6 && river > g {
                river
            } else {
                surface(d.p[0], level)
            };
            let top = g.max(water);
            if d.p[1] <= top {
                let (x, on_water) = (d.p[0], water > g);
                self.drops.swap_remove(i);
                if self.ripples.len() < MAX_RIPPLES && self.rng.unit() < 0.5 {
                    self.ripples.push(Ripple {
                        x,
                        y: top,
                        age: 0.0,
                        big: 0.5 + 0.5 * self.rng.unit(),
                        on_water,
                    });
                }
                if on_water && self.rng.unit() < 0.25 {
                    self.events.push(Event::Drop(x));
                }
                continue;
            }
            i += 1;
        }
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples
            .retain(|r| r.age < if r.on_water { 1.1 } else { 0.35 });
    }

    /// The water: rain into the hollow and the sand, the water table, the clay under it, the sun and the
    /// river beyond the saddle.
    fn water(&mut self, dt: f64) {
        let wet = wet(self.year);
        // rain on the dunes soaks into the sand and raises the table; rain on the water raises it at once
        self.table += self.raining * 0.1 * DEPTH * dt;
        let fill = self.raining * 0.15 * DEPTH * dt;
        // the sun and the wind take water from the lagoon and the sand, more in the dry season
        let sun = (0.03 + 0.19 * (1.0 - wet)) * DEPTH * dt;
        self.table -= sun * 0.9;
        // the table sinks slowly through the clay into the rock, and fast where nothing holds it up
        let leak = if self.on[CLAY] { 0.02 } else { 0.9 };
        self.table -= leak * DEPTH * dt;
        if !self.on[CLAY] {
            self.level -= 0.55 * DEPTH * dt;
        }
        // the lagoon and the table even out through the sand
        let k = 0.35 * dt;
        let d = (self.table - self.level) * k;
        self.level += d + fill - sun;
        self.table -= d * 0.6;
        self.table = self.table.clamp(stage::CLAY_TOP + 0.2, SILL + 1.2 * DEPTH);
        // the river beyond the saddle
        let want = if self.on[RIVERS] {
            river(self.year)
        } else {
            river(self.year).min(SILL - 0.9 * DEPTH)
        };
        self.river += (want - self.river) * (dt * 0.6).min(1.0);
        // a river standing over the saddle spills into the lagoon
        if self.river > SILL && self.river > self.level {
            self.level += ((self.river - SILL) * 2.0 * dt).min(self.river - self.level);
        }
        // over the saddle, the higher water runs to the lower
        let joined = self.level > SILL - 0.02 && self.river > SILL;
        if self.level > SILL {
            let top = self.river.max(SILL);
            self.level += (top - self.level) * (dt * 1.2).min(1.0);
        }
        if joined != self.joined {
            self.joined = joined;
            self.events
                .push(if joined { Event::Joined } else { Event::Parted });
        }
        self.level = self
            .level
            .clamp(-0.4 * DEPTH, stage::RIVER_HIGH + 0.4 * DEPTH);
        self.high = self.high.max(self.level);
        // the field's pools rise and fall with the same rains and the same clay, a little behind this one
        let want = (self.level / SILL).clamp(0.0, 1.0);
        self.field += (want - self.field) * (dt * 0.35).min(1.0);
        self.field_high = self.field_high.max(self.field);
    }

    /// The dry season's north-easterly takes sand off the crest and the saddle.
    fn blow(&mut self, dt: f64) {
        let dry = 1.0 - wet(self.year);
        let m = self.year * 12.0;
        let gusty = if (8.5..11.8).contains(&m) { 1.0 } else { 0.35 };
        self.wind = dry * gusty * (0.6 + 0.4 * (self.year * 900.0).sin().abs());
        let n = self.wind * 60.0 * dt;
        for k in 0..n.floor() as usize + usize::from(self.rng.unit() < n.fract()) {
            if self.grains.len() >= MAX_GRAINS {
                break;
            }
            let from = if k % 3 == 0 {
                [SILL_X, SILL]
            } else {
                stage::CREST
            };
            self.grains.push(Grain {
                p: [from[0] + self.rng.signed() * 0.3, from[1] + 0.05],
                v: [
                    -(2.0 + 3.0 * self.rng.unit()) * self.wind,
                    0.6 * self.rng.unit(),
                ],
                age: 0.0,
            });
        }
        for g in &mut self.grains {
            g.age += dt;
            g.v[1] -= 1.2 * dt;
            g.p[0] += g.v[0] * dt;
            g.p[1] += g.v[1] * dt;
        }
        let level = self.level;
        self.grains
            .retain(|g| g.age < 2.5 && g.p[1] > ground(g.p[0]).max(surface(g.p[0], level)));
    }

    /// Whether `p` lies in the lagoon's water (or the joined river's).
    pub fn in_water(&self, p: [f64; 2]) -> bool {
        p[1] < self.water_at(p[0]) && p[1] > ground(p[0])
    }

    /// The water's surface over `x`, if there is water there.
    pub fn water_at(&self, x: f64) -> f64 {
        if x > SILL_X && (self.joined || x > CHANNEL_X - 0.6) {
            return self
                .river
                .max(if self.joined { self.level } else { f64::MIN });
        }
        surface(x, self.level)
    }

    pub fn save(&self) -> String {
        format!("{} {} {} {}", self.year, self.level, self.table, self.river)
    }

    pub fn restore(&mut self, v: &[f64]) {
        if v.len() >= 4 && v.iter().all(|x| x.is_finite()) {
            self.year = v[0].rem_euclid(1.0);
            self.level = v[1].clamp(-0.4 * DEPTH, stage::RIVER_HIGH + 0.4 * DEPTH);
            self.high = self.level;
            self.field = (self.level / SILL).clamp(0.0, 1.0);
            self.field_high = self.field;
            self.table = v[2].clamp(stage::CLAY_TOP + 0.2, SILL + 1.2 * DEPTH);
            self.river = v[3].clamp(RIVER_LOW - 1.0, RIVER_HIGH + 0.5);
        }
    }
}

/// The lagoon's surface over `x` at `level`: the level where the hollow holds it (between the left dune
/// and the saddle), otherwise none (minus infinity).
pub fn surface(x: f64, level: f64) -> f64 {
    if level <= 0.0 || x > SILL_X + if level > SILL { 1.6 } else { 0.0 } || x < stage::CREST[0] {
        return f64::MIN;
    }
    if ground(x) < level {
        level
    } else {
        f64::MIN
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Left alone, a year fills the lagoon to the river and dries it out again.
    #[test]
    fn a_year_fills_and_dries() {
        let mut w = Weather::new(1);
        let (mut most, mut least, mut joined) = (0.0f64, 10.0f64, false);
        for _ in 0..(YEAR * 30.0) as usize {
            w.run(1.0 / 30.0);
            most = most.max(w.level);
            least = least.min(w.level);
            joined |= w.joined;
        }
        assert!(joined, "never joined; most {most}");
        assert!(least < 0.15, "never dried; least {least}");
    }

    /// With the clay switched off, the lagoon drains within seconds.
    #[test]
    fn without_clay_it_drains() {
        let mut w = Weather::new(2);
        w.on[CLAY] = false;
        (w.level, w.table) = (2.0, 2.0);
        let start = w.level;
        for _ in 0..90 {
            w.run(1.0 / 30.0);
        }
        assert!(w.level < start - 0.4, "{start} -> {}", w.level);
    }
}

#[cfg(test)]
mod trace {
    use super::*;

    /// Prints the year as the toy runs it: `cargo test --release -p lencois --lib -- --ignored --nocapture year_trace`.
    #[test]
    #[ignore]
    fn year_trace() {
        let mut w = Weather::new(1);
        for k in 0..(YEAR * 30.0) as usize {
            w.run(1.0 / 30.0);
            if k % 60 == 0 {
                println!(
                    "t {:5.1} month {:4.1} level {:5.2} table {:5.2} river {:5.2} joined {} rain {:4.2}",
                    k as f64 / 30.0,
                    w.year * 12.0,
                    w.level,
                    w.table,
                    w.river,
                    w.joined,
                    w.raining
                );
            }
        }
    }
}
