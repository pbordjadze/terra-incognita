//! The toy's own player: iterative deepening over the sliced alpha-beta search (`search.rs`), at three
//! strengths. It thinks a slice at a time (`Think::step`, a node budget a frame), never a whole move at
//! once, so a frame stays in its budget on a phone and in a browser with no threads.

pub mod eval;
pub mod search;

use crate::game::{Move, Position};
use search::{Search, MATE};

/// How strong the toy plays: how deep and how long it may look, and how much it misjudges at the root.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strength {
    pub depth: i32,
    pub nodes: u64,
    pub noise: i32,
}

/// The toy playing itself before a touch: quick, so something happens at once, and sound enough to watch.
pub const SHOW: Strength = Strength {
    depth: 2,
    nodes: 6_000,
    noise: 40,
};

/// From a beginner to a club player: the three a reader chooses between.
pub const STRENGTHS: [Strength; 3] = [
    Strength {
        depth: 1,
        nodes: 4_000,
        noise: 260,
    },
    Strength {
        depth: 3,
        nodes: 60_000,
        noise: 50,
    },
    Strength {
        depth: 12,
        nodes: 300_000,
        noise: 0,
    },
];

/// One move being thought about.
pub struct Think {
    search: Search,
    root: Option<Position>,
    strength: Strength,
    depth: i32,
    start_nodes: u64,
    best: Option<(Move, i32)>,
    only: Vec<Move>,
}

impl Default for Think {
    fn default() -> Think {
        Think::new()
    }
}

impl Think {
    pub fn new() -> Think {
        Think {
            search: Search::new(),
            root: None,
            strength: STRENGTHS[1],
            depth: 0,
            start_nodes: 0,
            best: None,
            only: Vec::with_capacity(640),
        }
    }

    /// A new game: what the search learned is forgotten.
    pub fn forget(&mut self) {
        self.search.clear();
        self.root = None;
    }

    /// Begins thinking about the side to move in `pos`, at strength `s` (0 to 2), its randomness seeded.
    pub fn begin(&mut self, pos: &Position, s: usize, seed: u64) {
        self.begin_at(pos, STRENGTHS[s.min(STRENGTHS.len() - 1)], seed);
    }

    /// Begins thinking at a strength of the caller's own.
    pub fn begin_at(&mut self, pos: &Position, strength: Strength, seed: u64) {
        let mut p = pos.clone();
        self.only = p.legal_moves();
        self.strength = strength;
        self.search.noise = (seed, self.strength.noise);
        self.depth = 0;
        self.best = None;
        self.start_nodes = self.search.nodes;
        self.root = Some(p);
    }

    /// The game so far, for judging repetitions (`Search::set_past`); a game begun without it is judged
    /// from the root alone.
    pub fn set_past(&mut self, keys: &[u64], checks: &[bool]) {
        self.search.set_past(keys, checks);
    }

    /// Whether a move is being thought about.
    pub fn busy(&self) -> bool {
        self.root.is_some()
    }

    /// Stops thinking (the position changed under it).
    pub fn cancel(&mut self) {
        self.root = None;
    }

    /// Nodes searched for this move so far.
    pub fn nodes(&self) -> u64 {
        self.search.nodes - self.start_nodes
    }

    /// Thinks for at most `budget` nodes more: Some(the move) once decided.
    pub fn step(&mut self, budget: u64) -> Option<Move> {
        let root = self.root.as_ref()?;
        if self.only.len() <= 1 {
            self.root = None;
            return self.only.first().copied();
        }
        let mut left = budget;
        loop {
            if self.depth == 0 {
                self.depth = 1;
                self.search.start(root, 1);
            }
            let before = self.search.nodes;
            // the strength's limit falls on the same node however the thinking is sliced
            let room = self.strength.nodes.saturating_sub(self.nodes()).max(1);
            let r = self.search.run(left.min(room));
            left = left.saturating_sub(self.search.nodes - before);
            let used = self.nodes();
            match r {
                Some((score, Some(m))) => {
                    self.best = Some((m, score));
                    let deep = self.depth >= self.strength.depth;
                    if deep || used >= self.strength.nodes || score.abs() > MATE - 200 {
                        return self.decide();
                    }
                    self.depth += 1;
                    self.search.start(root, self.depth);
                }
                Some((_, None)) => return self.decide(),
                None => {
                    if used >= self.strength.nodes {
                        return self.decide();
                    }
                }
            }
            if left == 0 {
                return None;
            }
        }
    }

    fn decide(&mut self) -> Option<Move> {
        self.root = None;
        // an unfinished deeper look still counts if its best already beats the finished one's
        let partial = self.search.root_best();
        let m = match (self.best, partial) {
            (Some((m, s)), Some((pm, ps))) if ps > s && self.only.contains(&pm) => {
                let _ = m;
                pm
            }
            (Some((m, _)), _) => m,
            (None, Some((pm, _))) => pm,
            (None, None) => *self.only.first()?,
        };
        Some(m)
    }
}

#[cfg(test)]
mod tests;
