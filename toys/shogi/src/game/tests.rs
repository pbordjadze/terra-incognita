//! Every rule its test, and perft counts from the standard positions (the counts every shogi program's
//! move generator is checked against).

use super::*;

fn pos(sfen: &str) -> Position {
    parse_sfen(sfen).expect("a good sfen")
}

fn lines(p: &mut Position) -> Vec<String> {
    let mut v: Vec<String> = p.legal_moves().iter().map(Move::to_line).collect();
    v.sort();
    v
}

#[test]
fn perft_from_the_start() {
    let mut p = Position::start(Rules::default());
    assert_eq!(p.perft(1), 30);
    assert_eq!(p.perft(2), 900);
    assert_eq!(p.perft(3), 25_470);
}

#[test]
fn perft_from_the_start_depth_four() {
    let mut p = Position::start(Rules::default());
    assert_eq!(p.perft(4), 719_731);
}

#[test]
fn perft_matsuri() {
    // the "matsuri" position, rich in drops and promotions
    let mut p = pos("l6nl/5+P1gk/2np1S3/p1p4Pp/3P2Sp1/1PPb2P1P/P5GS1/R8/LN4bKL w RGgsn5p 1");
    assert_eq!(p.perft(1), 207);
    assert_eq!(p.perft(2), 28_684);
    assert_eq!(p.perft(3), 4_809_015);
}

#[test]
fn the_most_moves_known() {
    let mut p = pos("R8/2K1S1SSk/4B4/9/9/9/9/9/1L1L1L3 b RBGSNLP3g3n17p 1");
    assert_eq!(p.legal_moves().len(), 593);
}

#[test]
fn sfen_round_trips() {
    for s in [
        START_SFEN,
        "l6nl/5+P1gk/2np1S3/p1p4Pp/3P2Sp1/1PPb2P1P/P5GS1/R8/LN4bKL w RGgsn5p 1",
    ] {
        assert_eq!(pos(s).sfen(), s);
    }
    assert!(parse_sfen("junk").is_none());
    assert!(parse_sfen("9/9/9 b - 1").is_none());
    assert!(parse_sfen("k8/9/9/9/9/9/9/9/K7K b - 1").is_none());
}

#[test]
fn a_move_as_text_and_back() {
    let mut p = Position::start(Rules::default());
    let m = Move::from_line(&mut p, "7g7f").expect("the pawn push");
    assert_eq!(m.to_line(), "7g7f");
    for junk in [
        "", "7g7e", "7c7d", "P*5e", "zzzz", "7g7f++", "p*5e", "7g7f+", "K*5e", "0a1b",
    ] {
        assert!(Move::from_line(&mut p, junk).is_none(), "{junk}");
    }
    let mut q = pos("4k4/9/9/9/9/9/9/9/4K4 b P 1");
    assert!(Move::from_line(&mut q, "P*5e").is_some());
    let mut r = pos("4k4/9/9/9/9/9/9/1B7/4K4 b - 1");
    assert_eq!(
        Move::from_line(&mut r, "8h2b+").map(|m| m.to_line()),
        Some("8h2b+".into())
    );
}

#[test]
fn a_game_restores_from_its_moves() {
    let moves = ["7g7f", "3c3d", "8h2b+", "3a2b", "B*4e"];
    let g = Game::from_lines(Rules::default(), &moves).expect("a real opening");
    assert_eq!(g.lines(), moves);
    assert_eq!(g.pos.hands[0], [0; 7]);
    assert_eq!(g.pos.hands[1][5], 1, "white holds the bishop it took");
    assert!(Game::from_lines(Rules::default(), &["7g7f", "7g7f"]).is_none());
    assert!(Game::from_lines(Rules::default(), &["7g7f", "junk"]).is_none());
}

#[test]
fn pieces_move_as_the_rules_say() {
    // a lone black piece of each kind on 5e, both kings far away
    let cases = [
        ("P", 1),
        ("L", 4),
        ("N", 2),
        ("S", 5),
        ("G", 6),
        ("B", 16),
        ("R", 16),
        ("+P", 6),
        ("+B", 20),
        ("+R", 20),
    ];
    for (piece, n) in cases {
        let mut p = pos(&format!("1k7/9/9/9/4{piece}4/9/9/9/7K1 b - 1"));
        let mut to: Vec<u8> = p
            .legal_moves()
            .into_iter()
            .filter(|m| m.from == From::Board(sq_at(4, 4).unwrap()))
            .map(|m| m.to)
            .collect();
        to.dedup();
        let from_5e = to.len();
        assert_eq!(from_5e, n, "{piece}");
    }
}

#[test]
fn a_knight_jumps_and_a_lance_is_blocked() {
    let mut p = pos("4k4/9/9/9/9/9/3ppp3/4L4/1N2K4 b - 1");
    let l = lines(&mut p);
    assert!(l.contains(&"8i9g".to_string()) && l.contains(&"8i7g".to_string()));
    assert!(l.contains(&"5h5g".to_string()));
    assert!(!l.iter().any(|m| m.starts_with("5h5f")));
}

#[test]
fn a_captured_piece_goes_to_the_hand_unpromoted() {
    let mut p = pos("4k4/9/9/9/4+r4/4G4/9/9/4K4 b - 1");
    let m = Move::from_line(&mut p, "5f5e").expect("the gold takes the dragon");
    p.make(m);
    assert_eq!(p.hands[0][6], 1, "a rook in hand");
    let m = Move::from_line(&mut p, "5a5b").expect("a king move");
    p.make(m);
    assert!(
        Move::from_line(&mut p, "R*1a").is_some(),
        "dropped unpromoted"
    );
}

#[test]
fn without_drops_a_capture_leaves_the_game() {
    let rules = Rules {
        drops: false,
        ..Rules::default()
    };
    let mut p = pos("4k4/9/9/9/4p4/4G4/9/9/4K4 b P 1");
    p.rules = rules;
    let m = Move::from_line(&mut p, "5f5e").expect("the gold takes");
    let u = p.make(m);
    assert_eq!(p.hands[0][0], 1, "only the pawn it already had");
    p.unmake(m, u);
    assert!(
        p.legal_moves().iter().all(|m| !m.is_drop()),
        "and nothing is dropped"
    );
}

#[test]
fn no_two_pawns_on_a_file() {
    let mut p = pos("4k4/9/9/9/9/9/4P4/9/4K4 b P 1");
    assert!(Move::from_line(&mut p, "P*5d").is_none(), "nifu");
    assert!(Move::from_line(&mut p, "P*4d").is_some());
    // a promoted pawn doesn't count
    let mut q = pos("4k4/9/9/9/9/9/4+P4/9/4K4 b P 1");
    assert!(Move::from_line(&mut q, "P*5d").is_some());
    p.rules.two_pawns = false;
    assert!(Move::from_line(&mut p, "P*5d").is_some(), "switched off");
}

#[test]
fn no_pawn_dropped_to_mate() {
    // the white king on 1a, hemmed by its own lance on 2a; the gold on 2c guards 1b
    let mut p = pos("7lk/9/7G1/9/9/9/9/9/K8 b P 1");
    assert!(Move::from_line(&mut p, "P*1b").is_none(), "uchifuzume");
    // a pawn pushed to mate is fine
    let mut q = pos("7lk/9/7GP/9/9/9/9/9/K8 b - 1");
    let m = Move::from_line(&mut q, "1c1b").expect("the push");
    let mut g = Game::from_position(q);
    assert!(g.play(m));
    assert_eq!(
        g.end(),
        Some(End::Mate {
            winner: Color::Black
        })
    );
    // a pawn drop that checks but doesn't mate is fine
    let mut r = pos("8k/9/9/9/9/9/9/9/K8 b P 1");
    assert!(Move::from_line(&mut r, "P*1b").is_some());
    p.rules.two_pawns = false;
    assert!(Move::from_line(&mut p, "P*1b").is_some(), "switched off");
}

#[test]
fn nothing_dropped_where_it_could_never_move() {
    let mut p = pos("4k4/9/9/9/9/9/9/9/4K4 b PLN 1");
    let l = lines(&mut p);
    for bad in ["P*1a", "L*9a", "N*5a", "N*5b"] {
        assert!(!l.contains(&bad.to_string()), "{bad}");
    }
    for good in ["P*1b", "L*9b", "N*5c"] {
        assert!(l.contains(&good.to_string()), "{good}");
    }
    // white's far ranks are i and h
    let mut w = pos("4k4/9/9/9/9/9/9/9/4K4 w pln 1");
    let l = lines(&mut w);
    assert!(!l.contains(&"P*1i".to_string()) && !l.contains(&"N*1h".to_string()));
    p.rules.forced = false;
    assert!(lines(&mut p).contains(&"N*1a".to_string()), "switched off");
}

#[test]
fn promotion_where_it_may_and_must() {
    // a pawn reaching the last rank must promote; a knight reaching the last two
    let mut p = pos("4k4/P8/9/2N6/9/9/9/9/4K4 b - 1");
    let l = lines(&mut p);
    assert!(l.contains(&"9b9a+".to_string()) && !l.contains(&"9b9a".to_string()));
    assert!(l.contains(&"7d8b+".to_string()) && !l.contains(&"7d8b".to_string()));
    // a silver may choose, entering the zone or leaving it
    let mut s = pos("4k4/9/9/4S4/9/9/9/9/K8 b - 1");
    let l = lines(&mut s);
    assert!(l.contains(&"5d5c+".to_string()) && l.contains(&"5d5c".to_string()));
    let mut out = pos("4k4/9/4S4/9/9/9/9/9/K8 b - 1");
    let l = lines(&mut out);
    assert!(l.contains(&"5c4d+".to_string()) && l.contains(&"5c4d".to_string()));
    // gold and king never promote; nothing promotes outside the zone
    let mut g = pos("4k4/9/9/4G4/9/9/9/9/K8 b - 1");
    assert!(lines(&mut g).iter().all(|m| !m.ends_with('+')));
    p.rules.forced = false;
    assert!(lines(&mut p).contains(&"9b9a".to_string()), "switched off");
}

#[test]
fn the_king_is_never_left_in_check() {
    // the black king on 5i in check from a lance on 5a; the gold must block or the king step aside
    let mut p = pos("4l4/9/9/9/9/9/9/3G5/4K4 b - 1");
    for m in p.legal_moves() {
        let mut q = p.clone();
        q.make(m);
        assert!(
            !q.attacked(q.king(Color::Black).unwrap(), Color::White),
            "{}",
            m.to_line()
        );
    }
    assert!(lines(&mut p).contains(&"6h5h".to_string()));
}

#[test]
fn mate_ends_the_game() {
    // a gold dropped on 5b, guarded by the pawn on 5c, mates the king on 5a
    let mut g = Game::from_position(pos("3pkp3/9/4P4/9/9/9/9/9/4K4 b G 1"));
    let m = Move::from_line(&mut g.pos, "G*5b").expect("the drop");
    assert!(g.play(m));
    assert_eq!(
        g.end(),
        Some(End::Mate {
            winner: Color::Black
        })
    );
    assert!(!g.play(m), "nothing after the end");
}

#[test]
fn the_fourth_repetition_is_sennichite() {
    let cycle = ["5i4h", "5a4b", "4h5i", "4b5a"];
    let moves: Vec<&str> = cycle.iter().cycle().take(11).copied().collect();
    let g = Game::from_lines(Rules::default(), &moves).expect("king walks");
    assert_eq!(g.end(), None, "three times is not yet");
    let moves: Vec<&str> = cycle.iter().cycle().take(12).copied().collect();
    let g = Game::from_lines(Rules::default(), &moves).expect("king walks");
    assert_eq!(g.end(), Some(End::Repetition));
}

#[test]
fn perpetual_check_loses() {
    let mut g = Game::from_position(pos("8k/9/9/9/9/9/9/9/K6R1 b - 1"));
    let cycle = ["2i1i", "1a2a", "1i2i", "2a1a"];
    for l in cycle.iter().cycle().take(12) {
        let m = Move::from_line(&mut g.pos, l).expect("the chase");
        assert!(g.play(m));
    }
    assert_eq!(
        g.end(),
        Some(End::PerpetualCheck {
            winner: Color::White
        })
    );
}

#[test]
fn a_king_in_the_camp_declares() {
    // black's king on 5b with rook, bishop, four golds and four silvers in the camp (18) and 13 pawns in hand
    let sfen = "GGGG5/SSSSK4/RB7/9/9/9/9/9/8k b 13P 1";
    let g = Game::from_position(pos(sfen));
    assert_eq!(
        g.end(),
        Some(End::Declared {
            winner: Color::Black
        })
    );
    let g = Game::from_position(pos("GGGG5/SSSSK4/RB7/9/9/9/9/9/8k b 12P 1"));
    assert_eq!(g.end(), None, "30 points is not enough");
    let g = Game::from_position(pos("GGGG5/SSSS5/RB2K4/9/9/9/9/9/8k b 18P 1"));
    assert!(g.can_declare(), "the king on the third rank is in");
    let g = Game::from_position(pos("GGGG5/SSS6/RB2K4/9/9/9/9/9/8k b 18P 1"));
    assert!(!g.can_declare(), "nine pieces there is not enough");
}

#[test]
fn five_hundred_moves_is_an_impasse() {
    let mut g = Game::from_position(pos("4k4/9/9/9/9/9/9/9/4K4 b - 1"));
    let mut seen = std::collections::HashMap::new();
    while g.end().is_none() {
        // the king move to the position seen least often, so nothing repeats four times
        let ms = g.pos.legal_moves();
        let m = *ms
            .iter()
            .min_by_key(|&&m| {
                let mut q = g.pos.clone();
                q.make(m);
                (seen.get(&q.hash()).copied().unwrap_or(0), m.to)
            })
            .expect("a king can always move");
        g.play_trusted(m);
        *seen.entry(g.pos.hash()).or_insert(0) += 1;
        assert!(g.moves().len() <= 500);
    }
    assert_eq!(g.end(), Some(End::Impasse));
    assert_eq!(g.moves().len(), 500);
}

#[test]
fn make_and_unmake_leave_it_as_it_was() {
    let mut p = pos("l6nl/5+P1gk/2np1S3/p1p4Pp/3P2Sp1/1PPb2P1P/P5GS1/R8/LN4bKL w RGgsn5p 1");
    let before = p.clone();
    for m in p.legal_moves() {
        let u = p.make(m);
        p.unmake(m, u);
        assert_eq!(p, before, "{}", m.to_line());
    }
}

#[test]
fn points_count_big_pieces_five() {
    let p = Position::start(Rules::default());
    assert_eq!(p.points(Color::Black, false), 27);
    assert_eq!(p.points(Color::White, false), 27);
}
