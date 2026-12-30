//! Every rule has a test: the perft counts from the Chess Programming Wiki's positions, then each piece's law,
//! the switches, the endings and the move lines.

use super::movegen::{legal, legal_from, perft};
use super::*;

fn pos(fen: &str) -> Position {
    Position::from_fen(fen).expect("a whole position")
}

fn p(name: &str) -> usize {
    let b = name.as_bytes();
    (b[1] - b'0') as usize * FILES + (b[0] - b'a') as usize
}

fn targets(ps: &Position, from: &str) -> Vec<String> {
    let mut v: Vec<String> = legal_from(ps, p(from))
        .iter()
        .map(|m| point_name(m.to as usize))
        .collect();
    v.sort();
    v
}

#[test]
fn perft_from_the_opening() {
    let mut s = Position::start();
    assert_eq!(perft(&mut s, 1), 44);
    assert_eq!(perft(&mut s, 2), 1_920);
    assert_eq!(perft(&mut s, 3), 79_666);
    assert_eq!(s, Position::start(), "make and unmake leave it as it was");
}

#[test]
#[ignore = "slow in debug: cargo test --release -p xiangqi -- --ignored"]
fn perft_from_the_opening_depth_4() {
    assert_eq!(perft(&mut Position::start(), 4), 3_290_240);
}

#[test]
fn perft_from_the_wikis_other_positions() {
    let cases: [(&str, [u64; 3]); 5] = [
        (
            "r1ea1a3/4kh3/2h1e4/pHp1p1p1p/4c4/6P2/P1P2R2P/1CcC5/9/2EAKAE2 w",
            [38, 1_128, 43_929],
        ),
        (
            "1ceak4/9/h2a5/2p1p3p/5cp2/2h2H3/6PCP/3AE4/2C6/3A1K1H1 w",
            [7, 281, 8_620],
        ),
        (
            "5a3/3k5/3aR4/9/5r3/5h3/9/3A1A3/5K3/2EC2E2 w",
            [25, 424, 9_850],
        ),
        ("C1hHk4/9/9/9/9/9/h1pp5/E3C4/9/3A1K3 w", [28, 222, 6_241]),
        ("2e1ka3/9/e3H4/4h4/9/9/9/4C4/2p6/2EK5 w", [21, 195, 3_883]),
    ];
    for (fen, want) in cases {
        let mut s = pos(fen);
        for (d, &n) in want.iter().enumerate() {
            assert_eq!(perft(&mut s, d as u32 + 1), n, "{fen} at depth {}", d + 1);
        }
    }
}

#[test]
fn the_fen_reads_back() {
    let s = Position::start();
    assert_eq!(s.fen(), START);
    assert_eq!(pos(&s.fen()), s);
    assert!(
        Position::from_fen("9/9/9/9/9/9/9/9/9/9 w").is_none(),
        "no generals"
    );
    assert!(
        Position::from_fen("4k4/9/9/9/9/9/9/9/9/K8 w").is_none(),
        "a general out of its palace"
    );
    assert!(Position::from_fen("junk").is_none());
}

#[test]
fn the_general_keeps_to_its_palace() {
    // the red general on d0: up, right, never left out of the palace
    let s = pos("5k3/9/9/9/9/9/9/9/9/3K5 w");
    assert_eq!(targets(&s, "d0"), ["d1", "e0"]);
}

#[test]
fn advisors_go_diagonally_in_the_palace() {
    let s = pos("4k4/9/9/9/9/9/9/9/4A4/3K5 w");
    assert_eq!(targets(&s, "e1"), ["d2", "f0", "f2"]);
}

#[test]
fn the_elephant_is_blocked_at_its_eye() {
    // c0's elephant: e2 is two points diagonally, d1 its eye
    let open = pos("3k5/9/9/9/9/9/9/9/9/2E1K4 w");
    assert_eq!(targets(&open, "c0"), ["a2", "e2"]);
    let blocked = pos("3k5/9/9/9/9/9/9/9/3P5/2E1K4 w");
    assert_eq!(targets(&blocked, "c0"), ["a2"]);
    let mut off = blocked.clone();
    off.laws.elephant_eye = false;
    assert_eq!(
        targets(&off, "c0"),
        ["a2", "e2"],
        "the switch off, it steps over"
    );
}

#[test]
fn the_elephant_never_crosses_the_river() {
    let s = pos("3k5/9/9/9/9/2E6/9/9/9/4K4 w");
    assert_eq!(targets(&s, "c4"), ["a2", "e2"]);
}

#[test]
fn the_horse_is_hobbled_at_its_leg() {
    let open = pos("3k5/9/9/9/9/9/9/9/9/1H2K4 w");
    assert_eq!(targets(&open, "b0"), ["a2", "c2", "d1"]);
    // a piece on b1 hobbles both forward jumps
    let hobbled = pos("3k5/9/9/9/9/9/9/9/1P7/1H2K4 w");
    assert_eq!(targets(&hobbled, "b0"), ["d1"]);
    let mut off = hobbled.clone();
    off.laws.horse_leg = false;
    assert_eq!(targets(&off, "b0"), ["a2", "c2", "d1"]);
}

#[test]
fn the_chariot_slides_and_takes_the_first() {
    let s = pos("3k5/9/9/9/9/9/9/9/9/R2hK4 w");
    // along the rank to the horse on d0 (taken), up the a file
    let t = targets(&s, "a0");
    assert!(t.contains(&"d0".into()) && t.contains(&"b0".into()) && t.contains(&"a9".into()));
    assert!(!t.contains(&"e0".into()));
}

#[test]
fn the_cannon_takes_only_over_one_screen() {
    // b2's cannon, black soldiers on b6 (a screen) and b8 (taken over it); b4 empty
    let s = pos("4k4/1p7/9/1p7/9/9/9/1C7/9/3K5 w");
    let t = targets(&s, "b2");
    assert!(t.contains(&"b8".into()), "over the screen");
    assert!(!t.contains(&"b6".into()), "not the screen itself");
    assert!(t.contains(&"b5".into()) && !t.contains(&"b7".into()));
    let mut off = s.clone();
    off.laws.cannon_screen = false;
    let t = targets(&off, "b2");
    assert!(
        t.contains(&"b6".into()) && !t.contains(&"b8".into()),
        "the switch off, it takes as a chariot"
    );
}

#[test]
fn the_soldier_moves_sideways_only_across_the_river() {
    let home = pos("4k4/9/9/9/9/9/4P4/9/9/3K5 w");
    assert_eq!(targets(&home, "e3"), ["e4"]);
    let across = pos("4k4/9/9/9/4P4/9/9/9/9/3K5 w");
    assert_eq!(targets(&across, "e5"), ["d5", "e6", "f5"], "never back");
}

#[test]
fn the_generals_may_not_face() {
    // the red chariot on e4 is all that stands between the generals: it can't leave the file
    let s = pos("4k4/9/9/9/9/4R4/9/9/9/4K4 w");
    let t = targets(&s, "e4");
    assert!(
        t.iter().all(|x| x.starts_with('e')),
        "pinned to the file: {t:?}"
    );
    let mut off = s.clone();
    off.laws.flying_general = false;
    assert!(
        targets(&off, "e4").contains(&"a4".into()),
        "the switch off, it may go"
    );
    // and a general can't step onto the open file
    let g = pos("3k5/9/9/9/9/9/9/9/9/4K4 w");
    assert!(!targets(&g, "e0").contains(&"d0".into()));
}

#[test]
fn mate_ends_it() {
    // two chariots: one on the ninth rank, one guarding the eighth
    let mut g = Game::from_position(pos("4k4/R8/9/9/9/9/9/9/9/1R1K5 w"));
    g.line("b0b9").unwrap();
    assert_eq!(g.end, Some(End::Mate { winner: Side::Red }));
}

#[test]
fn stalemate_is_a_loss() {
    // the black general on d9: d8 is the soldier's, e9 would face the red general
    let s = pos("3k5/9/3P5/9/9/9/9/9/9/4K4 b");
    assert!(!super::movegen::in_check(&s, Side::Black));
    assert!(legal(&s).is_empty());
    // one move to it: the soldier steps up and Black has none left
    let mut g2 = Game::from_position(pos("3k5/9/9/3P5/9/9/9/9/9/4K4 w"));
    g2.line("d6d7").unwrap();
    assert_eq!(g2.end, Some(End::Stalemate { winner: Side::Red }));
}

#[test]
fn perpetual_check_loses() {
    let mut g = Game::from_position(pos("9/4k4/R8/9/9/9/9/9/9/5K3 w"));
    for m in [
        "a7a8", "e8e9", "a8a9", "e9e8", "a9a8", "e8e9", "a8a9", "e9e8", "a9a8",
    ] {
        assert!(g.end.is_none(), "over before {m}");
        g.line(m).unwrap();
    }
    assert_eq!(
        g.end,
        Some(End::PerpetualCheck {
            winner: Side::Black
        })
    );
}

#[test]
fn perpetual_chase_loses() {
    // a red chariot following an unprotected black horse between two points
    let mut g = Game::from_position(pos("4k4/9/9/9/h8/9/9/9/9/R4K3 b"));
    for m in [
        "a5b7", "a0b0", "b7a5", "b0a0", "a5b7", "a0b0", "b7a5", "b0a0",
    ] {
        assert!(g.end.is_none(), "over before {m}");
        g.line(m).unwrap();
    }
    assert_eq!(
        g.end,
        Some(End::PerpetualChase {
            winner: Side::Black
        })
    );
}

#[test]
fn repetition_by_neither_is_drawn() {
    let mut g = Game::default();
    for m in [
        "b0c2", "b9c7", "c2b0", "c7b9", "b0c2", "b9c7", "c2b0", "c7b9",
    ] {
        g.line(m).unwrap();
    }
    assert_eq!(g.end, Some(End::Repetition));
}

#[test]
fn moves_read_and_write_as_iccs() {
    let mut g = Game::default();
    assert_eq!(g.line("h2e2").unwrap().mv.to_line(), "h2e2");
    assert_eq!(g.line("H9G7").unwrap().mv.to_line(), "h9g7", "any case");
    assert_eq!(
        g.line("h2e2"),
        Err(Refused::Illegal),
        "Red's cannon isn't on h2 now and it's Red's turn"
    );
    assert_eq!(g.line("zz99"), Err(Refused::Unreadable));
    assert_eq!(g.line(""), Err(Refused::Unreadable));
    assert_eq!(g.line("e3e3"), Err(Refused::Unreadable));
    assert_eq!(
        g.line("a0a5"),
        Err(Refused::Illegal),
        "the chariot can't pass its soldier"
    );
}

#[test]
fn a_game_restores_from_its_moves() {
    let mut g = Game::default();
    for m in ["h2e2", "h9g7", "h0g2", "i9h9", "i0h0", "b7b3"] {
        g.line(m).unwrap();
    }
    let back = Game::from_lines(Laws::default(), &g.lines()).expect("restores");
    assert_eq!(back.pos, g.pos);
    assert_eq!(back.lines(), g.lines());
    assert!(
        Game::from_lines(Laws::default(), "h2e2 h2e2").is_none(),
        "an illegal move refuses it all"
    );
    assert!(Game::from_lines(Laws::default(), "h2e2 nonsense").is_none());
}

#[test]
fn red_moves_first_and_the_opening_has_44() {
    let g = Game::default();
    assert_eq!(g.pos.side, Side::Red);
    assert_eq!(g.legal().len(), 44);
}
