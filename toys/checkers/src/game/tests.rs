//! A test for every rule (APCA's rules of play, SOURCES.md), and straight checkers' perft from the opening.

use super::board::{col, row, Position, Side};
use super::moves::{self, Move, Rules};
use super::{Draw, End, Game};

/// A position from square numbers (1 to 32) as players write them.
fn pos(bm: &[usize], bk: &[usize], wm: &[usize], wk: &[usize], to: Side) -> Position {
    let mask = |v: &[usize]| v.iter().fold(0u32, |m, &n| m | 1 << (n - 1));
    Position {
        pieces: [mask(bm) | mask(bk), mask(wm) | mask(wk)],
        kings: mask(bk) | mask(wk),
        to_move: to,
    }
}

fn lines(p: &Position, r: Rules) -> Vec<String> {
    let mut v = Vec::new();
    moves::legal(p, &r, &mut v);
    let mut l: Vec<String> = v.iter().map(Move::to_line).collect();
    l.sort();
    l
}

fn game_at(p: Position, r: Rules) -> Game {
    Game::from_position(r, p)
}

fn perft(p: &Position, r: &Rules, d: u32) -> u64 {
    if d == 0 {
        return 1;
    }
    let mut v = Vec::new();
    moves::legal(p, r, &mut v);
    if d == 1 {
        return v.len() as u64;
    }
    v.iter().map(|m| perft(&moves::apply(p, m), r, d - 1)).sum()
}

#[test]
fn the_board_is_numbered_as_players_number_it() {
    // square 1 on Black's back row, second column; 29 White's single corner; 32 and 28 White's double corner
    assert_eq!((row(0), col(0)), (0, 1));
    assert_eq!((row(28), col(28)), (7, 0));
    assert_eq!((row(31), col(31)), (7, 6));
    assert_eq!((row(27), col(27)), (6, 7));
    // the near-left corner (row 7, column 0) is dark: APCA Rule 2
    assert_eq!(super::board::at(7, 0), 28);
    assert!(Position::start().whole());
}

#[test]
fn black_opens_with_seven_moves() {
    let l = lines(&Position::start(), Rules::POOL);
    assert_eq!(
        l,
        ["10-14", "10-15", "11-15", "11-16", "12-16", "9-13", "9-14"]
    );
    assert_eq!(Position::start().to_move, Side::Black);
}

#[test]
fn straight_checkers_perft_from_the_opening() {
    // the published counts for 8×8 checkers with forced captures
    let p = Position::start();
    let want = [7, 49, 302, 1469, 7361, 36768];
    for (d, &w) in want.iter().enumerate() {
        assert_eq!(
            perft(&p, &Rules::STRAIGHT, d as u32 + 1),
            w,
            "depth {}",
            d + 1
        );
    }
}

#[test]
fn pool_and_straight_agree_until_a_man_could_jump_back() {
    // the first two moves each can hold no backward jump or king: the trees are the same
    let p = Position::start();
    assert_eq!(perft(&p, &Rules::POOL, 4), perft(&p, &Rules::STRAIGHT, 4));
}

#[test]
fn a_man_moves_forward_only() {
    // a white man on 22 steps to 17 or 18, never back to 25 or 26
    let p = pos(&[1], &[], &[22], &[], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["22-17", "22-18"]);
}

#[test]
fn captures_are_forced() {
    // White on 22 must take Black's 18; its other man may not move
    let p = pos(&[18], &[], &[22, 30], &[], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["22x15"]);
}

#[test]
fn without_forced_captures_a_quiet_move_may_be_played() {
    let p = pos(&[18], &[], &[22, 30], &[], Side::White);
    let r = Rules {
        forced: false,
        ..Rules::POOL
    };
    let l = lines(&p, r);
    assert!(l.contains(&"22x15".to_string()));
    assert!(l.contains(&"30-26".to_string()));
}

#[test]
fn men_capture_backwards_in_pool_only() {
    // a white man on 14 with a black man behind it on 18 and 22 empty
    let p = pos(&[18, 1], &[], &[14], &[], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["14x23"]);
    let l = lines(&p, Rules::STRAIGHT);
    assert!(l.iter().all(|m| m.contains('-')));
}

#[test]
fn a_jump_goes_on_to_the_end() {
    // White's man on 27 jumps 23 to 18, and must jump on over 14 to 9
    let p = pos(&[23, 14], &[], &[27], &[], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["27x18x9"]);
    assert_eq!(lines(&p, Rules::STRAIGHT), ["27x18x9"]);
}

#[test]
fn which_way_to_jump_is_the_players_but_not_the_most() {
    // from 22: over 18 to 15 and stop, or over 17 to 13 and over 9 to 6; no rule of the most
    let p = pos(&[18, 17, 9], &[], &[22], &[], Side::White);
    let l = lines(&p, Rules::STRAIGHT);
    assert_eq!(l, ["22x13x6", "22x15"]);
}

#[test]
fn a_flying_king_moves_the_whole_diagonal() {
    // a white king alone in the single corner: the long diagonal runs 25, 22, 18, 15, 11, 8, 4
    let p = pos(&[], &[], &[], &[29], Side::White);
    let flying = lines(&p, Rules::POOL);
    assert_eq!(flying.len(), 7);
    let short = lines(&p, Rules::STRAIGHT);
    assert_eq!(short, ["29-25"]);
}

#[test]
fn a_flying_king_captures_from_afar_and_lands_anywhere_beyond() {
    // king on 29, a black man on 15 with 11, 8, 4 empty beyond: three landings
    let p = pos(&[15, 3], &[], &[], &[29], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["29x11", "29x4", "29x8"]);
    // short kings: no capture at all from that far
    assert!(lines(&p, Rules::STRAIGHT).iter().all(|m| m.contains('-')));
}

#[test]
fn a_flying_king_must_land_where_the_jump_goes_on() {
    // the king on 29 over 15: of the landings 11, 8 and 4 only 11 lets it go on, over 7 to 2
    let p = pos(&[15, 7], &[], &[], &[29], Side::White);
    assert_eq!(lines(&p, Rules::POOL), ["29x11x2"]);
}

#[test]
fn a_taken_piece_stays_until_the_jump_is_done() {
    // a flying king among four men: no jump takes a piece twice or lands on a taken one
    let p = pos(&[6, 14, 15, 23], &[], &[], &[1], Side::White);
    let mut v = Vec::new();
    moves::legal(&p, &Rules::POOL, &mut v);
    for m in &v {
        assert_eq!(m.taken & p.pieces[0], m.taken);
        assert_eq!(
            m.taken.count_ones() as usize,
            m.len as usize - 1,
            "{}",
            m.to_line()
        );
        for &s in &m.stops()[1..] {
            assert_eq!(m.taken & (1 << s), 0);
        }
    }
    assert!(!v.is_empty());
}

#[test]
fn a_man_jumping_through_the_king_row_goes_on_uncrowned() {
    // White's man on 10 jumps 7 onto Black's back row at 3, and must jump on, backward, over 8 to 12
    let p = pos(&[7, 8], &[], &[10], &[], Side::White);
    let mut v = Vec::new();
    moves::legal(&p, &Rules::POOL, &mut v);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].to_line(), "10x3x12");
    assert!(
        !v[0].crowns,
        "it went on through the king row, so it is not crowned"
    );
    // and one that ends on the king row is crowned
    let p = pos(&[7], &[], &[10], &[], Side::White);
    let mut v = Vec::new();
    moves::legal(&p, &Rules::POOL, &mut v);
    assert_eq!(v[0].to_line(), "10x3");
    assert!(v[0].crowns);
}

#[test]
fn in_straight_checkers_a_crowning_ends_the_move() {
    // the same: crowned on 3, it can't go on (a man captures forward only, and a king made this move waits)
    let p = pos(&[7, 8], &[], &[10], &[], Side::White);
    let mut v = Vec::new();
    moves::legal(&p, &Rules::STRAIGHT, &mut v);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].to_line(), "10x3");
    assert!(v[0].crowns);
    let after = moves::apply(&p, &v[0]);
    assert!(after.is_king(2));
}

#[test]
fn a_quiet_move_to_the_far_row_crowns() {
    let p = pos(&[30], &[], &[5], &[], Side::White);
    let mut v = Vec::new();
    moves::legal(&p, &Rules::POOL, &mut v);
    let m = v.iter().find(|m| m.to_line() == "5-1").unwrap();
    assert!(m.crowns);
}

#[test]
fn no_move_left_loses() {
    // Black's last man taken
    let mut g = game_at(pos(&[18], &[], &[22], &[], Side::White), Rules::POOL);
    let m = g.from_line("22x15").unwrap();
    assert!(g.play(&m));
    assert_eq!(g.end, Some(End::Won(Side::White)));
    // blocked: a black man on 28 (row 6, right edge) facing a white man on 32 that can't be jumped
    let g = game_at(pos(&[28], &[], &[32], &[], Side::Black), Rules::POOL);
    assert_eq!(g.end, Some(End::Won(Side::White)));
}

#[test]
fn the_third_repetition_draws() {
    let mut g = game_at(pos(&[], &[29], &[], &[3], Side::Black), Rules::POOL);
    let walk = [
        "29-25", "3-7", "25-29", "7-3", "29-25", "3-7", "25-29", "7-3",
    ];
    for (i, l) in walk.iter().enumerate() {
        let m = g.from_line(l).unwrap_or_else(|| panic!("{l}"));
        assert!(g.play(&m));
        if i < walk.len() - 1 {
            assert_eq!(g.end, None, "after {l}");
        }
    }
    assert_eq!(g.end, Some(End::Drawn(Draw::Repetition)));
}

#[test]
fn thirty_moves_each_with_nothing_taken_draws() {
    let mut g = game_at(pos(&[], &[1, 2], &[], &[31, 32], Side::Black), Rules::POOL);
    g.quiet = 2 * super::COUNT_MOVES - 1;
    let m = g.legal()[0];
    g.play(&m);
    assert!(matches!(g.end, Some(End::Drawn(_))));
}

#[test]
fn a_lone_king_that_lasts_thirteen_moves_draws() {
    let mut g = game_at(pos(&[], &[1], &[], &[30, 31, 32], Side::Black), Rules::POOL);
    assert_eq!(g.lone_side(), Some(Side::Black));
    g.lone = super::LONE_MOVES - 1;
    // the lone king's move (one that isn't taken at once)
    let m = *g.legal().iter().find(|m| !m.is_capture()).expect("a move");
    g.play(&m);
    assert_eq!(g.end, Some(End::Drawn(Draw::Thirteen)));
}

#[test]
fn moves_are_written_and_read_as_players_write_them() {
    let mut g = Game::new(Rules::POOL);
    let m = g.from_line("11-15").unwrap();
    assert_eq!(m.to_line(), "11-15");
    assert!(g.play(&m));
    for junk in [
        "", "11", "11-", "0-4", "33-1", "11-15-19", "a-b", "11--15", "9-14x",
    ] {
        assert!(g.from_line(junk).is_none(), "{junk:?}");
    }
    // White's move now: 11-15 is not White's
    assert!(g.from_line("11-15").is_none());
    assert!(g.from_line("22-18").is_some());
}

#[test]
fn a_jump_reads_by_its_ends_when_only_one_jump_does_that() {
    let g = game_at(pos(&[23, 14], &[], &[27], &[], Side::White), Rules::POOL);
    assert_eq!(g.from_line("27x9").unwrap().to_line(), "27x18x9");
    assert_eq!(g.from_line("27x18x9").unwrap().to_line(), "27x18x9");
    assert!(g.from_line("27-18").is_none());
}

#[test]
fn a_game_restores_from_its_moves() {
    let mut g = Game::new(Rules::POOL);
    for _ in 0..40 {
        if g.end.is_some() {
            break;
        }
        let m = g.legal()[g.played.len() % g.legal().len()];
        g.play(&m);
    }
    let back = Game::restore(Rules::POOL, &g.lines()).expect("restores");
    assert_eq!(back.pos, g.pos);
    assert_eq!(back.end, g.end);
    let mut bad = g.lines();
    bad.insert(3, "1-5".into());
    assert!(Game::restore(Rules::POOL, &bad).is_none());
}

#[test]
fn an_illegal_move_is_refused() {
    let mut g = Game::new(Rules::POOL);
    let mut m = g.legal()[0];
    m.stops[1] = 20;
    assert!(!g.play(&m));
    assert!(g.played.is_empty());
}

#[test]
fn a_switch_after_the_end_leaves_the_game_decided() {
    // blocked, and lost: a rule switched on or off now is for the next game
    let mut g = game_at(pos(&[28], &[], &[32], &[], Side::Black), Rules::POOL);
    assert_eq!(g.end, Some(End::Won(Side::White)));
    g.set_rules(Rules::STRAIGHT);
    assert_eq!(g.end, Some(End::Won(Side::White)));
    assert!(g.legal().is_empty());
    g.set_rules(Rules::POOL);
    assert_eq!(g.end, Some(End::Won(Side::White)));
}
