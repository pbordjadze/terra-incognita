//! The transposition table (the CPW's "Transposition Table"): positions already searched, by their
//! Zobrist hash, with the best move found, the score and whether it is exact or only a bound. One table,
//! made once, always replacing.

use crate::game::board::Move;

pub const EXACT: u8 = 0;
/// The score is at least this (the search cut off above beta).
pub const LOWER: u8 = 1;
/// The score is at most this (nothing beat alpha).
pub const UPPER: u8 = 2;

#[derive(Clone, Copy, Debug, Default)]
pub struct Entry {
    pub key: u64,
    pub mv: Move,
    pub score: i32,
    pub depth: i16,
    pub bound: u8,
}

pub struct Tt {
    e: Vec<Entry>,
    mask: usize,
}

impl Tt {
    /// A table of 2^`bits` entries.
    pub fn new(bits: u32) -> Tt {
        let n = 1usize << bits;
        Tt {
            e: vec![Entry::default(); n],
            mask: n - 1,
        }
    }

    pub fn clear(&mut self) {
        self.e.fill(Entry::default());
    }

    pub fn probe(&self, key: u64) -> Option<Entry> {
        let e = self.e[(key as usize) & self.mask];
        (e.key == key && !e.mv.is_none()).then_some(e)
    }

    pub fn store(&mut self, key: u64, depth: i32, score: i32, bound: u8, mv: Move) {
        let slot = &mut self.e[(key as usize) & self.mask];
        // a shallower result for the same position never pushes out a deeper one
        if slot.key == key && slot.depth as i32 > depth && bound != EXACT {
            return;
        }
        *slot = Entry {
            key,
            mv,
            score,
            depth: depth.clamp(-1, 127) as i16,
            bound,
        };
    }
}
