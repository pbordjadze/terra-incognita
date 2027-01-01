//! What a 120th of a second of river costs on this machine (the rollback in `net.rs` replays up to a second
//! of them in one frame when a friend's tap arrives late): the opening river and the fullest night's.
//!
//!     cd toys && cargo run --release -p pteroptyx --example step_cost
use pteroptyx::river::River;
use std::time::Instant;

fn main() {
    for night in [0u32, 2] {
        let mut r = River::new(night, 0x5e1a_0001);
        for _ in 0..(120 * 10) {
            r.step(1.0 / 120.0);
        }
        let n = 1200;
        let t0 = Instant::now();
        for _ in 0..n {
            r.step(1.0 / 120.0);
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / n as f64;
        println!(
            "night {night}: {} flies, {:.1} µs a tick, a second replayed {:.2} ms",
            r.flies.len(),
            us,
            us * 120.0 / 1000.0
        );
    }
}
