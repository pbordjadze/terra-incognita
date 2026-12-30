//! The search with its stack kept as data, so it can stop after any node and go on in the next frame.
//! Each [`Frame`] is one node of a negamax alpha-beta search: entered (the table probed, the stand-pat
//! taken at a quiescence leaf, the moves made and ordered), then its moves tried one at a time, each child
//! pushed above it and its score handed back down when the child is done.

use super::eval::evaluate;
use super::order::{Order, MAX_PLY};
use crate::game::movegen::{captures, in_check, left_safe, pseudo};
use crate::game::{Laws, Move, Position, Undo};

pub const MATE: i32 = 30_000;
const INF: i32 = 32_000;
/// A repetition the other side forced by checking every move: it loses by the laws, so worth this much.
const REPEAT: i32 = 5_000;
const TT_BITS: u32 = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    mv: Move,
    score: i32,
    depth: i32,
    bound: Bound,
}

const EMPTY: Entry = Entry {
    key: 0,
    mv: Move::NULL,
    score: 0,
    depth: -99,
    bound: Bound::Upper,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Enter,
    Moves,
}

#[derive(Clone, Copy)]
struct Frame {
    stage: Stage,
    depth: i32,
    ply: usize,
    alpha: i32,
    alpha0: i32,
    beta: i32,
    best: i32,
    best_move: Move,
    tt_move: Move,
    start: usize,
    end: usize,
    next: usize,
    legal: u32,
    /// a quiescence node: captures only, the stand-pat its floor
    quiet: bool,
    in_check: bool,
    made: Move,
    undo: Undo,
}

impl Frame {
    fn new(depth: i32, ply: usize, alpha: i32, beta: i32, in_check: bool) -> Frame {
        Frame {
            stage: Stage::Enter,
            depth,
            ply,
            alpha,
            alpha0: alpha,
            beta,
            best: -INF,
            best_move: Move::NULL,
            tt_move: Move::NULL,
            start: 0,
            end: 0,
            next: 0,
            legal: 0,
            quiet: false,
            in_check,
            made: Move::NULL,
            undo: Undo {
                captured: Default::default(),
            },
        }
    }
}

pub struct Search {
    pos: Position,
    /// the hashes of the game's positions and then the search's path, each with whether the move to it
    /// gave check
    path: Vec<(u64, bool)>,
    moves: Vec<Move>,
    keys: Vec<i32>,
    stack: Vec<Frame>,
    tt: Vec<Entry>,
    /// the laws the table's entries were searched under (its hashes leave them out)
    tt_laws: Laws,
    order: Order,
    /// a score handed down from a child just finished
    ret: Option<i32>,
    depth_done: i32,
    max_depth: i32,
    cap: u64,
    noise: i32,
    seed: u64,
    pub nodes: u64,
    best: Option<Move>,
    best_score: i32,
    done: bool,
}

impl Default for Search {
    fn default() -> Search {
        Search::new()
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Search {
    pub fn new() -> Search {
        Search {
            pos: Position::start(),
            path: Vec::with_capacity(1024),
            moves: Vec::with_capacity(MAX_PLY * 160),
            keys: Vec::with_capacity(MAX_PLY * 160),
            stack: Vec::with_capacity(MAX_PLY + 2),
            tt: vec![EMPTY; 1 << TT_BITS],
            tt_laws: Laws::default(),
            order: Order::new(),
            ret: None,
            depth_done: 0,
            max_depth: 1,
            cap: 1,
            noise: 0,
            seed: 1,
            nodes: 0,
            best: None,
            best_score: 0,
            done: true,
        }
    }

    /// A new search of `pos`, `history` the game's positions up to it (hash, check) for the repetitions.
    pub fn begin(
        &mut self,
        pos: &Position,
        history: &[(u64, bool)],
        (max_depth, cap, noise): (i32, u64, i32),
        seed: u64,
    ) {
        self.pos = pos.clone();
        if pos.laws != self.tt_laws {
            // a law switched: what the table knows was judged under the others
            self.tt.fill(EMPTY);
            self.tt_laws = pos.laws;
        }
        self.path.clear();
        // (the last 120 plies are all a repetition could reach back to)
        let from = history.len().saturating_sub(120);
        self.path.extend_from_slice(&history[from..]);
        if self.path.last().map(|p| p.0) != Some(pos.hash) {
            self.path.push((pos.hash, false));
        }
        self.moves.clear();
        self.keys.clear();
        self.stack.clear();
        self.order.clear();
        self.ret = None;
        self.depth_done = 0;
        self.max_depth = max_depth.clamp(1, MAX_PLY as i32 / 2);
        self.cap = cap;
        self.noise = noise.max(0);
        self.seed = seed;
        self.nodes = 0;
        self.best = None;
        self.best_score = 0;
        self.done = false;
    }

    pub fn best(&self) -> Option<Move> {
        self.best
    }

    pub fn depth_done(&self) -> i32 {
        self.depth_done
    }

    /// The position searched (as it was given, once the search is over or between slices' nodes).
    pub fn position(&self) -> &Position {
        &self.pos
    }

    pub fn score(&self) -> i32 {
        self.best_score
    }

    /// Searches `budget` more nodes; true once the search is over.
    pub fn run(&mut self, budget: u64) -> bool {
        let stop = self.nodes.saturating_add(budget.max(1));
        while !self.done {
            if self.nodes >= stop {
                return false;
            }
            if self.stack.is_empty() {
                self.next_iteration();
                continue;
            }
            self.step();
        }
        true
    }

    fn next_iteration(&mut self) {
        let over = self.depth_done >= self.max_depth
            || (self.depth_done > 0 && self.nodes >= self.cap)
            || self.best_score.abs() > MATE - 100;
        if over {
            self.done = true;
            return;
        }
        let chk = in_check(&self.pos, self.pos.side);
        self.stack
            .push(Frame::new(self.depth_done + 1, 0, -INF, INF, chk));
    }

    fn step(&mut self) {
        // past the cap the iteration is abandoned: the last whole one stands
        if self.nodes >= self.cap.saturating_mul(2) && self.depth_done > 0 {
            self.abandon();
            return;
        }
        if let Some(s) = self.ret.take() {
            self.child_returned(s);
            return;
        }
        match self.stack.last().map(|f| f.stage) {
            Some(Stage::Enter) => self.enter(),
            Some(Stage::Moves) => self.next_move(),
            None => {}
        }
    }

    /// Unwinds the whole stack, every move taken back.
    fn abandon(&mut self) {
        // a child just finished has left its parent's move on the board
        if self.ret.take().is_some() {
            if let Some(top) = self.stack.last() {
                self.pos.unmake(top.made, top.undo);
                self.path.pop();
            }
        }
        while self.stack.pop().is_some() {
            if let Some(below) = self.stack.last() {
                self.pos.unmake(below.made, below.undo);
                self.path.pop();
            }
        }
        self.moves.clear();
        self.keys.clear();
        self.done = true;
    }

    /// The repetition's worth to the side to move, if the position now stood before on the path.
    fn repeated(&self) -> Option<i32> {
        let cur = self.path.len() - 1;
        let hash = self.path[cur].0;
        let mut j = cur;
        while j >= 2 && cur - j < 100 {
            j -= 2;
            if self.path[j].0 != hash {
                continue;
            }
            let all = |parity: usize| {
                (j + 1..=cur)
                    .filter(|k| (cur - k) % 2 == parity)
                    .all(|k| self.path[k].1)
            };
            // the side that just moved made the plies of parity 0
            return Some(match (all(0), all(1)) {
                (true, false) => REPEAT,
                (false, true) => -REPEAT,
                _ => 0,
            });
        }
        None
    }

    fn probe(&self) -> Entry {
        let e = self.tt[(self.pos.hash & ((1 << TT_BITS) - 1)) as usize];
        if e.key == self.pos.hash {
            e
        } else {
            EMPTY
        }
    }

    fn store(&mut self, depth: i32, ply: usize, score: i32, bound: Bound, mv: Move) {
        let i = (self.pos.hash & ((1 << TT_BITS) - 1)) as usize;
        if self.tt[i].key == self.pos.hash && self.tt[i].depth > depth {
            return;
        }
        let s = if score > MATE - 200 {
            score + ply as i32
        } else if score < 200 - MATE {
            score - ply as i32
        } else {
            score
        };
        self.tt[i] = Entry {
            key: self.pos.hash,
            mv,
            score: s,
            depth,
            bound,
        };
    }

    /// A table score at this ply, if it settles the node.
    fn table_cut(&self, f: &Frame, e: &Entry) -> Option<i32> {
        if f.ply == 0 || e.depth < f.depth {
            return None;
        }
        let ply = f.ply as i32;
        let s = if e.score > MATE - 200 {
            e.score - ply
        } else if e.score < 200 - MATE {
            e.score + ply
        } else {
            e.score
        };
        match e.bound {
            Bound::Exact => Some(s),
            Bound::Lower if s >= f.beta => Some(s),
            Bound::Upper if s <= f.alpha => Some(s),
            _ => None,
        }
    }

    fn enter(&mut self) {
        self.nodes += 1;
        let mut f = *self.stack.last().expect("a node");
        if f.ply > 0 {
            if let Some(s) = self.repeated() {
                return self.finish(s);
            }
        }
        if f.ply >= MAX_PLY - 1 {
            return self.finish(evaluate(&self.pos));
        }
        if f.in_check && f.depth >= 1 && (f.ply as i32) < 2 * self.max_depth + 4 {
            f.depth += 1;
        }
        f.quiet = f.depth <= 0 && !f.in_check;
        let e = self.probe();
        if !f.quiet {
            if let Some(s) = self.table_cut(&f, &e) {
                return self.finish(s);
            }
        }
        f.tt_move = e.mv;
        f.start = self.moves.len();
        if f.quiet {
            let stand = evaluate(&self.pos);
            if stand >= f.beta {
                return self.finish(stand);
            }
            f.best = stand;
            f.alpha = f.alpha.max(stand);
            captures(&self.pos, &mut self.moves);
        } else {
            pseudo(&self.pos, &mut self.moves);
        }
        f.end = self.moves.len();
        f.next = f.start;
        for k in f.start..f.end {
            let s = self.order.score(&self.pos, self.moves[k], f.tt_move, f.ply);
            self.keys.push(s);
        }
        f.stage = Stage::Moves;
        *self.stack.last_mut().expect("a node") = f;
    }

    fn next_move(&mut self) {
        let top = self.stack.len() - 1;
        let f = self.stack[top];
        if f.next >= f.end {
            return self.finish_node();
        }
        // the best left goes next
        let mut pick = f.next;
        for k in f.next + 1..f.end {
            if self.keys[k] > self.keys[pick] {
                pick = k;
            }
        }
        self.moves.swap(f.next, pick);
        self.keys.swap(f.next, pick);
        let m = self.moves[f.next];
        self.stack[top].next += 1;
        let undo = self.pos.make(m);
        if !left_safe(&self.pos) {
            self.pos.unmake(m, undo);
            return;
        }
        let chk = in_check(&self.pos, self.pos.side);
        self.path.push((self.pos.hash, chk));
        let f = &mut self.stack[top];
        f.legal += 1;
        f.made = m;
        f.undo = undo;
        let mut child = Frame::new(f.depth - 1, f.ply + 1, -f.beta, -f.alpha, chk);
        child.start = self.moves.len();
        self.stack.push(child);
    }

    fn noise_of(&self, m: Move) -> i32 {
        if self.noise == 0 {
            return 0;
        }
        let r = mix(self.seed ^ ((m.from as u64) << 8 | m.to as u64));
        (r % (2 * self.noise as u64 + 1)) as i32 - self.noise
    }

    fn child_returned(&mut self, s: i32) {
        let top = self.stack.len() - 1;
        let f = self.stack[top];
        self.pos.unmake(f.made, f.undo);
        self.path.pop();
        let mut s = -s;
        if f.ply == 0 {
            s += self.noise_of(f.made);
        }
        let f = &mut self.stack[top];
        if s > f.best {
            f.best = s;
            f.best_move = f.made;
        }
        if s > f.alpha {
            f.alpha = s;
        }
        if f.alpha >= f.beta {
            let (m, ply, depth, quiet, best) = (f.made, f.ply, f.depth, f.quiet, f.best);
            if !quiet {
                if f.undo.captured.is_none() {
                    self.order.cut(m, ply, depth);
                }
                self.store(depth, ply, best, Bound::Lower, m);
            }
            self.finish(best);
        }
    }

    fn finish_node(&mut self) {
        let f = *self.stack.last().expect("a node");
        let score = if f.legal == 0 && !f.quiet {
            // mated or stalemated: in xiangqi both lose
            f.ply as i32 - MATE
        } else {
            f.best
        };
        if !f.quiet {
            let bound = if f.best > f.alpha0 {
                Bound::Exact
            } else {
                Bound::Upper
            };
            self.store(f.depth, f.ply, score, bound, f.best_move);
        }
        self.finish(score);
    }

    /// The node on top is done with this score.
    fn finish(&mut self, score: i32) {
        let f = self.stack.pop().expect("a node");
        // (a node starts its moves where its parent's end, so this drops its own and no more)
        self.moves.truncate(f.start);
        self.keys.truncate(f.start);
        if self.stack.is_empty() {
            if !f.best_move.is_null() {
                self.best = Some(f.best_move);
                self.best_score = score;
            }
            self.depth_done += 1;
            return;
        }
        self.ret = Some(score);
    }
}
