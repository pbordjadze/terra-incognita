//! The table's hands: a drag plays, a bad drop slides back, a touch then a touch plays, a pawn's choice,
//! the candles, the toy's moves, and the Opera Game played alone to its mate.

use crate::game::board::*;
use crate::game::{Outcome, Rules};
use crate::table::*;

fn at(s: &str) -> [f64; 2] {
    square_middle(parse_square(s).unwrap())
}

fn run(t: &mut Table, from: f64, to: f64) {
    let mut x = from;
    while x < to {
        x += 1.0 / 60.0;
        t.update(x, 3000);
        t.step_cards((x * 12.0) as u64);
    }
}

/// A fresh table where a person plays White (the first touch, from White's seat, takes it).
fn person_white() -> Table {
    let mut t = Table::new(Rules::default());
    t.down(9, [-2.0, -2.0], WHITE, 0.1);
    t.up(9, [-2.0, -2.0], false);
    assert!(!t.alone);
    assert_eq!(t.who, [Who::Person, Who::Toy]);
    t
}

fn drag(t: &mut Table, from: &str, to: &str, time: f64) {
    let (a, b) = (at(from), at(to));
    t.down(1, a, WHITE, time);
    t.moved(1, [a[0], a[1] + 0.3]);
    // the card rides above the finger: the finger aims below the square
    t.moved(1, [b[0], b[1] - 0.35]);
    t.up(1, [b[0], b[1] - 0.35], false);
}

#[test]
fn a_drag_plays_a_legal_move_and_a_bad_one_slides_back() {
    let mut t = person_white();
    drag(&mut t, "e2", "e5", 1.0);
    assert!(t.game.moves.is_empty(), "e2e5 is no move");
    assert!(t.events.contains(&Ev::Refused));
    drag(&mut t, "e2", "e4", 2.0);
    assert_eq!(t.game.line(), "e2e4");
}

#[test]
fn a_touch_then_a_touch_plays() {
    let mut t = person_white();
    t.down(1, at("g1"), WHITE, 1.0);
    t.up(1, at("g1"), false);
    assert!(t.lift.is_some());
    assert_eq!(t.lift.as_ref().unwrap().moves.len(), 2);
    t.down(2, at("f3"), WHITE, 1.5);
    assert_eq!(t.game.line(), "g1f3");
}

#[test]
fn the_toy_answers_after_thinking() {
    let mut t = person_white();
    drag(&mut t, "e2", "e4", 1.0);
    run(&mut t, 1.0, 1.5);
    assert_eq!(t.game.moves.len(), 1, "it thinks a while first");
    run(&mut t, 1.5, 4.0);
    assert_eq!(t.game.moves.len(), 2);
    assert_eq!(t.game.side(), WHITE);
}

#[test]
fn a_pawn_on_its_last_rank_waits_for_its_piece() {
    let mut t = person_white();
    t.game =
        crate::game::Game::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", Rules::default()).unwrap();
    t.cards.clear();
    t.new_game([Who::Person, Who::Person]);
    t.game =
        crate::game::Game::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", Rules::default()).unwrap();
    t.cards.clear();
    t.rebuild_cards();
    drag(&mut t, "a7", "a8", 1.0);
    assert!(t.choice.is_some());
    assert!(t.game.moves.is_empty());
    // the knight, fourth of the column
    let k = choice_at(parse_square("a8").unwrap(), 3);
    t.down(3, k, WHITE, 2.0);
    assert_eq!(t.game.line(), "a7a8n");
    assert_eq!(kind(t.cards[t.card_at(0x70).unwrap()].piece), KNIGHT);
}

#[test]
fn the_toy_s_piece_touched_on_its_turn_is_taken_over() {
    let mut t = person_white();
    drag(&mut t, "e2", "e4", 1.0);
    t.down(5, at("e7"), BLACK, 1.1);
    assert_eq!(t.who, [Who::Person, Who::Person]);
    t.moved(5, [at("e7")[0], at("e7")[1] - 0.3]);
    let b = at("e5");
    t.moved(5, [b[0], b[1] + 0.35]);
    t.up(5, [b[0], b[1] + 0.35], false);
    assert_eq!(t.game.line(), "e2e4 e7e5");
}

#[test]
fn candles_give_a_side_to_the_toy_and_set_its_strength() {
    let mut t = person_white();
    t.candle(BLACK, 1.0);
    assert_eq!(t.strength[1].index(), 2);
    t.candle(BLACK, 1.1);
    assert_eq!(
        t.who[1],
        Who::Person,
        "after the tallest, the lamp: a person plays"
    );
    t.candle(BLACK, 1.2);
    assert_eq!((t.who[1], t.strength[1].index()), (Who::Toy, 0));
    t.candle(WHITE, 1.3);
    assert_eq!(t.who, [Who::Toy, Who::Toy]);
}

#[test]
fn alone_it_plays_the_opera_game_to_mate_then_again() {
    let mut t = Table::new(Rules::default());
    run(&mut t, 0.0, 55.0);
    assert!(t.alone);
    assert_eq!(
        t.outcome(),
        Some(Outcome::Mate { winner: WHITE }),
        "{}",
        t.game.line()
    );
    run(&mut t, 55.0, 63.0);
    assert!(t.game.moves.len() < 6, "and begins again");
}

#[test]
fn a_touch_after_the_end_plays_again() {
    let mut t = person_white();
    for (a, b) in [("f2", "f3"), ("e7", "e5"), ("g2", "g4"), ("d8", "h4")] {
        let m = t.game.from_line(&format!("{a}{b}")).unwrap();
        t.apply(m);
    }
    assert!(t.ended.is_some());
    t.down(1, at("e2"), WHITE, t.t + 0.2);
    assert!(t.ended.is_some(), "not at once");
    t.down(1, at("e2"), WHITE, t.t + 2.0);
    assert!(t.ended.is_none());
    assert!(t.game.moves.is_empty());
}

#[test]
fn every_card_reaches_its_place() {
    let mut t = person_white();
    drag(&mut t, "e2", "e4", 1.0);
    run(&mut t, 1.0, 8.0);
    for (i, c) in t.cards.iter().enumerate() {
        let g = t.goal(i);
        assert!((c.pos[0] - g[0]).abs() < 1e-9 && (c.pos[1] - g[1]).abs() < 1e-9);
    }
}
