//! The computer against itself, as the toy's card plays it: how many moves a game takes, how long the
//! thinking takes in all, and the count at the end, with the board. Prints each game's move line too (a
//! plan restores one near its end to film the count).
//! `cd toys && cargo run --release -p go --example selfplay [-- games level ["<move line to start from>"]]`
use go::engine::{Census, Engine, SLICE};
use go::game::{score, Color, Game, Move, Phase, Rules, KOMI};
use std::time::Instant;

const OPENING: [&str; 6] = ["E5", "C4", "G6", "C6", "F3", "D7"];

fn main() {
    let mut args = std::env::args().skip(1);
    let games: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let level: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let from: Option<String> = args.next();
    for k in 0..games {
        let mut g = Game::new(9, Rules::default());
        let start = from.clone().unwrap_or_else(|| OPENING.join(" "));
        for l in start.split_whitespace() {
            g.play(Move::parse(l, 9).expect("move")).expect("legal");
        }
        let laid = g.moves.len();
        let mut e = Engine::new(0x1623_0613 + k);
        e.level = level;
        let t = Instant::now();
        let mut slices = 0u32;
        while g.phase() == Phase::Playing && g.moves.len() < 300 {
            let m = loop {
                slices += 1;
                if let Some(m) = e.think(&g, true, SLICE) {
                    break m;
                }
            };
            g.play(m).expect("legal");
        }
        let think = t.elapsed().as_secs_f64();
        let mut c = Census::new(&g.board, 3);
        while !c.run(SLICE) {}
        let count = score::count(&g.board, &c.dead(), KOMI);
        println!(
            "{:?}game {k}: {} moves, {slices} slices ({:.1} s thinking), territory {:?}, prisoners {:?}, margin {} ({:?})",
            g.board,
            g.moves.len(),
            think,
            count.territory,
            count.prisoners,
            count.margin(),
            count.winner().map(|c| c == Color::Black)
        );
        println!("line: {}", g.line());
        let after: Vec<String> = g.moves[laid..].iter().map(|m| m.to_line()).collect();
        println!("after the start: {}", after.join(" "));
    }
}
