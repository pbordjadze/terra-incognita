//! One spring, from the ice coming down to the river clear: the jam, the water rising behind it toward
//! the village, the sappers' three charges, and how it ends. Saved, the river clears and the village
//! grows a house; flooded, the water tops the crest and spreads among the houses, floes are left in the
//! streets, the jam gives way of itself, and the next spring begins. A spring with no hand on it still
//! ends.

use crate::ice::{Ice, Rules, FLOW};
use crate::river::{River, Rng};

pub const CHARGES: u32 = 3;
/// Seconds a thrown charge flies from the depot to its floe.
pub const THROW_S: f32 = 0.2;
/// The village's houses at the first spring, and at most.
pub const HOMES: usize = 9;
pub const MOST_HOMES: usize = 16;
/// Seconds the iris takes to close or open between springs.
pub const IRIS_S: f32 = 0.9;
/// The most seconds the opening's ice runs on unseen (until its jam has held a second), and how far up the water stands when it is first seen.
const SETTLE_S: f32 = 8.0;
const OPENING_LEVEL: f32 = 0.04;
/// A spring that runs this long ends anyway (the ice all gone or not).
const LONGEST_S: f32 = 170.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// The ice coming down; a jam may hold and the water rise.
    Drift,
    /// The water topped the crest `t` seconds ago.
    Flood { t: f32 },
    /// The river clear and the village dry: the steamer leaves, `t` seconds ago.
    Clear { t: f32 },
    /// Between springs: the iris closing (0..1) then opening on the next.
    Iris { t: f32 },
}

/// A charge in the air, toward the floe with `seed`.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub seed: f32,
    pub to: [f32; 2],
    pub t: f32,
}

/// Something the ear and the drawing hear of once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A charge thrown (its fuse).
    Throw,
    /// A charge went off on a floe: how big the floe was (radius), where (x, 0..1 of the width).
    Blast { r: f32, x: f32 },
    /// No charges left: the sapper's empty hand.
    Empty,
    /// The jam gave way: how high the water stood behind it.
    Freed { level: f32 },
    /// The water topped the crest.
    Topped,
    /// The steamer's whistle as the river clears.
    Whistle,
    /// The water reached gauge post `k` (0 the lowest).
    Post { k: usize },
    /// A touch that threw nothing: on open water, on the ice once the charges are spent, on the land.
    Touch { on: Ground },
}

/// What a touch landed on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    Water,
    Ice,
    Land,
}

/// Seconds a touch's mark lasts.
pub const MARK_S: f32 = 1.2;

#[derive(Clone)]
pub struct Go {
    pub river: River,
    pub ice: Ice,
    pub phase: Phase,
    /// The water behind the jam: 0 its usual level, 1 the crest.
    pub level: f32,
    /// The highest the water has stood this spring: the wet mark it leaves on the bank.
    pub mark: f32,
    /// How far the flood has spread over the terrace from the breach (world).
    pub flood_r: f32,
    /// The current's surge as a released jam's water runs out (1 usual).
    pub surge: f32,
    pub charges: u32,
    pub throws: Vec<Throw>,
    /// Blasts' places and ages (for the drawing: the spray and the black smoke).
    pub blasts: Vec<([f32; 2], f32, f32)>,
    /// Touches' places, ages and what they landed on (each drawn as rings: "here", or "not there").
    pub marks: Vec<([f32; 2], f32, Ground)>,
    pub events: Vec<Event>,
    /// Springs come through, springs flooded; the next go's seed.
    pub saved: u32,
    pub flooded: u32,
    pub seed: u32,
    pub t: f32,
    held: f32,
    peak: f32,
    /// The steamer's place along the river, once the river is clear.
    pub steamer: f32,
    pub rules: Rules,
    pub backwater: bool,
    /// Seconds the water can't fall (a restored spring, its ice coming down again to the jam that held it).
    pub grace: f32,
    size: [f32; 2],
}

impl Go {
    pub fn new(size: [f32; 2], seed: u32) -> Go {
        let river = River::new(size, 0, seed, HOMES);
        let mut ice = Ice::new(seed);
        ice.spring(&river, seed, true);
        Go {
            river,
            ice,
            phase: Phase::Drift,
            level: 0.0,
            mark: 0.0,
            flood_r: 0.0,
            surge: 1.0,
            charges: CHARGES,
            throws: Vec::with_capacity(8),
            blasts: Vec::with_capacity(8),
            marks: Vec::with_capacity(8),
            events: Vec::with_capacity(16),
            saved: 0,
            flooded: 0,
            seed,
            t: 0.0,
            held: 0.0,
            peak: 0.0,
            steamer: 0.0,
            rules: Rules {
                friction: true,
                current: true,
            },
            backwater: true,
            grace: 0.0,
            size,
        }
        .settled()
    }

    /// The opening's ice run on for a moment, unseen, so the first wave has come to the narrows and
    /// lodged when the spring is first shown: the jam holding and the water starting up the bank.
    fn settled(mut self) -> Go {
        self.settle();
        self
    }

    fn settle(&mut self) {
        let dt = 1.0 / 60.0;
        let mut held = 0.0;
        for _ in 0..(SETTLE_S / dt) as u32 {
            self.ice.step(&self.river, self.rules, 1.0, dt);
            held = if self.ice.held(&self.river) > 0.8 {
                held + dt
            } else {
                0.0
            };
            if held > 1.0 {
                break;
            }
        }
        let held = self.ice.held(&self.river);
        self.held = held;
        // the water already a little way up: the jam lodged a few seconds before we look
        self.level = if held > 0.6 { OPENING_LEVEL } else { 0.0 };
        self.mark = self.level;
    }

    /// The go's number: how hard this spring is.
    pub fn number(&self) -> u32 {
        self.saved + self.flooded / 2
    }

    pub fn homes(&self) -> usize {
        (HOMES + self.saved as usize).min(MOST_HOMES)
    }

    /// The next spring: a new reach, its ice already coming down.
    pub fn next_spring(&mut self) {
        let seed = Rng::new(self.seed.wrapping_add(0x51ed)).0;
        let phase = self.phase;
        self.restart(seed);
        self.phase = phase;
    }

    /// The spring cut from `seed` (a restore): its reach, its ice coming down afresh, under way.
    pub fn restart(&mut self, seed: u32) {
        self.seed = seed;
        self.river = River::new(self.size, self.number(), seed, self.homes());
        self.ice.spring(&self.river, seed, true);
        self.phase = Phase::Drift;
        self.level = 0.0;
        self.mark = 0.0;
        self.flood_r = 0.0;
        self.surge = 1.0;
        self.charges = CHARGES;
        self.throws.clear();
        self.blasts.clear();
        self.t = 0.0;
        self.held = 0.0;
        self.peak = 0.0;
        self.steamer = 0.0;
        self.grace = 0.0;
        self.settle();
    }

    /// The same spring on a screen of another shape: the reach cut again for it, the ice placed afresh.
    pub fn resize(&mut self, size: [f32; 2]) {
        if (size[0] - self.size[0]).abs() < 1e-4 && (size[1] - self.size[1]).abs() < 1e-4 {
            return;
        }
        self.size = size;
        self.river = River::new(size, self.number(), self.seed, self.homes());
        self.ice.spring(&self.river, self.seed, true);
        self.throws.clear();
        self.flood_r = self.flood_r.min(0.0);
        if matches!(self.phase, Phase::Flood { .. }) {
            self.phase = Phase::Drift;
            self.level = self.level.min(0.9);
        }
    }

    /// A touch at `p` (world): a charge thrown at the floe there, if one is left; anywhere else, a ring
    /// in the water or a puff on the land, so every touch answers at once. Whether a charge was thrown.
    pub fn tap(&mut self, p: [f32; 2]) -> bool {
        let floe = self.ice.at(p, 0.035);
        let on = match floe {
            Some(_) => Ground::Ice,
            None if self.river.in_channel(p) || self.flood_r > 0.0 => Ground::Water,
            None => Ground::Land,
        };
        if self.marks.len() >= 8 {
            self.marks.remove(0);
        }
        let at = floe.map_or(p, |i| self.ice.floes[i].p);
        self.marks.push((at, 0.0, on));
        let throw = matches!(self.phase, Phase::Drift) && self.charges > 0;
        let Some(i) = floe.filter(|_| throw) else {
            self.events
                .push(if floe.is_some() && matches!(self.phase, Phase::Drift) {
                    Event::Empty
                } else {
                    Event::Touch { on }
                });
            return false;
        };
        self.charges -= 1;
        let f = self.ice.floes[i];
        self.throws.push(Throw {
            seed: f.seed,
            to: f.p,
            t: 0.0,
        });
        self.events.push(Event::Throw);
        true
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        // the water stored behind an opening jam rushes out through it and carries the ice
        let rush = 1.0 + 2.2 * self.level.min(1.0) * (1.0 - self.held).max(0.0);
        let surge = self.surge.max(rush);
        self.ice.step(&self.river, self.rules, surge, dt);
        self.surge = 1.0 + (self.surge - 1.0) * (1.0 - dt / 3.0).max(0.0);
        self.fly(dt);
        for b in &mut self.blasts {
            b.1 += dt;
        }
        self.blasts.retain(|b| b.1 < 2.5);
        for m in &mut self.marks {
            m.1 += dt;
        }
        self.marks.retain(|m| m.1 < MARK_S);
        let held = self.ice.held(&self.river);
        self.held += (held - self.held) * (dt / 1.0).min(1.0);
        self.water(dt);
        match self.phase {
            Phase::Drift => self.drift(),
            Phase::Flood { t } => self.flood(t + dt, dt),
            Phase::Clear { t } => {
                let t = t + dt;
                self.surge = self.surge.max(2.2);
                self.steamer += dt * FLOW * 1.6;
                self.phase = if t > 7.0 {
                    Phase::Iris { t: 0.0 }
                } else {
                    Phase::Clear { t }
                };
            }
            Phase::Iris { t } => {
                let t = t + dt;
                if t >= IRIS_S && t - dt < IRIS_S {
                    self.next_spring();
                }
                self.phase = if t > 2.0 * IRIS_S {
                    Phase::Drift
                } else {
                    Phase::Iris { t }
                };
            }
        }
    }

    /// The water: rising behind a held jam, fastest at first and slower as it spreads up the wider bank
    /// (the river's flow stored over a growing area), falling once the jam runs.
    fn water(&mut self, dt: f32) {
        let flood = matches!(self.phase, Phase::Flood { .. });
        // the spring is over once it is won: what ice is left runs off, and no jam can hold the water
        let over = matches!(self.phase, Phase::Clear { .. } | Phase::Iris { .. });
        let under = |go: &Go, st: &[f32; 2]| go.level_at(st[0]) > st[1];
        let mut was = [false; 8];
        for (w, st) in was.iter_mut().zip(&self.river.stakes) {
            *w = under(self, st);
        }
        if self.backwater && self.held > 0.6 && !over {
            // dL/dt = 0.65 / (flood_s (0.15 + L)): from the usual level to the crest in flood_s seconds,
            // fast at first (the narrow channel fills), slower as the water spreads up the bank
            let spread = 0.15 + self.level.clamp(0.0, 1.0);
            let rise =
                dt * 0.65 / (self.river.hard.flood_s * spread) * ((self.held - 0.6) / 0.3).min(1.0);
            // with no charge left nothing can free the jam: the water comes up three times as fast, so a
            // lost spring isn't a long wait for what is already settled
            let spent = if self.charges == 0 && self.throws.is_empty() {
                3.0
            } else {
                1.0
            };
            self.level += rise * if flood { 0.25 } else { spent };
        } else if self.grace <= 0.0 {
            let fall = dt * (0.04 + 0.2 * (1.0 - self.held));
            self.level -= fall.min(self.level);
        }
        self.grace = (self.grace - dt).max(0.0);
        if !self.backwater {
            self.level -= (dt * 0.3).min(self.level);
        }
        self.level = self.level.clamp(0.0, 1.25);
        self.mark = self.mark.max(self.level.min(1.0));
        for (k, st) in self.river.stakes.iter().enumerate().take(8) {
            if under(self, st) && !was[k] {
                self.events.push(Event::Post { k });
                // the water closing over its foot
                let foot = [self.river.left_at(st[0]) - self.river.up_bank(st[1]), st[0]];
                if self.marks.len() >= 8 {
                    self.marks.remove(0);
                }
                self.marks.push((foot, 0.0, Ground::Water));
            }
        }
        // the jam gives way: the water stored behind it rushes out and carries the ice
        if self.peak > 0.02 && self.held < 0.3 {
            self.events.push(Event::Freed { level: self.peak });
            self.surge = self.surge.max(1.6 + 1.4 * self.peak.min(1.0));
            self.peak = 0.0;
        }
        if self.held > 0.5 {
            self.peak = self.peak.max(self.level);
        }
    }

    fn drift(&mut self) {
        if self.level >= 1.0 {
            self.phase = Phase::Flood { t: 0.0 };
            self.flooded += 1;
            self.events.push(Event::Topped);
            return;
        }
        // won once no pan is left to come down or above the narrows, and the jam is gone: the drift
        // still coming can't lodge without them, so the outcome is settled and the spring ends at once
        let n = self.river.narrows;
        let pan_above = self.ice.floes.iter().any(|f| {
            // (a pan hung up on the ice aground far above the gap for a long while counts as gone)
            let hung = f.still > 10.0 && f.p[1] < n - 0.35;
            f.pan && !f.grounded && !f.stranded && !hung && f.p[1] < n + 0.05
        });
        let gone = self.ice.pans_to_come(&self.river) == 0
            && !pan_above
            && self.held < 0.3
            && self.level < 0.25;
        if gone && self.throws.is_empty() {
            self.saved += 1;
            self.phase = Phase::Clear { t: 0.0 };
            // the last of the drift hurries off ahead of the steamer
            self.ice.stop();
            self.surge = self.surge.max(2.2);
            self.events.push(Event::Whistle);
        } else if self.t > LONGEST_S {
            self.phase = Phase::Iris { t: 0.0 };
        }
    }

    /// The flood: the water spreading over the terrace from the breach, floes carried into the streets,
    /// then the jam giving way of itself and the river clearing.
    fn flood(&mut self, t: f32, dt: f32) {
        self.flood_r += dt * (0.14 - 0.008 * t).max(0.03);
        if t > 1.2 && t - dt <= 1.2 {
            self.strand();
        }
        if t > 6.0 && t - dt <= 6.0 {
            // the head of water behind it breaks the jam: the big loaded floes crushed, the pan first
            for _ in 0..3 {
                let most = self
                    .ice
                    .floes
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.stranded)
                    .map(|(i, f)| (i, f.p, f.r, f.r * f.r * (1.0 + f.load)))
                    .max_by(|a, b| a.3.total_cmp(&b.3))
                    .map(|(i, p, r, _)| (i, p, r));
                if let Some((i, p, r)) = most {
                    self.ice.crack(i);
                    self.blasts.push((p, 0.0, r));
                }
            }
            self.events.push(Event::Freed { level: self.level });
            self.surge = 2.4;
            self.ice.stop();
        }
        self.phase = if t > 14.0 {
            Phase::Iris { t: 0.0 }
        } else {
            Phase::Flood { t }
        };
    }

    /// The floes nearest the breach are carried over the crest and left in the streets.
    fn strand(&mut self) {
        let b = self.river.breach;
        let mut near: Vec<(usize, f32)> = self
            .ice
            .floes
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.stranded)
            .map(|(i, f)| (i, (f.p[0] - b[0]).hypot(f.p[1] - b[1])))
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut rng = Rng::new(self.seed ^ 0x57a4);
        for (k, (i, _)) in near.into_iter().take(6).enumerate() {
            let f = &mut self.ice.floes[i];
            let a = -1.2 - 1.6 * (k as f32 / 6.0) + rng.range(-0.2, 0.2);
            let d = 0.08 + 0.2 * rng.unit();
            f.p = [b[0] + a.cos() * d - 0.04, b[1] + a.sin() * d * 1.4];
            f.r *= 0.8;
            f.v = [0.0, 0.0];
            f.stranded = true;
        }
    }

    fn fly(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.throws.len() {
            self.throws[k].t += dt;
            let th = self.throws[k];
            // follow the floe as it drifts
            let i = self.ice.floes.iter().position(|f| f.seed == th.seed);
            if let Some(i) = i {
                self.throws[k].to = self.ice.floes[i].p;
            }
            if th.t < THROW_S {
                k += 1;
                continue;
            }
            self.throws.swap_remove(k);
            match i {
                Some(i) => {
                    let f = self.ice.floes[i];
                    self.ice.crack(i);
                    self.blasts.push((f.p, 0.0, f.r));
                    self.events.push(Event::Blast {
                        r: f.r,
                        x: f.p[0] / self.size[0],
                    });
                }
                None => {
                    // its floe went under or away: the charge goes off in the water
                    self.blasts.push((th.to, 0.0, 0.02));
                    self.events.push(Event::Blast {
                        r: 0.02,
                        x: th.to[0] / self.size[0],
                    });
                }
            }
        }
    }

    /// The water's level at `y`: the jam's head stands high, below the narrows the river runs at its
    /// usual level (a little up in a released jam's surge).
    pub fn level_at(&self, y: f32) -> f32 {
        let n = self.river.narrows;
        let t = ((n + 0.08 - y) / 0.3).clamp(0.0, 1.0);
        let below = 0.12 * (self.surge - 1.0).min(1.0);
        below + (self.level - below) * t * t * (3.0 - 2.0 * t)
    }

    /// The floor a contact's force must reach to be drawn as a dark line: a good share of the strongest,
    /// so the lines are the chains, not every touch in the pile.
    pub fn line_floor(&self) -> f32 {
        let n = self.river.narrows;
        let most = self
            .ice
            .contacts
            .iter()
            .filter(|c| c.at[1] > n - 0.5 && c.at[1] < n + 0.15)
            .map(|c| c.force)
            .fold(0.0, f32::max);
        crate::scene::RIDGE.max(0.3 * most)
    }

    /// The dark lines on each floe (by index): how many of the drawn chains touch it.
    pub fn lines(&self) -> Vec<u32> {
        let floor = self.line_floor();
        let mut on = vec![0u32; self.ice.floes.len()];
        for c in self.ice.contacts.iter().filter(|c| c.force >= floor) {
            if let Some(n) = on.get_mut(c.a) {
                *n += 1;
            }
            if let Some(n) = c.b.and_then(|b| on.get_mut(b)) {
                *n += 1;
            }
        }
        on
    }

    /// The floe the lines meet in at the narrows (the one a reader of the chains taps): of the floes afloat
    /// in the gap, the one carrying the most of the push from upstream to the bank and the island (its
    /// load over its share of the gap: a chip wedged beside the pan carries the pan's push, not its own).
    pub fn keystone(&self) -> Option<usize> {
        let r = &self.river;
        let n = r.narrows;
        let isle = r.islands[0].c[0];
        self.ice
            .floes
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                !f.stranded
                    && !f.grounded
                    && f.load > crate::scene::RIDGE
                    && f.p[1] > n - 0.25
                    && f.p[1] < n + 0.1
                    && f.p[0] < isle
            })
            .max_by(|a, b| (a.1.load * a.1.r).total_cmp(&(b.1.load * b.1.r)))
            .map(|(i, _)| i)
    }

    /// Where the charge in flight is: from the depot toward its floe, arcing up.
    pub fn throw_at(&self, th: &Throw) -> ([f32; 2], f32) {
        let u = (th.t / THROW_S).clamp(0.0, 1.0);
        let a = self.river.depot;
        let p = [a[0] + (th.to[0] - a[0]) * u, a[1] + (th.to[1] - a[1]) * u];
        (p, 4.0 * u * (1.0 - u))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spring_left_alone_floods_then_starts_again() {
        let mut go = Go::new([1.0, 2.17], 3);
        let mut flooded = false;
        let mut again = false;
        for _ in 0..(60 * 200) {
            go.step(1.0 / 60.0);
            flooded |= matches!(go.phase, Phase::Flood { .. });
            again |= flooded && matches!(go.phase, Phase::Drift) && go.t < 1.0;
        }
        assert!(flooded, "the water never topped the bank");
        assert!(again, "the next spring never began");
    }
}
