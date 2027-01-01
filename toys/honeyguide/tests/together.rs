//! A friend's phone in a room of three: only the keeper (the lowest seat here) may lay its hunt over
//! everyone's; a world from another seat is ignored.
//!
//! `cd toys && cargo test -p honeyguide --test together`

use honeyguide::hunt::World;
use honeyguide::net::Wire;
use honeyguide::play::Play;
use toy_kit::together::{Ask, Line, Together};

/// A line seated at 2 with seats 0, 1 and 2 here.
fn seat_two() -> Line {
    let g = Together::new("honeyguide", 4);
    let mut line = Line::default();
    line.ask(Ask::Join("BCDF".into()), Some(&g));
    line.ask(Ask::Got(r#"{"you":2,"here":[0,1,2]}"#.into()), Some(&g));
    assert_eq!(line.here(), &[0, 1, 2]);
    assert!(!line.keeper());
    line
}

fn hand(line: &mut Line, from: u8, seed: u32) {
    let text = Wire::world(&World::new(seed), 0.0).text();
    let raw = serde_json::json!({ "from": from, "m": text }).to_string();
    line.ask(Ask::Got(raw), None);
}

#[test]
fn only_the_keepers_world_is_adopted() {
    let mut p = Play::new(7);
    let mut line = seat_two();
    p.update(&mut line, 0.0, 1.0 / 60.0);
    let mine = p.world.seed;
    assert_ne!(mine, 4242);

    hand(&mut line, 1, 4242);
    p.update(&mut line, 0.1, 1.0 / 60.0);
    assert_eq!(
        p.world.seed, mine,
        "a world from seat 1, not the keeper, was adopted"
    );

    hand(&mut line, 0, 4242);
    p.update(&mut line, 0.2, 1.0 / 60.0);
    assert_eq!(p.world.seed, 4242, "the keeper's world was not adopted");
}
