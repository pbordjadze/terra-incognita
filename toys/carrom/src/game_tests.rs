//! A test for every law the game keeps, named by the ICF's law number (SOURCES.md).

use super::*;

fn st(whites: u8, blacks: u8, queen: bool, striker: bool) -> Stroke {
    Stroke {
        whites,
        blacks,
        queen,
        striker,
        touched: true,
    }
}

/// A singles game past the break, seat 0 (whites) to play.
fn broken() -> Game {
    let mut g = Game::new(2, Laws::default());
    g.breaking = false;
    g
}

#[test]
fn law_43_the_breaker_has_the_whites() {
    let g = Game::new(2, Laws::default());
    assert_eq!(g.colour(g.team(0)), Colour::White);
    assert_eq!(g.colour(g.team(1)), Colour::Black);
}

#[test]
fn law_45_three_chances_at_the_break_then_the_turn_passes() {
    let mut g = Game::new(2, Laws::default());
    let miss = Stroke::default();
    assert!(g.stroke(miss).again);
    assert!(g.stroke(miss).again);
    let v = g.stroke(miss);
    assert!(!v.again);
    assert_eq!(g.turn, 1);
    assert!(g.breaking, "the break is still to be made");
    // the opponent breaks with the blacks: colours don't change
    assert_eq!(g.colour(g.team(1)), Colour::Black);
}

#[test]
fn law_45c_striker_pocketed_at_the_break_without_touching_loses_the_turn_without_a_due() {
    let mut g = Game::new(2, Laws::default());
    let v = g.stroke(Stroke {
        striker: true,
        ..Stroke::default()
    });
    assert!(!v.due);
    assert_eq!(g.owed, [0, 0]);
    assert_eq!(g.turn, 1);
}

#[test]
fn law_44_a_touch_makes_the_break() {
    let mut g = Game::new(2, Laws::default());
    g.stroke(st(0, 0, false, false));
    assert!(!g.breaking);
    assert_eq!(g.turn, 1);
}

#[test]
fn law_48_pocketing_your_own_keeps_the_turn() {
    let mut g = broken();
    let v = g.stroke(st(2, 0, false, false));
    assert!(v.again);
    assert_eq!(g.turn, 0);
    assert_eq!(g.on_white, 7);
    let v = g.stroke(st(0, 0, false, false));
    assert!(!v.again);
    assert_eq!(g.turn, 1);
}

#[test]
fn law_125_pocketing_only_theirs_loses_the_turn_and_counts_for_them() {
    let mut g = broken();
    let v = g.stroke(st(0, 1, false, false));
    assert!(!v.again);
    assert_eq!(g.on_black, 8, "it stays pocketed");
    assert_eq!(g.turn, 1);
}

#[test]
fn law_72a_striker_alone_is_a_due_owed_until_one_of_yours_is_pocketed() {
    let mut g = broken();
    let v = g.stroke(st(0, 0, false, true));
    assert!(v.due && !v.again);
    assert_eq!(v.back_white, 0, "72c: nothing to take out yet");
    assert_eq!(g.owed[0], 1);
    // black plays and misses; white pockets one: the due comes straight back out
    g.stroke(st(0, 0, false, false));
    let v = g.stroke(st(1, 0, false, false));
    assert_eq!(v.back_white, 1);
    assert_eq!(g.owed[0], 0);
    assert_eq!(g.on_white, 9);
}

#[test]
fn law_73_striker_with_your_own_brings_them_out_with_a_due_and_you_go_on() {
    let mut g = broken();
    g.stroke(st(3, 0, false, false));
    let v = g.stroke(st(2, 0, false, true));
    assert_eq!(v.back_white, 3, "the two, and one due");
    assert!(v.again);
    assert_eq!(g.on_white, 6 + 3 - 2);
}

#[test]
fn law_74_striker_with_theirs_they_stay_down_a_due_and_the_turn_is_lost() {
    let mut g = broken();
    g.stroke(st(1, 0, false, false));
    let v = g.stroke(st(0, 2, false, true));
    assert_eq!(g.on_black, 7);
    assert_eq!(v.back_white, 1);
    assert!(!v.again);
}

#[test]
fn law_95a_the_queen_before_any_of_your_own_comes_back_and_the_turn_is_lost() {
    let mut g = broken();
    let v = g.stroke(st(0, 0, true, false));
    assert!(v.back_queen && !v.again);
    assert_eq!(g.queen, Queen::OnBoard);
}

#[test]
fn law_95b_not_while_a_due_is_owed() {
    let mut g = broken();
    g.stroke(st(0, 0, false, true));
    g.stroke(st(0, 0, false, false));
    let v = g.stroke(st(0, 0, true, false));
    assert!(v.back_queen);
}

#[test]
fn law_15_96_the_queen_is_covered_by_your_next_stroke_or_comes_back() {
    let mut g = broken();
    g.stroke(st(1, 0, false, false));
    let v = g.stroke(st(0, 0, true, false));
    assert!(v.again && !v.back_queen);
    assert_eq!(g.queen, Queen::Pending(0));
    let v = g.stroke(st(1, 0, false, false));
    assert!(v.covered);
    assert_eq!(g.queen, Queen::Covered(0));

    let mut g = broken();
    g.stroke(st(1, 0, false, false));
    g.stroke(st(0, 0, true, false));
    let v = g.stroke(st(0, 0, false, false));
    assert!(v.back_queen && !v.again);
    assert_eq!(g.queen, Queen::OnBoard);
}

#[test]
fn law_97a_the_queen_with_one_of_yours_is_covered() {
    let mut g = broken();
    g.stroke(st(1, 0, false, false));
    let v = g.stroke(st(1, 0, true, false));
    assert!(v.covered);
    assert_eq!(g.queen, Queen::Covered(0));
}

#[test]
fn law_97b_with_all_nine_on_the_board_one_with_her_must_still_be_covered_two_cover_her() {
    let mut g = Game::new(2, Laws::default());
    g.stroke(st(1, 0, true, false));
    assert_eq!(g.queen, Queen::Pending(0), "at the break, one with her");
    let mut g = Game::new(2, Laws::default());
    g.stroke(st(2, 0, true, false));
    assert_eq!(g.queen, Queen::Covered(0));
}

#[test]
fn law_99a_queen_and_striker_the_queen_out_and_a_due() {
    let mut g = broken();
    g.stroke(st(2, 0, false, false));
    let v = g.stroke(st(0, 0, true, true));
    assert!(v.back_queen && v.due);
    assert_eq!(v.back_white, 1);
}

#[test]
fn law_100a_covering_with_the_striker_alone_the_queen_and_a_due_come_out() {
    let mut g = broken();
    g.stroke(st(2, 0, false, false));
    g.stroke(st(0, 0, true, false));
    let v = g.stroke(st(0, 0, false, true));
    assert!(v.back_queen && v.due && !v.again);
    assert_eq!(g.queen, Queen::OnBoard);
}

#[test]
fn law_101a_covering_with_your_own_and_the_striker_the_cover_waits_a_stroke() {
    let mut g = broken();
    g.stroke(st(2, 0, false, false));
    g.stroke(st(0, 0, true, false));
    let v = g.stroke(st(1, 0, false, true));
    assert!(v.again && !v.covered);
    assert_eq!(g.queen, Queen::Pending(0));
    let v = g.stroke(st(0, 0, false, false));
    assert!(v.back_queen);
}

#[test]
fn law_52_53_the_winner_scores_their_carrommen_left_and_the_queen_if_they_covered_her() {
    let mut g = broken();
    g.on_white = 2;
    g.on_black = 5;
    g.queen = Queen::Covered(0);
    let v = g.stroke(st(2, 0, false, false));
    assert_eq!(v.won, Some((0, 5 + 3)));
    assert_eq!(g.points, [8, 0]);
    // the next board: black's seat breaks, so it has the whites
    assert_eq!(g.breaker, 1);
    assert_eq!(g.colour(g.team(1)), Colour::White);
    assert_eq!((g.on_white, g.on_black, g.queen), (9, 9, Queen::OnBoard));
}

#[test]
fn law_53c_the_loser_who_covered_the_queen_gets_nothing_for_her() {
    let mut g = broken();
    g.on_white = 1;
    g.on_black = 4;
    g.queen = Queen::Covered(1);
    let v = g.stroke(st(1, 0, false, false));
    assert_eq!(v.won, Some((0, 4)));
}

#[test]
fn law_54_no_queen_from_22_points() {
    let mut g = broken();
    g.points = [22, 0];
    g.on_white = 1;
    g.on_black = 3;
    g.queen = Queen::Covered(0);
    assert_eq!(g.stroke(st(1, 0, false, false)).won, Some((0, 3)));
}

#[test]
fn law_107a_your_last_with_the_queen_still_out_loses_by_3() {
    let mut g = broken();
    g.on_white = 1;
    g.on_black = 6;
    let v = g.stroke(st(1, 0, false, false));
    assert_eq!(v.won, Some((1, 3)));
}

#[test]
fn law_106a_their_last_with_the_queen_out_you_lose_by_yours_and_the_queen() {
    let mut g = broken();
    g.on_white = 4;
    g.on_black = 1;
    let v = g.stroke(st(0, 1, false, false));
    assert_eq!(v.won, Some((1, 4 + 3)));
}

#[test]
fn law_104a_the_queen_with_your_last_and_theirs_wins_by_3() {
    let mut g = broken();
    g.on_white = 1;
    g.on_black = 1;
    let v = g.stroke(st(1, 1, true, false));
    assert_eq!(v.won, Some((0, 3)));
}

#[test]
fn law_105a_your_last_and_theirs_with_the_queen_out_gives_them_3() {
    let mut g = broken();
    g.on_white = 1;
    g.on_black = 1;
    let v = g.stroke(st(1, 1, false, false));
    assert_eq!(v.won, Some((1, 3)));
}

#[test]
fn law_55_at_most_12_a_board() {
    let mut g = broken();
    g.on_white = 1;
    g.queen = Queen::Covered(0);
    assert_eq!(g.stroke(st(1, 0, false, false)).won, Some((0, 12)));
}

#[test]
fn law_56a_a_game_is_25_points_or_eight_boards() {
    let mut g = broken();
    g.points = [20, 3];
    g.on_white = 1;
    g.queen = Queen::Covered(0);
    g.stroke(st(1, 0, false, false));
    assert_eq!(g.winner, Some(0));

    let mut g = broken();
    g.boards = 7;
    g.points = [4, 6];
    g.on_white = 1;
    g.on_black = 9;
    g.queen = Queen::Covered(1);
    g.stroke(st(1, 0, false, false));
    assert_eq!(g.points, [13, 6]);
    assert_eq!(g.winner, Some(0));
}

#[test]
fn law_56b_level_after_eight_boards_plays_another() {
    let mut g = broken();
    g.boards = 7;
    g.points = [0, 3];
    g.on_white = 1;
    g.on_black = 3;
    g.queen = Queen::Covered(1);
    g.stroke(st(1, 0, false, false));
    assert_eq!(g.points, [3, 3]);
    assert_eq!(g.winner, None);
}

#[test]
fn law_28_49b_doubles_partners_opposite_and_the_turn_passes_right() {
    let mut g = Game::new(4, Laws::default());
    assert_eq!(g.team(0), g.team(2));
    assert_eq!(g.team(1), g.team(3));
    g.stroke(st(0, 0, false, false));
    assert_eq!(g.turn, 1);
    g.stroke(st(0, 0, false, false));
    assert_eq!(g.turn, 2);
    assert_eq!(
        g.colour(g.team(2)),
        Colour::White,
        "seat 0's partner plays the whites too"
    );
}

#[test]
fn law_49a_the_break_alternates() {
    let mut g = Game::new(4, Laws::default());
    g.breaking = false;
    g.on_white = 1;
    g.queen = Queen::Covered(0);
    g.stroke(st(1, 0, false, false));
    assert_eq!(g.breaker, 1);
    assert_eq!(g.turn, 1);
    assert!(g.breaking);
}

#[test]
fn switch_off_the_queen_is_yours_once_she_falls() {
    let mut g = Game::new(
        2,
        Laws {
            cover: false,
            ..Laws::default()
        },
    );
    g.breaking = false;
    let v = g.stroke(st(0, 0, true, false));
    assert!(v.covered && v.again);
    assert_eq!(g.queen, Queen::Covered(0));
}

#[test]
fn switch_off_the_striker_costs_nothing() {
    let mut g = Game::new(
        2,
        Laws {
            striker_due: false,
            ..Laws::default()
        },
    );
    g.breaking = false;
    g.stroke(st(2, 0, false, false));
    let v = g.stroke(st(1, 0, false, true));
    assert!(!v.due && v.again);
    assert_eq!(v.back_white, 0);
    assert_eq!(g.owed, [0, 0]);
}

#[test]
fn a_restored_game_must_be_whole() {
    let g = broken();
    assert!(g.whole());
    let mut bad = g.clone();
    bad.turn = 7;
    assert!(!bad.whole());
    let mut bad = g;
    bad.on_white = 12;
    assert!(!bad.whole());
}

#[test]
fn law_55_a_board_is_worth_at_most_12_even_with_the_striker_in() {
    let mut g = broken();
    g.on_white = 9;
    g.on_black = 1;
    // whites pocket the blacks' last with the striker, all nine of theirs and the queen still out
    let v = g.stroke(st(0, 1, false, true));
    assert_eq!(v.won, Some((1, 12)));
}

#[test]
fn switch_off_the_cover_the_queen_with_the_striker_still_comes_back() {
    let mut g = Game::new(
        2,
        Laws {
            cover: false,
            ..Laws::default()
        },
    );
    g.breaking = false;
    let v = g.stroke(st(0, 0, true, true));
    assert!(v.back_queen && v.due);
    assert_eq!(g.queen, Queen::OnBoard);
}
