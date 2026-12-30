//! A save of the toy playing itself a few moves from a game's end, for a plan's `"restore"` (the end's
//! evidence: `plans/end.json`). `cd toys && cargo run --release -p oware --example near_end`
use oware::game::{Board, Game, Rules};
use oware::play::Table;

fn main() {
    // south 23 seeds, north 17; eight left on the board, south to move
    let b = Board {
        houses: [0, 2, 1, 0, 0, 1, 1, 0, 2, 1, 0, 0],
        stores: [23, 17],
        to_move: 0,
    };
    let mut tb = Table::new(Rules::ABAPA);
    tb.game = Game::from(b, Rules::ABAPA);
    let save = tb.save();
    println!("{}", serde_json::to_string(&save).unwrap_or_default());
}
