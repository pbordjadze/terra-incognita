//! The toy's own opponent, written here from the Chess Programming Wiki's pages (no other engine's code):
//! a search (`search.rs`) over a modest evaluation (`eval.rs`) with a transposition table (`tt.rs`). It
//! thinks a slice at a time, a few thousand nodes a frame, and its strength is how far it may look and how
//! much chosen randomness it plays with.

pub mod eval;
pub mod search;
#[cfg(test)]
mod tests;
pub mod tt;

use crate::game::{Game, Move};
pub use search::{Limits, Search};

/// How strong the toy plays: the candle the reader sets beside its side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strength {
    /// A beginner: two plies, a wide randomness, and now and then a move it hardly looked at.
    Beginner,
    /// A club player: five plies at most, a little randomness.
    #[default]
    Club,
    /// As strong as a phone's few seconds allow.
    Strong,
}

impl Strength {
    pub const ALL: [Strength; 3] = [Strength::Beginner, Strength::Club, Strength::Strong];

    pub fn index(self) -> usize {
        match self {
            Strength::Beginner => 0,
            Strength::Club => 1,
            Strength::Strong => 2,
        }
    }

    pub fn from_index(i: usize) -> Strength {
        Strength::ALL[i.min(2)]
    }

    /// Its limits for a move, `seed` choosing the randomness.
    pub fn limits(self, seed: u64) -> Limits {
        match self {
            // one move in five it plays from a glance: one ply and a wide randomness (a blunder, often)
            Strength::Beginner if seed.is_multiple_of(5) => Limits {
                depth: 1,
                nodes: 2_000,
                noise: 220,
            },
            Strength::Beginner => Limits {
                depth: 2,
                nodes: 6_000,
                noise: 70,
            },
            Strength::Club => Limits {
                depth: 5,
                nodes: 60_000,
                noise: 15,
            },
            Strength::Strong => Limits {
                depth: 40,
                nodes: 400_000,
                noise: 0,
            },
        }
    }
}

/// The engine as the toy drives it: given the game, thinking a slice a frame, then a move.
pub struct Engine {
    search: Search,
    thinking: bool,
}

impl Default for Engine {
    fn default() -> Engine {
        Engine::new()
    }
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            search: Search::new(),
            thinking: false,
        }
    }

    /// Begins thinking about the game's position.
    pub fn begin(&mut self, game: &Game, strength: Strength, seed: u64) {
        self.search
            .start(&game.board, game.hashes(), strength.limits(seed), seed);
        self.thinking = true;
    }

    pub fn thinking(&self) -> bool {
        self.thinking
    }

    /// Stops (a person took the side, or the game was put away).
    pub fn stop(&mut self) {
        self.thinking = false;
    }

    /// Thinks for up to `nodes`; the move once it has decided.
    pub fn think(&mut self, nodes: u64) -> Option<Move> {
        if !self.thinking {
            return None;
        }
        if self.search.step(nodes) {
            self.thinking = false;
            let m = self.search.best;
            return (!m.is_none()).then_some(m);
        }
        None
    }

    /// Nodes searched for the move being thought about.
    pub fn nodes(&self) -> u64 {
        self.search.nodes
    }

    /// How deep the last finished iteration went, and its score (centipawns for the side to move).
    pub fn depth_and_score(&self) -> (i32, i32) {
        (self.search.completed, self.search.score)
    }
}
