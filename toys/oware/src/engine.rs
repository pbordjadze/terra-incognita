//! The computer's player: negamax with alpha-beta pruning, deepened one ply at a time (iterative deepening,
//! the best move of the last depth searched first), its stack kept by hand so the search stops after a
//! number of positions and carries on in the next frame: no threads (the browser has none), no clock (a
//! frame's slice is counted in positions). Written here from the textbook algorithms (Knuth and Moore,
//! "An analysis of alpha-beta pruning", 1975; the Chess Programming Wiki's pages on negamax and iterative
//! deepening); no code from any other engine.
//!
//! The score is captured seeds: mine less theirs, with a small pull toward keeping seeds on my side (more
//! moves later, fewer for the opponent to capture), and a won or lost end far beyond any count.

use crate::game::{Board, Move, Moves, Rules, Status};

/// A won game's score, less the plies it takes (so a quicker win is better).
const WON: i32 = 10_000;

/// How strong the computer plays: how deep it looks, and how often the weakest picks a move at random.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strength {
    pub depth: u8,
    /// Positions it may look at for one move, all told.
    pub most: u32,
    /// In a hundred: the chance it plays any legal move instead.
    pub wander: u8,
}

/// The three strengths, weakest first.
pub const STRENGTHS: [Strength; 3] = [
    Strength {
        depth: 2,
        most: 2_000,
        wander: 30,
    },
    Strength {
        depth: 5,
        most: 40_000,
        wander: 0,
    },
    Strength {
        depth: 12,
        most: 600_000,
        wander: 0,
    },
];

/// The score of a board for the side to move, looked at no further.
pub fn eval(b: &Board) -> i32 {
    let me = b.to_move as usize;
    let caught = b.stores[me] as i32 - b.stores[1 - me] as i32;
    let kept = b.on_side(me as u8) as i32 - b.on_side(1 - me as u8) as i32;
    caught * 16 + kept
}

/// One position on the search's stack: its moves, which is next, the window and the best so far.
#[derive(Clone, Copy)]
struct Node {
    board: Board,
    moves: Moves,
    next: usize,
    alpha: i32,
    beta: i32,
    best: i32,
    depth: u8,
}

/// A search for one move, done a slice at a time.
pub struct Search {
    root: Board,
    rules: Rules,
    strength: Strength,
    /// The root's moves, best first after each depth.
    order: Vec<Move>,
    /// The depth being searched, and the root move being searched at it.
    depth: u8,
    at: usize,
    /// This depth's scores of the root moves searched so far.
    scores: Vec<i32>,
    stack: Vec<Node>,
    /// The best move of the last finished depth.
    best: Option<Move>,
    pub nodes: u32,
    done: bool,
    seed: u64,
}

impl Search {
    pub fn new(root: Board, rules: Rules, strength: Strength, seed: u64) -> Search {
        let legal = root.legal(&rules);
        let order: Vec<Move> = legal.iter().copied().collect();
        let only = order.len() <= 1;
        Search {
            root,
            rules,
            strength,
            best: order.first().copied(),
            order,
            depth: 1,
            at: 0,
            scores: Vec::with_capacity(6),
            stack: Vec::with_capacity(32),
            nodes: 0,
            done: only,
            seed: seed | 1,
        }
    }

    pub fn done(&self) -> bool {
        self.done
    }

    /// The move chosen (once done; the best so far before).
    pub fn best(&mut self) -> Option<Move> {
        if self.done && self.strength.wander > 0 && self.order.len() > 1 {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            if (self.seed % 100) < self.strength.wander as u64 {
                let k = (self.seed >> 8) as usize % self.order.len();
                return Some(self.order[k]);
            }
        }
        self.best
    }

    /// Looks at up to `budget` positions more. True once the move is chosen.
    pub fn step(&mut self, budget: u32) -> bool {
        let mut left = budget;
        while !self.done && left > 0 {
            if self.nodes >= self.strength.most && self.depth > 1 {
                // out of positions mid-depth: the last whole depth's best stands
                self.stack.clear();
                self.done = true;
                break;
            }
            if self.stack.is_empty() {
                if self.at == self.order.len() {
                    self.finish_depth();
                    continue;
                }
                // the next root move: its child, searched with the window the root has so far
                let alpha = self.scores.iter().copied().max().unwrap_or(-WON * 2);
                let child = self.root.play(self.order[self.at], &self.rules);
                match self.leaf(&child, self.depth - 1) {
                    Some(v) => {
                        self.scores.push(-v);
                        self.at += 1;
                    }
                    None => self.push(child, self.depth - 1, -WON * 2, -alpha),
                }
                left -= 1;
                continue;
            }
            left -= 1;
            self.advance();
        }
        self.done
    }

    /// A score for `b` without searching it, if it is an end or the depth is spent.
    fn leaf(&mut self, b: &Board, depth: u8) -> Option<i32> {
        self.nodes += 1;
        match b.status(&self.rules) {
            Status::Over { seeds, .. } => {
                let me = b.to_move as usize;
                let d = seeds[me] as i32 - seeds[1 - me] as i32;
                let ply = (self.depth - depth) as i32;
                Some(match d.signum() {
                    1 => WON - ply,
                    -1 => -WON + ply,
                    _ => 0,
                })
            }
            Status::Playing if depth == 0 => Some(eval(b)),
            Status::Playing => None,
        }
    }

    fn push(&mut self, board: Board, depth: u8, alpha: i32, beta: i32) {
        let mut moves = board.legal(&self.rules);
        order_captures_first(&board, &self.rules, &mut moves);
        self.stack.push(Node {
            board,
            moves,
            next: 0,
            alpha,
            beta,
            best: -WON * 2,
            depth,
        });
    }

    /// One step of the position on top of the stack: its next child scored or pushed, or itself finished.
    fn advance(&mut self) {
        let top = self.stack.len() - 1;
        let n = self.stack[top];
        if n.next >= n.moves.len() || n.alpha >= n.beta {
            self.stack.pop();
            self.give(-n.best);
            return;
        }
        let m = n.moves.get(n.next).unwrap_or_default();
        self.stack[top].next += 1;
        let child = n.board.play(m, &self.rules);
        match self.leaf(&child, n.depth - 1) {
            Some(v) => self.take(top, -v),
            None => self.push(child, n.depth - 1, -n.beta, -n.alpha),
        }
    }

    /// A child's score (for its parent) handed up: to the node below, or to the root.
    fn give(&mut self, v: i32) {
        match self.stack.len() {
            0 => {
                self.scores.push(v);
                self.at += 1;
            }
            k => self.take(k - 1, v),
        }
    }

    fn take(&mut self, i: usize, v: i32) {
        let n = &mut self.stack[i];
        n.best = n.best.max(v);
        n.alpha = n.alpha.max(v);
    }

    /// Every root move searched at this depth: the best of them is the move, they are searched best first at
    /// the next, and the search ends at its depth or its positions.
    fn finish_depth(&mut self) {
        let mut pairs: Vec<(i32, Move)> = self
            .scores
            .iter()
            .copied()
            .zip(self.order.iter().copied())
            .collect();
        // (stable: of equal scores, the one searched first stays first)
        pairs.sort_by_key(|p| std::cmp::Reverse(p.0));
        self.order = pairs.iter().map(|p| p.1).collect();
        self.best = self.order.first().copied();
        let solved = pairs.first().is_some_and(|p| p.0.abs() > WON / 2);
        self.scores.clear();
        self.at = 0;
        if self.depth >= self.strength.depth || self.nodes >= self.strength.most || solved {
            self.done = true;
        } else {
            self.depth += 1;
        }
    }
}

/// Moves that capture first, then the rest as they were.
fn order_captures_first(b: &Board, rules: &Rules, moves: &mut Moves) {
    let mut first = Moves::default();
    let mut rest = Moves::default();
    let me = b.to_move as usize;
    for &m in moves.iter() {
        if b.play(m, rules).stores[me] > b.stores[me] {
            first.push(m);
        } else {
            rest.push(m);
        }
    }
    for &m in rest.iter() {
        first.push(m);
    }
    *moves = first;
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
