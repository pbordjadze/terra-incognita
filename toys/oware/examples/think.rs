//! The computer's thinking measured: positions a millisecond, and how long each strength takes over a game
//! against itself, in slices of the size the toy uses. `cd toys && cargo run --release -p oware --example think`
use oware::engine::{Search, STRENGTHS};
use oware::game::{Game, Rules, Status};
use std::time::Instant; // wasm-ok: a tool run natively, never in the toy

fn main() {
    for (i, s) in STRENGTHS.iter().enumerate() {
        let mut g = Game::new(0, Rules::ABAPA);
        let (mut nodes, mut most_ms, mut slice_ms, mut moves) = (0u64, 0f64, 0f64, 0);
        let start = Instant::now();
        while g.status() == Status::Playing && moves < 200 {
            let mut search = Search::new(g.board(), Rules::ABAPA, *s, 9 + moves as u64);
            let t = Instant::now();
            loop {
                let ts = Instant::now();
                let done = search.step(oware::SLICE);
                slice_ms = slice_ms.max(ts.elapsed().as_secs_f64() * 1e3);
                if done {
                    break;
                }
            }
            most_ms = most_ms.max(t.elapsed().as_secs_f64() * 1e3);
            nodes += search.nodes as u64;
            g.play(search.best().unwrap()).unwrap();
            moves += 1;
        }
        let ms = start.elapsed().as_secs_f64() * 1e3;
        println!(
            "strength {i}: {moves} moves, {:.0} positions/ms, longest move {most_ms:.1} ms, longest slice {slice_ms:.2} ms",
            nodes as f64 / ms
        );
    }
}
