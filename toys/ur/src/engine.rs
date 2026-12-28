//! The toy's opponent: expectiminimax over the dice (Michie 1966; the Chess Programming Wiki's
//! "Expectimax"), written for this toy. Each throw is a chance node, its five scores weighed by their
//! chances in sixteen (1, 4, 6, 4, 1); each move a max node for the side thinking and a min node for the
//! other; a rosette's second throw is the same side's chance node again. The leaves are `eval.rs`.
//!
//! It thinks in slices: the search is a stack of frames held between calls (`Think::step`), a few
//! thousand positions a call, so the toy can give it a couple of milliseconds a frame and never stall
//! a frame, with no thread (a browser has none). Strength is how many throws it looks ahead, and, at the
//! weakest, some chosen noise on what it thinks each move is worth.

use crate::eval::{chance, eval, WIN};
use crate::game::{Move, Moves, Pos, Rules};

/// Positions looked at in one frame's slice (about 1 ms here, under 3 on a phone; `examples/think.rs` measures it).
pub const SLICE: u64 = 10_000;

/// How strong: how far it looks and how much it blurs what it sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strength {
    /// Looks at where each move lands, through a haze.
    Novice,
    /// Looks one throw ahead: what the other side could do next.
    Player,
    /// Looks four throws ahead.
    Scribe,
}

impl Strength {
    pub const ALL: [Strength; 3] = [Strength::Novice, Strength::Player, Strength::Scribe];

    /// Throws looked ahead after the move.
    pub fn depth(self) -> u8 {
        match self {
            Strength::Novice => 0,
            Strength::Player => 1,
            Strength::Scribe => 4,
        }
    }

    /// The noise on each move's worth (in squares of progress).
    pub fn haze(self) -> f32 {
        match self {
            Strength::Novice => 9.0,
            Strength::Player => 1.5,
            Strength::Scribe => 0.0,
        }
    }

    pub fn index(self) -> usize {
        Strength::ALL.iter().position(|&s| s == self).unwrap_or(0)
    }

    pub fn from_index(i: usize) -> Strength {
        Strength::ALL[i.min(2)]
    }
}

/// One frame of the search.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// A throw to come: the scores tried so far, their weighed worth.
    Chance {
        pos: Pos,
        depth: u8,
        roll: u8,
        acc: f32,
    },
    /// A throw came: its moves, the one being tried, the best (or worst) so far.
    Decide {
        pos: Pos,
        depth: u8,
        moves: Moves,
        i: u8,
        best: f32,
        max: bool,
    },
}

/// A search for the best move of one throw, done a slice at a time.
#[derive(Clone, Debug)]
pub struct Think {
    rules: Rules,
    root: Pos,
    throw: u8,
    moves: Moves,
    depth: u8,
    haze: f32,
    seed: u64,
    /// The worth of each root move searched so far.
    values: [f32; 8],
    /// The root move being searched.
    at: usize,
    stack: Vec<Frame>,
    /// Positions looked at.
    pub nodes: u64,
    chosen: Option<Move>,
}

/// The side whose throw it is after a throw that moves nothing.
fn passed(mut p: Pos) -> Pos {
    p.turn = 1 - p.turn;
    p
}

impl Think {
    /// Starts thinking about the move for `throw` in `pos` (the side to throw is the one thinking). A throw
    /// with no moves, or one, is decided at once.
    pub fn new(pos: Pos, rules: Rules, throw: u8, strength: Strength, seed: u64) -> Think {
        let moves = pos.moves(&rules, throw);
        let mut t = Think {
            rules,
            root: pos,
            throw,
            moves,
            depth: strength.depth(),
            haze: strength.haze(),
            seed: seed | 1,
            values: [0.0; 8],
            at: 0,
            stack: Vec::with_capacity(16),
            nodes: 0,
            chosen: None,
        };
        match moves.len() {
            0 => {
                t.chosen = Some(Move { throw, from: None });
            }
            1 => {
                t.chosen = Some(Move {
                    throw,
                    from: Some(moves.as_slice()[0]),
                });
            }
            _ => {}
        }
        t
    }

    /// The move, once thought out.
    pub fn chosen(&self) -> Option<Move> {
        self.chosen
    }

    /// Thinks on for about `budget` positions; true once the move is chosen.
    pub fn step(&mut self, budget: u64) -> bool {
        let end = self.nodes + budget.max(1);
        while self.chosen.is_none() && self.nodes < end {
            if self.stack.is_empty() {
                self.open_root_move();
                continue;
            }
            self.advance();
        }
        self.chosen.is_some()
    }

    /// Thinks it all out at once (for tests and the headless measure).
    pub fn finish(&mut self) -> Move {
        while !self.step(1 << 20) {}
        self.chosen.unwrap_or(Move {
            throw: self.throw,
            from: None,
        })
    }

    /// Takes the next root move: plays it and starts searching what follows.
    fn open_root_move(&mut self) {
        if self.at >= self.moves.len() {
            self.choose();
            return;
        }
        let mut child = self.root;
        child.play(
            &self.rules,
            Move {
                throw: self.throw,
                from: Some(self.moves.as_slice()[self.at]),
            },
        );
        self.nodes += 1;
        if self.depth == 0 || child.winner().is_some() {
            let v = self.leaf(&child);
            self.give(v);
        } else {
            self.stack.push(Frame::Chance {
                pos: child,
                depth: self.depth,
                roll: 0,
                acc: 0.0,
            });
        }
    }

    fn me(&self) -> usize {
        self.root.turn as usize
    }

    fn leaf(&self, p: &Pos) -> f32 {
        eval(p, &self.rules, self.me())
    }

    /// One step of the search: the top frame tries its next branch, or is done and hands its worth down.
    fn advance(&mut self) {
        let Some(top) = self.stack.last_mut() else {
            return;
        };
        match *top {
            Frame::Chance {
                pos, depth, roll, ..
            } => {
                if roll > 4 {
                    let Some(Frame::Chance { acc, .. }) = self.stack.pop() else {
                        return;
                    };
                    self.give(acc);
                    return;
                }
                let moves = pos.moves(&self.rules, roll);
                self.nodes += 1;
                if moves.is_empty() {
                    let next = passed(pos);
                    self.child(next, depth - 1);
                } else {
                    let max = pos.turn as usize == self.me();
                    self.stack.push(Frame::Decide {
                        pos,
                        depth,
                        moves,
                        i: 0,
                        best: if max {
                            f32::NEG_INFINITY
                        } else {
                            f32::INFINITY
                        },
                        max,
                    });
                }
            }
            Frame::Decide {
                pos,
                depth,
                moves,
                i,
                ..
            } => {
                if i as usize >= moves.len() {
                    let Some(Frame::Decide { best, .. }) = self.stack.pop() else {
                        return;
                    };
                    self.give(best);
                    return;
                }
                let mut next = pos;
                let roll = self.roll_of_top_chance();
                next.play(
                    &self.rules,
                    Move {
                        throw: roll,
                        from: Some(moves.as_slice()[i as usize]),
                    },
                );
                self.nodes += 1;
                self.child(next, depth - 1);
            }
        }
    }

    /// The throw a Decide frame is deciding: its parent chance frame's roll.
    fn roll_of_top_chance(&self) -> u8 {
        let n = self.stack.len();
        match n.checked_sub(2).and_then(|i| self.stack.get(i)) {
            Some(Frame::Chance { roll, .. }) => *roll,
            _ => 0,
        }
    }

    /// A position reached at `depth` throws still to look: a leaf at once, or a new chance frame.
    fn child(&mut self, p: Pos, depth: u8) {
        if depth == 0 || p.winner().is_some() {
            let v = self.leaf(&p);
            self.give(v);
        } else {
            self.stack.push(Frame::Chance {
                pos: p,
                depth,
                roll: 0,
                acc: 0.0,
            });
        }
    }

    /// A worth handed down to the frame below (or to the root move, when the stack is empty).
    fn give(&mut self, v: f32) {
        match self.stack.last_mut() {
            None => {
                if self.at < self.values.len() {
                    self.values[self.at] = v;
                }
                self.at += 1;
            }
            Some(Frame::Chance { roll, acc, .. }) => {
                *acc += chance(*roll) * v;
                *roll += 1;
            }
            Some(Frame::Decide { i, best, max, .. }) => {
                *best = if *max { best.max(v) } else { best.min(v) };
                *i += 1;
            }
        }
    }

    /// Every root move searched: the best, blurred by the haze.
    fn choose(&mut self) {
        let mut best = (f32::NEG_INFINITY, 0usize);
        for k in 0..self.moves.len() {
            let mut v = self.values[k];
            // a sure win is never hazed away
            if self.haze > 0.0 && v < WIN * 0.5 {
                v += self.haze * (self.rand() * 2.0 - 1.0);
            }
            if v > best.0 {
                best = (v, k);
            }
        }
        self.chosen = Some(Move {
            throw: self.throw,
            from: Some(self.moves.as_slice()[best.1]),
        });
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 40) as f32 / (1u64 << 24) as f32
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
