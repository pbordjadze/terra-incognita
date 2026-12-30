//! How fast the engine thinks, and how its strengths play: nodes a second, nodes and depth a move at each
//! strength over the Opera Game's positions, and how long one slice of `SLICE` nodes takes (the frame's
//! share). Run: `cd toys && cargo run --release -p chess --example think [-- <slice nodes>]`.

use chess::engine::{Engine, Strength};
use chess::game::{Game, Rules};
use std::time::Instant;

fn main() {
    let slice: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(chess::SLICE_NODES);
    let mut g = Game::new(Rules::default());
    let mut positions = vec![g.clone()];
    for l in chess::opera::LINES.split_whitespace() {
        let m = g.from_line(l).expect("legal");
        g.play(m);
        if g.outcome().is_none() {
            positions.push(g.clone());
        }
    }
    for s in Strength::ALL {
        let mut e = Engine::new();
        let (mut nodes, mut depth, mut slices, mut worst) = (0u64, 0i32, 0u64, 0f64);
        let t0 = Instant::now();
        for (i, p) in positions.iter().enumerate() {
            e.begin(p, s, i as u64 + 1);
            loop {
                let t = Instant::now();
                let done = e.think(slice).is_some();
                worst = worst.max(t.elapsed().as_secs_f64());
                slices += 1;
                if done || !e.thinking() {
                    break;
                }
            }
            nodes += e.nodes();
            depth += e.depth_and_score().0;
        }
        let secs = t0.elapsed().as_secs_f64();
        let n = positions.len() as f64;
        println!(
            "{s:?}: {:.0} nodes a move, depth {:.1}, {:.0} k nodes/s, a slice of {slice} {:.2} ms (worst {:.2} ms), {:.1} slices a move",
            nodes as f64 / n,
            depth as f64 / n,
            nodes as f64 / secs / 1000.0,
            secs / slices as f64 * 1000.0,
            worst * 1000.0,
            slices as f64 / n
        );
    }
}
