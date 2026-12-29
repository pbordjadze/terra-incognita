//! Chess at Uig (a working title).

pub mod cards;
pub mod engine;
pub mod game;
pub mod hands;
pub mod opera;
pub mod pen;
pub mod table;
#[cfg(test)]
mod table_tests;

/// Nodes the engine searches in a frame: about 2 ms on this VM (`examples/think.rs` measures it).
pub const SLICE_NODES: u64 = 3000;
