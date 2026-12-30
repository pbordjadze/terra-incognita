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
    /// Each empty point's area, and each area's walls (1 Black's, 2 White's, 3 both) and size.
    region: Vec<u16>,
    walls: Vec<(u8, u16)>,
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
            region: vec![u16::MAX; CELLS],
            walls: Vec::with_capacity(CELLS),
        }
    }

    /// Forgets the thought (the game changed under it).
    pub fn forget(&mut self) {
        self.about = None;
    }

    pub fn thinking(&self) -> bool {
        self.about.is_some()
    }

    /// The win rate the last thought gave its best move, for the mover (0..1).
    pub fn rate(&self) -> f32 {
        self.tree.moves().first().map_or(0.5, |m| m.2)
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

    /// The move: the most visited (or, spread over the best few, chosen by visits) of the moves that
    /// still do something. The search counts by area, and by area a stone in your own territory or a
    /// hopeless one in theirs costs nothing, so it plays them as readily as any other when the result is
    /// already clear; by the Japanese count each costs a point, and no player makes them. So a move the
    /// playouts say only fills a point already settled is left out, and when nothing else is left the
    /// computer passes.
    fn decide(&mut self, game: &Game, spread: usize) -> Move {
        let b = &game.board;
        let mut moves = self.tree.moves();
        let all: f32 = moves.iter().map(|m| m.1.max(0.0)).sum::<f32>().max(1.0);
        // once the result is clear either way, the search can no longer tell its moves apart (they all
        // win, or all lose): then only a point still in doubt, a capture or a save is worth a stone
        let rate = moves.first().map_or(0.5, |m| m.2);
        self.regions(b);
        let late = b.empties().len() * 10 < b.size() * b.size() * 4;
        // and once the result is beyond doubt (the loser would resign), even before the end: a stone
        // for a lost cause only becomes a prisoner
        let sure = game.moves.len() > b.size() * b.size() / 4 && !(0.04..=0.96).contains(&rate);
        let clear = sure || (late && (!(0.1..=0.9).contains(&rate) || b.passes > 0));
        moves.retain(|m| m.0 != PASS && !self.settled(b, m.0) && !(clear && self.decided(b, m.0)));
        // a move almost never tried is no move: the search had better things to look at, and none left
        moves.retain(|m| m.1 > all * 0.004);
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
        if pick == PASS {
            // before passing, the dame: a point between live stones of both sides is no one's while it
            // stays open, and an open border leaves the whole area behind it no one's at the count
            // (articles 8 and 10), so players fill them first
            return self.dame(b).map_or(Move::Pass, |p| game.move_at(p));
        }
        game.move_at(pick)
    }

    /// A neutral point worth filling before the game stops: one the count as it stands gives no one
    /// (the playouts' dead stones taken off), beside a live stone of the other side, so filling it
    /// closes a border; legal for the mover, not one of its eyes and not a self-atari; the one the
    /// search liked best.
    fn dame(&self, b: &Board) -> Option<u16> {
        let me = b.to_play;
        let alive = |q: u16, c: Color| b.get(q) == c.cell() && self.owned(q, c) >= 0.25;
        let mut dead = vec![false; CELLS];
        for p in b.points() {
            if let Some(c) = Color::of_cell(b.get(p)) {
                dead[p as usize] = self.owned(p, c) < 0.25;
            }
        }
        let count = crate::game::score::count(b, &dead, 0.0);
        let visits = self.tree.moves();
        b.empties()
            .iter()
            .copied()
            .filter(|&p| {
                count.owner[p as usize] == crate::game::score::Owner::None
                    && b.around(p).iter().any(|&q| alive(q, me.other()))
                    && b.legal(p, me).is_ok()
                    && !b.is_eye(p, me)
                    && !policy::self_atari(b, p, me)
            })
            .max_by(|&p, &q| {
                let v = |m: u16| visits.iter().find(|x| x.0 == m).map_or(0.0, |x| x.1);
                v(p).total_cmp(&v(q)).then(q.cmp(&p))
            })
    }

    /// How surely the playouts give point `p` to `c` at the end (0..1; a half when never seen).
    pub fn owned(&self, p: u16, c: Color) -> f32 {
        let (bl, wh) = (
            self.tree.black_end[p as usize] as f32,
            self.tree.white_end[p as usize] as f32,
        );
        if bl + wh < 1.0 {
            return 0.5;
        }
        if c == Color::Black {
            bl / (bl + wh)
        } else {
            wh / (bl + wh)
        }
    }

    /// Finds the board's empty areas, and which side's stones wall each in (a stone the playouts give
    /// to the other side counts as theirs: a dead stone inside a territory doesn't open it).
    fn regions(&mut self, b: &Board) {
        self.region.fill(u16::MAX);
        self.walls.clear();
        let mut stack = Vec::with_capacity(64);
        for start in b.points() {
            if b.get(start) != EMPTY || self.region[start as usize] != u16::MAX {
                continue;
            }
            let id = self.walls.len() as u16;
            let (mut walls, mut size) = (0u8, 0u16);
            self.region[start as usize] = id;
            stack.push(start);
            while let Some(p) = stack.pop() {
                size += 1;
                for q in b.around(p) {
                    match b.get(q) {
                        EMPTY if self.region[q as usize] == u16::MAX => {
                            self.region[q as usize] = id;
                            stack.push(q);
                        }
                        EMPTY => {}
                        c @ (BLACK | WHITE) => {
                            let col = if c == BLACK {
                                Color::Black
                            } else {
                                Color::White
                            };
                            let alive = self.owned(q, col) >= 0.25;
                            let as_black = (col == Color::Black) == alive;
                            walls |= if as_black { 1 } else { 2 };
                        }
                        _ => {}
                    }
                }
            }
            self.walls.push((walls, size));
        }
    }

    /// Whether the point `p` is already one side's more often than not by far, and a stone there takes
    /// or saves nothing.
    fn decided(&self, b: &Board, p: u16) -> bool {
        if saves_or_takes(b, p) {
            return false;
        }
        let mine = self.owned(p, b.to_play);
        !(0.2..=0.8).contains(&mine)
    }

    /// Whether a stone at `p` only fills a point already settled: one of the mover's own (no live stone
    /// of the other side within two lines that it might be answering), or one surely the other side's.
    /// A capture, or a save of a chain in atari, is never settled.
    pub fn settled(&self, b: &Board, p: u16) -> bool {
        let me = b.to_play;
        if saves_or_takes(b, p) {
            return false;
        }
        // an empty area walled only by the mover's stones (and the edge, and stones of theirs the
        // playouts call dead) is the mover's territory; one walled only by theirs and too small to live
        // in is theirs
        let r = self.region[p as usize] as usize;
        if let Some(&(walls, size)) = self.walls.get(r) {
            let mine = if me == Color::Black { 1 } else { 2 };
            if walls == mine || (walls == 3 - mine && size <= 8) {
                return true;
            }
        }
        // open boards are fuzzier: be surer before leaving a move out
        let open = b.empties().len() as f32 / (b.size() * b.size()) as f32;
        let sure = if open > 0.6 { 0.97 } else { 0.9 };
        let mine = self.owned(p, me);
        if mine < 1.0 - sure {
            return true;
        }
        if mine < sure {
            return false;
        }
        // in the mover's own ground: settled unless a live stone of theirs is near (an invasion to answer,
        // a cut to mend)
        let (x, y) = b.xy(p);
        let n = b.size();
        let them = me.other().cell();
        for v in y.saturating_sub(2)..(y + 3).min(n) {
            for u in x.saturating_sub(2)..(x + 3).min(n) {
                if u.abs_diff(x) + v.abs_diff(y) > 2 {
                    continue;
                }
                let q = b.at(u, v);
                if b.get(q) == them && self.owned(q, me.other()) > 0.2 {
                    return false;
                }
            }
        }
        true
    }
}

/// Whether a stone at `p` takes a chain in atari or saves one (gives it a liberty back).
fn saves_or_takes(b: &Board, p: u16) -> bool {
    b.around(p).into_iter().any(|q| {
        let c = b.get(q);
        (c == BLACK || c == WHITE) && b.atari_at(q) == Some(p)
    })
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
