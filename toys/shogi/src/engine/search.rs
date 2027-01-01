//! Alpha-beta search (negamax, fail-soft) with a quiescence search over captures, a transposition table,
//! killer and history move ordering and a check extension: the classic design as the Chess Programming
//! Wiki describes it, written here for shogi. The search keeps its own stack of nodes instead of recursing,
//! so it can stop after any number of nodes and carry on in the next frame exactly where it was: a phone's
//! frame, or a browser's with no threads, gets a slice of it at a time.

use super::eval::{capture_gain, evaluate, value};
use crate::game::{sq_at, xy, From, Kind, Move, Position, Undo};

pub const MATE: i32 = 30_000;
const INF: i32 = 32_000;
/// The deepest the search goes, quiescence included.
pub const MAX_PLY: usize = 40;
const TT_BITS: u32 = 17;
/// A repetition won by the side the other checked all the way through: as good as a won game, below a mate.
pub const REPEAT_WIN: i32 = 20_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
struct Entry {
    key: u64,
    mv: u32,
    score: i16,
    depth: i8,
    bound: Bound,
}

const EMPTY: Entry = Entry {
    key: 0,
    mv: 0,
    score: 0,
    depth: -1,
    bound: Bound::Upper,
};

fn pack(m: Move) -> u32 {
    let from = match m.from {
        From::Board(f) => f as u32,
        From::Hand(k) => 81 + k as u32,
    };
    1 + (from | ((m.to as u32) << 8) | ((m.promote as u32) << 16))
}

fn unpack(p: u32) -> Option<Move> {
    let p = p.checked_sub(1)?;
    let from = (p & 0xFF) as u8;
    let to = ((p >> 8) & 0xFF) as u8;
    if to > 80 || from > 87 {
        return None;
    }
    Some(Move {
        from: if from < 81 {
            From::Board(from)
        } else {
            From::Hand(Kind::from_index((from - 81) as usize))
        },
        to,
        promote: (p >> 16) & 1 == 1,
    })
}

/// One node on the search's own stack.
#[derive(Clone, Copy)]
struct Frame {
    alpha: i32,
    alpha0: i32,
    beta: i32,
    depth: i32,
    ply: usize,
    /// moves tried so far (the buffer's first `idx` are sorted and done)
    idx: usize,
    best: i32,
    best_move: Option<Move>,
    made: Option<(Move, Undo)>,
    qs: bool,
    legal: u32,
    /// how many repetitions the search had met when the node began: a node whose own search met one is
    /// worth what it is only on this path, and is kept out of the table
    reps: u32,
}

pub struct Search {
    pub pos: Position,
    tt: Vec<Entry>,
    buf: Vec<Vec<Move>>,
    order: Vec<Vec<i32>>,
    stack: Vec<Frame>,
    /// the position's key at each ply on the way down, and whether it stood in check
    path: Vec<u64>,
    path_check: Vec<bool>,
    /// the game's positions before the root, oldest first, each with whether it stood in check (a repeat
    /// of one, or of the path, is judged as `Game` judges the fourth: `repeat`)
    past: Vec<u64>,
    past_check: Vec<bool>,
    killers: Vec<[Option<Move>; 2]>,
    history: Vec<i32>,
    /// how far the root's iteration goes (checks extend only within twice it)
    root_depth: i32,
    /// a little chosen randomness at the root, by move: its seed and size (the weak strengths)
    pub noise: (u64, i32),
    pub nodes: u64,
    /// repetitions met so far (`Frame::reps`)
    reps: u32,
    /// a root settled as it began (its value, no move)
    done: Option<(i32, Option<Move>)>,
    /// the root's best move once its node is done
    root_move: Option<Move>,
}

impl Default for Search {
    fn default() -> Search {
        Search::new()
    }
}

impl Search {
    /// Everything a search needs, made once: nothing is allocated while it runs.
    pub fn new() -> Search {
        Search {
            pos: Position::start(Default::default()),
            tt: vec![EMPTY; 1 << TT_BITS],
            buf: (0..MAX_PLY).map(|_| Vec::with_capacity(640)).collect(),
            order: (0..MAX_PLY).map(|_| Vec::with_capacity(640)).collect(),
            stack: Vec::with_capacity(MAX_PLY),
            path: Vec::with_capacity(MAX_PLY + 1),
            path_check: Vec::with_capacity(MAX_PLY + 1),
            past: Vec::new(),
            past_check: Vec::new(),
            killers: vec![[None; 2]; MAX_PLY],
            history: vec![0; 88 * 81],
            root_depth: 1,
            noise: (0, 0),
            nodes: 0,
            reps: 0,
            done: None,
            root_move: None,
        }
    }

    /// Forgets what it learned (a new game).
    pub fn clear(&mut self) {
        self.tt.iter_mut().for_each(|e| *e = EMPTY);
        self.history.iter_mut().for_each(|h| *h = 0);
        self.killers.iter_mut().for_each(|k| *k = [None; 2]);
    }

    /// The game so far: each position's key from the start's, the root's last (it is left out), and
    /// whether each move gave check (`checks[j]` for `keys[j + 1]`).
    pub fn set_past(&mut self, keys: &[u64], checks: &[bool]) {
        let n = keys.len().saturating_sub(1);
        self.past.clear();
        self.past.extend_from_slice(&keys[..n]);
        self.past_check.clear();
        self.past_check
            .extend((0..n).map(|i| i > 0 && checks.get(i - 1).copied().unwrap_or(false)));
    }

    /// A position come round again, seen from the side to move in it: a loss for the side that checked
    /// with every move since it last stood (連続王手の千日手), otherwise a draw. `ago` is how many moves back it
    /// stood; `check(k)` whether the position `k` moves back stood in check (the move into it gave check).
    pub(crate) fn repeat(ago: usize, check: impl Fn(usize) -> bool) -> i32 {
        // the moves into 0, 2, 4.. moves back were the other side's; into 1, 3.. this side's
        let theirs = (0..ago).step_by(2).all(&check);
        let ours = ago > 1 && (1..ago).step_by(2).all(&check);
        if theirs {
            REPEAT_WIN
        } else if ours {
            -REPEAT_WIN
        } else {
            0
        }
    }

    /// Whether this node's position stood before, on the path or in the game: its value if so.
    pub(crate) fn repeated(&self, h: u64, ply: usize, in_check: bool) -> Option<i32> {
        let (np, nq) = (self.past.len(), ply);
        // position k moves back: path[ply - k] for k <= ply, then the game's past
        let key = |k: usize| {
            if k <= nq {
                self.path[nq - k]
            } else {
                self.past[np - (k - nq)]
            }
        };
        let check = |k: usize| {
            if k == 0 {
                in_check
            } else if k <= nq {
                self.path_check[nq - k]
            } else {
                self.past_check[np - (k - nq)]
            }
        };
        // the same side to move: an even number of moves back; the checks are counted from the oldest
        // time it stood, as the game counts them from the first
        let ago = (2..=nq + np).step_by(2).filter(|&k| key(k) == h).last()?;
        Some(Self::repeat(ago, check))
    }

    /// Begins a search of `pos` to `depth`; `run` carries it out.
    pub fn start(&mut self, pos: &Position, depth: i32) {
        self.pos = pos.clone();
        self.stack.clear();
        self.path.clear();
        self.path_check.clear();
        self.done = None;
        self.root_move = None;
        self.root_depth = depth;
        // halve the history between iterations, so the newest counts most
        self.history.iter_mut().for_each(|h| *h /= 2);
        if let Some(v) = self.enter(-INF, INF, depth, 0) {
            self.done = Some((v, None));
        }
    }

    /// The best move of the search's root so far this iteration, with its score.
    pub fn root_best(&self) -> Option<(Move, i32)> {
        let f = self.stack.first()?;
        f.best_move.map(|m| (m, f.best))
    }

    /// Runs up to `budget` more nodes. Some((score, best move)) once the root is searched.
    pub fn run(&mut self, budget: u64) -> Option<(i32, Option<Move>)> {
        if let Some(d) = self.done.take() {
            return Some(d);
        }
        let stop = self.nodes + budget;
        let mut ret: Option<i32> = None;
        loop {
            if let Some(v) = ret.take() {
                if self.stack.is_empty() {
                    return Some((v, self.root_move.take()));
                }
                ret = self.deliver(v);
                continue;
            }
            if self.stack.is_empty() {
                return Some((0, None));
            }
            if self.nodes >= stop {
                return None;
            }
            ret = self.advance();
        }
    }

    fn key_index(&self, h: u64) -> usize {
        (h >> (64 - TT_BITS)) as usize
    }

    fn probe(&self, h: u64) -> Option<Entry> {
        let e = self.tt[self.key_index(h)];
        (e.key == h && e.depth >= 0).then_some(e)
    }

    fn store(&mut self, h: u64, depth: i32, score: i32, bound: Bound, m: Option<Move>, ply: usize) {
        let i = self.key_index(h);
        let old = self.tt[i];
        if old.key != h && old.depth > depth as i8 + 2 {
            return;
        }
        // mates are kept as distance from this node, not from the root
        let s = if score > MATE - 200 {
            score + ply as i32
        } else if score < -MATE + 200 {
            score - ply as i32
        } else {
            score
        };
        self.tt[i] = Entry {
            key: h,
            mv: m.map_or(if old.key == h { old.mv } else { 0 }, pack),
            score: s.clamp(-INF, INF) as i16,
            depth: depth.clamp(0, 100) as i8,
            bound,
        };
    }

    /// A node begins: Some(its value) if it is settled at once, or None with its frame pushed.
    fn enter(&mut self, mut alpha: i32, beta: i32, depth: i32, ply: usize) -> Option<i32> {
        self.nodes += 1;
        let h = self.pos.hash();
        self.path.truncate(ply);
        self.path_check.truncate(ply);
        let in_check = self.pos.in_check();
        if ply > 0 {
            if let Some(v) = self.repeated(h, ply, in_check) {
                self.reps = self.reps.wrapping_add(1);
                return Some(v);
            }
        }
        self.path.push(h);
        self.path_check.push(in_check);
        if ply + 1 >= MAX_PLY {
            return Some(evaluate(&self.pos));
        }
        let qs = depth <= 0 && !in_check;
        let tt = self.probe(h);
        if let (Some(e), false, true) = (tt, qs, ply > 0) {
            if e.depth as i32 >= depth {
                let s = e.score as i32;
                let s = if s > MATE - 200 {
                    s - ply as i32
                } else if s < -MATE + 200 {
                    s + ply as i32
                } else {
                    s
                };
                match e.bound {
                    Bound::Exact => return Some(s),
                    Bound::Lower if s >= beta => return Some(s),
                    Bound::Upper if s <= alpha => return Some(s),
                    _ => {}
                }
            }
        }
        let mut best = -INF;
        if qs {
            let stand = evaluate(&self.pos);
            if stand >= beta {
                return Some(stand);
            }
            alpha = alpha.max(stand);
            best = stand;
        }
        let tt_move = tt.and_then(|e| unpack(e.mv));
        self.generate(ply, qs, tt_move);
        self.stack.push(Frame {
            alpha,
            alpha0: alpha,
            beta,
            depth,
            ply,
            idx: 0,
            best,
            best_move: None,
            made: None,
            qs,
            legal: 0,
            reps: self.reps,
        });
        None
    }

    /// The node's moves into its buffer, each with an ordering score.
    fn generate(&mut self, ply: usize, qs: bool, tt_move: Option<Move>) {
        let mut ms = std::mem::take(&mut self.buf[ply]);
        let mut sc = std::mem::take(&mut self.order[ply]);
        ms.clear();
        sc.clear();
        self.pos.pseudo(&mut ms, qs);
        let drops = self.pos.rules.drops;
        for &m in &ms {
            let s = if Some(m) == tt_move {
                1_000_000
            } else if let Some(v) = self.pos.at(m.to) {
                let a = self.pos.mover(m).map_or(0, |p| value(p.kind));
                100_000 + capture_gain(v.kind, drops) * 8 - a / 8
            } else if m.promote {
                90_000
            } else if self.killers[ply].contains(&Some(m)) {
                80_000
            } else {
                self.history[history_index(m)]
            };
            sc.push(s);
        }
        self.buf[ply] = ms;
        self.order[ply] = sc;
    }

    /// The top node tries its next move, or finishes: Some(value) to hand up, or None after a child
    /// frame was pushed or a move skipped.
    fn advance(&mut self) -> Option<i32> {
        let top = self.stack.len() - 1;
        let f = self.stack[top];
        let ply = f.ply;
        let n = self.buf[ply].len();
        if f.idx >= n {
            return Some(self.finish());
        }
        // pick the best ordered of those left
        let i = f.idx;
        let mut j = i;
        for k in i + 1..n {
            if self.order[ply][k] > self.order[ply][j] {
                j = k;
            }
        }
        self.buf[ply].swap(i, j);
        self.order[ply].swap(i, j);
        let m = self.buf[ply][i];
        self.stack[top].idx += 1;
        let us = self.pos.side;
        let u = self.pos.make(m);
        if self.illegal(m, us) {
            self.pos.unmake(m, u);
            return None;
        }
        let frame = &mut self.stack[top];
        frame.made = Some((m, u));
        frame.legal += 1;
        let (alpha, beta) = (frame.alpha, frame.beta);
        let mut d = f.depth - 1;
        if !f.qs && self.pos.in_check() && (ply as i32) < self.root_depth * 2 {
            d += 1;
        }
        let d = if f.qs { 0 } else { d };
        self.enter(-beta, -alpha, d, ply + 1)
    }

    /// Whether the move just made by `us` was against the rules: its king left attacked, or a pawn
    /// dropped to mate.
    fn illegal(&mut self, m: Move, us: crate::game::Color) -> bool {
        let p = &self.pos;
        if p.king(us).is_some_and(|k| p.attacked(k, us.other())) {
            return true;
        }
        if m.from == From::Hand(Kind::Pawn) && p.rules.two_pawns {
            let (x, y) = xy(m.to);
            let checks = sq_at(x, y + us.forward()).is_some_and(|s| p.king(us.other()) == Some(s));
            return checks && !self.pos.has_move();
        }
        false
    }

    /// A child's value comes back to the top node: None to go on, or Some(the top's own value) when it
    /// is done (a cutoff).
    fn deliver(&mut self, v: i32) -> Option<i32> {
        let top = self.stack.len() - 1;
        let Some((m, u)) = self.stack[top].made.take() else {
            return Some(self.finish());
        };
        self.pos.unmake(m, u);
        let mut score = -v;
        let f = &mut self.stack[top];
        if f.ply == 0 && self.noise.1 > 0 {
            score += noise(self.noise.0, m, self.noise.1);
        }
        if score > f.best {
            f.best = score;
            f.best_move = Some(m);
        }
        if score > f.alpha {
            f.alpha = score;
        }
        if f.alpha >= f.beta {
            let (ply, depth) = (f.ply, f.depth);
            if self.pos.at(m.to).is_none() && !m.promote {
                let k = &mut self.killers[ply];
                if k[0] != Some(m) {
                    k[1] = k[0];
                    k[0] = Some(m);
                }
                let h = &mut self.history[history_index(m)];
                *h = (*h + depth * depth).min(60_000);
            }
            return Some(self.finish());
        }
        None
    }

    /// The top node is done: its value, stored, and its frame popped.
    fn finish(&mut self) -> i32 {
        let f = self.stack.pop().expect("a node to finish");
        let v = if f.legal == 0 && !f.qs {
            // no move at all: mated (in shogi a side with no move loses, in check or not)
            -MATE + f.ply as i32
        } else {
            f.best
        };
        if !f.qs && self.reps == f.reps {
            let bound = if v <= f.alpha0 {
                Bound::Upper
            } else if v >= f.beta {
                Bound::Lower
            } else {
                Bound::Exact
            };
            let h = self.path.get(f.ply).copied().unwrap_or(self.pos.hash());
            self.store(h, f.depth, v, bound, f.best_move, f.ply);
        }
        if f.ply == 0 {
            self.root_move = f.best_move;
        }
        v
    }
}

fn history_index(m: Move) -> usize {
    let from = match m.from {
        From::Board(f) => f as usize,
        From::Hand(k) => 81 + k as usize,
    };
    from * 81 + m.to as usize
}

/// A fixed nudge for each move at the root, from the game's seed: how a weak player misjudges.
fn noise(seed: u64, m: Move, size: i32) -> i32 {
    let mut z = seed ^ (pack(m) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 29;
    (z % (2 * size as u64 + 1)) as i32 - size
}
