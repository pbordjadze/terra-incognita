//! The player finds what it must, gives the board back as it found it, and thinks the same however its
//! thought is sliced.

use super::*;
use crate::game::{Laws, Position};

fn game(fen: &str) -> Game {
    Game::from_position(Position::from_fen(fen).expect("a whole position"))
}

#[test]
fn it_mates_in_one() {
    let g = game("4k4/R8/9/9/9/9/9/9/9/1R1K5 w");
    for s in 2..=Strength::MOST {
        let m = Engine::new().solve(&g, Strength(s)).expect("a move");
        let mut after = g.clone();
        after.play(m).unwrap();
        assert!(after.end.is_some(), "strength {s} played {}", m.to_line());
    }
}

#[test]
fn it_takes_a_hanging_chariot() {
    // Black's chariot on b7 stands unguarded on Red's chariot's file
    let g = game("5k3/9/1r7/9/9/9/9/9/9/1R2K4 w");
    let m = Engine::new().solve(&g, Strength(3)).expect("a move");
    assert_eq!(m.to_line(), "b0b7");
}

#[test]
fn it_sees_the_cannon_needs_a_screen() {
    // the red cannon can't take the black chariot straight; the chariot can
    let g = game("3k5/9/1r7/9/9/9/9/9/9/1C2K1R2 w");
    let m = Engine::new().solve(&g, Strength(3)).expect("a move");
    assert_ne!(m.to_line(), "b0b7");
}

#[test]
fn the_board_comes_back_as_it_was() {
    let g = Game::default();
    let mut e = Engine::new();
    e.start(&g, Strength(3));
    while e.think(97).is_none() && e.thinking() {}
    assert_eq!(e.search.position(), &g.pos);
}

#[test]
fn slices_dont_change_the_thought() {
    let mut g = Game::default();
    for m in ["h2e2", "h9g7", "h0g2"] {
        g.line(m).unwrap();
    }
    let whole = Engine::new().solve(&g, Strength(3));
    let mut e = Engine::new();
    e.start(&g, Strength(3));
    let mut sliced = None;
    while sliced.is_none() && e.thinking() {
        sliced = e.think(7);
    }
    assert_eq!(whole, sliced);
}

#[test]
fn every_strength_plays_legal_moves_through_a_game() {
    let mut g = Game::new(Laws::default());
    let mut e = Engine::new();
    for ply in 0..24 {
        if g.end.is_some() {
            break;
        }
        let s = Strength(1 + (ply % 3) as u8);
        let m = e.solve(&g, s).expect("a move while the game is on");
        g.play(m)
            .unwrap_or_else(|r| panic!("{r:?} {}", m.to_line()));
    }
}

#[test]
fn it_plays_with_a_law_switched_off() {
    let laws = Laws {
        cannon_screen: false,
        ..Laws::default()
    };
    let g = Game::from_position({
        let mut p = Position::from_fen("5k3/9/1r7/9/9/9/9/9/9/1C2K4 w").unwrap();
        p.laws = laws;
        p
    });
    // with the screen's law off, the cannon takes straight
    let m = Engine::new().solve(&g, Strength(3)).expect("a move");
    assert_eq!(m.to_line(), "b0b7");
}
