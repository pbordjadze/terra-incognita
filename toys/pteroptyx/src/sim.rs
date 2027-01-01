//! The river on a shared clock, the same on every phone. It moves in ticks of a 120th of a second, numbered
//! on the clock the keeper sets (`net.rs`), and what the players do (a tap, a rule switched) is an `Input`
//! at a tick. The keeper numbers every input as it takes it, at its own tick, and tells everyone; a phone
//! that hears of one at a tick it has already passed goes back to the state it kept just before
//! (`Snap`, every tenth of a second for the last few seconds) and plays the ticks again with it. The
//! river's arithmetic is the same to the bit everywhere (`det.rs`), so every phone that has heard the same
//! inputs shows the same river at the same tick: the same fireflies lit, the same night won.
//!
//! Your own tap is played at once, at your own tick, as a guess (`Key::Mine`); when the keeper's numbered
//! copy comes back it takes the guess's place, at the keeper's tick, and the river is played again from
//! there. So your tree answers your finger at once, and a moment later agrees with everyone's.

use crate::bank::Bank;
use crate::river::{River, Rng, MOST_TREES};
use crate::snap::Snap;

/// Ticks a second, and one tick (s).
pub const HZ: f64 = 120.0;
pub const TICK: f32 = 1.0 / 120.0;
/// The river's order and the far bank are reckoned every few ticks.
const SLOW: u64 = 4;
/// A snap kept every so many ticks, and how many (2.4 s of them).
const SNAP_EVERY: u64 = 12;
const SNAPS: usize = 24;
/// The most inputs held (they go once older than the oldest snap).
const MOST_INPUTS: usize = 256;
/// The most ticks played in one frame (again or new).
pub const MOST_STEPS: u32 = 180;
/// Further than this from the clock's tick (ahead or behind), the river is simply given the clock's
/// number (its history forgotten) rather than played to it.
const JUMP: u64 = 240;
/// Tap coordinates cross the line in 10000ths of the river's width.
pub const Q: f32 = 10_000.0;

/// What a player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A flash at (x, y) (in `Q`ths), `late` thousandths of a second before its tick (a friend's, as it
    /// reached the keeper).
    Tap { x: i32, y: i32, late: u16 },
    /// A rule (`river::RULES`) switched.
    Switch { i: u8, on: bool },
}

/// The keeper's number for an input, or this phone's own guess (its own count) until that comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Seq(u32),
    Mine(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub tick: u64,
    pub key: Key,
    pub seat: u8,
    pub what: What,
}

impl What {
    /// A tap's point in the river's world.
    pub fn point(x: i32, y: i32) -> [f32; 2] {
        [x as f32 / Q, y as f32 / Q]
    }
    /// A world point as the line carries it.
    pub fn q(p: [f32; 2]) -> (i32, i32) {
        let c = |v: f32| (v.clamp(-0.2, 1.2) * Q).round() as i32;
        (c(p[0]), c(p[1]))
    }
}

/// What the new ticks of a frame did (for the sound): never the ticks played again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fresh {
    pub tree_flashes: [u32; MOST_TREES],
    pub flashes: u32,
    pub ticks: u32,
}

pub struct World {
    pub river: River,
    pub bank: Bank,
    /// The next tick to be played (the state is as it stands before it).
    pub tick: u64,
    /// The furthest tick played yet (ticks before it, played again, are silent).
    reached: u64,
    snaps: Vec<Snap>,
    spare: Vec<Snap>,
    inputs: Vec<Input>,
    /// The earliest tick an input arrived for after it had been played.
    dirty: Option<u64>,
    pub fresh: Fresh,
}

impl World {
    pub fn new(river: River) -> World {
        World {
            river,
            bank: Bank::default(),
            tick: 0,
            reached: 0,
            snaps: Vec::with_capacity(SNAPS),
            spare: Vec::with_capacity(SNAPS),
            inputs: Vec::with_capacity(MOST_INPUTS),
            dirty: None,
            fresh: Fresh::default(),
        }
    }

    /// One tick: the inputs at it, in the keeper's order, then a 120th of a second of river.
    fn step(&mut self) {
        let k = self.tick;
        let a = self.inputs.partition_point(|i| i.tick < k);
        let b = self.inputs.partition_point(|i| i.tick <= k);
        for n in a..b {
            let inp = self.inputs[n];
            apply(&mut self.river, inp.what);
        }
        self.river.step_once(TICK);
        if (k + 1).is_multiple_of(SLOW) {
            self.river.measure(TICK * SLOW as f32);
            self.bank.step(TICK * SLOW as f32, &self.river);
        }
        if self.river.day_over() {
            let (night, seed) = (self.river.night + 1, next_seed(self.river.seed));
            let (stars, on) = (self.river.stars, self.river.on);
            self.river.lay_out(night, seed);
            self.river.stars = stars;
            self.river.on = on;
        }
        self.tick += 1;
    }

    /// Ticks played without a clock or anyone (the opening's run ahead, the tests).
    pub fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step();
        }
        self.reached = self.reached.max(self.tick);
    }

    /// An input, in its place. False if it is older than anything kept (the river can't go back that far:
    /// the caller asks for the keeper's whole river).
    pub fn add(&mut self, inp: Input) -> bool {
        if inp.tick < self.tick && self.snaps.first().is_none_or(|s| s.tick > inp.tick) {
            return false;
        }
        if self
            .inputs
            .iter()
            .any(|i| i.key == inp.key && i.seat == inp.seat)
        {
            return true;
        }
        if self.inputs.len() >= MOST_INPUTS {
            self.inputs.remove(0);
        }
        let at = self
            .inputs
            .partition_point(|i| (i.tick, i.key) <= (inp.tick, inp.key));
        self.inputs.insert(at, inp);
        if inp.tick < self.tick {
            self.dirty = Some(self.dirty.map_or(inp.tick, |d| d.min(inp.tick)));
        }
        true
    }

    /// This phone's guess `mine`, taken back (the keeper's copy has come, or never will).
    pub fn forget(&mut self, mine: u32, seat: u8) {
        if let Some(n) = self
            .inputs
            .iter()
            .position(|i| i.key == Key::Mine(mine) && i.seat == seat)
        {
            let t = self.inputs.remove(n).tick;
            if t < self.tick {
                self.dirty = Some(self.dirty.map_or(t, |d| d.min(t)));
            }
        }
    }

    /// Guesses still waiting, and how old the oldest is (ticks).
    pub fn guesses(&self) -> impl Iterator<Item = &Input> {
        self.inputs.iter().filter(|i| matches!(i.key, Key::Mine(_)))
    }

    /// Every guess made a settled input where it stands (this phone has become the keeper: what it
    /// guessed is now so).
    pub fn settle_guesses(&mut self, first_seq: u32) -> u32 {
        let mut n = first_seq;
        for i in self.inputs.iter_mut() {
            if matches!(i.key, Key::Mine(_)) {
                i.key = Key::Seq(n);
                n += 1;
            }
        }
        self.inputs.sort_by_key(|i| (i.tick, i.key));
        n
    }

    /// Play to `target` (the shared clock's tick): back first, if an input came for a tick already played.
    pub fn advance(&mut self, target: u64) {
        self.fresh = Fresh::default();
        if target > self.tick.saturating_add(JUMP) || target.saturating_add(JUMP) < self.tick {
            self.relabel(target);
        }
        if let Some(d) = self.dirty.take() {
            self.back_to(d);
        }
        let mut steps = 0;
        while self.tick < target && steps < MOST_STEPS {
            if self.tick.is_multiple_of(SNAP_EVERY) {
                self.keep();
            }
            self.step();
            steps += 1;
            if self.tick > self.reached {
                self.reached = self.tick;
                self.fresh.ticks += 1;
                self.fresh.flashes += self.river.flashes;
                for (a, f) in self
                    .fresh
                    .tree_flashes
                    .iter_mut()
                    .zip(self.river.tree_flashes)
                {
                    *a += f;
                }
            }
        }
    }

    /// The river given the clock's number, as it is: what was kept is forgotten.
    fn relabel(&mut self, target: u64) {
        self.tick = target;
        self.reached = target;
        self.spare.append(&mut self.snaps);
        self.inputs.clear();
        self.dirty = None;
    }

    /// A snap of now (any kept at or after now go: they were of a past since changed).
    pub fn keep(&mut self) {
        while self.snaps.last().is_some_and(|s| s.tick >= self.tick) {
            let s = self.snaps.pop().expect("a last snap");
            self.spare.push(s);
        }
        let mut s = if self.snaps.len() >= SNAPS {
            self.snaps.remove(0)
        } else {
            self.spare.pop().unwrap_or_default()
        };
        s.take(self.tick, &self.river, &self.bank);
        self.snaps.push(s);
        let oldest = self.snaps[0].tick;
        let gone = self.inputs.partition_point(|i| i.tick < oldest);
        self.inputs.drain(..gone);
    }

    /// Back to the last snap at or before `tick`.
    fn back_to(&mut self, tick: u64) {
        while self.snaps.len() > 1 && self.snaps.last().is_some_and(|s| s.tick > tick) {
            let s = self.snaps.pop().expect("a last snap");
            self.spare.push(s);
        }
        let Some(s) = self.snaps.last() else {
            return;
        };
        if s.tick <= tick && s.put(&mut self.river, &mut self.bank) {
            self.tick = s.tick;
        }
    }

    /// The fingerprint this phone kept for `tick`, if it kept one.
    pub fn hash_at(&self, tick: u64) -> Option<u64> {
        self.snaps.iter().find(|s| s.tick == tick).map(|s| s.hash)
    }

    /// The newest kept snap's tick and fingerprint.
    pub fn newest(&self) -> Option<(u64, u64)> {
        self.snaps.last().map(|s| (s.tick, s.hash))
    }

    /// The keeper's river taken whole (`snap`, at its tick), the settled inputs after it (`after`: those
    /// numbered from the snap's on) kept, and played on to `target` in the next `advance`. False if it
    /// doesn't fit (nothing changed).
    pub fn install(&mut self, snap: Snap, after: &[Input]) -> bool {
        let mut river = River::new(snap.night, snap.seed);
        let mut bank = Bank::default();
        if !snap.put(&mut river, &mut bank) {
            return false;
        }
        crate::snap::relit(&mut river);
        self.river = river;
        self.bank = bank;
        self.spare.append(&mut self.snaps);
        self.tick = snap.tick;
        self.reached = self.reached.clamp(snap.tick, snap.tick.saturating_add(60));
        self.inputs
            .retain(|i| matches!(i.key, Key::Mine(_)) && i.tick >= snap.tick);
        self.dirty = None;
        self.keep();
        for a in after {
            self.add(*a);
        }
        true
    }

    /// The keeper's: its river rounded as the line will carry it, and snapped now (`keep`), for sending.
    pub fn round_now(&mut self) -> &Snap {
        crate::snap::round(&mut self.river);
        self.keep();
        self.snaps.last().expect("just kept")
    }

    /// The first keeper's number not yet played into the state at `tick` (the snap at it holds every input
    /// before).
    pub fn first_seq_from(&self, tick: u64, next: u32) -> u32 {
        self.inputs
            .iter()
            .filter(|i| i.tick >= tick)
            .filter_map(|i| match i.key {
                Key::Seq(n) => Some(n),
                Key::Mine(_) => None,
            })
            .min()
            .unwrap_or(next)
    }
}

/// An input done to the river.
fn apply(river: &mut River, what: What) {
    match what {
        What::Tap { x, y, late } => {
            river.pulse(What::point(x, y), late.min(1000) as f32 / 1000.0);
        }
        What::Switch { i, on } => {
            if let Some(r) = river.on.get_mut(i as usize) {
                *r = on;
            }
        }
    }
}

/// The next night's seed (kept under 2^32: it crosses the line as four bytes).
pub fn next_seed(seed: u64) -> u64 {
    Rng(seed).bits() & 0xffff_ffff
}

#[cfg(test)]
#[path = "sim_tests.rs"]
mod tests;
