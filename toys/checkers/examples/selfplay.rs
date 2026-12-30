//! The toy playing itself from a line of moves, for choosing what a plan opens on: each move, whether it
//! crowned, and the end. `cd toys && cargo run --release -p checkers --example selfplay -- <seed> [moves..]`
use checkers::engine::{Strength, Thinker, SLICE};
use checkers::game::{Game, Rules};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(0x5EED);
    let mut g = Game::new(Rules::POOL);
    for l in args.iter().skip(1) {
        let Some(m) = g.from_line(l) else {
            eprintln!("not legal here: {l}");
            std::process::exit(1);
        };
        g.play(&m);
    }
    let mut th = Thinker::new(seed);
    let mut n = 0;
    while g.end.is_none() && n < 300 {
        let mut m = None;
        while m.is_none() {
            m = th.step(&g, Strength::Porch, SLICE);
        }
        let m = m.unwrap_or_else(|| unreachable!());
        let line = m.to_line();
        g.play(&m);
        n += 1;
        println!("{n:>3} {line}{}", if m.crowns { " crowned" } else { "" });
    }
    println!("end: {:?}", g.end);
    println!("{}", g.lines().join(" "));
}
