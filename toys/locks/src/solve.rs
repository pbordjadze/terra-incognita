//! The flight in whole moves, for setting each go: the same rules as `flight.rs` with every tap run to the
//! end at once (the levels meet, the water over a wall runs down the stairs, every boat that can go
//! goes). A breadth-first search over taps finds the fewest a go needs and the long pound's water that
//! takes, so a go is set neither impossible nor too long (keeping to taps that leave every chamber empty
//! or full, which is how the flight is worked). It runs a slice at a time (`Search::step`), so
//! no frame waits for it.

use crate::flight::{coping, floor, CHAMBERS, GATES, LEVEL, MUD, REGIONS, RISE, STEP};
use std::collections::HashSet;

/// The most boats a solved go has.
pub const MAX_BOATS: usize = 4;

/// A boat in whole moves: where it is (a region) and which way it goes.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Piece {
    pub dir: i8,
    pub region: u8,
}

impl Piece {
    fn done(&self) -> bool {
        (self.dir > 0 && self.region as usize == REGIONS - 1) || (self.dir < 0 && self.region == 0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Disc {
    /// the chambers' levels (m)
    pub z: [f32; CHAMBERS],
    pub boats: [Piece; MAX_BOATS],
    pub n: usize,
    /// the long pound's level, held (the search doesn't let it fall)
    pub pound: f32,
    /// water drawn from the pound so far (chambers' steps)
    pub water: f32,
}

impl Disc {
    pub fn new(z: [f32; CHAMBERS], pound: f32) -> Disc {
        Disc {
            z,
            boats: [Piece::default(); MAX_BOATS],
            n: 0,
            pound,
            water: 0.0,
        }
    }

    pub fn add(&mut self, dir: i8, region: usize) {
        if self.n < MAX_BOATS {
            self.boats[self.n] = Piece {
                dir,
                region: region as u8,
            };
            self.n += 1;
        }
    }

    fn level(&self, r: usize) -> f32 {
        match r {
            0 => 0.0,
            r if r == REGIONS - 1 => self.pound,
            r => self.z[r - 1],
        }
    }

    pub fn goal(&self) -> bool {
        self.boats[..self.n].iter().all(|b| b.done())
    }

    /// A whole tap on gate `g`: the levels meet (and what's too much runs down), then the boats go.
    pub fn tap(&self, g: usize) -> Option<Disc> {
        let mut d = *self;
        let (a, b) = (g, g + 1);
        if (d.level(b) - d.level(a)).abs() < 0.01 {
            return None;
        }
        if a == 0 {
            d.z[0] = 0.0;
        } else if b == REGIONS - 1 {
            let z8 = d.z[CHAMBERS - 1];
            if z8 < d.pound {
                d.water += (d.pound - z8) / STEP as f32;
            }
            d.z[CHAMBERS - 1] = d.pound;
        } else {
            let m = 0.5 * (d.z[a - 1] + d.z[b - 1]);
            let cap = coping(a) as f32;
            if m > cap {
                d.z[a - 1] = cap;
                d.z[b - 1] = cap;
                d.down(a - 1, 2.0 * (m - cap));
            } else {
                d.z[a - 1] = m;
                d.z[b - 1] = m.max(floor(b) as f32 + 0.05);
            }
        }
        d.go();
        Some(d)
    }

    /// Water over chamber `r`'s walls (`r` counted from 1) runs down the stairs.
    fn down(&mut self, mut r: usize, mut v: f32) {
        while r >= 1 && v > 0.0 {
            self.z[r - 1] += v;
            let over = self.z[r - 1] - coping(r) as f32;
            if over <= 0.0 {
                return;
            }
            self.z[r - 1] = coping(r) as f32;
            v = over;
            r -= 1;
        }
    }

    /// Every boat that can go through a level gate goes, until none can.
    fn go(&mut self) {
        for _ in 0..32 {
            let mut moved = false;
            for g in 0..GATES {
                if (self.level(g + 1) - self.level(g)).abs() < LEVEL as f32 {
                    moved |= self.through(g);
                }
            }
            if !moved {
                return;
            }
        }
    }

    fn at(&self, r: usize, dir: i8) -> Option<usize> {
        self.boats[..self.n]
            .iter()
            .position(|b| b.region as usize == r && b.dir == dir)
    }

    fn occupied(&self, r: usize) -> bool {
        self.boats[..self.n].iter().any(|b| b.region as usize == r)
    }

    fn through(&mut self, g: usize) -> bool {
        let pound = REGIONS - 1;
        let up = self.at(g, 1);
        let down = self
            .at(g + 1, -1)
            .filter(|_| g + 1 != pound || self.pound >= MUD as f32);
        let room_up = g + 1 == pound || !self.occupied(g + 1) || down.is_some();
        let room_down = g == 0 || !self.occupied(g) || up.is_some();
        let mut moved = false;
        if let (Some(u), true) = (up, room_up) {
            self.boats[u].region += 1;
            moved = true;
        }
        if let (Some(d), true) = (down, room_down) {
            self.boats[d].region -= 1;
            moved = true;
        }
        moved
    }

    /// Whether every chamber is at a step, empty or full: the search keeps to taps that leave it so (a
    /// tap that runs a chamber over its walls or leaves two half full is never the shortest way).
    pub fn clean(&self) -> bool {
        self.z.iter().enumerate().all(|(k, &z)| {
            let (e, f) = ((k as f32) * STEP as f32, (k + 1) as f32 * STEP as f32);
            (z - e).abs() < 0.05 || (z - f).abs() < 0.05
        })
    }

    fn key(&self) -> u128 {
        let mut k: u128 = 0;
        for &z in &self.z {
            let q = ((z + 3.0) / 0.02).round().clamp(0.0, 2047.0) as u128;
            k = (k << 11) | q;
        }
        for b in &self.boats[..self.n] {
            k = (k << 4) | b.region as u128;
        }
        k
    }
}

/// What a search found: the fewest taps, and the water they take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub taps: u32,
    pub water: f32,
}

pub enum Outcome {
    Working,
    Solved(Found),
    Failed,
}

pub struct Search {
    frontier: Vec<Disc>,
    next: Vec<Disc>,
    seen: HashSet<u128>,
    depth: u32,
    max_depth: u32,
    cap: usize,
    found: Option<Found>,
    failed: bool,
}

impl Search {
    pub fn new(mut start: Disc, max_depth: u32, cap: usize) -> Search {
        start.go();
        let mut seen = HashSet::new();
        seen.insert(start.key());
        let found = start.goal().then_some(Found {
            taps: 0,
            water: 0.0,
        });
        Search {
            frontier: vec![start],
            next: Vec::new(),
            seen,
            depth: 0,
            max_depth,
            cap,
            found,
            failed: false,
        }
    }

    /// Looks at up to `budget` positions; says what it knows so far.
    pub fn step(&mut self, budget: usize) -> Outcome {
        let mut left = budget;
        while left > 0 {
            if let Some(f) = self.found.filter(|f| f.taps == self.depth) {
                return Outcome::Solved(f);
            }
            if self.failed {
                return Outcome::Failed;
            }
            let Some(d) = self.frontier.pop() else {
                self.layer();
                continue;
            };
            left -= 1;
            for g in 0..GATES {
                let Some(c) = d.tap(g).filter(Disc::clean) else {
                    continue;
                };
                if c.goal() {
                    let f = Found {
                        taps: self.depth + 1,
                        water: c.water,
                    };
                    if self.found.is_none_or(|o| f.water < o.water) {
                        self.found = Some(f);
                    }
                    continue;
                }
                if self.seen.insert(c.key()) {
                    self.next.push(c);
                }
            }
            if self.seen.len() > self.cap {
                self.failed = self.found.is_none();
            }
        }
        Outcome::Working
    }

    /// One layer of taps done: the next, or the end.
    fn layer(&mut self) {
        self.depth += 1;
        if self.found.is_some() {
            return;
        }
        if self.next.is_empty() || self.depth >= self.max_depth {
            self.failed = true;
            return;
        }
        std::mem::swap(&mut self.frontier, &mut self.next);
    }

    /// The whole search at once (tests and tools).
    pub fn run(mut self) -> Option<Found> {
        loop {
            match self.step(100_000) {
                Outcome::Working => {}
                Outcome::Solved(f) => return Some(f),
                Outcome::Failed => return None,
            }
        }
    }
}

/// The chamber's levels with each empty (false) or full (true).
pub fn pattern(full: [bool; CHAMBERS]) -> [f32; CHAMBERS] {
    let mut z = [0.0; CHAMBERS];
    for (k, &f) in full.iter().enumerate() {
        z[k] = (if f { k + 1 } else { k }) as f32 * STEP as f32;
    }
    z
}

pub const NOMINAL: f32 = RISE as f32;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_boat_up_a_ready_flight_takes_eight_taps_and_one_chamber() {
        let mut full = [true; CHAMBERS];
        full[0] = false;
        let mut d = Disc::new(pattern(full), NOMINAL);
        d.add(1, 0);
        let f = Search::new(d, 14, 50_000).run().expect("solved");
        assert_eq!(f.taps, 8);
        assert!((f.water - 1.0).abs() < 0.05, "{f:?}");
    }

    #[test]
    fn one_boat_down_an_empty_flight_takes_nine() {
        let mut d = Disc::new(pattern([false; CHAMBERS]), NOMINAL);
        d.add(-1, REGIONS - 1);
        let f = Search::new(d, 14, 50_000).run().expect("solved");
        assert_eq!(f.taps, 9);
    }

    #[test]
    fn the_search_finishes_in_slices() {
        let mut full = [true; CHAMBERS];
        full[0] = false;
        let mut d = Disc::new(pattern(full), NOMINAL);
        d.add(1, 0);
        d.add(1, 0);
        let mut s = Search::new(d, 18, 80_000);
        let mut n = 0;
        let found = loop {
            n += 1;
            match s.step(500) {
                Outcome::Working => assert!(n < 10_000),
                Outcome::Solved(f) => break Some(f),
                Outcome::Failed => break None,
            }
        };
        let f = found.expect("two boats up");
        assert!(f.taps >= 16 && f.taps <= 18, "{f:?}");
    }
}
