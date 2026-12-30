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
