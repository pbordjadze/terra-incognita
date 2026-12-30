//! A game played to mate by the toy's own player, strong against weak, for the plans that show an ending:
//! prints the moves (USI) as a JSON list and how it ended. `cargo run --release -p shogi --example mate --
//! [black strength] [white strength] [seed]`
use shogi::engine::Think;
use shogi::game::{Game, Rules};

fn main() {
    let arg = |i: usize, d: u64| {
        std::env::args()
            .nth(i)
            .and_then(|a| a.parse().ok())
            .unwrap_or(d)
    };
    let (black, white, seed) = (arg(1, 0) as usize, arg(2, 2) as usize, arg(3, 1));
    let mut g = Game::new(Rules::default());
    let mut t = Think::new();
    while g.end().is_none() && g.moves().len() < 400 {
        let s = if g.moves().len().is_multiple_of(2) {
            black
        } else {
            white
        };
        t.begin(&g.pos, s, seed * 1000 + g.moves().len() as u64);
        let m = loop {
            if let Some(m) = t.step(5000) {
                break m;
            }
        };
        g.play(m);
    }
    println!("{}", serde_json::to_string(&g.lines()).unwrap_or_default());
    eprintln!("{} moves, {:?}", g.moves().len(), g.end());
}
