use super::*;
use crate::game::{Game, Status};

fn think(b: Board, s: Strength) -> (Move, u32) {
    let mut search = Search::new(b, Rules::ABAPA, s, 7);
    let mut slices = 0;
    while !search.step(3_000) {
        slices += 1;
        assert!(slices < 10_000, "never finished");
    }
    (search.best().unwrap(), search.nodes)
}

fn board(houses: [u8; 12], stores: [u8; 2]) -> Board {
    Board {
        houses,
        stores,
        to_move: 0,
    }
}

#[test]
fn it_takes_a_capture_on_offer() {
    // house 5's one seed takes north's 2 in house 6; nothing else captures
    let b = board([0, 0, 1, 0, 0, 1, 1, 6, 6, 6, 6, 6], [10, 5]);
    for s in &STRENGTHS[1..] {
        assert_eq!(think(b, *s).0, Move(5));
    }
}

#[test]
fn it_sees_a_win_a_few_moves_off() {
    // south has 24: taking north's house 6 wins at once
    let b = board([0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 3], [24, 7]);
    assert_eq!(think(b, STRENGTHS[2]).0, Move(5));
}

#[test]
fn a_search_in_slices_chooses_the_same_as_one_long_search() {
    let b = Board::start(0);
    let mut a = Search::new(b, Rules::ABAPA, STRENGTHS[1], 1);
    while !a.step(17) {}
    let mut c = Search::new(b, Rules::ABAPA, STRENGTHS[1], 1);
    while !c.step(1_000_000) {}
    assert_eq!(a.best(), c.best());
    assert_eq!(a.nodes, c.nodes);
}

#[test]
fn it_plays_only_legal_moves_and_stays_within_its_positions() {
    let mut g = Game::new(0, Rules::ABAPA);
    let mut plies = 0;
    while g.status() == Status::Playing && plies < 300 {
        let s = STRENGTHS[plies % 3];
        let (m, nodes) = think(g.board(), s);
        assert!(nodes <= s.most + 3_000, "{nodes}");
        assert!(g.board().legal(&g.rules).contains(&m));
        g.play(m).unwrap();
        plies += 1;
    }
}

#[test]
fn the_strongest_beats_the_weakest() {
    let mut wins = 0;
    for first in 0..2u8 {
        let mut g = Game::new(first, Rules::ABAPA);
        while g.status() == Status::Playing {
            let b = g.board();
            let s = if b.to_move == 0 {
                STRENGTHS[2]
            } else {
                STRENGTHS[0]
            };
            let mut search = Search::new(b, Rules::ABAPA, s, 3 + g.moves.len() as u64);
            while !search.step(5_000) {}
            g.play(search.best().unwrap()).unwrap();
        }
        wins += usize::from(g.winner() == Some(0));
    }
    assert_eq!(wins, 2);
}

#[test]
fn a_position_with_one_move_needs_no_thought() {
    let b = board([0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0], [22, 23]);
    let mut s = Search::new(b, Rules::ABAPA, STRENGTHS[2], 1);
    assert!(s.step(1));
    assert_eq!(s.best(), Some(Move(5)));
}
