use super::*;
use crate::solve::{choose, Dice, Table, Val, STRONGEST};

fn all() -> Vec<Variant> {
    let mut v = Vec::new();
    for board in [Board::Square, Board::Wheel] {
        for moving in [false, true] {
            for misere in [false, true] {
                v.push(Variant {
                    board,
                    moving,
                    misere,
                });
            }
        }
    }
    v
}

#[test]
fn noughts_and_crosses_is_the_known_game() {
    let t = Table::solve(Variant::default());
    // every legal position of noughts and crosses, the empty board included
    assert_eq!(t.len(), 5478);
    assert_eq!(t.val(&Game::new(Variant::default())), Val::Draw);
}

#[test]
fn misere_noughts_and_crosses_is_a_draw() {
    let v = Variant {
        misere: true,
        ..Variant::default()
    };
    assert_eq!(Table::solve(v).val(&Game::new(v)), Val::Draw);
}

#[test]
fn a_line_wins_and_misere_loses() {
    let mut g = Game::new(Variant::default());
    for p in [0, 3, 1, 4, 2] {
        assert!(g.play(Move::Place(p)));
    }
    assert_eq!(
        g.end,
        Some(End::Won {
            side: 1,
            line: [0, 1, 2]
        })
    );
    assert!(g.moves().is_empty());
    let mut g = Game::new(Variant {
        misere: true,
        ..Variant::default()
    });
    for p in [0, 3, 1, 4, 2] {
        g.play(Move::Place(p));
    }
    assert_eq!(
        g.end,
        Some(End::Won {
            side: 2,
            line: [0, 1, 2]
        })
    );
}

#[test]
fn a_full_board_with_no_line_is_drawn() {
    let mut g = Game::new(Variant::default());
    for p in [0, 1, 2, 4, 3, 5, 7, 6, 8] {
        assert!(g.play(Move::Place(p)), "{p}");
    }
    assert_eq!(g.end, Some(End::Drawn));
}

#[test]
fn the_wheel_counts_three_round_the_rim() {
    let v = Variant {
        board: Board::Wheel,
        ..Variant::default()
    };
    let mut g = Game::new(v);
    // 1, 2, 5 lie next to each other round the rim: a line on the wheel, not on the square
    for p in [1, 0, 2, 3, 5] {
        g.play(Move::Place(p));
    }
    assert!(matches!(g.end, Some(End::Won { side: 1, .. })));
    let mut s = Game::new(Variant::default());
    for p in [1, 0, 2, 3, 5] {
        s.play(Move::Place(p));
    }
    assert_eq!(s.end, None);
}

#[test]
fn the_moving_game_lays_three_then_slides_to_a_neighbour() {
    let v = Variant {
        moving: true,
        ..Variant::default()
    };
    let mut g = Game::new(v);
    // the first pebble may not take the middle
    assert!(!g.legal(Move::Place(MIDDLE)));
    for p in [0, 4, 8, 2, 6, 1] {
        assert!(g.play(Move::Place(p)), "{p}");
    }
    assert!(!g.placing());
    assert!(g.moves().iter().all(|m| matches!(m, Move::Slide(..))));
    // 6 slides to 3 or 7, never across the board
    assert_eq!(g.slides_from(6), vec![3, 7]);
    assert!(!g.legal(Move::Slide(0, 5)));
    assert!(!g.legal(Move::Place(3)));
    assert!(g.play(Move::Slide(6, 3)));
    assert_eq!(g.end, None);
}

#[test]
fn every_variant_is_solved_and_its_start_is_what_it_is() {
    for v in all() {
        let t = Table::solve(v);
        let start = t.val(&Game::new(v));
        println!("{v:?}: {} positions, the start {start:?}", t.len());
        assert!(t.len() > 100);
    }
}

#[test]
fn the_strongest_never_loses_a_held_game() {
    for v in all() {
        let t = Table::solve(v);
        if t.val(&Game::new(v)) != Val::Draw {
            continue;
        }
        let mut dice = Dice(7);
        for seat in 0..2u8 {
            for _ in 0..60 {
                let mut g = Game::new(v);
                while g.end.is_none() {
                    let s = if g.to_move == seat + 1 { STRONGEST } else { 0 };
                    let m = choose(&t, &g, s, &mut dice).expect("a move");
                    assert!(g.play(m));
                }
                if let Some(End::Won { side, .. }) = g.end {
                    assert_eq!(side, seat + 1, "{v:?}: the strongest lost");
                }
            }
        }
    }
}

#[test]
fn a_random_game_always_ends() {
    for v in all() {
        let t = Table::solve(v);
        let mut dice = Dice(11);
        for _ in 0..200 {
            let mut g = Game::new(v);
            let mut turns = 0;
            while g.end.is_none() {
                let m = choose(&t, &g, 0, &mut dice)
                    .expect("a side always has a move or the game is over");
                assert!(g.play(m));
                turns += 1;
                assert!(turns < 60, "{v:?} ran on");
            }
        }
    }
}

#[test]
fn a_move_survives_serialising() {
    for m in [Move::Place(3), Move::Slide(6, 7)] {
        let s = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Move>(&s).unwrap(), m);
    }
}
