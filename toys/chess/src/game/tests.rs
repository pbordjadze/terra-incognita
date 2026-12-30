//! A test for every rule, and perft: the number of leaves of the legal move tree from the Chess
//! Programming Wiki's standard positions ("Perft Results"), which only a move generator right in every
//! corner (castling through check, en passant pins, promotions) reproduces.

use super::board::*;
use super::*;

fn perft(fen: &str, depth: u32) -> u64 {
    Board::from_fen(fen).expect("fen").perft(depth)
}

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POS4_MIRRORED: &str = "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1";
const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POS6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

#[test]
fn perft_start() {
    assert_eq!(perft(START, 1), 20);
    assert_eq!(perft(START, 2), 400);
    assert_eq!(perft(START, 3), 8_902);
    assert_eq!(perft(START, 4), 197_281);
    assert_eq!(perft(START, 5), 4_865_609);
}

#[test]
fn perft_kiwipete() {
    assert_eq!(perft(KIWIPETE, 1), 48);
    assert_eq!(perft(KIWIPETE, 2), 2_039);
    assert_eq!(perft(KIWIPETE, 3), 97_862);
    assert_eq!(perft(KIWIPETE, 4), 4_085_603);
}

#[test]
fn perft_position_3() {
    assert_eq!(perft(POS3, 1), 14);
    assert_eq!(perft(POS3, 2), 191);
    assert_eq!(perft(POS3, 3), 2_812);
    assert_eq!(perft(POS3, 4), 43_238);
    assert_eq!(perft(POS3, 5), 674_624);
}

#[test]
fn perft_position_4() {
    for fen in [POS4, POS4_MIRRORED] {
        assert_eq!(perft(fen, 1), 6);
        assert_eq!(perft(fen, 2), 264);
        assert_eq!(perft(fen, 3), 9_467);
        assert_eq!(perft(fen, 4), 422_333);
    }
}

#[test]
fn perft_position_5() {
    assert_eq!(perft(POS5, 1), 44);
    assert_eq!(perft(POS5, 2), 1_486);
    assert_eq!(perft(POS5, 3), 62_379);
    assert_eq!(perft(POS5, 4), 2_103_487);
}

#[test]
fn perft_position_6() {
    assert_eq!(perft(POS6, 1), 46);
    assert_eq!(perft(POS6, 2), 2_079);
    assert_eq!(perft(POS6, 3), 89_890);
    assert_eq!(perft(POS6, 4), 3_894_594);
}

#[test]
fn fen_round_trips_and_the_hash_follows_every_move() {
    for fen in [START, POS4, POS5, POS6] {
        let mut b = Board::from_fen(fen).unwrap();
        let again = Board::from_fen(&b.fen()).unwrap();
        assert_eq!(again.fen(), b.fen());
        for m in b.legal() {
            let before = b.clone();
            let u = b.make(m);
            assert_eq!(b.hash, b.hash_from_scratch(), "{}", m.to_line());
            b.unmake(m, &u);
            assert_eq!(b, before, "unmake {}", m.to_line());
        }
    }
}

#[test]
fn junk_positions_are_refused() {
    for fen in [
        "",
        "8/8/8/8/8/8/8/8 w - - 0 1",
        "rnbqkbnr/pppppppp/9/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP w KQkq - 0 1",
        "kk6/8/8/8/8/8/8/K7 w - - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR x KQkq - 0 1",
    ] {
        assert!(Board::from_fen(fen).is_none(), "{fen}");
    }
}

fn game(fen: &str) -> Game {
    Game::from_fen(fen, Rules::default()).unwrap()
}

fn has(g: &mut Game, line: &str) -> bool {
    g.from_line(line).is_some()
}

fn play(g: &mut Game, lines: &str) {
    for l in lines.split_whitespace() {
        let m = g.from_line(l).unwrap_or_else(|| panic!("{l} is legal"));
        assert!(g.play(m));
    }
}

#[test]
fn castling_both_ways_moves_the_rook() {
    let mut g = game("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    play(&mut g, "e1g1");
    assert_eq!(g.board.sq[0x05], WHITE | ROOK);
    assert_eq!(g.board.sq[0x07], 0);
    play(&mut g, "e8c8");
    assert_eq!(g.board.sq[0x73], BLACK | ROOK);
    assert_eq!(g.board.sq[0x72], BLACK | KING);
    assert_eq!(g.board.sq[0x70], 0);
}

#[test]
fn castling_is_lost_once_the_king_or_that_rook_has_moved() {
    let mut g = game("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    play(&mut g, "h1h2 a8a7 h2h1 a7a8");
    assert!(!has(&mut g, "e1g1"), "the king side rook moved");
    assert!(has(&mut g, "e1c1"));
    play(&mut g, "e1d1 e8d8 d1e1 d8e8");
    assert!(!has(&mut g, "e1c1"), "the king moved");
    assert!(!has(&mut g, "e1g1"));
}

#[test]
fn castling_is_lost_when_the_rook_is_taken() {
    let mut g = game("r3k2r/8/8/8/8/8/8/R3K1BR b KQkq - 0 1");
    play(&mut g, "a8a1");
    assert_eq!(g.board.castle & WQ, 0);
}

#[test]
fn castling_waits_while_the_king_or_its_path_is_attacked_or_blocked() {
    // in check
    assert!(!has(
        &mut game("4k3/8/8/8/8/8/4r3/R3K2R w KQ - 0 1"),
        "e1g1"
    ));
    // the square crossed (f1) attacked
    assert!(!has(
        &mut game("4k3/8/8/8/8/8/5r2/R3K2R w KQ - 0 1"),
        "e1g1"
    ));
    // the square landed on (g1) attacked
    assert!(!has(
        &mut game("4k3/8/8/8/8/8/6r1/R3K2R w KQ - 0 1"),
        "e1g1"
    ));
    // the queen side's b1 attacked does not stop it: the king doesn't cross b1
    assert!(has(&mut game("4k3/8/8/8/8/8/1r6/R3K2R w KQ - 0 1"), "e1c1"));
    // a piece between
    assert!(!has(&mut game("4k3/8/8/8/8/8/8/RN2K2R w KQ - 0 1"), "e1c1"));
}

#[test]
fn en_passant_only_on_the_move_after_the_double_step() {
    let mut g = game("4k3/3p4/8/4P3/8/8/8/4K3 b - - 0 1");
    play(&mut g, "d7d5");
    assert!(has(&mut g, "e5d6"));
    let m = g.from_line("e5d6").unwrap();
    let mut after = g.clone();
    after.play(m);
    assert_eq!(after.board.sq[0x43], 0, "the pawn taken in passing is gone");
    play(&mut g, "e1e2 e8e7");
    assert!(!has(&mut g, "e5d6"), "one move later it is too late");
}

#[test]
fn en_passant_is_refused_when_it_would_leave_the_king_in_check() {
    // both pawns leave the fifth rank: the rook sees the king
    let mut g = game("8/8/8/KPp4r/8/8/8/7k w - c6 0 1");
    assert!(!has(&mut g, "b5c6"));
}

#[test]
fn promotion_offers_four_pieces_and_none_else() {
    let mut g = game("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    for l in ["a7a8q", "a7a8r", "a7a8b", "a7a8n", "a7b8q", "a7b8n"] {
        assert!(has(&mut g, l), "{l}");
    }
    assert!(
        !has(&mut g, "a7a8"),
        "a pawn on the last rank must become a piece"
    );
    assert!(!has(&mut g, "a7a8k"));
    play(&mut g, "a7b8n");
    assert_eq!(g.board.sq[0x71], WHITE | KNIGHT);
}

#[test]
fn checkmate_ends_it() {
    let mut g = Game::new(Rules::default());
    play(&mut g, "f2f3 e7e5 g2g4 d8h4");
    assert_eq!(g.outcome(), Some(Outcome::Mate { winner: BLACK }));
    assert!(g.legal().is_empty());
}

#[test]
fn stalemate_is_a_draw() {
    let mut g = game("7k/8/5QK1/8/8/8/8/8 w - - 0 1");
    play(&mut g, "f6f7");
    assert_eq!(g.outcome(), Some(Outcome::Stalemate));
}

#[test]
fn dead_positions_by_material() {
    let d = |fen: &str| dead(&Board::from_fen(fen).unwrap());
    assert!(d("8/8/4k3/8/8/3K4/8/8 w - - 0 1"));
    assert!(d("8/8/4k3/8/8/3KN3/8/8 w - - 0 1"));
    assert!(d("8/8/4k3/8/8/3KB3/8/8 w - - 0 1"));
    // bishops all on squares of one colour (c1 and h6 are both dark)
    assert!(d("8/8/4k2b/8/8/3K4/8/2B5 w - - 0 1"));
    assert!(
        !d("8/4kb2/8/8/8/3K4/8/2B5 w - - 0 1"),
        "opposite colours can mate"
    );
    assert!(
        !d("8/8/4k3/8/8/3KNN2/8/8 w - - 0 1"),
        "two knights can mate with help"
    );
    assert!(!d("8/8/4k3/8/8/3K4/7P/8 w - - 0 1"));
    let mut g = game("8/8/4k3/8/8/3K4/8/7r w - - 0 1");
    play(&mut g, "d3d2 h1h2");
    assert_eq!(g.outcome(), None);
    let mut g = game("8/8/4k3/8/8/3K4/4r3/8 w - - 0 1");
    play(&mut g, "d3e2");
    assert_eq!(g.outcome(), Some(Outcome::Dead));
}

#[test]
fn the_third_time_a_position_appears_is_a_draw() {
    let mut g = Game::new(Rules::default());
    play(&mut g, "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
    assert_eq!(
        g.outcome(),
        None,
        "the start position has come twice so far"
    );
    play(&mut g, "f6g8");
    assert_eq!(g.outcome(), Some(Outcome::Repetition));
}

#[test]
fn positions_differ_when_castling_rights_differ() {
    // the king steps out and back: the pieces stand as before, but the rights are gone
    let mut g = game("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    play(&mut g, "e1f1 e8f8 f1e1 f8e8 e1f1 e8f8 f1e1 f8e8");
    assert_eq!(g.outcome(), None, "the first position had castling rights");
    play(&mut g, "e1f1 e8f8");
    assert_eq!(g.outcome(), Some(Outcome::Repetition));
}

#[test]
fn an_en_passant_square_no_pawn_can_use_does_not_make_the_position_new() {
    // after d7d5, taking in passing would open the fifth rank to the rook on a5: no en passant is
    // possible, so the position counts the same as one without the square
    let mut h = game("4k3/3p4/8/r3PK2/8/8/8/8 b - - 0 1");
    play(&mut h, "d7d5");
    assert!(!has(&mut h, "e5d6"));
    let key_with_square = h.position_key();
    let mut b = h.board.clone();
    b.ep = NO_SQ;
    let fen = b.fen();
    let mut plain = game(&fen);
    assert_eq!(key_with_square, plain.position_key());
}

#[test]
fn fifty_moves_without_a_capture_or_pawn_move_is_a_draw() {
    let mut g = game("4k3/8/8/8/8/8/R7/4K3 w - - 99 80");
    play(&mut g, "a2b2");
    assert_eq!(g.outcome(), Some(Outcome::Fifty));
    // mate on that move takes precedence
    let mut g = game("4k3/R7/4K3/8/8/8/8/8 w - - 99 80");
    play(&mut g, "a7a8");
    assert_eq!(g.outcome(), Some(Outcome::Mate { winner: WHITE }));
    // a pawn move starts the count again
    let mut g = game("4k3/8/8/8/8/8/P7/4K3 w - - 99 80");
    play(&mut g, "a2a3");
    assert_eq!(g.outcome(), None);
}

#[test]
fn lines_go_out_and_come_back_only_when_legal() {
    let mut g = Game::new(Rules::default());
    let m = g.from_line("e2e4").unwrap();
    assert_eq!(m.to_line(), "e2e4");
    assert!(g.from_line("e2e5").is_none(), "illegal");
    assert!(g.from_line("e7e5").is_none(), "not White's");
    for junk in ["", "e2", "e2e4e", "z9z9", "e2e4qq", "é2e4", "e1g1", "  "] {
        assert!(g.from_line(junk).is_none(), "{junk:?}");
    }
    play(&mut g, "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1");
    let line = g.line();
    assert_eq!(line, "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1");
    let back = Game::restore(&line, Rules::default()).unwrap();
    assert_eq!(back.board, g.board);
    assert!(Game::restore("e2e4 e2e4", Rules::default()).is_none());
    let mut p = game("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    assert_eq!(p.from_line("a7b8q").unwrap().to_line(), "a7b8q");
}

#[test]
fn a_finished_game_takes_no_more_moves() {
    let mut g = Game::new(Rules::default());
    play(&mut g, "f2f3 e7e5 g2g4 d8h4");
    assert!(g.from_line("a2a3").is_none());
    assert!(!g.play(Move {
        from: 0x10,
        to: 0x20,
        promo: 0,
        flag: 0
    }));
}

#[test]
fn the_switches_take_their_rules_away() {
    let mut g = Game::new(Rules {
        double_step: false,
        ..Rules::default()
    });
    assert!(!has(&mut g, "e2e4"));
    assert_eq!(g.legal().len(), 12);
    let mut g = Game::from_fen(
        "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        Rules {
            castling: false,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(!has(&mut g, "e1g1") && !has(&mut g, "e1c1"));
    let mut g = Game::from_fen(
        "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",
        Rules {
            en_passant: false,
            ..Rules::default()
        },
    )
    .unwrap();
    assert!(!has(&mut g, "e5d6"));
    g.set_rules(Rules::default());
    assert!(has(&mut g, "e5d6"));
}

#[test]
fn the_opera_game_is_legal_and_ends_in_mate() {
    let mut g = Game::new(Rules::default());
    play(&mut g, crate::opera::LINES);
    assert_eq!(g.outcome(), Some(Outcome::Mate { winner: WHITE }));
}
