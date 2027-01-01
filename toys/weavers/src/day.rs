//! A round: one winter's day and its night in the Kgalagadi, on the clock the keeper sets. The colony's
//! flights, the genet's climb and the night's judgement all run from the day's time and the round's
//! number, so every phone that keeps the same clock sees the same birds in the same places.

use crate::nest::{self, unit, Nest};

/// A round, seconds: day, dusk, the night, the dawn (short, so a sitting sees a whole day and night).
pub const ROUND: f64 = 44.0;
/// When the day's building stops and the colony goes in.
pub const DUSK: f64 = 24.0;
pub const NIGHT: f64 = 28.0;
/// When the chambers are judged one by one, and the night holds on the nest.
pub const LIGHTS: f64 = 28.5;
pub const HOLD: f64 = 32.0;
pub const HOLD_END: f64 = 42.0;
pub const DAWN: f64 = 38.5;
/// When the colony wakes and streams out of the doors into the light.
pub const WAKE: f64 = 39.0;
/// When a new chamber opens, after a night with every bird warm.
pub const OPENS: f64 = 39.5;
/// Building is possible from the first light to a little after dusk begins.
pub const BUILD_FROM: f64 = 1.0;
pub const BUILD_TO: f64 = 25.0;
/// Where a first visit begins: mid-morning, the colony already at work.
pub const OPENING: f64 = 5.0;

/// The night's air outside, round by round as the winter deepens (°C; Kalahari winter nights fall below
/// freezing; the Kgalagadi has recorded −11: Wikipedia, Kgalagadi Transfrontier Park). Invented: the steps.
pub fn air(round: u32) -> f64 {
    (-1.0 - 1.3 * round as f64).max(-10.0)
}

/// The light: (day 0..1, dusk glow 0..1, night 0..1) at day time `d`.
pub fn light(d: f64) -> (f64, f64, f64) {
    let night = smooth((d - DUSK - 0.5) / 4.0) * (1.0 - smooth((d - DAWN + 0.5) / 2.5));
    let dusk = bump(d, DUSK + 2.5, 4.5) + 0.6 * bump(d, ROUND - 0.4, 2.4) + 0.6 * bump(d, 0.0, 2.4);
    let day = 1.0 - night;
    (day, dusk.min(1.0), night)
}

/// The sun's place in the sky: across from east (left) to west over the day, (x, y) in world units.
pub fn sun(d: f64) -> [f64; 2] {
    let u = ((d + 3.0) / (DUSK + 6.0)).clamp(0.0, 1.0);
    let a = std::f64::consts::PI * (1.0 - u);
    [0.62 * a.cos(), 1.05 + 0.4 * a.sin()]
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn bump(d: f64, at: f64, w: f64) -> f64 {
    let x = ((d - at) / w).abs();
    if x < 1.0 {
        let k = 1.0 - x * x;
        k * k
    } else {
        0.0
    }
}

/// The colony birds that fly straw, and where each of them rests.
pub const COLONY: usize = 9;

pub fn perch(b: usize) -> [f64; 2] {
    // along the branches over and beside the nest
    let i = b as f64;
    let x = -0.42 + 0.84 * ((i * 0.618 + 0.13) % 1.0);
    let top = nest::CENTRE[1] + nest::RY * 0.9 + 0.03;
    [
        x,
        top + 0.07 * (1.0 - (x / 0.45).powi(2)).max(0.0) + 0.02 * unit(b as u32 ^ 0xBEEF),
    ]
}

/// A colony bird's trips: one every `period` seconds, offset by `off`.
pub fn trip(b: usize) -> (f64, f64) {
    let period = 3.8 + 1.2 * unit(b as u32 ^ 0x7121);
    let off = period * unit(b as u32 ^ 0x51AB);
    (period, off)
}

/// What a colony bird is doing in trip `k` of round `round`: the grass it pulls from and the cell it
/// thatches (picked by the hash alone, so every phone agrees).
pub fn errand(b: usize, k: i64, round: u32, inside: &[bool; nest::CELLS]) -> ([f64; 2], usize) {
    let h = (b as u32).wrapping_mul(0x01000193)
        ^ (k as u32).wrapping_mul(0x9E3779B9)
        ^ round.wrapping_mul(0x85EBCA6B);
    let gx = -0.46 + 0.92 * unit(h ^ 0x6A55);
    let grass = [gx, 0.005];
    let mut c = (mix_to(h, nest::CELLS as u32)) as usize;
    for step in 0..nest::CELLS {
        let k = (c + step * 7) % nest::CELLS;
        if inside[k] {
            c = k;
            break;
        }
    }
    (grass, c)
}

fn mix_to(h: u32, n: u32) -> u32 {
    nest::mix(h ^ 0xC0FF_EE11) % n.max(1)
}

/// The fractions of a trip: down to the grass, pulling, up to the nest, pushing it in, back.
pub const T_GRASS: f64 = 0.32;
pub const T_PULL: f64 = 0.42;
pub const T_NEST: f64 = 0.76;
pub const T_PUSH: f64 = 0.86;

/// A colony bird at day time `d`: (where it is, heading +1 right / -1 left, carrying a straw,
/// flying). It rests on its perch outside the building hours, or when the colony doesn't build.
pub struct Flight {
    pub at: [f64; 2],
    pub dir: f64,
    pub carrying: bool,
    pub flying: bool,
}

pub fn colony_bird(
    b: usize,
    d: f64,
    round: u32,
    inside: &[bool; nest::CELLS],
    builds: bool,
) -> Flight {
    let home = perch(b);
    let rest = Flight {
        at: home,
        dir: if b.is_multiple_of(2) { 1.0 } else { -1.0 },
        carrying: false,
        flying: false,
    };
    if !builds || !(BUILD_FROM..BUILD_TO).contains(&d) {
        return rest;
    }
    let (period, off) = trip(b);
    let s = d - BUILD_FROM - off;
    if s < 0.0 {
        return rest;
    }
    let k = (s / period).floor() as i64;
    let u = s / period - k as f64;
    // only trips that end inside the building hours
    if BUILD_FROM + off + (k as f64 + 1.0) * period > BUILD_TO + 0.5 {
        return rest;
    }
    let (grass, c) = errand(b, k, round, inside);
    let target = nest::cell_centre(c);
    let (at, carrying, flying, from, to) = if u < T_GRASS {
        let f = u / T_GRASS;
        (arc(home, grass, f, 0.10), false, true, home, grass)
    } else if u < T_PULL {
        let f = (u - T_GRASS) / (T_PULL - T_GRASS);
        let tug = (f * std::f64::consts::PI * 3.0).sin() * 0.004;
        (
            [grass[0] + tug, grass[1] + 0.012],
            f > 0.5,
            false,
            grass,
            grass,
        )
    } else if u < T_NEST {
        let f = (u - T_PULL) / (T_NEST - T_PULL);
        (arc(grass, target, f, 0.12), true, true, grass, target)
    } else if u < T_PUSH {
        let f = (u - T_NEST) / (T_PUSH - T_NEST);
        let push = (f * std::f64::consts::PI).sin() * 0.008;
        (
            [target[0], target[1] - 0.01 + push],
            f < 0.5,
            false,
            target,
            target,
        )
    } else {
        let f = (u - T_PUSH) / (1.0 - T_PUSH);
        (arc(target, home, f, 0.05), false, true, target, home)
    };
    let dir = if (to[0] - from[0]).abs() < 1e-6 {
        if b.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        }
    } else {
        (to[0] - from[0]).signum()
    };
    Flight {
        at,
        dir,
        carrying,
        flying,
    }
}

/// The straws the colony pushes in between day times `a` (exclusive) and `b` (inclusive): (bird, cell).
pub fn colony_straws(
    a: f64,
    b: f64,
    round: u32,
    inside: &[bool; nest::CELLS],
    out: &mut Vec<(usize, usize)>,
) {
    out.clear();
    if b <= a || b - a > 2.0 {
        return;
    }
    for bird in 0..COLONY {
        let (period, off) = trip(bird);
        let at = |k: f64| BUILD_FROM + off + (k + T_NEST + 0.5 * (T_PUSH - T_NEST)) * period;
        let k0 = ((a - BUILD_FROM - off) / period).floor() - 1.0;
        for k in [k0, k0 + 1.0, k0 + 2.0] {
            if k < 0.0 {
                continue;
            }
            let t = at(k);
            let ends = BUILD_FROM + off + (k + 1.0) * period;
            if t > a && t <= b && ends <= BUILD_TO + 0.5 {
                let (_, c) = errand(bird, k as i64, round, inside);
                out.push((bird, c));
            }
        }
    }
}

/// A flight from `a` to `b` at `f` (0..1), bowed upward by `bow`.
pub fn arc(a: [f64; 2], b: [f64; 2], f: f64, bow: f64) -> [f64; 2] {
    let f = f.clamp(0.0, 1.0);
    let e = f * f * (3.0 - 2.0 * f) * 0.7 + f * 0.3;
    let lift = 4.0 * e * (1.0 - e) * bow;
    [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e + lift]
}

// --- the genet -------------------------------------------------------------------------------------

/// What the genet is doing (the keeper's word, adopted by the others).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    #[default]
    Away = 0,
    Climbing = 1,
    AtDoor = 2,
    Falling = 3,
    Leaving = 4,
}

impl Phase {
    pub fn from(n: u8) -> Option<Phase> {
        Some(match n {
            0 => Phase::Away,
            1 => Phase::Climbing,
            2 => Phase::AtDoor,
            3 => Phase::Falling,
            4 => Phase::Leaving,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Genet {
    pub phase: Phase,
    /// how far up its way (0 the grass, 1 the door)
    pub s: f64,
    pub hits: u8,
    pub chamber: u8,
    /// seconds in this phase
    pub since: f64,
    /// whether it came this round already
    pub came: bool,
    /// how long it has waited at the door in all (a peck knocks it back, but its patience is kept)
    pub waited: f64,
    /// how long the colony has mobbed it since its last peck from them
    pub mob: f64,
}

/// Pecks that drive a genet off (the colony mobs it with alarm calls; invented: the number).
pub const HITS: u8 = 6;
/// Once it is up by the nest the colony mobs it, a peck every so often (s; invented), each one counted:
/// alone it gives up within a few seconds at the door (where spiky straws hold it), and a person's
/// pecks finish it sooner and lower down.
pub const MOB_FROM: f64 = 0.55;
pub const MOB_EVERY: f64 = 1.1;
const MOB_KNOCK: f64 = 0.03;
pub const CLIMB: f64 = 0.1;
/// How fast a driven-off genet runs back down its way and off across the sand (of its way a second).
pub const RETREAT: f64 = 0.55;
/// Past the trunk's foot, how far along the sand it runs before it is gone (in its way's units).
const SLINK: f64 = 0.75;
const KNOCK: f64 = 0.075;

/// When the genet comes in round `round` (day time).
pub fn genet_due(round: u32) -> f64 {
    if round == 0 {
        10.0
    } else {
        8.0 + 6.0 * unit(round ^ 0x5A4E)
    }
}

/// The way a driven-off genet takes, from where it was struck (`from`) at 0: head first back down
/// its climb, then along the sand to the right, away from the tree.
pub fn retreat_way(chamber: usize, from: f64, u: f64) -> [f64; 2] {
    if u <= from {
        genet_way(chamber, from - u)
    } else {
        let foot = genet_way(chamber, 0.0);
        [
            foot[0] + (u - from) * 0.9,
            foot[1] - 0.012 * ((u - from) * 9.0).sin().abs(),
        ]
    }
}

/// The genet's body: from the grass at the trunk's foot, up the trunk, along under the nest to a door.
pub fn genet_way(chamber: usize, s: f64) -> [f64; 2] {
    let foot: [f64; 2] = [0.07, -0.01];
    let fork: [f64; 2] = [0.03, 0.64];
    let door = nest::door(chamber);
    let mouth = [door[0], door[1] - 0.025];
    let la = ((fork[0] - foot[0]).powi(2) + (fork[1] - foot[1]).powi(2)).sqrt();
    let lb = ((mouth[0] - fork[0]).powi(2) + (mouth[1] - fork[1]).powi(2)).sqrt();
    let d = s.clamp(0.0, 1.0) * (la + lb);
    if d < la {
        let f = d / la;
        [
            foot[0] + (fork[0] - foot[0]) * f,
            foot[1] + (fork[1] - foot[1]) * f,
        ]
    } else {
        let f = (d - la) / lb.max(1e-6);
        let sag = 4.0 * f * (1.0 - f) * -0.03;
        [
            fork[0] + (mouth[0] - fork[0]) * f,
            fork[1] + (mouth[1] - fork[1]) * f + sag,
        ]
    }
}

/// What happened to the genet this step, for the sound and the marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaidNews {
    Came,
    /// the colony's mob landed a peck
    Mobbed,
    Fell,
    Raided(u8),
}

impl Genet {
    /// The keeper runs the genet: it comes at its hour, climbs, is knocked back by pecks, and at a door
    /// waits (longer where spiky straws guard it) and goes in.
    pub fn run(
        &mut self,
        d: f64,
        dt: f64,
        round: u32,
        nest: &Nest,
        spikes: bool,
    ) -> Option<RaidNews> {
        self.since += dt;
        match self.phase {
            Phase::Away => {
                if !self.came && d >= genet_due(round) && d < DUSK - 8.0 {
                    let taken: Vec<usize> =
                        (0..nest::CHAMBERS).filter(|&k| nest.taken(k)).collect();
                    let pick = (nest::mix(round ^ 0x0C0B) as usize) % taken.len().max(1);
                    *self = Genet {
                        phase: Phase::Climbing,
                        s: 0.0,
                        hits: 0,
                        chamber: taken.get(pick).copied().unwrap_or(4) as u8,
                        since: 0.0,
                        came: true,
                        waited: 0.0,
                        mob: 0.0,
                    };
                    return Some(RaidNews::Came);
                }
            }
            Phase::Climbing => {
                self.s = (self.s + CLIMB * dt).min(1.0);
                if self.s >= 1.0 {
                    self.phase = Phase::AtDoor;
                    self.since = 0.0;
                }
                return self.mobbed(dt);
            }
            Phase::AtDoor => {
                let wait = if spikes { 4.5 } else { 0.6 };
                self.waited += dt;
                if self.waited >= wait {
                    self.phase = Phase::Leaving;
                    self.since = 0.0;
                    return Some(RaidNews::Raided(self.chamber));
                }
                return self.mobbed(dt);
            }
            Phase::Falling => {
                if self.since * RETREAT > self.s + SLINK {
                    self.phase = Phase::Away;
                }
            }
            Phase::Leaving => {
                self.s = (self.s - 0.22 * dt).max(0.0);
                if self.s <= 0.0 {
                    self.phase = Phase::Away;
                }
            }
        }
        None
    }

    /// The colony's mob, up by the nest: now and then one of them lands a peck.
    fn mobbed(&mut self, dt: f64) -> Option<RaidNews> {
        if self.s < MOB_FROM {
            return None;
        }
        self.mob += dt;
        if self.mob < MOB_EVERY {
            return None;
        }
        self.mob -= MOB_EVERY;
        Some(self.knock(MOB_KNOCK).unwrap_or(RaidNews::Mobbed))
    }

    /// A person's peck on the genet (the keeper counts them).
    pub fn peck(&mut self) -> Option<RaidNews> {
        self.knock(KNOCK)
    }

    fn knock(&mut self, by: f64) -> Option<RaidNews> {
        if !matches!(self.phase, Phase::Climbing | Phase::AtDoor) {
            return None;
        }
        self.hits = self.hits.saturating_add(1);
        self.s = (self.s - by).max(0.0);
        if self.phase == Phase::AtDoor {
            self.phase = Phase::Climbing;
        }
        if self.hits >= HITS {
            self.phase = Phase::Falling;
            self.since = 0.0;
            return Some(RaidNews::Fell);
        }
        None
    }

    /// Where its head is now, if it is about.
    pub fn head(&self) -> Option<[f64; 2]> {
        match self.phase {
            Phase::Away => None,
            Phase::Falling => Some(retreat_way(
                self.chamber as usize,
                self.s,
                self.since * RETREAT,
            )),
            _ => Some(genet_way(self.chamber as usize, self.s)),
        }
    }

    pub fn about(&self) -> bool {
        !matches!(self.phase, Phase::Away)
    }

    pub fn new_round(&mut self) {
        *self = Genet::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_colony_builds_a_steady_amount_a_day() {
        let n = Nest::new();
        let mut out = Vec::new();
        let mut total = 0;
        let mut d = 0.0;
        while d < ROUND {
            colony_straws(d, d + 1.0 / 30.0, 0, &n.inside, &mut out);
            total += out.len();
            d += 1.0 / 30.0;
        }
        assert!((40..90).contains(&total), "{total}");
        // and the same counted in big steps
        let mut big = 0;
        let mut d = 0.0;
        while d < ROUND {
            colony_straws(d, d + 1.0, 0, &n.inside, &mut out);
            big += out.len();
            d += 1.0;
        }
        assert_eq!(big, total);
    }

    #[test]
    fn pecks_drive_the_genet_off() {
        let n = Nest::new();
        let mut s = Genet::default();
        let mut d = 0.0;
        while s.phase == Phase::Away {
            s.run(d, 0.1, 0, &n, true);
            d += 0.1;
        }
        for _ in 0..HITS {
            s.peck();
        }
        assert_eq!(s.phase, Phase::Falling);
    }

    #[test]
    fn an_unpecked_genet_gets_in() {
        let n = Nest::new();
        let mut s = Genet::default();
        let mut d = 0.0;
        let mut raided = false;
        while d < ROUND {
            if let Some(RaidNews::Raided(_)) = s.run(d, 0.1, 0, &n, false) {
                raided = true;
            }
            d += 0.1;
        }
        assert!(raided);
    }
}
