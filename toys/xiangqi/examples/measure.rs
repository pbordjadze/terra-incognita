//! The player measured without pictures: for each strength, how long a slice of thought takes (the median and
//! worst of every slice through a game), how many slices a move, and a few games of the strongest against the
//! weakest.
//!
//!     cd toys && cargo run --release -p xiangqi --example measure [-- games]

use std::time::Instant; // wasm-ok: a native measuring tool, never built for the web
use xiangqi::engine::{Engine, Strength, SLICE};
use xiangqi::game::{Game, Side};

fn main() {
    let games: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(4);
    for s in 1..=Strength::MOST {
        let mut g = Game::default();
        let mut e = Engine::new();
        let mut slices = Vec::new();
        let mut per_move = Vec::new();
        for _ in 0..40 {
            if g.end.is_some() {
                break;
            }
            e.start(&g, Strength(s));
            let mut n = 0;
            let m = loop {
                let t = Instant::now(); // wasm-ok: as above
                let r = e.think(SLICE);
                slices.push(t.elapsed().as_secs_f64() * 1e3);
                n += 1;
                if let Some(m) = r {
                    break m;
                }
            };
            per_move.push(n);
            g.play(m).expect("legal");
        }
        slices.sort_by(f64::total_cmp);
        per_move.sort();
        let med = slices[slices.len() / 2];
        let p99 = slices[slices.len() * 99 / 100];
        let worst = slices.last().copied().unwrap_or(0.0);
        println!(
            "strength {s}: slice median {med:.2} ms, 99th {p99:.2} ms, worst {worst:.2} ms; slices a move median {}, most {}",
            per_move[per_move.len() / 2],
            per_move.last().unwrap()
        );
    }
    let mut wins = [0; 3];
    for k in 0..games {
        let mut g = Game::default();
        let mut e = Engine::new();
        // the strong side alternates colours
        let strong = if k % 2 == 0 { Side::Red } else { Side::Black };
        while g.end.is_none() {
            let s = if g.pos.side == strong {
                Strength(4)
            } else {
                Strength(1)
            };
            let m = e.solve(&g, s).expect("a move");
            g.play(m).unwrap();
        }
        let end = g.end.unwrap();
        match end.winner() {
            Some(w) if w == strong => wins[0] += 1,
            Some(_) => wins[1] += 1,
            None => wins[2] += 1,
        }
        println!("game {k}: {end:?} in {} plies", g.plies.len());
    }
    println!(
        "strongest against weakest: won {}, lost {}, drawn {}",
        wins[0], wins[1], wins[2]
    );
}
