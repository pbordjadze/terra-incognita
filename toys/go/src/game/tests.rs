//! A test for every rule: captures, ko, suicide, passing and the end, the count, the moves as lines.

use super::board::{Illegal, BLACK, CELLS, EMPTY, WHITE};
use super::score::{area_quick, count, Owner};
use super::*;

/// A board from a picture, top row first (X black, O white, anything else empty), `next` to play.
fn setup(rows: &[&str], next: Color, rules: Rules) -> Board {
    let size = rows.len();
    let mut b = Board::new(size, rules);
    for (r, row) in rows.iter().enumerate() {
        let y = size - 1 - r;
        for (x, ch) in row.chars().filter(|c| !c.is_whitespace()).enumerate() {
            let c = match ch {
                'X' => Color::Black,
                'O' => Color::White,
                _ => continue,
            };
            b.play_with(b.at(x, y), c, &mut |_| {});
        }
    }
    b.to_play = next;
    b.ko = None;
    b.prisoners = [0; 2];
    b
}

fn at(b: &Board, line: &str) -> u16 {
    match Move::parse(line, b.size()) {
        Some(Move::Play(x, y)) => b.at(x as usize, y as usize),
        _ => panic!("not a point: {line}"),
    }
}

#[test]
fn a_stone_with_no_liberty_is_taken() {
    let mut b = setup(
        &[".....", ".....", "..X..", ".XO..", "..X.."],
        Color::Black,
        Rules::default(),
    );
    let o = at(&b, "C2");
    assert_eq!(b.get(o), WHITE);
    assert_eq!(b.play(at(&b, "D2")), Ok(1));
    assert_eq!(b.get(o), EMPTY);
    assert_eq!(b.prisoners, [1, 0]);
}

#[test]
fn a_chain_on_the_edge_is_taken_whole() {
    let mut b = setup(
        &[".....", ".....", ".....", "XXXX.", "OOO.."],
        Color::Black,
        Rules::default(),
    );
    assert_eq!(b.play(at(&b, "D1")), Ok(3));
    assert_eq!(b.prisoners[0], 3);
    for l in ["A1", "B1", "C1"] {
        assert_eq!(b.get(at(&b, l)), EMPTY);
    }
}

#[test]
fn atari_is_seen_and_its_point_named() {
    let b = setup(
        &[".....", ".....", "..X..", ".XO..", "..X.."],
        Color::Black,
        Rules::default(),
    );
    assert_eq!(b.atari_at(at(&b, "C2")), Some(at(&b, "D2")));
    assert_eq!(b.atari_at(at(&b, "C3")), None);
}

#[test]
fn ko_cannot_be_retaken_at_once() {
    // a ko in the middle: Black takes at C3, White may not retake at once
    let mut b = setup(
        &[".....", "..XO.", ".XO.O", "..XO.", "....."],
        Color::Black,
        Rules::default(),
    );
    assert_eq!(b.play(at(&b, "D3")), Ok(1));
    let back = at(&b, "C3");
    assert_eq!(b.legal(back, Color::White), Err(Illegal::Ko));
    // a move elsewhere and the ko may be taken again
    b.play(at(&b, "A5")).unwrap();
    b.play(at(&b, "E5")).unwrap();
    assert_eq!(b.legal(back, Color::White), Ok(()));
    assert_eq!(b.play(back), Ok(1));
}

#[test]
fn ko_switched_off_retakes_at_once() {
    let mut b = setup(
        &[".....", "..XO.", ".XO.O", "..XO.", "....."],
        Color::Black,
        Rules {
            ko: false,
            no_suicide: true,
        },
    );
    b.play(at(&b, "D3")).unwrap();
    assert_eq!(b.play(at(&b, "C3")), Ok(1));
}

#[test]
fn taking_two_is_no_ko() {
    let mut b = setup(
        &["XOO..", ".XX..", ".....", ".....", "....."],
        Color::Black,
        Rules::default(),
    );
    assert_eq!(b.play(at(&b, "D5")), Ok(2));
    assert_eq!(b.ko, None);
}

#[test]
fn suicide_is_forbidden() {
    let b = setup(
        &[".X...", "X....", ".....", ".....", "....."],
        Color::White,
        Rules::default(),
    );
    assert_eq!(b.legal(at(&b, "A5"), Color::White), Err(Illegal::Suicide));
    // a group's suicide too
    let b = setup(
        &["O.X..", "XX...", ".....", ".....", "....."],
        Color::White,
        Rules::default(),
    );
    assert_eq!(b.legal(at(&b, "B5"), Color::White), Err(Illegal::Suicide));
}

#[test]
fn a_move_with_no_liberty_that_takes_is_no_suicide() {
    let mut b = setup(
        &[".XO..", "XO...", "O....", ".....", "....."],
        Color::White,
        Rules::default(),
    );
    // White A5 has no liberty of its own, but takes B5 and A4, so it stands
    assert_eq!(b.legal(at(&b, "A5"), Color::White), Ok(()));
    assert_eq!(b.play(at(&b, "A5")), Ok(2));
    assert_eq!(b.get(at(&b, "A5")), WHITE);
}

#[test]
fn suicide_switched_off_takes_your_own() {
    let mut b = setup(
        &["O.X..", "XX...", ".....", ".....", "....."],
        Color::White,
        Rules {
            ko: true,
            no_suicide: false,
        },
    );
    assert_eq!(b.legal(at(&b, "B5"), Color::White), Ok(()));
    assert_eq!(b.play(at(&b, "B5")), Ok(2));
    assert_eq!(b.get(at(&b, "A5")), EMPTY);
    assert_eq!(b.get(at(&b, "B5")), EMPTY);
    assert_eq!(b.prisoners[0], 2);
}

#[test]
fn eyes_are_seen() {
    let b = setup(
        &[".X...", "XX...", ".....", ".....", "....."],
        Color::Black,
        Rules::default(),
    );
    assert!(b.is_eye(at(&b, "A5"), Color::Black));
    assert!(!b.is_eye(at(&b, "A5"), Color::White));
    assert!(!b.is_eye(at(&b, "C3"), Color::Black));
}

#[test]
fn chains_and_liberties_agree_with_a_count() {
    // play a long random game and check every chain's atari test against counting its liberties
    let mut g = Game::new(9, Rules::default());
    let mut seed = 12345u32;
    let mut libs = Vec::new();
    for _ in 0..400 {
        let e = g.board.empties().to_vec();
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut played = false;
        for k in 0..e.len() {
            let p = e[(seed as usize + k) % e.len()];
            if g.play(g.move_at(p)).is_ok() {
                played = true;
                break;
            }
        }
        if !played {
            g.play(Move::Pass).unwrap();
        }
        for p in g.board.points() {
            let c = g.board.get(p);
            if c != BLACK && c != WHITE {
                continue;
            }
            g.board.liberties(p, 99, &mut libs);
            assert!(!libs.is_empty(), "a chain without liberties stayed");
            assert_eq!(g.board.atari_at(p).is_some(), libs.len() == 1);
            if libs.len() == 1 {
                assert_eq!(g.board.atari_at(p), Some(libs[0]));
            }
            assert_eq!(g.board.chain_stones(p).count(), g.board.chain_len(p));
        }
        let stones = g
            .board
            .points()
            .filter(|&p| g.board.get(p) != EMPTY)
            .count();
        assert_eq!(stones + g.board.empties().len(), 81);
    }
}

#[test]
fn moves_go_to_lines_and_back() {
    let g = Game::new(19, Rules::default());
    for (m, l) in [
        (Move::Play(3, 3), "D4"),
        (Move::Play(8, 0), "J1"),
        (Move::Play(18, 18), "T19"),
        (Move::Pass, "pass"),
    ] {
        assert_eq!(m.to_line(), l);
        assert_eq!(g.from_line(l), Some(m));
    }
    assert_eq!(Move::parse("i5", 19), None, "there is no I");
    for junk in [
        "", "Z4", "D0", "D20", "D", "4D", "D4x", "D-1", "passs", "D 4",
    ] {
        assert_eq!(g.from_line(junk), None, "{junk:?}");
    }
    let small = Game::new(9, Rules::default());
    assert_eq!(small.from_line("K5"), None, "off a 9x9 board");
}

#[test]
fn an_illegal_line_is_refused() {
    let mut g = Game::new(9, Rules::default());
    g.play(Move::Play(4, 4)).unwrap();
    assert_eq!(g.from_line("E5"), None, "occupied");
    assert_eq!(g.from_line("e6"), Some(Move::Play(4, 5)));
}

#[test]
fn a_game_restores_from_its_moves() {
    let mut g = Game::new(9, Rules::default());
    for l in ["E5", "C3", "G7", "pass", "D4"] {
        let m = g.from_line(l).unwrap();
        g.play(m).unwrap();
    }
    let again = Game::from_moves_line(9, Rules::default(), &[], &g.line()).unwrap();
    assert_eq!(again.moves, g.moves);
    for p in g.board.points() {
        assert_eq!(again.board.get(p), g.board.get(p));
    }
    assert!(Game::from_moves_line(9, Rules::default(), &[], "E5 E5").is_none());
    assert!(Game::replay(9, Rules::default(), &[Move::Play(9, 9)]).is_none());
}

#[test]
fn two_passes_stop_the_game_and_a_move_resumes_it() {
    let mut g = Game::new(9, Rules::default());
    g.play(Move::Play(2, 2)).unwrap();
    g.play(Move::Pass).unwrap();
    assert_eq!(g.phase(), Phase::Playing);
    g.play(Move::Pass).unwrap();
    assert_eq!(g.phase(), Phase::Stopped);
    g.play(Move::Play(6, 6)).unwrap();
    assert_eq!(g.phase(), Phase::Playing);
}

#[test]
fn territory_and_prisoners_are_counted_with_komi() {
    // a 5x5 game split down the middle: Black has columns A-B (10 points less his wall), White D-E
    let b = setup(
        &["..XO.", "..XO.", "..XO.", "..XO.", "..XO."],
        Color::Black,
        Rules::default(),
    );
    let dead = vec![false; CELLS];
    let c = count(&b, &dead, KOMI);
    assert_eq!(c.territory, [10, 5]);
    assert_eq!(c.prisoners, [0, 0]);
    assert!((c.margin() - (10.0 - 5.0 - 6.5)).abs() < 1e-6);
    assert_eq!(c.owner[at(&b, "A1") as usize], Owner::Black);
    assert_eq!(c.owner[at(&b, "E1") as usize], Owner::White);
    // by area the stones count too: 15 against 10 + 6.5
    assert!((c.area_margin() - (15.0 - 10.0 - 6.5)).abs() < 1e-6);
}

#[test]
fn dead_stones_come_off_as_prisoners() {
    let b = setup(
        &["..XO.", ".OXO.", "..XO.", "..XO.", "..XO."],
        Color::Black,
        Rules::default(),
    );
    let mut dead = vec![false; CELLS];
    dead[at(&b, "B4") as usize] = true;
    let c = count(&b, &dead, KOMI);
    assert_eq!(c.prisoners, [1, 0]);
    assert_eq!(c.territory, [10, 5]);
    assert_eq!(c.winner(), Some(Color::White));
    let c = count(&b, &dead, 0.0);
    assert_eq!(c.winner(), Some(Color::Black));
}

#[test]
fn a_jigo_is_a_draw() {
    let b = setup(
        &[".XO.", ".XO.", ".XO.", ".XO."],
        Color::Black,
        Rules::default(),
    );
    let c = count(&b, &vec![false; CELLS], 0.0);
    assert_eq!(c.territory, [4, 4]);
    assert_eq!(c.winner(), None);
}

#[test]
fn dame_is_no_ones() {
    let b = setup(
        &[
            "..X.O..", "..X.O..", "..X.O..", "..X.O..", "..X.O..", "..X.O..", "..X.O..",
        ],
        Color::Black,
        Rules::default(),
    );
    let c = count(&b, &vec![false; CELLS], 0.0);
    assert_eq!(c.territory, [14, 14]);
    assert_eq!(c.owner[at(&b, "D4") as usize], Owner::None);
    assert!(c.seki.is_empty(), "walls beside dame are not in seki");
}

#[test]
fn the_eye_of_stones_in_seki_is_not_territory() {
    // Black's inner chain (an eye at A7) and White's (an eye at E7) share one liberty, C7: whoever
    // fills it puts himself in atari and takes nothing, so both live in seki and neither eye is territory
    let b = setup(
        &[
            ".X.O.OX", "XXXOOOX", "OOOXXXX", "OOOX...", "..OX...", "..OX...", "..OX...",
        ],
        Color::Black,
        Rules::default(),
    );
    let c = count(&b, &vec![false; CELLS], 0.0);
    assert_eq!(c.owner[at(&b, "A7") as usize], Owner::None);
    assert_eq!(c.owner[at(&b, "E7") as usize], Owner::None);
    assert_eq!(c.owner[at(&b, "C7") as usize], Owner::None);
    assert!(c.seki.contains(&at(&b, "B6")));
    assert!(c.seki.contains(&at(&b, "D6")));
    assert!(
        !c.seki.contains(&at(&b, "D5")),
        "the outer wall has liberties to spare"
    );
    // the open ground beside the walls is still counted
    assert_eq!(c.owner[at(&b, "G1") as usize], Owner::Black);
    assert_eq!(c.owner[at(&b, "A1") as usize], Owner::White);
}

#[test]
fn a_race_to_take_is_not_seki() {
    // the shared liberty C5 joins either inner chain to its own wall, putting the other in atari: whoever
    // plays first takes, so neither is in seki
    let b = setup(
        &[
            ".XO.OX.", "XXOOOX.", "OX.XXX.", "OOOX...", "..OX...", "..OX...", "..OX...",
        ],
        Color::Black,
        Rules::default(),
    );
    let c = count(&b, &vec![false; CELLS], 0.0);
    assert!(c.seki.is_empty(), "{:?}", c.seki);
}

#[test]
fn a_stone_that_one_move_joins_home_is_not_in_seki() {
    // Black's lone E1 has two liberties, D1 and the dame E2 beside White's F2; Black filling E2 joins it
    // to the wall, so it is no seki, and the territory beside it is still Black's
    let b = setup(
        &[
            "...XO..", "...XO..", "...XO..", "...XO..", "...XO..", "...X.O.", "....XO.",
        ],
        Color::Black,
        Rules::default(),
    );
    let c = count(&b, &vec![false; CELLS], 0.0);
    assert!(c.seki.is_empty(), "{:?}", c.seki);
    assert_eq!(c.owner[at(&b, "D1") as usize], Owner::Black);
    assert_eq!(c.owner[at(&b, "A1") as usize], Owner::Black);
}

#[test]
fn a_playout_count_sees_eyes_and_stones() {
    let b = setup(
        &[".X.O.", "XX.OO", ".XO..", "XXO.O", ".XOO."],
        Color::Black,
        Rules::default(),
    );
    // Black: 7 stones and A5, A3, A1; White: 8 stones and E5, D3, E3, D2, E1; C5 and C4 are no one's
    assert_eq!(area_quick(&b), (7 + 3) - (8 + 5));
}
