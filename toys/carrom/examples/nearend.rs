//! A save near the end of a game the toy plays against itself, for a plan that films a game's end (the
//! `restore` of `plans/ending.json`): the shots of a whole game, less its last `back` strokes, with the seed it
//! was played on (so the restored game plays its last strokes as it did). Given no seed, it looks through
//! seeds for a game won by reaching 25 (not by the eight boards running out).
//!
//!     cd toys && cargo run --release -p carrom --example nearend -- [back 3] [strength 2] [seed]
use carrom::table::{Phase, Table};

/// The whole game on `seed`: its shots and its final points.
fn game(seed: u64, strength: usize) -> (Vec<String>, [u32; 2], u32) {
    let mut t = Table::new(2, Default::default(), true, seed);
    t.strength = strength;
    let mut frames = 0u64;
    while t.phase != Phase::Over && frames < 60 * 3600 * 6 {
        t.update(1.0 / 60.0);
        t.events.clear();
        frames += 1;
    }
    (t.shots.clone(), t.game.points, t.game.boards)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let back: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    let strength = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2);
    let given: Option<u64> = a.get(3).and_then(|s| s.parse().ok());
    let (seed, shots) = match given {
        Some(s) => (s, game(s, strength).0),
        None => (1..400)
            .find_map(|s| {
                let (shots, points, boards) = game(s, strength);
                eprintln!("seed {s}: {points:?} after {boards} boards");
                (points.iter().any(|&p| p >= 25) && boards < 8).then_some((s, shots))
            })
            .expect("a game won at 25"),
    };
    let keep = shots.len().saturating_sub(back);
    let shots = &shots[..keep];
    let r = Table::replay(2, shots, seed).expect("the game replays");
    eprintln!(
        "seed {seed}: {} shots of {}; at the restore: points {:?}, on the board white {} black {}",
        keep,
        keep + back,
        r.game.points,
        r.game.on_white,
        r.game.on_black
    );
    // the restored game played on, as the toy will: does it end as it did?
    let mut on = r;
    on.strength = strength;
    on.sit(0, carrom::table::Who::Toy);
    on.sit(1, carrom::table::Who::Toy);
    let mut frames = 0;
    while on.phase != Phase::Over && frames < 60 * 60 {
        on.update(1.0 / 60.0);
        on.events.clear();
        frames += 1;
    }
    eprintln!(
        "played on from the restore: {:?} after {:.1} s, {} more strokes",
        on.game.points,
        frames as f64 / 60.0,
        on.shots.len() - keep
    );
    let v = serde_json::json!({
        "v": 1, "seats": 2, "shots": shots, "who": [0, 0], "strength": strength, "seed": seed,
        "on": [true, true, true],
    });
    println!("{v}");
}
