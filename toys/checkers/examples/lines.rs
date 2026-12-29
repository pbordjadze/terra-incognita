//! The game after some moves, for writing plans: the board and the legal moves.
//! `cd toys && cargo run --release -p checkers --example lines -- 11-15 23-19 8-11 22-17 9-14`
//! (`--straight` first for straight checkers).
use checkers::game::board::{at, Side};
use checkers::game::{Game, Rules};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let rules = if args.first().is_some_and(|a| a == "--straight") {
        args.remove(0);
        Rules::STRAIGHT
    } else {
        Rules::POOL
    };
    let mut g = Game::new(rules);
    for l in &args {
        let Some(m) = g.from_line(l) else {
            eprintln!("not legal here: {l}");
            std::process::exit(1);
        };
        g.play(&m);
    }
    for r in 0..8 {
        let mut line = String::new();
        for c in 0..8 {
            let s = at(r, c);
            line += &if s == 255 {
                " . ".to_string()
            } else {
                let s = s as usize;
                match g.pos.side_at(s) {
                    Some(Side::Black) if g.pos.is_king(s) => " B ".into(),
                    Some(Side::Black) => " b ".into(),
                    Some(Side::White) if g.pos.is_king(s) => " W ".into(),
                    Some(Side::White) => " w ".into(),
                    None => format!("{:>2} ", s + 1),
                }
            };
        }
        println!("{line}");
    }
    let to: Vec<String> = g.legal().iter().map(|m| m.to_line()).collect();
    println!("{:?} to move: {}", g.pos.to_move, to.join(" "));
    println!("end: {:?}", g.end);
}
