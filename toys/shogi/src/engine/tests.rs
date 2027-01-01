use super::*;
use crate::game::{parse_sfen, Game, Rules};

fn think(sfen: &str, s: usize, slice: u64) -> Move {
    let mut p = parse_sfen(sfen).expect("sfen");
    let mut t = Think::new();
    t.begin(&p, s, 7);
    for _ in 0..1_000_000 {
        if let Some(m) = t.step(slice) {
            assert!(p.legal_moves().contains(&m), "{}", m.to_line());
            return m;
        }
    }
    panic!("never decided");
}

#[test]
fn every_strength_mates_in_one() {
    for s in 0..3 {
        let m = think("3pkp3/9/4P4/9/9/9/9/9/4K4 b G 1", s, 1_000);
        assert_eq!(m.to_line(), "G*5b", "strength {s}");
    }
}

#[test]
fn it_takes_a_rook_left_hanging() {
    let m = think("4k4/9/9/9/4r4/9/4P4/9/3GK4 w - 1", 1, 2_000);
    // white to move: its rook on 5e is attacked by nothing; black's pawn on 5g hangs to it
    assert!(m.to_line().starts_with("5e5g"), "{}", m.to_line());
}

#[test]
fn it_mates_in_three() {
    // a silver drop checks, the king must take or step, and a gold drop mates
    let sfen = "7nk/9/6P1P/9/9/9/9/9/K8 b GS 1";
    let mut g = Game::from_position(parse_sfen(sfen).unwrap());
    let mut t = Think::new();
    for _ in 0..2 {
        t.begin(&g.pos, 2, 1);
        let m = loop {
            if let Some(m) = t.step(5_000) {
                break m;
            }
        };
        assert!(g.play(m));
        if g.end().is_some() {
            break;
        }
        let reply = g.pos.legal_moves()[0];
        assert!(g.play(reply));
    }
    assert_eq!(
        g.end().and_then(|e| e.winner()),
        Some(crate::game::Color::Black),
        "{:?}",
        g.lines()
    );
}

#[test]
fn thinking_in_slices_decides_as_thinking_at_once() {
    let sfen = "l6nl/5+P1gk/2np1S3/p1p4Pp/3P2Sp1/1PPb2P1P/P5GS1/R8/LN4bKL w RGgsn5p 1";
    let a = think(sfen, 1, 300);
    let b = think(sfen, 1, u64::MAX / 4);
    assert_eq!(a, b);
}

#[test]
fn it_plays_a_whole_game_by_the_rules() {
    let mut g = Game::new(Rules::default());
    let mut t = Think::new();
    let mut n = 0;
    while g.end().is_none() && g.moves().len() < 160 {
        t.begin(&g.pos, n % 2, n as u64);
        let m = loop {
            if let Some(m) = t.step(2_000) {
                break m;
            }
        };
        assert!(g.play(m), "{} after {:?}", m.to_line(), g.lines());
        n += 1;
    }
    assert!(g.moves().len() > 20);
}

/// A repetition is judged as the game judges the fourth: lost by the side that checked with every move
/// since the position stood, a draw otherwise.
#[test]
fn a_repetition_by_checks_is_lost_by_the_checker() {
    use super::search::{Search, REPEAT_WIN};
    // four moves back: the moves into 0 and 2 moves back were the other side's, into 1 and 3 ours
    assert_eq!(Search::repeat(4, |k| k % 2 == 0), REPEAT_WIN);
    assert_eq!(Search::repeat(4, |k| k % 2 == 1), -REPEAT_WIN);
    assert_eq!(Search::repeat(4, |_| false), 0);
    assert_eq!(Search::repeat(4, |k| k == 0), 0);
}

/// The search sees the game's own earlier positions, not only its path: kings stepped out and back
/// leave the start standing twice, and a position from before the root is known as a repeat.
#[test]
fn the_search_knows_the_games_past() {
    use super::search::Search;
    let mut g = Game::new(Rules::default());
    for l in ["5i5h", "5a5b", "5h5i", "5b5a", "5i5h"] {
        let mut pos = g.pos.clone();
        let m = Move::from_line(&mut pos, l).expect("a move");
        assert!(g.play(m));
    }
    let (keys, checks) = g.past();
    let mut s = Search::new();
    s.set_past(keys, checks);
    // black's king out once more, white to move: as it stood four moves back
    let now = g.pos.hash();
    assert_eq!(s.repeated(now, 0, false), Some(0));
    // with only the start before it, nothing repeats
    let mut fresh = Search::new();
    fresh.set_past(&keys[..2], &checks[..1]);
    assert_eq!(fresh.repeated(now, 0, false), None);
}

/// The checks are counted from the first time a position stood, as the game counts them: quiet moves
/// before checks make the repetition a draw, though the last cycle was all checks.
#[test]
fn a_repetition_counts_from_its_first_time() {
    use super::search::Search;
    let (p, a, b, c, d, e, f, r) = (1u64, 2, 3, 4, 5, 6, 7, 8);
    let keys = [p, a, b, c, p, d, e, f, r];
    // checks[j]: the move into keys[j + 1] gave check: the first cycle quiet, the second all checks
    let checks = [false, false, false, false, true, true, true, true];
    let mut s = Search::new();
    s.set_past(&keys, &checks);
    assert_eq!(s.repeated(p, 0, true), Some(0));
}
