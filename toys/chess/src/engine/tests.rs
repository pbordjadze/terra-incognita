//! The engine finds mates and wins material, thinks the same however its slices fall, and the strong
//! one beats the beginner.

use super::*;
use crate::game::{Outcome, Rules};

fn best(fen: &str, s: Strength, slice: u64) -> (Move, u64) {
    let g = Game::from_fen(fen, Rules::default()).unwrap();
    let mut e = Engine::new();
    e.begin(&g, s, 1);
    loop {
        if let Some(m) = e.think(slice) {
            return (m, e.nodes());
        }
    }
}

#[test]
fn finds_mate_in_one() {
    let (m, _) = best("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1", Strength::Club, 1000);
    assert_eq!(m.to_line(), "a1a8");
}

#[test]
fn finds_mate_in_two() {
    // a queen sacrifice then a smothered... a back-rank mate in two: Qd8+ Rxd8, Rxd8#
    let (m, _) = best(
        "3r2k1/5ppp/8/8/8/8/3Q1PPP/3R2K1 w - - 0 1",
        Strength::Strong,
        2000,
    );
    assert_eq!(m.to_line(), "d2d8");
}

#[test]
fn takes_a_hanging_queen_and_saves_its_own() {
    let (m, _) = best("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", Strength::Club, 1000);
    assert_eq!(m.to_line(), "d2d5");
    let fen = "4k3/8/8/8/8/2p5/3Q4/4K3 w - - 0 1";
    let (m, _) = best(fen, Strength::Club, 1000);
    let mut b = crate::game::Board::from_fen(fen).unwrap();
    assert_eq!(m.from, 0x13, "the queen, attacked, moves");
    b.make(m);
    assert!(
        !b.attacked(m.to, crate::game::board::BLACK),
        "to a square nothing attacks"
    );
}

#[test]
fn slices_never_change_the_answer() {
    let fen = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3";
    let a = best(fen, Strength::Club, 1);
    let b = best(fen, Strength::Club, 997);
    let c = best(fen, Strength::Club, 1_000_000);
    assert_eq!(a, b);
    assert_eq!(b, c);
}

#[test]
fn only_legal_moves_and_a_move_when_one_is_forced() {
    let (m, _) = best("7k/8/8/8/8/8/1r6/K7 w - - 0 1", Strength::Strong, 100);
    assert_eq!(m.to_line(), "a1b2");
}

/// Plays a game between two strengths; the outcome.
fn duel(white: Strength, black: Strength, seed: u64) -> Option<Outcome> {
    let mut g = Game::new(Rules::default());
    let mut e = Engine::new();
    for ply in 0..240u64 {
        if g.outcome().is_some() {
            break;
        }
        let s = if g.side() == 0 { white } else { black };
        e.begin(&g, s, seed * 1000 + ply);
        let m = loop {
            if let Some(m) = e.think(50_000) {
                break m;
            }
        };
        assert!(g.play(m), "the engine's move {} is legal", m.to_line());
    }
    g.outcome()
}

#[test]
fn the_club_player_beats_the_beginner() {
    let mut wins = 0;
    for seed in 0..2 {
        if let Some(Outcome::Mate { winner: 0 }) = duel(Strength::Club, Strength::Beginner, seed) {
            wins += 1;
        }
    }
    assert!(wins >= 1, "club won {wins} of 2");
}

#[test]
fn randomness_never_turns_a_bound_into_a_best_move() {
    // with the root's randomness, a shallow bound once looked better than winning the queen
    let g = Game::from_fen("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", Rules::default()).unwrap();
    for seed in 0..20 {
        let mut s = Search::new();
        let lim = Limits {
            depth: 5,
            nodes: 60_000,
            noise: 15,
        };
        s.start(&g.board, g.hashes(), lim, seed);
        while !s.step(1000) {}
        assert_eq!(s.best.to_line(), "d2d5", "seed {seed}");
    }
}
