//! The toy's own player: alpha-beta search with iterative deepening, a quiescence search over captures at
//! the leaves, a transposition table, the check extension, and moves tried in the order the Chess
//! Programming Wiki describes (the table's move, captures by most valuable victim and least valuable
//! attacker, two killers a ply, the history heuristic). Written here from those descriptions; no other
//! engine's code.
//!
//! It never blocks a frame. The search keeps its whole stack as data ([`search`]), so it can stop after any
//! node and carry on in the next frame: [`Engine::think`] searches a budget of nodes (a slice of a few
//! milliseconds) and returns. Its strength is how deep it may go, how many nodes in all, and a little chosen
//! randomness at the root for the weaker ones.

pub mod eval;
mod order;
pub mod search;

use crate::game::{Game, Move};
pub use search::Search;

/// How strong: the lamp's wicks, 1 to 4.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Strength(pub u8);

impl Strength {
    pub const MOST: u8 = 4;
    /// Its deepest search (plies), most nodes, and the noise at the root (hundredths of a soldier).
    pub fn limits(self) -> (i32, u64, i32) {
        match self.0.clamp(1, Self::MOST) {
            1 => (1, 4_000, 160),
            2 => (2, 20_000, 60),
            3 => (4, 120_000, 18),
            _ => (8, 250_000, 0),
        }
    }
}

/// Nodes searched in one slice (about 2 to 3 ms on a phone).
pub const SLICE: u64 = 2_400;

/// The player: a search under way, or none.
pub struct Engine {
    search: Box<Search>,
    thinking: bool,
    seed: u64,
}

impl Default for Engine {
    fn default() -> Engine {
        Engine::new()
    }
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            search: Box::new(Search::new()),
            thinking: false,
            seed: 0x9E37_79B9,
        }
    }

    /// Starts thinking about the side to move's reply in `game` (anything under way is dropped).
    pub fn start(&mut self, game: &Game, strength: Strength) {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407 ^ game.pos.hash);
        let history: Vec<(u64, bool)> = std::iter::once((game.start_hash(), false))
            .chain(game.plies.iter().map(|p| (p.hash, p.check)))
            .collect();
        self.search
            .begin(&game.pos, &history, strength.limits(), self.seed);
        self.thinking = true;
    }

    pub fn stop(&mut self) {
        self.thinking = false;
    }

    pub fn thinking(&self) -> bool {
        self.thinking
    }

    /// One slice of thought: `nodes` more searched. The move once the search is done.
    pub fn think(&mut self, nodes: u64) -> Option<Move> {
        if !self.thinking {
            return None;
        }
        let done = self.search.run(nodes);
        if done {
            self.thinking = false;
            return self.search.best();
        }
        None
    }

    /// How deep it has searched so far, and its best guess.
    pub fn progress(&self) -> (i32, Option<Move>) {
        (self.search.depth_done(), self.search.best())
    }

    /// Thinks to the end without stopping (tests and the headless measure).
    pub fn solve(&mut self, game: &Game, strength: Strength) -> Option<Move> {
        self.start(game, strength);
        loop {
            if let Some(m) = self.think(SLICE) {
                return Some(m);
            }
            if !self.thinking {
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests;
