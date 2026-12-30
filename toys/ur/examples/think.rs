//! How fast the opponent thinks: every strength over many positions from real games, the positions it
//! looks at a move, and the time a slice of the toy's budget takes on this machine.
//!
//!     cd toys && cargo run --release -p ur --example think
use std::time::Instant;
use ur::engine::{Strength, Think, SLICE};
use ur::game::{Game, Move, Rules};

fn main() {
    let r = Rules::default();
    let mut s = 12345u64;
    for st in Strength::ALL {
        let (mut moves, mut nodes, mut most_nodes, mut worst_slice, mut total) =
            (0, 0u64, 0u64, 0f64, 0f64);
        for game in 0..6 {
            let mut g = Game::new(r);
            while !g.over() {
                s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407 + game);
                let throw = ((s >> 33) as u32 & 15).count_ones() as u8;
                let mut t = Think::new(g.pos, g.rules, throw, st, s);
                let t0 = Instant::now();
                loop {
                    let a = Instant::now();
                    let done = t.step(SLICE);
                    worst_slice = worst_slice.max(a.elapsed().as_secs_f64() * 1000.0);
                    if done {
                        break;
                    }
                }
                total += t0.elapsed().as_secs_f64() * 1000.0;
                moves += 1;
                nodes += t.nodes;
                most_nodes = most_nodes.max(t.nodes);
                let m: Move = t.chosen().unwrap();
                g.play(m).unwrap();
            }
        }
        println!(
            "{st:?}: {moves} moves, {:.0} positions a move (most {most_nodes}), {:.3} ms a move, worst slice {worst_slice:.2} ms",
            nodes as f64 / moves as f64,
            total / moves as f64
        );
    }
}
