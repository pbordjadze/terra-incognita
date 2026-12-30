//! The order moves are tried in: the transposition table's move, then captures by most valuable victim and
//! least valuable attacker, then the ply's two killers, then the rest by their history.

use super::eval::value;
use crate::game::{Move, Position, POINTS};

pub const MAX_PLY: usize = 48;

pub struct Order {
    pub killers: [[Move; 2]; MAX_PLY],
    pub history: Vec<i32>,
}

impl Order {
    pub fn new() -> Order {
        Order {
            killers: [[Move::NULL; 2]; MAX_PLY],
            history: vec![0; POINTS * POINTS],
        }
    }

    pub fn clear(&mut self) {
        self.killers = [[Move::NULL; 2]; MAX_PLY];
        // old history fades rather than vanishing
        self.history.iter_mut().for_each(|h| *h /= 8);
    }

    /// A move's place in the order (higher first).
    pub fn score(&self, pos: &Position, m: Move, tt: Move, ply: usize) -> i32 {
        if m == tt {
            return 1 << 30;
        }
        let victim = pos.board[m.to as usize];
        if let Some(v) = victim.kind() {
            let a = pos.board[m.from as usize].kind().map_or(0, value);
            return (1 << 24) + value(v) * 16 - a / 10;
        }
        let k = &self.killers[ply.min(MAX_PLY - 1)];
        if m == k[0] {
            return 1 << 22;
        }
        if m == k[1] {
            return (1 << 22) - 1;
        }
        self.history[m.from as usize * POINTS + m.to as usize].min((1 << 21) - 1)
    }

    /// A quiet move caused a cut-off at `ply`, `depth` from the leaves.
    pub fn cut(&mut self, m: Move, ply: usize, depth: i32) {
        let k = &mut self.killers[ply.min(MAX_PLY - 1)];
        if k[0] != m {
            k[1] = k[0];
            k[0] = m;
        }
        let h = &mut self.history[m.from as usize * POINTS + m.to as usize];
        *h = (*h + depth * depth).min(1 << 20);
    }
}
