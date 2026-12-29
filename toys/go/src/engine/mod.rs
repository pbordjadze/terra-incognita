//! The toy's opponent: Monte Carlo tree search with RAVE (`tree.rs`) over playouts by MoGo's four rules
//! (`policy.rs`), written here from the papers (`SOURCES.md` names them; no other engine's code). It
//! thinks in slices: [`Engine::think`] does a fixed amount of work and returns, so a frame is never held
//! up and nothing needs a thread (there are none on the web). Its strength is how many simulations it
//! runs before it moves, and at the weakest a little chosen randomness among its best few.
//!
//! The same playouts estimate which stones are dead when the game stops ([`Census`]): a chain is dead
//! when the other side ends up holding its points in most playouts from there.

pub mod policy;
pub mod tree;

use crate::game::board::{Board, BLACK, CELLS, EMPTY, WHITE};
use crate::game::{Color, Game, Move};
use policy::Rng;
use tree::{Tree, PASS};

/// The strengths, weakest first: simulations before a move, and how many of the best moves the choice
/// is spread over.
pub const LEVELS: [(u32, usize); 3] = [(400, 3), (2500, 1), (9000, 1)];

/// Moves of work a slice (tree and playouts): about two milliseconds on this machine's 9×9 boards.
pub const SLICE: u32 = 6_000;

pub struct Engine {
    tree: Tree,
    /// The position thought about: its move count, so a changed game starts the thought again.
    about: Option<usize>,
    pub level: usize,
    rng: Rng,
    /// Work spent on the thought so far (moves), for the toy's measure.
    pub spent: u64,
}

impl Engine {
    pub fn new(seed: u64) -> Engine {
        let b = Board::new(9, Default::default());
        Engine {
            tree: Tree::new(&b, true, seed),
            about: None,
            level: 1,
            rng: Rng::new(seed ^ 0x5eed),
            spent: 0,
        }
    }

    /// Forgets the thought (the game changed under it).
    pub fn forget(&mut self) {
        self.about = None;
    }

    pub fn thinking(&self) -> bool {
        self.about.is_some()
    }

    /// How far into its thought, 0..1.
    pub fn progress(&self) -> f32 {
        if self.about.is_none() {
            return 0.0;
        }
        let want = LEVELS[self.level.min(2)].0;
        (self.tree.sims as f32 / want as f32).min(1.0)
    }

    /// Thinks about `game` for one slice of `budget` moves of work; returns the move once it has
    /// thought enough.
    pub fn think(&mut self, game: &Game, komi: bool, budget: u32) -> Option<Move> {
        let n = game.moves.len();
        if self.about != Some(n) {
            let seed = self.rng.bits();
            self.tree.reset(&game.board, komi, seed);
            self.about = Some(n);
            self.spent = 0;
        }
        let (want, spread) = LEVELS[self.level.min(2)];
        self.spent += self.tree.run(budget, want) as u64;
        if self.tree.sims < want {
            return None;
        }
        self.about = None;
        Some(self.decide(game, spread))
    }

    /// The move: the most visited (or, spread over the best few, chosen by visits), passed instead
    /// when, after the other side's pass, it would only fill a point already settled (under territory scoring a stone
    /// in your own territory, or a dead one in theirs, costs a point).
    fn decide(&mut self, game: &Game, spread: usize) -> Move {
        let moves = self.tree.moves();
        let mut top: Vec<(u16, f32, f32)> = moves.into_iter().take(spread.max(1)).collect();
        if spread > 1 {
            top.retain(|m| m.1 > 0.0);
        }
        let total: f32 = top.iter().map(|m| m.1.max(0.0)).sum();
        let mut pick = top.first().map_or(PASS, |m| m.0);
        if spread > 1 && total > 0.0 {
            let mut r = self.rng.unit() * total;
            for m in &top {
                r -= m.1.max(0.0);
                if r <= 0.0 {
                    pick = m.0;
                    break;
                }
            }
        }
        let b = &game.board;
        if pick == PASS || self.settled(b, pick) {
            return Move::Pass;
        }
        game.move_at(pick)
    }

    /// Whether playing at `p` only fills a point the playouts already give to one side, late in the game.
    /// Before the other side has passed, only far from its last move and surer still (a move near it may
    /// be the answer to an invasion).
    fn settled(&self, b: &Board, p: u16) -> bool {
        let size = b.size() * b.size();
        if b.empties().len() * 10 > size * 4 {
            return false;
        }
        let sure = if b.passes > 0 {
            0.93
        } else {
            let near = b.last.is_some_and(|q| {
                let ((x, y), (u, v)) = (b.xy(p), b.xy(q));
                x.abs_diff(u) + y.abs_diff(v) <= 3
            });
            if near {
                return false;
            }
            0.97
        };
        let me = b.to_play;
        // a capture or a save is never "settled"
        for q in b.around(p) {
            let c = b.get(q);
            if (c == BLACK || c == WHITE) && b.atari_at(q) == Some(p) {
                return false;
            }
        }
        let (bl, wh) = (
            self.tree.black_end[p as usize],
            self.tree.white_end[p as usize],
        );
        let all = (bl + wh).max(1) as f32;
        let mine = if me == Color::Black { bl } else { wh } as f32 / all;
        mine > sure || mine < 1.0 - sure
    }
}

/// The dead-stone estimate at the end, done in slices: playouts from the stopped position, each point's
/// final owner counted.
pub struct Census {
    board: Board,
    rng: Rng,
    black: Vec<u32>,
    white: Vec<u32>,
    runs: u32,
    pub want: u32,
    first: Box<[u16; CELLS]>,
    who: Box<[u8; CELLS]>,
    work: Vec<u16>,
}

impl Census {
    pub fn new(board: &Board, seed: u64) -> Census {
        Census {
            board: board.clone(),
            rng: Rng::new(seed),
            black: vec![0; CELLS],
            white: vec![0; CELLS],
            runs: 0,
            want: 300,
            first: Box::new([0; CELLS]),
            who: Box::new([0; CELLS]),
            work: Vec::with_capacity(64),
        }
    }

    pub fn done(&self) -> bool {
        self.runs >= self.want
    }

    /// Plays out about `budget` moves' worth; true once done.
    pub fn run(&mut self, budget: u32) -> bool {
        let mut spent = 0;
        while spent < budget && !self.done() {
            let mut b = self.board.clone();
            // both sides keep playing: start with the side to move, as if the game resumed
            let (_, moves) = policy::playout(
                &mut b,
                &mut self.rng,
                0,
                &mut self.first,
                &mut self.who,
                &mut self.work,
            );
            self.who.fill(0);
            spent += moves.max(1);
            for p in b.points() {
                let owner = match b.get(p) {
                    EMPTY => b
                        .around(p)
                        .into_iter()
                        .map(|q| b.get(q))
                        .find(|&c| c == BLACK || c == WHITE),
                    c => Some(c),
                };
                match owner {
                    Some(BLACK) => self.black[p as usize] += 1,
                    Some(WHITE) => self.white[p as usize] += 1,
                    _ => {}
                }
            }
            self.runs += 1;
        }
        self.done()
    }

    /// The dead stones (by point): every chain whose points the other side holds in most playouts.
    pub fn dead(&self) -> Vec<bool> {
        let mut dead = vec![false; CELLS];
        let b = &self.board;
        let mut seen = vec![false; CELLS];
        for p in b.points() {
            let c = b.get(p);
            if (c != BLACK && c != WHITE) || seen[p as usize] {
                continue;
            }
            let mut theirs = 0u32;
            let mut all = 0u32;
            for s in b.chain_stones(p) {
                seen[s as usize] = true;
                let (bl, wh) = (self.black[s as usize], self.white[s as usize]);
                theirs += if c == BLACK { wh } else { bl };
                all += bl + wh;
            }
            if all > 0 && theirs * 2 > all {
                for s in b.chain_stones(p) {
                    dead[s as usize] = true;
                }
            }
        }
        dead
    }
}

#[cfg(test)]
mod tests;
