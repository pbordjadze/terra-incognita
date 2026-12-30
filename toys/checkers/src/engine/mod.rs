//! The toy's player: iterative deepening over the search (`search.rs`) and the evaluation (`eval.rs`), done in
//! slices a frame at a time. Each slice is a budget of nodes (the same on every machine, so the headless
//! check plays the same game every run; about 2 ms of a phone's frame), and a move is chosen once the
//! strength's depth or node budget is reached. Weaker strengths look less far and add a little chosen
//! randomness to the root's scores, as a person who sees less and guesses more.

pub mod eval;
pub mod search;

use crate::game::{Game, Move};
use search::{Search, Table, INF};

/// How strong the toy plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Strength {
    /// A child learning: two plies, and guesses.
    Learner,
    /// A porch player: six plies, a little guessing.
    Porch,
    /// The club's best: as deep as its budget allows.
    Club,
}

impl Strength {
    pub const ALL: [Strength; 3] = [Strength::Learner, Strength::Porch, Strength::Club];
    fn depth(self) -> i32 {
        match self {
            Strength::Learner => 2,
            Strength::Porch => 6,
            Strength::Club => 30,
        }
    }
    /// Nodes for one move, at most.
    fn budget(self) -> u64 {
        match self {
            Strength::Learner => 4_000,
            Strength::Porch => 60_000,
            Strength::Club => 600_000,
        }
    }
    /// The randomness added to each root move's score (hundredths of a man).
    fn noise(self) -> i32 {
        match self {
            Strength::Learner => 90,
            Strength::Porch => 18,
            Strength::Club => 0,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Strength::Learner => 0,
            Strength::Porch => 1,
            Strength::Club => 2,
        }
    }
    pub fn from_index(i: usize) -> Strength {
        Strength::ALL[i.min(2)]
    }
}

/// Nodes a slice: the frame's share of thinking.
pub const SLICE: u64 = 5_000;

/// A move being thought about, across frames.
pub struct Thinker {
    table: Table,
    job: Option<Job>,
    rng: u64,
    /// Nodes in the last slice (for the measure).
    pub last_nodes: u64,
}

struct Job {
    game_key: u64,
    strength: Strength,
    depth: i32,
    nodes: u64,
    best: Option<Move>,
    /// The root moves' scores at the last depth searched to its end (a depth cut off mid-way never lands
    /// here, so a noisy choice is always among every move, at one depth).
    scored: Vec<(Move, i32)>,
    /// The depth being searched now.
    trial: Vec<(Move, i32)>,
}

impl Thinker {
    pub fn new(seed: u64) -> Thinker {
        Thinker {
            table: Table::new(),
            job: None,
            rng: seed | 1,
            last_nodes: 0,
        }
    }

    /// Forget the move being thought about (the position changed under it).
    pub fn cancel(&mut self) {
        self.job = None;
    }

    pub fn thinking(&self) -> bool {
        self.job.is_some()
    }

    fn rand(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Think for one slice of `slice` nodes about the move in `game` at `strength`; the move once chosen.
    pub fn step(&mut self, game: &Game, strength: Strength, slice: u64) -> Option<Move> {
        let legal = game.legal();
        if legal.is_empty() {
            self.job = None;
            return None;
        }
        let key = game.pos.hash() ^ (game.played.len() as u64).wrapping_mul(0x9E37);
        if self
            .job
            .as_ref()
            .is_none_or(|j| j.game_key != key || j.strength != strength)
        {
            self.job = Some(Job {
                game_key: key,
                strength,
                depth: 1,
                nodes: 0,
                best: None,
                scored: Vec::with_capacity(legal.len()),
                trial: Vec::with_capacity(legal.len()),
            });
        }
        if legal.len() == 1 {
            self.job = None;
            return Some(legal[0]);
        }
        let mut job = self.job.take()?;
        let noise = strength.noise();
        let mut left = slice;
        self.last_nodes = 0;
        loop {
            let done_depth = job.depth > strength.depth();
            let done_budget = job.nodes >= strength.budget() && job.best.is_some();
            if done_depth || done_budget || job.depth > 60 {
                return Some(self.choose(&job, noise, legal));
            }
            if left == 0 {
                self.job = Some(job);
                return None;
            }
            let mut s = Search::new(game.rules, &mut self.table, game.seen());
            s.limit = left;
            let ok = s.root(&game.pos, job.depth, legal, noise > 0, &mut job.trial);
            let used = s.nodes.min(left);
            left -= used;
            job.nodes += used;
            self.last_nodes += used;
            match ok {
                Some(()) => {
                    std::mem::swap(&mut job.scored, &mut job.trial);
                    job.best = job.scored.first().map(|x| x.0);
                    // a won or lost game seen to the end needs no deeper look
                    let decided = job
                        .scored
                        .first()
                        .is_some_and(|x| x.1.abs() > search::MATE - 200);
                    job.depth = if decided { INF } else { job.depth + 1 };
                }
                None => {
                    left = 0;
                }
            }
        }
    }

    fn choose(&mut self, job: &Job, noise: i32, legal: &[Move]) -> Move {
        if noise == 0 || job.scored.is_empty() {
            return job.best.unwrap_or(legal[0]);
        }
        let n = noise as u64 * 2 + 1;
        let mut best = job.scored[0];
        let mut best_s = i32::MIN;
        for i in 0..job.scored.len() {
            let (m, s) = job.scored[i];
            let r = (self.rand() % n) as i32 - noise;
            if s + r > best_s {
                best_s = s + r;
                best = (m, s);
            }
        }
        best.0
    }

    /// The table cleared (a new game).
    pub fn forget(&mut self) {
        self.table.clear();
        self.job = None;
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
