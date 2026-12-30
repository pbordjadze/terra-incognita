//! The dead-stone census of one finished game, printed as each point's share of playouts Black ends
//! holding, for a few seeds: to see whether the census agrees with the eye.
//! `cd toys && cargo run --release -p go --example census -- "<move line>" [seeds]`
use go::engine::{Census, SLICE};
use go::game::{score, Game, Rules, KOMI};

fn main() {
    let mut args = std::env::args().skip(1);
    let line = args.next().expect("a move line");
    let seeds: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let g = Game::from_moves_line(9, Rules::default(), &[], &line).expect("a game");
    println!("{:?}", g.board);
    for seed in 1..=seeds {
        let mut c = Census::new(&g.board, seed);
        while !c.run(SLICE) {}
        let dead = c.dead();
        let count = score::count(&g.board, &dead, KOMI);
        let n = g.board.size();
        let mut map = String::new();
        for y in (0..n).rev() {
            for x in 0..n {
                let p = g.board.at(x, y);
                let ch = match (g.board.get(p), dead[p as usize]) {
                    (go::game::board::BLACK, true) => 'x',
                    (go::game::board::WHITE, true) => 'o',
                    (go::game::board::BLACK, false) => 'X',
                    (go::game::board::WHITE, false) => 'O',
                    _ => '.',
                };
                map.push(ch);
            }
            map.push('\n');
        }
        let mut own = String::new();
        for y in (0..n).rev() {
            for x in 0..n {
                let p = g.board.at(x, y) as usize;
                own.push(
                    match (map.as_bytes()[(n - 1 - y) * (n + 1) + x], count.owner[p]) {
                        (b'.', score::Owner::Black) => 'b',
                        (b'.', score::Owner::White) => 'w',
                        (c, _) => c as char,
                    },
                );
            }
            own.push('\n');
        }
        println!(
            "seed {seed}: margin {} territory {:?}\n{own}",
            count.margin(),
            count.territory
        );
    }
}
