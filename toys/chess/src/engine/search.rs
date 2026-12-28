//! The search: negamax alpha-beta (the CPW's "Alpha-Beta"), deepened one ply at a time (iterative
//! deepening), ending each line in a quiescence search of captures only, with a stand-pat score (the CPW's
//! "Quiescence Search"); moves tried in order of the table's best move, then captures by most valuable
//! victim and least valuable attacker (MVV-LVA), then two killer moves a ply and the history heuristic;
//! a check extended by a ply; a null move (the CPW's "Null Move Pruning": let the other side move twice,
//! and if a shallow search still can't bring the score under beta, cut off). Draws by repetition and the fifty-move rule are seen inside the tree.
//!
//! It is written without recursion, as a stack of frames, so it can stop after any number of nodes and
//! carry on next frame from exactly where it was: a phone's frame (and the web's, which has no threads)
//! gives it two or three milliseconds, never more.

use super::eval::{eval, VALUE};
use super::tt::{Tt, EXACT, LOWER, UPPER};
use crate::game::board::*;

pub const INF: i32 = 32_000;
pub const MATE: i32 = 31_000;
pub const MAX_PLY: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Enter,
    Next,
    Wait,
}

/// One node of the tree being searched.
#[derive(Clone, Copy, Debug)]
struct Frame {
    depth: i32,
    ply: usize,
    alpha: i32,
    beta: i32,
    alpha0: i32,
    best: i32,
    best_move: Move,
    tt_move: Move,
    /// its moves in the shared buffer: start..end, the next to try
    start: usize,
    end: usize,
    next: usize,
    stage: Stage,
    quiesce: bool,
    in_check: bool,
    legal: u32,
    /// the move being searched below (Move::NONE: the null move)
    current: Move,
    undo: Undo,
}

/// How much shallower the null move's search is.
const NULL_R: i32 = 2;

impl Frame {
    fn new(depth: i32, ply: usize, alpha: i32, beta: i32, quiesce: bool, at: usize) -> Frame {
        Frame {
            depth,
            ply,
            alpha,
            beta,
            alpha0: alpha,
            best: -INF,
            best_move: Move::NONE,
            tt_move: Move::NONE,
            start: at,
            end: at,
            next: at,
            stage: Stage::Enter,
            quiesce,
            in_check: false,
            legal: 0,
            current: Move::NONE,
            undo: Undo::default(),
        }
    }
}

/// How hard to think.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// The deepest iteration (plies).
    pub depth: i32,
    /// The most nodes in all.
    pub nodes: u64,
    /// The root's chosen randomness: each root move's score moved by up to this (centipawns).
    pub noise: i32,
}

pub struct Search {
    pub board: Board,
    stack: Vec<Frame>,
    moves: Vec<Move>,
    scores: Vec<i32>,
    tt: Tt,
    killers: [[Move; 2]; MAX_PLY],
    history: Vec<i32>,
    /// the hashes of the game's positions since its last capture or pawn move, then the line searched
    path: Vec<u64>,
    pub nodes: u64,
    limits: Limits,
    seed: u64,
    depth: i32,
    /// the best move of the deepest iteration finished, its score and that depth
    pub best: Move,
    pub score: i32,
    pub completed: i32,
    done: bool,
}

/// Mate scores count from the root; the table keeps them from the node.
fn to_tt(s: i32, ply: usize) -> i32 {
    if s > MATE - 200 {
        s + ply as i32
    } else if s < -MATE + 200 {
        s - ply as i32
    } else {
        s
    }
}

fn from_tt(s: i32, ply: usize) -> i32 {
    if s > MATE - 200 {
        s - ply as i32
    } else if s < -MATE + 200 {
        s + ply as i32
    } else {
        s
    }
}

impl Default for Search {
    fn default() -> Search {
        Search::new()
    }
}

impl Search {
    pub fn new() -> Search {
        Search {
            board: Board::start(),
            stack: Vec::with_capacity(MAX_PLY + 2),
            moves: Vec::with_capacity(MAX_PLY * 64),
            scores: Vec::with_capacity(MAX_PLY * 64),
            tt: Tt::new(16),
            killers: [[Move::NONE; 2]; MAX_PLY],
            history: vec![0; 64 * 64],
            path: Vec::with_capacity(256),
            nodes: 0,
            limits: Limits {
                depth: 1,
                nodes: 1,
                noise: 0,
            },
            seed: 0,
            depth: 0,
            best: Move::NONE,
            score: 0,
            completed: 0,
            done: true,
        }
    }

    /// Starts thinking about `board`, whose game came through the positions `history` (their hashes,
    /// since the last capture or pawn move, the board's own last).
    pub fn start(&mut self, board: &Board, history: &[u64], limits: Limits, seed: u64) {
        self.board = board.clone();
        self.path.clear();
        self.path
            .extend_from_slice(&history[history.len().saturating_sub(120)..]);
        if self.path.last() != Some(&board.hash) {
            self.path.push(board.hash);
        }
        self.limits = limits;
        self.seed = seed;
        self.nodes = 0;
        self.killers = [[Move::NONE; 2]; MAX_PLY];
        for h in &mut self.history {
            *h /= 4;
        }
        let legal = self.board.legal();
        self.best = legal.first().copied().unwrap_or(Move::NONE);
        self.score = 0;
        self.completed = 0;
        self.depth = 1;
        self.done = legal.len() <= 1;
        self.stack.clear();
        self.moves.clear();
        self.scores.clear();
        if !self.done {
            self.stack
                .push(Frame::new(1, 0, -INF, INF, false, self.moves.len()));
        }
    }

    pub fn done(&self) -> bool {
        self.done
    }

    /// Thinks for up to `budget` more nodes; true once it has finished.
    pub fn step(&mut self, budget: u64) -> bool {
        let until = self.nodes + budget;
        while !self.done && self.nodes < until {
            if self.nodes >= self.limits.nodes {
                self.done = true;
                break;
            }
            let Some(top) = self.stack.last().map(|f| f.stage) else {
                self.done = true;
                break;
            };
            match top {
                Stage::Enter => self.enter(),
                Stage::Next => self.next(),
                Stage::Wait => {
                    // (a frame waits only while its child is above it)
                    self.done = true;
                }
            }
        }
        if self.done {
            self.stack.clear();
            self.moves.clear();
        }
        self.done
    }

    fn top(&mut self) -> &mut Frame {
        let n = self.stack.len() - 1;
        &mut self.stack[n]
    }

    /// Whether the line searched has come to a draw: fifty moves, a repetition, or no material to mate.
    fn drawn(&self) -> bool {
        if self.board.halfmove >= 100 || crate::game::dead(&self.board) {
            return true;
        }
        let n = self.path.len();
        let back = (self.board.halfmove as usize).min(n.saturating_sub(1));
        // the same side to move: every second position back
        (2..=back)
            .step_by(2)
            .any(|k| self.path[n - 1 - k] == self.board.hash)
    }

    fn enter(&mut self) {
        self.nodes += 1;
        let ply = self.top().ply;
        if ply > 0 && self.drawn() {
            return self.leave(0);
        }
        if ply >= MAX_PLY - 1 {
            let e = eval(&self.board);
            return self.leave(e);
        }
        let in_check = self.board.in_check(self.board.side);
        let f = self.top();
        f.in_check = in_check;
        if !f.quiesce && in_check {
            f.depth += 1;
        }
        if !f.quiesce && f.depth <= 0 {
            f.quiesce = true;
        }
        if let Some(s) = self.probe() {
            return self.leave(s);
        }
        if self.top().quiesce && !in_check {
            // standing pat: the side to move need not capture at all
            let stand = eval(&self.board);
            let f = self.top();
            if stand >= f.beta {
                return self.leave(stand);
            }
            f.alpha = f.alpha.max(stand);
            f.best = stand;
        }
        self.generate();
        self.try_null();
    }

    /// The table's word on the top frame: its best move for the ordering, and its score when that is
    /// already enough.
    fn probe(&mut self) -> Option<i32> {
        let probe = self.tt.probe(self.board.hash);
        let f = self.top();
        let e = probe.filter(|_| !f.quiesce)?;
        f.tt_move = e.mv;
        if f.ply == 0 || (e.depth as i32) < f.depth {
            return None;
        }
        let s = from_tt(e.score, f.ply);
        let hit = match e.bound {
            EXACT => true,
            LOWER => s >= f.beta,
            _ => s <= f.alpha,
        };
        hit.then_some(s)
    }

    /// The top frame's moves, into the buffer with their order.
    fn generate(&mut self) {
        let f = *self.top();
        let noisy = f.quiesce && !f.in_check;
        let start = self.moves.len();
        self.board.pseudo_into(&mut self.moves, noisy);
        let end = self.moves.len();
        self.scores.truncate(start);
        for i in start..end {
            let s = self.order(self.moves[i], f.tt_move, f.ply);
            self.scores.push(s);
        }
        let f = self.top();
        f.start = start;
        f.end = end;
        f.next = start;
        f.stage = Stage::Next;
    }

    /// The null move, where it is safe: a shallower search with the other side to move twice.
    fn try_null(&mut self) {
        let f = *self.top();
        let ok = !f.quiesce
            && !f.in_check
            && f.ply > 0
            && f.depth >= 3
            && f.beta < MATE - 200
            && self.board.halfmove > 0
            && !self.after_null()
            && self.pieces_besides_pawns();
        if !ok {
            return;
        }
        let u = self.board.make_null();
        self.path.push(self.board.hash);
        let fr = self.top();
        fr.current = Move::NONE;
        fr.undo = u;
        fr.stage = Stage::Wait;
        let child = Frame::new(
            f.depth - 1 - NULL_R,
            f.ply + 1,
            -f.beta,
            -f.beta + 1,
            false,
            f.end,
        );
        self.stack.push(child);
    }

    /// Whether the top frame was reached by a null move (two in a row would only pass back).
    fn after_null(&self) -> bool {
        let n = self.stack.len();
        n >= 2 && self.stack[n - 2].current.is_none()
    }

    /// Whether the side to move has a piece besides pawns and the king (a null move is unsafe without:
    /// zugzwang).
    fn pieces_besides_pawns(&self) -> bool {
        let us = self.board.side;
        self.board
            .pieces()
            .any(|(_, p)| colour(p) == us && !matches!(kind(p), PAWN | KING))
    }

    /// A move's place in the order: the table's move, captures (MVV-LVA), a queen's promotion, the killers,
    /// then the history of quiet moves that cut off before.
    fn order(&self, m: Move, tt_move: Move, ply: usize) -> i32 {
        if m == tt_move {
            return 1 << 24;
        }
        if m.is_capture() {
            let victim = if m.flag & EN_PASSANT != 0 {
                PAWN
            } else {
                kind(self.board.sq[m.to as usize])
            };
            let attacker = kind(self.board.sq[m.from as usize]);
            return (1 << 20) + VALUE[victim as usize] * 8 - attacker as i32 + m.promo as i32 * 100;
        }
        if m.promo == QUEEN {
            return 1 << 20;
        }
        if m.promo != 0 {
            return -(1 << 10);
        }
        if self.killers[ply][0] == m {
            return (1 << 18) + 1;
        }
        if self.killers[ply][1] == m {
            return 1 << 18;
        }
        self.history[idx64(m.from) * 64 + idx64(m.to)].min((1 << 18) - 1)
    }

    fn next(&mut self) {
        let us = self.board.side;
        loop {
            let f = *self.top();
            if f.next >= f.end {
                return self.no_more(f);
            }
            // the best of those left to the front
            let mut pick = f.next;
            for i in f.next + 1..f.end {
                if self.scores[i] > self.scores[pick] {
                    pick = i;
                }
            }
            self.moves.swap(f.next, pick);
            self.scores.swap(f.next, pick);
            let m = self.moves[f.next];
            self.top().next += 1;
            let u = self.board.make(m);
            if self.board.in_check(us) {
                self.board.unmake(m, &u);
                continue;
            }
            self.path.push(self.board.hash);
            let at = self.moves.len();
            let fr = self.top();
            fr.legal += 1;
            fr.current = m;
            fr.undo = u;
            fr.stage = Stage::Wait;
            // at the root, a move's randomness shifts its window, so a bound comes back as a bound
            let nz = if f.ply == 0 { self.noise(m) } else { 0 };
            let (a, b) = (f.alpha.saturating_sub(nz), f.beta.saturating_sub(nz));
            let child = Frame::new(f.depth - 1, f.ply + 1, -b, -a, f.quiesce, at);
            self.stack.push(child);
            return;
        }
    }

    fn no_more(&mut self, f: Frame) {
        if f.legal == 0 && (!f.quiesce || f.in_check) {
            self.top().best = if f.in_check { -MATE + f.ply as i32 } else { 0 };
        }
        self.finish();
    }

    /// The top frame is searched: into the table, and back to its parent.
    fn finish(&mut self) {
        let f = *self.top();
        if !f.quiesce && !f.best_move.is_none() {
            let bound = if f.best <= f.alpha0 {
                UPPER
            } else if f.best >= f.beta {
                LOWER
            } else {
                EXACT
            };
            self.tt.store(
                self.board.hash,
                f.depth,
                to_tt(f.best, f.ply),
                bound,
                f.best_move,
            );
        }
        self.leave(f.best);
    }

    /// The root's chosen randomness for a move.
    fn noise(&self, m: Move) -> i32 {
        if self.limits.noise <= 0 {
            return 0;
        }
        let mut h =
            self.seed ^ ((m.from as u64) << 8 | m.to as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 32;
        let span = 2 * self.limits.noise as u64 + 1;
        (h % span) as i32 - self.limits.noise
    }

    /// The top frame's value is `v`: pop it and give it to its parent.
    fn leave(&mut self, v: i32) {
        let Some(f) = self.stack.pop() else {
            return;
        };
        self.moves.truncate(f.start);
        self.scores.truncate(f.start);
        if self.stack.is_empty() {
            return self.root_done(f, v);
        }
        let p = self.top();
        let (m, u) = (p.current, p.undo);
        self.path.pop();
        if m.is_none() {
            // the null move came back: still at or over beta after passing, this node cuts off
            self.board.unmake_null(&u);
            let p = self.top();
            p.stage = Stage::Next;
            if -v >= p.beta {
                return self.leave(-v);
            }
            return;
        }
        self.board.unmake(m, &u);
        let mut score = -v;
        if self.top().ply == 0 {
            score += self.noise(m);
        }
        let p = self.top();
        p.stage = Stage::Next;
        if score > p.best {
            p.best = score;
            p.best_move = m;
            if score > p.alpha {
                p.alpha = score;
                if score >= p.beta {
                    let (ply, depth) = (p.ply, p.depth);
                    if !m.is_capture() && m.promo == 0 {
                        let k = &mut self.killers[ply];
                        if k[0] != m {
                            k[1] = k[0];
                            k[0] = m;
                        }
                        let h = &mut self.history[idx64(m.from) * 64 + idx64(m.to)];
                        *h = (*h + depth * depth).min(1 << 17);
                    }
                    self.finish();
                }
            }
        }
    }

    /// An iteration is done: keep its move, and go one ply deeper if there is time.
    fn root_done(&mut self, f: Frame, v: i32) {
        if !f.best_move.is_none() {
            self.best = f.best_move;
            self.score = v;
            self.completed = self.depth;
        }
        let mate_found = v.abs() > MATE - 200;
        if self.depth >= self.limits.depth || mate_found || self.nodes >= self.limits.nodes {
            self.done = true;
            return;
        }
        self.depth += 1;
        let at = self.moves.len();
        self.stack
            .push(Frame::new(self.depth, 0, -INF, INF, false, at));
    }
}
