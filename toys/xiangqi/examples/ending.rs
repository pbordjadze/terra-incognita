//! A game played to its end without pictures, for the plans that show an ending: the toy's third strength as Red
//! against its first as Black, and the move list (ICCS, as `save` keeps it) a few plies short of the mate, so a
//! plan's `restore` starts there and the toy's hand plays the end.
//!
//!     cd toys && cargo run --release -p xiangqi --example ending [-- plies-short]

use xiangqi::engine::{Engine, Strength};
use xiangqi::game::{Game, Side};

fn main() {
    let short: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(3);
    let mut g = Game::default();
    let mut e = Engine::new();
    while g.end.is_none() {
        let s = if g.pos.side == Side::Red { 3 } else { 1 };
        let m = e.solve(&g, Strength(s)).expect("a move");
        g.play(m).unwrap();
    }
    let lines = g.lines();
    let moves: Vec<&str> = lines.split_whitespace().collect();
    let cut = moves.len().saturating_sub(short);
    println!("{:?} in {} plies", g.end, moves.len());
    println!("{}", moves[..cut].join(" "));
}
