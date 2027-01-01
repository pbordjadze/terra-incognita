//! The search: negamax alpha-beta with a principal-variation window, a transposition table keyed by the
//! position's Zobrist key, killer moves, and a quiescence search that never stands still while a capture is
//! forced (a checkers position with a jump on the board is never quiet). All of it as described on the Chess
//! Programming Wiki's pages and in Knuth and Moore's 1975 analysis of alpha-beta; no other engine's code.
//!
//! It stops when its node budget for the slice runs out (`Search::limit`), mid-tree: the work of every
//! subtree it finished is kept in the table, so the same depth searched again next frame goes much faster,
//! and a few frames finish what one frame couldn't, never blocking any of them.

use super::eval::{evaluate, MAN};
use crate::game::moves::{self, Move};
use crate::game::{Position, Rules};

pub const MATE: i32 = 30_000;
pub const INF: i32 = 32_000;
const MAX_PLY: usize = 64;

#[derive(Clone, Copy, Default)]
struct Entry {
    key: u64,
    taken: u32,
    score: i16,
    depth: i8,
    /// 0 empty, 1 exact, 2 lower bound, 3 upper bound
    flag: u8,
    from: u8,
    to: u8,
}

/// The table: a fixed number of entries, made once.
pub struct Table {
    e: Vec<Entry>,
}

const TABLE_BITS: u32 = 17;

impl Table {
    pub fn new() -> Table {
        Table {
            e: vec![Entry::default(); 1 << TABLE_BITS],
        }
    }
    fn slot(&self, key: u64) -> usize {
        (key >> (64 - TABLE_BITS)) as usize
    }
    fn get(&self, key: u64) -> Option<&Entry> {
        let e = &self.e[self.slot(key)];
        (e.flag != 0 && e.key == key).then_some(e)
    }
    fn put(&mut self, key: u64, e: Entry) {
        let i = self.slot(key);
        let old = &self.e[i];
        // keep the deeper result of the same position; anything replaces another position's
        if old.key != key || e.depth >= old.depth || e.flag == 1 {
            self.e[i] = Entry { key, ..e };
        }
    }
    pub fn clear(&mut self) {
        self.e.iter_mut().for_each(|e| *e = Entry::default());
    }
}

impl Default for Table {
    fn default() -> Table {
        Table::new()
    }
}

/// One search's working state.
pub struct Search<'a> {
    pub rules: Rules,
    pub table: &'a mut Table,
    pub nodes: u64,
    /// Stop (aborted) once `nodes` passes this.
    pub limit: u64,
    pub aborted: bool,
    /// The positions on the way here (the game's last few, then the search's own), for repetitions.
    pub path: Vec<u64>,
    killers: [[(u8, u8); 2]; MAX_PLY],
    lists: Vec<Vec<Move>>,
}

impl<'a> Search<'a> {
    pub fn new(rules: Rules, table: &'a mut Table, history: &[u64]) -> Search<'a> {
        let keep = history.len().saturating_sub(16);
        let mut path = Vec::with_capacity(MAX_PLY + 20);
        path.extend_from_slice(&history[keep..]);
        Search {
            rules,
            table,
            nodes: 0,
            limit: u64::MAX,
            aborted: false,
            path,
            killers: [[(255, 255); 2]; MAX_PLY],
            lists: (0..MAX_PLY + 2).map(|_| Vec::with_capacity(48)).collect(),
        }
    }

    /// The root's moves, each searched to `depth`, best first: their scores (exact for the best when
    /// `full`, else bounds), or None if the slice ran out.
    pub fn root(
        &mut self,
        p: &Position,
        depth: i32,
        list: &[Move],
        full: bool,
        out: &mut Vec<(Move, i32)>,
    ) -> Option<()> {
        out.clear();
        let mut alpha = -INF;
        let key = p.hash();
        // the table's best move first
        let mut order: Vec<Move> = list.to_vec();
        if let Some(e) = self.table.get(key) {
            if let Some(i) = order.iter().position(|m| {
                m.from() == e.from as usize && m.to() == e.to as usize && m.taken == e.taken
            }) {
                order.swap(0, i);
            }
        }
        for (k, m) in order.iter().enumerate() {
            let q = moves::apply(p, m);
            self.path.push(q.hash());
            let s = if full || k == 0 {
                -self.negamax(&q, depth - 1, 1, -INF, -alpha.max(-INF + 1))
            } else {
                let mut s = -self.negamax(&q, depth - 1, 1, -alpha - 1, -alpha);
                if s > alpha && !self.aborted {
                    s = -self.negamax(&q, depth - 1, 1, -INF, -alpha);
                }
                s
            };
            self.path.pop();
            if self.aborted {
                return None;
            }
            out.push((*m, s));
            if !full {
                alpha = alpha.max(s);
            }
        }
        out.sort_by_key(|x| std::cmp::Reverse(x.1));
        if let Some((m, s)) = out.first() {
            self.store(key, depth, *s, 1, m);
        }
        Some(())
    }

    fn store(&mut self, key: u64, depth: i32, score: i32, flag: u8, m: &Move) {
        self.table.put(
            key,
            Entry {
                key,
                taken: m.taken,
                score: score.clamp(-INF, INF) as i16,
                depth: depth.clamp(-1, 100) as i8,
                flag,
                from: m.from() as u8,
                to: m.to() as u8,
            },
        );
    }

    fn repeated(&self, key: u64) -> bool {
        // the same side to move: every second position back
        let n = self.path.len();
        (2..n.min(25))
            .step_by(2)
            .any(|k| self.path[n - 1 - k] == key)
    }

    /// The table's word on this position: a score that settles it, or the move to try first.
    fn probe(&self, key: u64, depth: i32, alpha: i32, beta: i32) -> Result<(u8, u8, u32), i32> {
        let Some(e) = self.table.get(key) else {
            return Ok((255, 255, 0));
        };
        if e.depth as i32 >= depth {
            let s = e.score as i32;
            match e.flag {
                1 => return Err(s),
                2 if s >= beta => return Err(s),
                3 if s <= alpha => return Err(s),
                _ => {}
            }
        }
        Ok((e.from, e.to, e.taken))
    }

    /// The moves to search here into `list`: all of them, or past the horizon only the captures (and, with
    /// captures not forced, the choice to stand: a score that settles it, or raises alpha).
    fn gather(
        &self,
        p: &Position,
        depth: i32,
        list: &mut Vec<Move>,
        alpha: &mut i32,
        beta: i32,
    ) -> Option<i32> {
        if depth > 0 {
            moves::legal(p, &self.rules, list);
            return None;
        }
        moves::captures(p, &self.rules, list);
        if !self.rules.forced {
            let stand = evaluate(p, &self.rules);
            if stand >= beta {
                return Some(stand);
            }
            *alpha = (*alpha).max(stand);
        }
        None
    }

    fn killer(&mut self, m: &Move, ply: usize) {
        if !m.is_capture() && ply < MAX_PLY {
            let km = (m.from() as u8, m.to() as u8);
            if self.killers[ply][0] != km {
                self.killers[ply][1] = self.killers[ply][0];
                self.killers[ply][0] = km;
            }
        }
    }

    /// Each of `list`'s moves searched to `d`: the best score and its move.
    fn children(
        &mut self,
        p: &Position,
        list: &[Move],
        d: i32,
        ply: usize,
        mut alpha: i32,
        beta: i32,
    ) -> (i32, Move) {
        let mut best = -INF;
        let mut best_move = list[0];
        for (k, m) in list.iter().enumerate() {
            let q = moves::apply(p, m);
            self.path.push(q.hash());
            let lo = if k == 0 { -beta } else { -alpha - 1 };
            let mut s = -self.negamax(&q, d, ply + 1, lo, -alpha);
            if k > 0 && s > alpha && s < beta && !self.aborted {
                s = -self.negamax(&q, d, ply + 1, -beta, -alpha);
            }
            self.path.pop();
            if self.aborted {
                break;
            }
            if s > best {
                best = s;
                best_move = *m;
            }
            alpha = alpha.max(s);
            if alpha >= beta {
                self.killer(m, ply);
                break;
            }
        }
        (best, best_move)
    }

    fn negamax(&mut self, p: &Position, depth: i32, ply: usize, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        if self.nodes > self.limit {
            self.aborted = true;
            return 0;
        }
        let key = p.hash();
        if ply > 1 && self.repeated(key) {
            return 0;
        }
        if ply >= MAX_PLY || (depth <= 0 && !moves::can_capture(p, &self.rules)) {
            return evaluate(p, &self.rules);
        }
        let tt_move = match self.probe(key, depth, alpha, beta) {
            Ok(m) => m,
            Err(s) => return s,
        };
        let mut list = std::mem::take(&mut self.lists[ply]);
        if let Some(s) = self.gather(p, depth, &mut list, &mut alpha, beta) {
            self.lists[ply] = list;
            return s;
        }
        if list.is_empty() {
            self.lists[ply] = list;
            return -MATE + ply as i32;
        }
        self.order(&mut list, tt_move, ply);
        let a0 = alpha;
        // a forced jump is no choice at all: look past it (an extension)
        let d = depth - 1 + i32::from(list.len() == 1 && depth > 0);
        let (best, best_move) = self.children(p, &list, d, ply, alpha, beta);
        if self.aborted {
            self.lists[ply] = list;
            return 0;
        }
        // past the horizon with jumps not forced, the side may decline them all: never worse than standing pat
        let best = if depth <= 0 && !self.rules.forced {
            best.max(evaluate(p, &self.rules))
        } else {
            best
        };
        self.lists[ply] = list;
        let flag = if best <= a0 {
            3
        } else if best >= beta {
            2
        } else {
            1
        };
        self.store(key, depth.max(0), best, flag, &best_move);
        best
    }

    fn order(&self, list: &mut [Move], tt: (u8, u8, u32), ply: usize) {
        let k = self.killers[ply.min(MAX_PLY - 1)];
        let score = |m: &Move| -> i32 {
            let (f, t) = (m.from() as u8, m.to() as u8);
            if (f, t, m.taken) == tt {
                return 1_000_000;
            }
            let mut s = m.taken.count_ones() as i32 * 1000;
            if m.crowns {
                s += 500;
            }
            if (f, t) == k[0] {
                s += 300;
            } else if (f, t) == k[1] {
                s += 200;
            }
            s
        };
        list.sort_unstable_by_key(|m| -score(m));
    }
}

/// A score as men (for logs).
pub fn as_men(s: i32) -> f32 {
    s as f32 / MAN as f32
}
