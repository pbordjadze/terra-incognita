//! The opening's seed: the toy's own first board, played from the break exactly as the toy opens (`Carrom::new`),
//! timed for each seed, so the start film can open on a board the toy wins inside its first seconds.
//!
//!     cd toys && cargo run --release -p carrom --example opening -- [strength 1] [seeds 400] [seats 2]
use carrom::table::{Phase, Table};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let strength = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let seeds: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(400);
    let seats = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut best: Vec<(f64, u64, usize, [u32; 2])> = Vec::new();
    for seed in 0..seeds {
        let mut t = Table::new(seats, Default::default(), true, seed);
        t.strength = strength;
        let mut frames = 0u32;
        while !matches!(t.phase, Phase::BoardOver { .. } | Phase::Over) && frames < 60 * 90 {
            t.update(1.0 / 60.0);
            t.events.clear();
            frames += 1;
        }
        best.push((frames as f64 / 60.0, seed, t.shots.len(), t.game.points));
    }
    best.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (s, seed, shots, pts) in best.iter().take(12) {
        println!("seed {seed}: the first board won at {s:.1} s, {shots} shots, points {pts:?}");
    }
}
