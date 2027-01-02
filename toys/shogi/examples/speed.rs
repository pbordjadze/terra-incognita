//! How fast the toy's player thinks: nodes a millisecond, and the longest slice of a given budget, over a
//! self-played game at each strength. `cargo run --release -p shogi --example speed -- [slice nodes]`
use shogi::engine::Think;
use shogi::game::{Game, Rules};
use std::time::Instant;

fn main() {
    let slice: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(3000);
    for s in 0..3 {
        let mut g = Game::new(Rules::default());
        let mut t = Think::new();
        let (mut nodes, mut secs, mut worst, mut slices, mut moves) = (0u64, 0f64, 0f64, 0u64, 0);
        let mut per_move = Vec::new();
        while g.end().is_none() && g.moves().len() < 80 {
            t.begin(&g.pos, s, g.moves().len() as u64);
            let mut n_slices = 0;
            let m = loop {
                let a = Instant::now();
                let before = t.nodes();
                let r = t.step(slice);
                let dt = a.elapsed().as_secs_f64();
                nodes += t.nodes() - before;
                secs += dt;
                worst = worst.max(dt);
                if dt > 0.006 && std::env::var("WORST").is_ok() {
                    println!(
                        "slow slice {:.2} ms at {} ({} nodes)",
                        dt * 1000.0,
                        g.pos.sfen(),
                        t.nodes() - before
                    );
                }
                slices += 1;
                n_slices += 1;
                if let Some(m) = r {
                    break m;
                }
            };
            per_move.push(n_slices);
            g.play(m);
            moves += 1;
        }
        per_move.sort();
        println!(
            "strength {s}: {moves} moves, {:.0} nodes/ms, slice mean {:.2} ms worst {:.2} ms, slices a move median {} max {}, end {:?}",
            nodes as f64 / secs / 1000.0,
            secs / slices as f64 * 1000.0,
            worst * 1000.0,
            per_move[per_move.len() / 2],
            per_move.last().unwrap(),
            g.end()
        );
    }
}
