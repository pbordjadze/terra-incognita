//! Monte Carlo tree search with rapid action value estimation (MC–RAVE), as Gelly and Silver set it
//! out (Artificial Intelligence, 2011; `SOURCES.md`): a tree grown one node at a time from the
//! position, each simulation walking down it by the best value, then played out to the end by the
//! policy (`policy.rs`) and the result backed up. Each node keeps its own wins and visits and its
//! all-moves-as-first count (every simulation through its parent in which its move was played later by
//! the same side), and the two are mixed by the hand-selected schedule
//! `β = sqrt(k / (3n + k))`, with their equivalence parameter k = 1000. A new node starts from a prior,
//! a few imagined visits that favour captures and saving moves and doubt self-ataris and the first line
//! (their "heuristic" prior, after Gelly and Silver 2007), so no exploration term is needed.
//!
//! The search is resumable: [`Tree::run`] does a given amount of work and returns, so the toy thinks a
//! slice a frame and never holds a frame up.

use super::policy::{self, Rng};
use crate::game::board::{Board, CELLS, EMPTY};
use crate::game::{Color, KOMI};

/// RAVE's equivalence parameter.
const K: f32 = 1000.0;
/// The most nodes a tree holds (each 32 bytes), made once and kept for every search.
pub const MOST_NODES: usize = 120_000;
/// The pass, as a node's move.
pub const PASS: u16 = 0;

#[derive(Clone, Copy, Debug, Default)]
struct Node {
    mv: u16,
    /// Simulations through the node, and the wins in them for the side that played `mv`.
    n: f32,
    w: f32,
    /// The prior's imagined visits (the real ones are `n - n0`).
    n0: f32,
    rn: f32,
    rw: f32,
    first: u32,
    kids: u16,
    grown: bool,
}

pub struct Tree {
    root: Board,
    nodes: Vec<Node>,
    /// Visits a leaf gets before it grows children (more on a bigger board, whose nodes have more).
    expand_at: f32,
    rng: Rng,
    komi: f32,
    /// Simulations done.
    pub sims: u32,
    /// For each point, how often it ended Black's (stone or territory) in the playouts, and how often
    /// White's: the dead stones' estimate.
    pub black_end: Vec<u32>,
    pub white_end: Vec<u32>,
    // the work buffers, made once
    path: Vec<u32>,
    first: Box<[u16; CELLS]>,
    who: Box<[u8; CELLS]>,
    work: Vec<u16>,
}

impl Tree {
    /// A search of the position `root` (its side to play moves first), `komi` for White when on.
    pub fn new(root: &Board, komi: bool, seed: u64) -> Tree {
        let mut t = Tree {
            root: root.clone(),
            nodes: Vec::with_capacity(MOST_NODES),
            expand_at: 4.0,
            rng: Rng::new(seed),
            komi: 0.0,
            sims: 0,
            black_end: vec![0; CELLS],
            white_end: vec![0; CELLS],
            path: Vec::with_capacity(1024),
            first: Box::new([0; CELLS]),
            who: Box::new([0; CELLS]),
            work: Vec::with_capacity(64),
        };
        t.reset(root, komi, seed);
        t
    }

    /// Starts again on a new position, keeping every buffer (no allocation after the first).
    pub fn reset(&mut self, root: &Board, komi: bool, seed: u64) {
        self.root = root.clone();
        self.komi = if komi { KOMI } else { 0.0 };
        self.rng = Rng::new(seed);
        self.sims = 0;
        self.black_end.fill(0);
        self.white_end.fill(0);
        self.who.fill(0);
        let s = root.size();
        self.expand_at = (s * s) as f32 / 20.0;
        self.nodes.clear();
        self.nodes.push(Node {
            n: 1.0,
            n0: 1.0,
            ..Node::default()
        });
        let r = self.root.clone();
        self.grow(0, &r);
    }

    /// Runs simulations until about `budget` moves (in the tree and the playouts) have been played, or
    /// `sims` simulations are done. Returns the moves played.
    pub fn run(&mut self, budget: u32, sims: u32) -> u32 {
        let mut spent = 0;
        while spent < budget && self.sims < sims {
            spent += self.simulate();
        }
        spent
    }

    fn simulate(&mut self) -> u32 {
        let mut b = self.root.clone();
        self.path.clear();
        self.path.push(0);
        let mut node = 0u32;
        let mut ply = 0u16;
        loop {
            let nd = self.nodes[node as usize];
            if !nd.grown {
                if nd.n - nd.n0 >= self.expand_at && self.nodes.len() + CELLS < MOST_NODES {
                    self.grow(node, &b);
                } else {
                    break;
                }
            }
            let Some(kid) = self.best_kid(node) else {
                break;
            };
            let mv = self.nodes[kid as usize].mv;
            let c = b.to_play;
            if mv == PASS {
                b.pass();
            } else {
                if self.who[mv as usize] == 0 {
                    self.who[mv as usize] = c.cell();
                    self.first[mv as usize] = ply;
                }
                b.play_with(mv, c, &mut |_| {});
            }
            ply += 1;
            node = kid;
            self.path.push(kid);
        }
        let (area, moves) = policy::playout(
            &mut b,
            &mut self.rng,
            ply,
            &mut self.first,
            &mut self.who,
            &mut self.work,
        );
        let black_won = area as f32 - self.komi > 0.0;
        for p in b.points() {
            match b.get(p) {
                crate::game::board::BLACK => self.black_end[p as usize] += 1,
                crate::game::board::WHITE => self.white_end[p as usize] += 1,
                _ => {
                    // an empty point at a playout's end is an eye: whose are its neighbours?
                    if let Some(q) = b.around(p).into_iter().find(|&q| b.get(q) != EMPTY) {
                        match b.get(q) {
                            crate::game::board::BLACK => self.black_end[p as usize] += 1,
                            crate::game::board::WHITE => self.white_end[p as usize] += 1,
                            _ => {}
                        }
                    }
                }
            }
        }
        self.back_up(black_won);
        self.sims += 1;
        ply as u32 + moves
    }

    /// Backs the result up the path: each node's own result for the side that moved into it, and the
    /// all-moves-as-first counts of its children whose point the same side played later.
    fn back_up(&mut self, black_won: bool) {
        let root_side = self.root.to_play;
        for (depth, &id) in self.path.iter().enumerate() {
            // the side to play at this node
            let side = if depth % 2 == 0 {
                root_side
            } else {
                root_side.other()
            };
            let mover_won = (side.other() == Color::Black) == black_won;
            let nd = &mut self.nodes[id as usize];
            nd.n += 1.0;
            if mover_won {
                nd.w += 1.0;
            }
            if !nd.grown {
                continue;
            }
            let side_won = (side == Color::Black) == black_won;
            let (start, kids) = (nd.first as usize, nd.kids as usize);
            for k in start..start + kids {
                let mv = self.nodes[k].mv;
                if mv == PASS {
                    continue;
                }
                let m = mv as usize;
                if self.who[m] == side.cell() && self.first[m] as usize >= depth {
                    let c = &mut self.nodes[k];
                    c.rn += 1.0;
                    if side_won {
                        c.rw += 1.0;
                    }
                }
            }
        }
        self.who.fill(0);
    }

    /// The child to walk into: the highest mix of its own and its all-moves-as-first win rates.
    fn best_kid(&self, node: u32) -> Option<u32> {
        let nd = &self.nodes[node as usize];
        if nd.kids == 0 {
            return None;
        }
        let mut best = (f32::MIN, None);
        for k in nd.first..nd.first + nd.kids as u32 {
            let c = &self.nodes[k as usize];
            let q = c.w / c.n.max(1e-3);
            let v = if c.rn > 0.0 {
                let beta = (K / (3.0 * c.n + K)).sqrt();
                (1.0 - beta) * q + beta * c.rw / c.rn
            } else {
                q
            };
            if v > best.0 {
                best = (v, Some(k));
            }
        }
        best.1
    }

    /// Gives a node its children: every legal move that doesn't fill the mover's own eye, and the pass,
    /// each with its prior.
    fn grow(&mut self, node: u32, b: &Board) {
        let c = b.to_play;
        let first = self.nodes.len() as u32;
        let near_last = b.last;
        for p in b.points() {
            if b.get(p) != EMPTY || b.is_eye(p, c) || b.legal(p, c).is_err() {
                continue;
            }
            let (pn, pw) = prior(b, p, c, near_last);
            self.nodes.push(Node {
                mv: p,
                n: pn,
                w: pw,
                n0: pn,
                ..Node::default()
            });
        }
        // the pass: doubtful while the board is open, fair once it fills
        let open = b.empties().len() as f32 / (b.size() * b.size()) as f32;
        let pass_rate = if open > 0.5 { 0.1 } else { 0.35 };
        self.nodes.push(Node {
            mv: PASS,
            n: 10.0,
            w: 10.0 * pass_rate,
            n0: 10.0,
            ..Node::default()
        });
        let kids = self.nodes.len() as u32 - first;
        let nd = &mut self.nodes[node as usize];
        nd.first = first;
        nd.kids = kids as u16;
        nd.grown = true;
    }

    /// The root's moves with their visits and win rates (for the side to play), most visited first.
    pub fn moves(&self) -> Vec<(u16, f32, f32)> {
        let r = &self.nodes[0];
        let mut v: Vec<(u16, f32, f32)> = (r.first..r.first + r.kids as u32)
            .map(|k| {
                let c = &self.nodes[k as usize];
                (c.mv, c.n - c.n0, c.w / c.n.max(1e-3))
            })
            .collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }

    pub fn root(&self) -> &Board {
        &self.root
    }
}

/// A new child's prior: imagined visits and wins (Gelly and Silver's heuristic prior, our own weights).
fn prior(b: &Board, p: u16, c: Color, last: Option<u16>) -> (f32, f32) {
    let (x, y) = b.xy(p);
    let s = b.size();
    let line = x.min(y).min(s - 1 - x).min(s - 1 - y);
    let mut n: f32 = 10.0;
    let mut rate: f32 = 0.5;
    // takes a chain in atari, or saves one of ours
    for q in b.around(p) {
        let v = b.get(q);
        if v == c.other().cell() && b.atari_at(q) == Some(p) {
            rate += 0.25;
            n += 10.0;
        } else if v == c.cell() && b.atari_at(q) == Some(p) {
            rate += 0.2;
            n += 10.0;
        }
    }
    if policy::self_atari(b, p, c) {
        rate -= 0.3;
        n += 10.0;
    }
    if line == 0 {
        rate -= 0.15;
    } else if line == 1 && b.empties().len() * 4 > s * s * 3 {
        rate -= 0.05;
    }
    if let Some(l) = last {
        let (lx, ly) = b.xy(l);
        if lx.abs_diff(x) <= 1 && ly.abs_diff(y) <= 1 {
            rate += 0.05;
        }
    }
    if s > 9 && policy::pattern(b, p, c) {
        rate += 0.05;
    }
    let rate = rate.clamp(0.05, 0.95);
    (n, n * rate)
}
