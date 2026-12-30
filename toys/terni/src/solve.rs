//! The toy's players: every position of a variant solved once, backwards from the ends (retrograde
//! analysis, so the moving game's loops come out as draws), and a hand that plays from that table as well as
//! its strength allows. At its strongest it never loses a game that can be held; at its weakest it plays as
//! a child does, taking a win it sees, sometimes missing the block.

use crate::rules::{Board, End, Game, Move, Variant};

/// What a position is worth to the side to move: a win or loss in so many turns, or a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Val {
    Win(u8),
    Loss(u8),
    Draw,
}

/// A variant's every reachable position and its worth.
#[derive(Clone, Debug)]
pub struct Table {
    pub variant: Variant,
    /// each position's place in `vals` by its key, `NONE` for one never reached
    index: Vec<u32>,
    vals: Vec<Val>,
}

/// A position's key: the cells in base three, and whose turn (the slide count left out: a position is the
/// same however long it took to reach).
/// How many keys there are: three states for each of nine points, two sides to move.
const KEYS: usize = 19683 * 2;
/// A key no position has taken.
const NONE: u32 = u32::MAX;

pub fn key(g: &Game) -> u32 {
    let mut k = 0u32;
    for &c in &g.cells {
        k = k * 3 + c as u32;
    }
    k * 2 + (g.to_move as u32 - 1)
}

fn ended(g: &Game) -> Option<Val> {
    match g.end? {
        End::Drawn => Some(Val::Draw),
        End::Won { side, .. } if side == g.to_move => Some(Val::Win(0)),
        End::Won { .. } => Some(Val::Loss(0)),
    }
}

impl Table {
    pub fn solve(variant: Variant) -> Table {
        // every position reachable from the empty board
        let mut games = vec![Game::new(variant)];
        let mut index = vec![NONE; KEYS];
        index[key(&games[0]) as usize] = 0;
        let mut succ: Vec<Vec<u32>> = Vec::new();
        let mut i = 0;
        while i < games.len() {
            let g = games[i];
            let mut out = Vec::new();
            for m in g.moves() {
                let mut c = g;
                c.slides = 0;
                c.play(m);
                c.slides = 0;
                let k = key(&c);
                let mut j = index[k as usize];
                if j == NONE {
                    games.push(c);
                    j = (games.len() - 1) as u32;
                    index[k as usize] = j;
                }
                out.push(j);
            }
            succ.push(out);
            i += 1;
        }
        let n = games.len();
        let mut pred: Vec<Vec<u32>> = vec![Vec::new(); n];
        for (u, s) in succ.iter().enumerate() {
            for &v in s {
                pred[v as usize].push(u as u32);
            }
        }
        let mut vals: Vec<Option<Val>> = vec![None; n];
        let mut left: Vec<usize> = succ.iter().map(|s| s.len()).collect();
        let mut deepest = vec![0u8; n];
        let mut queue = std::collections::VecDeque::new();
        for (u, g) in games.iter().enumerate() {
            if let Some(v) = ended(g) {
                vals[u] = Some(v);
                queue.push_back(u);
            }
        }
        while let Some(v) = queue.pop_front() {
            let val = vals[v].unwrap_or(Val::Draw);
            for &u in &pred[v] {
                let u = u as usize;
                if vals[u].is_some() {
                    continue;
                }
                match val {
                    Val::Loss(d) => {
                        vals[u] = Some(Val::Win(d.saturating_add(1)));
                        queue.push_back(u);
                    }
                    Val::Win(d) => {
                        deepest[u] = deepest[u].max(d);
                        left[u] -= 1;
                        if left[u] == 0 {
                            vals[u] = Some(Val::Loss(deepest[u].saturating_add(1)));
                            queue.push_back(u);
                        }
                    }
                    Val::Draw => {}
                }
            }
        }
        Table {
            variant,
            index,
            vals: vals.into_iter().map(|v| v.unwrap_or(Val::Draw)).collect(),
        }
    }

    /// How many positions.
    pub fn len(&self) -> usize {
        self.vals.len()
    }

    pub fn is_empty(&self) -> bool {
        self.vals.is_empty()
    }

    /// The worth of a position to its side to move (a draw for one the table never met).
    pub fn val(&self, g: &Game) -> Val {
        if let Some(v) = ended(g) {
            return v;
        }
        match self.index.get(key(g) as usize) {
            Some(&i) if i != NONE => self.vals[i as usize],
            _ => Val::Draw,
        }
    }

    /// A move's worth to the side making it: higher is better (a quick win best, a slow loss least bad).
    pub fn score(&self, g: &Game, m: Move) -> i32 {
        let mut c = *g;
        if !c.play(m) {
            return i32::MIN;
        }
        // (the slide cap: a move that runs the game out is a draw)
        match self.val(&c) {
            Val::Loss(d) => 1000 - d as i32,
            Val::Draw => 0,
            Val::Win(d) => -1000 + d as i32,
        }
    }
}

/// A small seeded random source.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Dice(pub u64);

impl Dice {
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

/// How well a player plays: 0 a child's game, `STRONGEST` never a mistake.
pub const STRONGEST: u8 = 4;

/// The chance a player of strength `s` sees the whole game this turn.
fn sees(s: u8) -> f64 {
    [0.2, 0.45, 0.65, 0.85, 1.0][s.min(STRONGEST) as usize]
}

/// The move a player of strength `strength` makes.
pub fn choose(t: &Table, g: &Game, strength: u8, dice: &mut Dice) -> Option<Move> {
    let moves = g.moves();
    if moves.is_empty() {
        return None;
    }
    if dice.unit() < sees(strength) {
        let best = moves.iter().map(|&m| t.score(g, m)).max()?;
        let top: Vec<Move> = moves
            .iter()
            .copied()
            .filter(|&m| t.score(g, m) == best)
            .collect();
        return Some(top[dice.below(top.len())]);
    }
    Some(shallow(g, &moves, dice))
}

/// A short-sighted move: a line made now if it sees one, a block of the other's line now if it notices it,
/// otherwise anything (and, under misère, it tries not to make its own line).
fn shallow(g: &Game, moves: &[Move], dice: &mut Dice) -> Move {
    let me = g.to_move;
    let finishes = |side: u8, m: Move| {
        let mut c = *g;
        c.to_move = side;
        // (a block looks at the other side's move to the same point)
        c.end = None;
        c.play(m) && c.line_of(side).is_some()
    };
    let wins: Vec<Move> = moves.iter().copied().filter(|&m| finishes(me, m)).collect();
    if g.variant.misere {
        let safe: Vec<Move> = moves
            .iter()
            .copied()
            .filter(|m| !wins.contains(m))
            .collect();
        if !safe.is_empty() && dice.unit() < 0.7 {
            return safe[dice.below(safe.len())];
        }
        return moves[dice.below(moves.len())];
    }
    if !wins.is_empty() && dice.unit() < 0.8 {
        return wins[dice.below(wins.len())];
    }
    if g.placing() {
        let blocks: Vec<Move> = moves
            .iter()
            .copied()
            .filter(|&m| finishes(3 - me, m))
            .collect();
        if !blocks.is_empty() && dice.unit() < 0.5 {
            return blocks[dice.below(blocks.len())];
        }
    }
    moves[dice.below(moves.len())]
}

/// The tables made so far, one a variant, kept as the switches turn.
#[derive(Clone, Debug, Default)]
pub struct Tables(Vec<Table>);

impl Tables {
    pub fn get(&mut self, v: Variant) -> &Table {
        if let Some(i) = self.0.iter().position(|t| t.variant == v) {
            return &self.0[i];
        }
        self.0.push(Table::solve(v));
        &self.0[self.0.len() - 1]
    }

    /// Solves one of the eight rule sets not yet solved, so a switch later costs nothing: true once all are.
    pub fn warm_one(&mut self) -> bool {
        for k in 0..8u8 {
            let v = Variant {
                board: if k & 1 == 0 {
                    Board::Square
                } else {
                    Board::Wheel
                },
                moving: k & 2 != 0,
                misere: k & 4 != 0,
            };
            if !self.0.iter().any(|t| t.variant == v) {
                self.0.push(Table::solve(v));
                return false;
            }
        }
        true
    }
}
