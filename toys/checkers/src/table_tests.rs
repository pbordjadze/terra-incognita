//! The table without a screen: the toy plays itself, a person takes a side by carrying a cap, a cap put down
//! where it can't go slides back, and after a person's game a touch starts the next.

use super::{Heard, Table, Who};
use crate::game::board::{Position, Side};
use crate::game::{End, Game, Rules};
use crate::layout::Layout;
use toy_kit::{Phase, PointerEvent};

fn lay() -> Layout {
    Layout::new([393.0, 852.0])
}

fn ev(id: u64, phase: Phase, p: [f64; 2], t: f64) -> PointerEvent {
    PointerEvent {
        id,
        phase,
        x: p[0],
        y: p[1],
        t,
    }
}

/// A finger carries a cap from square `a` to square `b` (numbers as players write them).
fn carry(tb: &mut Table, a: usize, b: usize, t: f64) {
    let l = lay();
    let (pa, pb) = (l.square(a - 1), l.square(b - 1));
    tb.pointer(&l, &ev(1, Phase::Down, pa, t));
    let mid = [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5];
    tb.pointer(&l, &ev(1, Phase::Move, mid, t + 0.1));
    tb.pointer(&l, &ev(1, Phase::Move, pb, t + 0.2));
    tb.pointer(&l, &ev(1, Phase::Up, pb, t + 0.25));
}

fn run(tb: &mut Table, from: f64, to: f64) -> f64 {
    let mut t = from;
    while t < to {
        tb.update(t);
        t += 1.0 / 60.0;
    }
    t
}

#[test]
fn alone_it_plays_itself_and_starts_again() {
    let mut tb = Table::new(Rules::POOL);
    tb.strength = crate::engine::Strength::Learner;
    let mut games = 0;
    let mut t = 0.0;
    let mut was_over = false;
    while t < 900.0 && games < 1 {
        t = run(&mut tb, t, t + 1.0);
        let over = tb.game.end.is_some();
        if was_over && !over {
            games += 1;
        }
        was_over = over;
    }
    assert!(games >= 1, "no game finished and restarted in {t} s");
    assert_eq!(tb.who, [Who::Toy; 2]);
}

#[test]
fn carrying_a_cap_takes_its_side() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    carry(&mut tb, 11, 15, 0.2);
    assert_eq!(tb.who[Side::Black.index()], Who::Person);
    assert_eq!(tb.who[Side::White.index()], Who::Toy);
    assert_eq!(tb.game.played.len(), 1);
    assert_eq!(tb.game.played[0].to_line(), "11-15");
    assert!(tb.matched.playing());
    // the toy answers for White
    run(&mut tb, 0.5, 6.0);
    assert_eq!(tb.game.played.len(), 2);
}

#[test]
fn a_cap_put_down_where_it_cannot_go_slides_back() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    carry(&mut tb, 11, 18, 0.2);
    assert!(tb.game.played.is_empty());
    assert!(tb.heard.contains(&Heard::Back));
}

#[test]
fn a_tap_then_a_tap_moves_a_cap() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    let l = lay();
    let (a, b) = (l.square(8), l.square(12));
    tb.pointer(&l, &ev(1, Phase::Down, a, 0.2));
    tb.pointer(&l, &ev(1, Phase::Up, a, 0.3));
    tb.pointer(&l, &ev(2, Phase::Down, b, 0.6));
    tb.pointer(&l, &ev(2, Phase::Up, b, 0.7));
    assert_eq!(
        tb.game.played.first().map(|m| m.to_line()),
        Some("9-13".into())
    );
}

#[test]
fn after_a_persons_game_a_touch_starts_the_next() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    // White's last jump takes Black's last man
    let p = Position {
        pieces: [1 << 17, (1 << 21) | (1 << 31)],
        kings: 0,
        to_move: Side::White,
    };
    tb.game = Game::from_position(Rules::POOL, p);
    carry(&mut tb, 22, 15, 0.2);
    run(&mut tb, 0.5, 3.0);
    assert_eq!(tb.game.end, Some(End::Won(Side::White)));
    let l = lay();
    tb.pointer(&l, &ev(3, Phase::Down, l.square(5), 3.5));
    run(&mut tb, 3.6, 3.8);
    assert!(tb.game.end.is_none(), "a new game");
    assert!(tb.game.played.is_empty());
}

#[test]
fn a_persons_side_left_alone_goes_back_to_the_toy() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    carry(&mut tb, 11, 15, 0.2);
    run(&mut tb, 0.5, super::IDLE + 10.0);
    assert_eq!(tb.who, [Who::Toy; 2]);
}

#[test]
fn the_toy_opens_on_its_own_game_with_its_piles_counted() {
    let mut tb = Table::new(Rules::POOL);
    let lines: Vec<String> = crate::OPENING.iter().map(|l| l.to_string()).collect();
    assert!(tb.restore_game(Rules::POOL, &lines));
    assert_eq!(tb.game.played.len(), crate::OPENING.len());
    // every cap off the board is on a pile
    let on = |s: Side| tb.game.pos.pieces[s.index()].count_ones() as usize;
    assert_eq!(on(Side::White) + tb.piles[Side::Black.index()], 12);
    assert_eq!(on(Side::Black) + tb.piles[Side::White.index()], 12);
}

#[test]
fn after_a_win_the_winners_caps_are_counted_out_one_by_one() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    let p = Position {
        pieces: [1 << 17, (1 << 21) | (1 << 31)],
        kings: 0,
        to_move: Side::White,
    };
    tb.game = Game::from_position(Rules::POOL, p);
    tb.piles = [10, 11];
    carry(&mut tb, 22, 15, 0.2);
    let mut counted = 0;
    let mut t = 0.5;
    while t < 4.0 {
        tb.update(t);
        counted += tb.heard.drain(..).filter(|h| *h == Heard::Counted).count();
        t += 1.0 / 60.0;
    }
    assert_eq!(tb.game.end, Some(End::Won(Side::White)));
    assert_eq!(tb.piles[Side::White.index()], 12);
    assert_eq!(counted, 12);
}

#[test]
fn the_toys_player_reaches_before_the_cap_moves() {
    let mut tb = Table::new(Rules::POOL);
    let mut t = 0.0;
    while tb.showing.is_none() && t < 10.0 {
        tb.update(t);
        t += 1.0 / 60.0;
    }
    let sh = tb.showing.as_ref().map(|s| s.t0).unwrap_or(0.0);
    assert!(sh - tb.pending_t >= super::REACH - 1e-9);
}

#[test]
fn a_person_taking_a_side_marks_when_the_toys_player_got_up() {
    let mut tb = Table::new(Rules::POOL);
    run(&mut tb, 0.0, 0.1);
    carry(&mut tb, 11, 15, 0.2);
    assert_eq!(tb.seat_t[Side::Black.index()], 0.2);
    assert!(tb.seat_t[Side::White.index()] < 0.0);
}

#[test]
fn the_lamp_lights_the_end_whose_turn_it_is() {
    let mut tb = Table::new(Rules::POOL);
    // Black moves first: Black's end lit (the lamp's order is White's, Black's)
    tb.update(1.0);
    assert_eq!(crate::seated::lights(&tb, 1.0), [0.0, 1.0]);
    let mut t = 1.0;
    while tb.game.played.is_empty() || tb.showing.is_some() {
        t += 1.0 / 60.0;
        tb.update(t);
    }
    assert_eq!(crate::seated::lights(&tb, t + 1.0), [1.0, 0.0]);
}

#[test]
fn the_bottles_stand_at_the_toys_end_only() {
    let mut tb = Table::new(Rules::POOL);
    // the toy plays both: at the top's end (Black's) only
    assert_eq!(tb.bottle_side(), Some(Side::Black));
    run(&mut tb, 0.0, 0.1);
    // a person takes Black: the bottles go to the toy's end, White's
    carry(&mut tb, 11, 15, 0.2);
    assert_eq!(tb.bottle_side(), Some(Side::White));
    // people at both ends: no bottles
    tb.take(Side::White, 0.3);
    assert_eq!(tb.bottle_side(), None);
}

#[test]
fn the_toys_hands_never_come_over_the_board() {
    // a phone, an iPad, a phone on its side
    for size in [[390.0, 844.0], [1024.0, 1366.0], [844.0, 390.0]] {
        hands_stay_at_the_edge(Layout::new(size));
    }
}

fn hands_stay_at_the_edge(lay: Layout) {
    let mut tb = Table::new(Rules::POOL);
    let mut t = 0.0;
    let mut games = 0;
    let mut pointed = false;
    // a whole game or so, frame by frame, the end and the loser's hand included
    while t < 400.0 && games < 1 {
        t += 1.0 / 30.0;
        tb.update(t);
        if tb.game.end.is_some() && tb.ended_for(t) > 5.0 {
            games += 1;
        }
        for (pose, _, _) in crate::seated::poses(&tb, &lay, t) {
            for tip in pose.tips {
                assert!(
                    tip[1] >= crate::seated::EDGE - 1e-9,
                    "a fingertip at {tip:?} at t={t}"
                );
            }
            // the sleeves: each elbow and wrist (a forearm's half width in) short of the frame
            for j in crate::figure::joints(&pose) {
                assert!(
                    j[1] >= 4.15 + 0.4 * pose.scale - 1e-9,
                    "an arm at {j:?} at t={t}"
                );
            }
            pointed |= pose.point.iter().any(|&p| p);
        }
    }
    assert!(games == 1 && pointed);
}
