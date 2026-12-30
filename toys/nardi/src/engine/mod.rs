//! The toy's player: expectiminimax over the dice, written here from the textbook idea (a max node for the
//! mover's choice of play, a chance node averaging the other side's 21 distinct throws, each answered by its
//! best play) on the hand-built judgement in `eval.rs`. Three strengths: a beginner who judges one ply and
//! picks loosely among the good plays, a player who judges one ply, and a master who looks a full throw
//! ahead (two ply) at its best few plays.
//!
//! It thinks in slices: `Think::step` does a given amount of work and returns, keeping where it was, so a
//! frame never waits for it (no threads: the web has none).

pub mod eval;

use crate::game::{other, plays, Play, Position, Rules};

/// The 21 distinct throws and how many of the 36 each is.
pub fn throws() -> impl Iterator<Item = ([u8; 2], f32)> {
    (1..=6u8).flat_map(|a| (a..=6u8).map(move |b| ([b, a], if a == b { 1.0 } else { 2.0 })))
}

/// How hard the toy plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Strength {
    Beginner,
    Player,
    Master,
}

impl Strength {
    pub fn from_index(i: u8) -> Strength {
        match i {
            0 => Strength::Beginner,
            1 => Strength::Player,
            _ => Strength::Master,
        }
    }
    pub fn index(self) -> u8 {
        self as u8
    }
}

/// The master's look-ahead goes to this many of its best plays at one ply.
const DEEP: usize = 6;

enum Stage {
    /// Judging candidate `i` at one ply.
    Rank(usize),
    /// Looking a throw ahead: candidate `order[k]`, throw `roll` of the 21, the sum so far.
    Deep {
        order: Vec<usize>,
        k: usize,
        roll: usize,
        sum: f32,
    },
    Done(usize),
}

/// One choice of play being thought about.
pub struct Think {
    rules: Rules,
    side: u8,
    /// whether the other side has yet to play its first turn (long nardi's head)
    their_first: bool,
    strength: Strength,
    cands: Vec<Play>,
    score: Vec<f32>,
    stage: Stage,
    seed: u64,
    /// work done (positions judged) in all
    pub work: u64,
}

impl Think {
    /// `side` is to play `dice` from `pos`.
    #[allow(clippy::too_many_arguments)] // everything a choice depends on
    pub fn new(
        pos: &Position,
        rules: Rules,
        side: u8,
        dice: [u8; 2],
        first: bool,
        their_first: bool,
        strength: Strength,
        seed: u64,
    ) -> Think {
        let cands = plays(pos, &rules, side, dice, first);
        let n = cands.len();
        let stage = if n <= 1 {
            Stage::Done(0)
        } else {
            Stage::Rank(0)
        };
        Think {
            rules,
            side,
            their_first,
            strength,
            cands,
            score: vec![0.0; n],
            stage,
            seed: seed | 1,
            work: n as u64,
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 40) as f32 / (1u64 << 24) as f32
    }

    /// How many whole plays there are to choose among.
    pub fn choices(&self) -> usize {
        self.cands.len()
    }

    /// Thinks for about `budget` positions judged; the play once it is chosen.
    pub fn step(&mut self, budget: u32) -> Option<Play> {
        let mut left = budget as i64;
        while left > 0 {
            match &mut self.stage {
                Stage::Done(i) => return self.cands.get(*i).cloned(),
                Stage::Rank(i) => {
                    let i = *i;
                    let v = self.rules.variant;
                    self.score[i] = eval::eval(&self.cands[i].end, v, self.side);
                    left -= 1;
                    self.work += 1;
                    self.stage = if i + 1 < self.cands.len() {
                        Stage::Rank(i + 1)
                    } else {
                        self.ranked()
                    };
                }
                Stage::Deep { .. } => left -= self.deep_step() as i64,
            }
        }
        match self.stage {
            Stage::Done(i) => self.cands.get(i).cloned(),
            _ => None,
        }
    }

    /// The one-ply ranking is done: choose, or go deeper.
    fn ranked(&mut self) -> Stage {
        let n = self.cands.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| self.score[b].total_cmp(&self.score[a]));
        match self.strength {
            Strength::Player => Stage::Done(order[0]),
            Strength::Beginner => {
                // among the plays within a few pips of the best, any; now and then a worse one
                let top = self.score[order[0]];
                let near: Vec<usize> = order
                    .iter()
                    .copied()
                    .filter(|&i| self.score[i] > top - 6.0)
                    .collect();
                let r = self.rand();
                let pool = if r < 0.25 {
                    &order[..order.len().min(6)]
                } else {
                    &near[..]
                };
                let k = (self.rand() * pool.len() as f32) as usize;
                Stage::Done(pool[k.min(pool.len() - 1)])
            }
            Strength::Master => {
                order.truncate(DEEP);
                Stage::Deep {
                    order,
                    k: 0,
                    roll: 0,
                    sum: 0.0,
                }
            }
        }
    }

    /// One throw of the other side's answer to one candidate: its best play, judged. Returns the work.
    fn deep_step(&mut self) -> u32 {
        let Stage::Deep {
            order,
            k,
            roll,
            sum,
        } = &mut self.stage
        else {
            return 1;
        };
        let i = order[*k];
        let (dice, weight) = throws().nth(*roll).unwrap_or(([1, 1], 1.0));
        let them = other(self.side);
        let end = self.cands[i].end;
        let answers = plays(&end, &self.rules, them, dice, self.their_first);
        let v = self.rules.variant;
        let best = answers
            .iter()
            .map(|a| eval::eval(&a.end, v, them))
            .fold(f32::NEG_INFINITY, f32::max);
        *sum += weight * -best;
        let work = answers.len() as u32 * 2 + 1;
        self.work += work as u64;
        *roll += 1;
        if *roll == 21 {
            self.score[i] = *sum / 36.0;
            *sum = 0.0;
            *roll = 0;
            *k += 1;
            if *k == order.len() {
                let best = order
                    .iter()
                    .copied()
                    .max_by(|&a, &b| self.score[a].total_cmp(&self.score[b]))
                    .unwrap_or(0);
                self.stage = Stage::Done(best);
            }
        }
        work
    }
}

#[cfg(test)]
mod tests;
