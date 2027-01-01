//! The engine: it thinks in slices without changing its mind for it, it is stronger the stronger it is told
//! to be, and it never plays an illegal move.

use super::{Strength, Thinker, SLICE};
use crate::game::board::{Position, Side};
use crate::game::{End, Game, Rules};

fn think(t: &mut Thinker, g: &Game, s: Strength, slice: u64) -> crate::game::Move {
    for _ in 0..100_000 {
        if let Some(m) = t.step(g, s, slice) {
            return m;
        }
    }
    panic!("never chose");
}

fn play(black: Strength, white: Strength, rules: Rules, seed: u64) -> Option<End> {
    let mut g = Game::new(rules);
    let mut tb = Thinker::new(seed);
    let mut tw = Thinker::new(seed * 7 + 3);
    while g.end.is_none() {
        let m = if g.pos.to_move == Side::Black {
            think(&mut tb, &g, black, SLICE)
        } else {
            think(&mut tw, &g, white, SLICE)
        };
        assert!(g.play(&m), "illegal {}", m.to_line());
    }
    g.end
}

#[test]
fn small_slices_choose_what_one_big_slice_chooses() {
    let mut g = Game::new(Rules::POOL);
    for l in ["11-15", "22-18", "15x22", "25x18"] {
        let m = g.from_line(l).unwrap();
        g.play(&m);
    }
    let a = think(&mut Thinker::new(1), &g, Strength::Porch, 500);
    let b = think(&mut Thinker::new(1), &g, Strength::Porch, 10_000_000);
    // the work is the same (the budget per move is in nodes), so the choice is
    assert_eq!(a.to_line(), b.to_line());
}

#[test]
fn it_wins_a_man_left_hanging() {
    // White's king on 29 and a black man on 15 with nothing beyond guarded: the jump is forced anyway, so
    // test a choice: a black king on 1 may take White's 6 or step away; it takes
    let p = Position {
        pieces: [1 << 0, (1 << 5) | (1 << 31)],
        kings: (1 << 0) | (1 << 31),
        to_move: Side::Black,
    };
    let g = Game::from_position(
        Rules {
            forced: false,
            ..Rules::POOL
        },
        p,
    );
    let m = think(&mut Thinker::new(3), &g, Strength::Club, SLICE);
    assert!(m.is_capture(), "{}", m.to_line());
}

#[test]
fn the_club_player_beats_the_learner() {
    let mut points = 0.0;
    for seed in 1..=2u64 {
        match play(Strength::Club, Strength::Learner, Rules::POOL, seed) {
            Some(End::Won(Side::Black)) => points += 1.0,
            Some(End::Drawn(_)) => points += 0.5,
            _ => {}
        }
        match play(Strength::Learner, Strength::Club, Rules::POOL, seed) {
            Some(End::Won(Side::White)) => points += 1.0,
            Some(End::Drawn(_)) => points += 0.5,
            _ => {}
        }
    }
    assert!(points >= 3.0, "the club player scored {points} of 4");
}

#[test]
fn it_plays_straight_checkers_to_the_end() {
    let end = play(Strength::Porch, Strength::Porch, Rules::STRAIGHT, 5);
    assert!(end.is_some());
}

/// How fast it thinks here: `cargo test --release -p checkers -- --ignored --nocapture nodes`.
#[test]
#[ignore]
fn nodes_a_millisecond() {
    let g = Game::new(Rules::POOL);
    let mut t = Thinker::new(9);
    let at = std::time::Instant::now(); // wasm-ok: a native test's stopwatch
    let mut n = 0;
    for _ in 0..200 {
        t.step(&g, Strength::Club, SLICE);
        n += t.last_nodes;
    }
    let ms = at.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{n} nodes in {ms:.1} ms: {:.0} a ms, a slice {:.2} ms",
        n as f64 / ms,
        ms / 200.0
    );
}
