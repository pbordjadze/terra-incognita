//! The toy playing itself, without pictures: a game's length, how its strokes went, and how long the
//! computer's thinking takes on this machine per frame's share of work (to set `ai::WORK_PER_FRAME`).
//!
//!     cd toys && cargo run --release -p carrom --example selfplay -- [seats 2|4] [strength 0..2] [seed]
use carrom::ai::{self, Ai};
use carrom::table::{Phase, Table};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seats = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(2);
    let strength = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let seed = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut t = Table::new(seats, Default::default(), true, seed);
    t.strength = strength;
    let start = Instant::now();
    let mut frames = 0u64;
    let mut last_board = 0;
    while t.phase != Phase::Over && frames < 60 * 3600 * 6 {
        t.update(1.0 / 60.0);
        t.events.clear();
        frames += 1;
        if t.game.boards != last_board {
            last_board = t.game.boards;
            println!(
                "board {} after {} shots: {:?}",
                t.game.boards,
                t.shots.len(),
                t.game.points
            );
        }
    }
    println!(
        "game over: {:?} after {} shots, {:.0} s of play, computed in {:.2} s",
        t.game.points,
        t.shots.len(),
        frames as f64 / 60.0,
        start.elapsed().as_secs_f64()
    );
    // the think time a frame: one frame's share of work, timed over a few positions
    let mut worst: f64 = 0.0;
    let mut sum = 0.0;
    let mut n = 0;
    let b = carrom::board::Board::new();
    let mut g = carrom::game::Game::new(seats, Default::default());
    g.breaking = false;
    for s in 0..20 {
        let mut ai = Ai::default();
        ai.begin(&b, &g, 0, 2, s);
        loop {
            let t0 = Instant::now();
            let done = ai.think(ai::WORK_PER_FRAME).is_some();
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            worst = worst.max(ms);
            sum += ms;
            n += 1;
            if done {
                break;
            }
        }
    }
    println!(
        "thinking: {:.2} ms a frame on average, {:.2} ms at worst ({n} frames)",
        sum / n as f64,
        worst
    );
}
