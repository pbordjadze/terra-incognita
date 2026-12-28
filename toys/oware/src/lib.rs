pub mod engine;
pub mod game;

/// Positions the computer looks at in one frame's slice (about 1 ms on this VM natively: `examples/think.rs`).
pub const SLICE: u32 = 6_000;
