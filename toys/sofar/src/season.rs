//! A winter: the whales start far apart and have until it ends to meet. The keeper (alone, or the lowest
//! seat in a room) runs it: where each whale starts, when they have met (all within `MEET_KM` of one
//! another, in one chain), when time is up, and the sea's own whale, which calls now and then as a fin
//! whale's song does and swims toward what it hears.

use crate::sea;
use crate::world::{bearing, dist, swim, wrap, Who, World, MEET_KM, SWIM_KM_S, WHALES};

/// A winter's search (s), and how long the meeting and the parting last before the next.
pub const WINTER_S: f64 = 150.0;
pub const MET_S: f64 = 9.0;
pub const MISSED_S: f64 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Search,
    Met,
    Missed,
}

impl Phase {
    pub fn code(self) -> u8 {
        match self {
            Phase::Search => 0,
            Phase::Met => 1,
            Phase::Missed => 2,
        }
    }

    pub fn of(c: u8) -> Phase {
        match c {
            1 => Phase::Met,
            2 => Phase::Missed,
            _ => Phase::Search,
        }
    }
}

/// The winter as everyone keeps it.
#[derive(Clone, Copy, Debug)]
pub struct Season {
    pub n: u32,
    pub start: f64,
    pub phase: Phase,
    pub until: f64,
    /// Winters met in.
    pub met: u32,
    /// The placings made (each phone takes its own whale's once).
    pub gen: u32,
}

impl Season {
    pub fn first() -> Season {
        Season {
            n: 0,
            start: 0.0,
            phase: Phase::Search,
            until: 0.0,
            met: 0,
            gen: 0,
        }
    }

    /// How far apart the whales start in winter `n` (km): further each winter, always within hearing.
    pub fn apart(n: u32) -> f64 {
        (480.0 + 140.0 * n as f64).min(980.0)
    }

    /// How much of the winter is gone, 0..1.
    pub fn gone(&self, now: f64) -> f64 {
        match self.phase {
            Phase::Search => ((now - self.start) / WINTER_S).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}

/// A small, seeded random stream (xorshift).
#[derive(Clone, Copy, Debug)]
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A deep place within `r` km of `around`, or `around`.
fn deep_near(d: &mut Dice, around: [f64; 2], r: f64) -> [f64; 2] {
    for _ in 0..60 {
        let a = d.roll() * std::f64::consts::TAU;
        let k = r * d.roll().sqrt();
        let p = [around[0] + a.sin() * k, around[1] + a.cos() * k];
        if sea::depth(p) > 3000.0 && sea::open(p) {
            return p;
        }
    }
    around
}

/// Places for every whale here at the start of winter `n`: spread on a circle round a deep centre, the
/// first two `apart` across.
pub fn placings(d: &mut Dice, n: u32, here: &[usize]) -> Vec<(usize, [f64; 2], f64)> {
    let apart = Season::apart(n);
    for _ in 0..40 {
        let centre = deep_near(d, [180.0, -150.0], 450.0);
        let a0 = d.roll() * std::f64::consts::TAU;
        let k = here.len().max(1) as f64;
        let mut out = Vec::new();
        for (i, w) in here.iter().enumerate() {
            let a = a0 + std::f64::consts::TAU * i as f64 / k.max(2.0);
            let p = [
                centre[0] + a.sin() * apart * 0.5,
                centre[1] + a.cos() * apart * 0.5,
            ];
            let h = d.roll() * std::f64::consts::TAU;
            out.push((*w, p, h));
        }
        if out
            .iter()
            .all(|(_, p, _)| sea::depth(*p) > 2500.0 && sea::open(*p))
        {
            return out;
        }
    }
    // (a sea with no room: everyone near Bermuda's south-east, still apart)
    here.iter()
        .enumerate()
        .map(|(i, w)| (*w, [300.0 + 300.0 * i as f64, -500.0], 0.0))
        .collect()
}

/// Whether every whale here is in one chain of meetings.
pub fn all_met(world: &World) -> bool {
    let here: Vec<usize> = (0..WHALES).filter(|w| world.whales[*w].here()).collect();
    if here.len() < 2 {
        return false;
    }
    let mut joined = vec![here[0]];
    let mut grew = true;
    while grew {
        grew = false;
        for w in &here {
            if joined.contains(w) {
                continue;
            }
            let near = joined
                .iter()
                .any(|j| dist(world.whales[*j].pos, world.whales[*w].pos) < MEET_KM);
            if near {
                joined.push(*w);
                grew = true;
            }
        }
    }
    joined.len() == here.len()
}

/// The sea's whales for `dt`: each heads for where it last heard a call (or the whale it has met), calls
/// on its own every 14 to 22 s while searching (fin whales' pulses come 7 to 26 s apart).
pub fn sea_whales(world: &mut World, dice: &mut Dice, dt: f64, phase: Phase) {
    let now = world.now;
    for w in 0..WHALES {
        if world.whales[w].who != Who::Ai {
            continue;
        }
        let pos = world.whales[w].pos;
        // a whale it has met it keeps beside
        let close = (0..WHALES)
            .filter(|o| *o != w && world.whales[*o].here())
            .map(|o| world.whales[o].pos)
            .find(|p| dist(*p, pos) < MEET_KM * 2.0);
        let goal = close.or(world.whales[w].goal);
        let wh = &mut world.whales[w];
        let (speed, turn_to) = match goal {
            Some(g) if dist(g, pos) > 12.0 => (SWIM_KM_S * 0.5, Some(bearing(pos, g))),
            Some(_) => (SWIM_KM_S * 0.1, None),
            None => (SWIM_KM_S * 0.12, None),
        };
        if let Some(b) = turn_to {
            let d = wrap(b - wh.heading);
            wh.heading += d.clamp(-1.2 * dt, 1.2 * dt);
        } else {
            wh.heading += (dice.roll() - 0.5) * 0.4 * dt;
        }
        wh.speed += (speed - wh.speed) * (dt * 1.5).min(1.0);
        swim(wh, dt);
        let calls = phase == Phase::Search && now >= wh.next_call;
        if calls {
            wh.next_call = now + 14.0 + 8.0 * dice.roll();
            world.call(w, None);
        }
    }
}
