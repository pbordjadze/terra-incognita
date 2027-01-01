//! The engine's tests: it takes what's there to take, saves what it must, never plays an illegal move,
//! beats a random player, and sees dead stones.

use super::policy::{self, Rng};
use super::*;
use crate::game::{Game, Rules};

fn game_from(rows: &[&str], next: Color) -> Game {
    let size = rows.len();
    let mut g = Game::new(size, Rules::default());
    for (r, row) in rows.iter().enumerate() {
        let y = size - 1 - r;
        for (x, ch) in row.chars().enumerate() {
            let c = match ch {
                'X' => Color::Black,
                'O' => Color::White,
                _ => continue,
            };
            let p = g.board.at(x, y);
            g.board.play_with(p, c, &mut |_| {});
        }
    }
    g.board.to_play = next;
    g.board.ko = None;
    g.board.last = None;
    g
}

fn think_all(e: &mut Engine, g: &Game) -> Move {
    for _ in 0..100_000 {
        if let Some(m) = e.think(g, true, SLICE) {
            return m;
        }
    }
    panic!("never moved");
}

#[test]
fn the_patterns_match_a_hane() {
    // White at D6 on top of Black's D5: Black's hane is at E6, round White's head
    let g = game_from(
        &[
            ".........",
            ".........",
            ".........",
            "...O.....",
            "...X.....",
            ".........",
            ".........",
            ".........",
            ".........",
        ],
        Color::Black,
    );
    let p = g.board.at(4, 5);
    assert!(policy::pattern(&g.board, p, Color::Black));
    // a point in open space matches nothing
    assert!(!policy::pattern(&g.board, g.board.at(7, 7), Color::Black));
}

#[test]
fn it_takes_a_big_chain_in_atari() {
    let g = game_from(
        &[
            ".........",
            ".........",
            "..XXXX...",
            ".XOOOO...",
            "..XXXX...",
            ".........",
            ".........",
            ".........",
            ".........",
        ],
        Color::Black,
    );
    let mut e = Engine::new(7);
    e.level = 1;
    assert_eq!(think_all(&mut e, &g), Move::Play(6, 5), "G6 takes four");
}

#[test]
fn it_saves_its_own_chain() {
    let g = game_from(
        &[
            ".........",
            ".........",
            "..OOOO...",
            ".OXXXX...",
            "..OOOO...",
            ".........",
            ".........",
            ".........",
            ".........",
        ],
        Color::Black,
    );
    let mut e = Engine::new(3);
    let m = think_all(&mut e, &g);
    assert_eq!(m, Move::Play(6, 5), "G6 runs out");
}

#[test]
fn a_playout_always_ends_legally() {
    let mut rng = Rng::new(99);
    let mut first = Box::new([0u16; CELLS]);
    let mut who = Box::new([0u8; CELLS]);
    let mut work = Vec::new();
    for size in [9, 13, 19] {
        for _ in 0..20 {
            let mut b = Board::new(size, Rules::default());
            let (area, moves) =
                policy::playout(&mut b, &mut rng, 0, &mut first, &mut who, &mut work);
            who.fill(0);
            assert!(moves > 0);
            assert!(area.unsigned_abs() as usize <= size * size);
            assert_eq!(b.passes, 2, "ended by two passes");
        }
    }
}

/// A beginner: a random legal move that doesn't fill its own eye, taking anything in atari first.
fn beginner(g: &Game, rng: &mut Rng) -> Move {
    let b = &g.board;
    let c = b.to_play;
    for p in b.points() {
        if b.get(p) == EMPTY && b.legal(p, c).is_ok() {
            for q in b.around(p) {
                if b.get(q) == c.other().cell() && b.atari_at(q) == Some(p) {
                    return g.move_at(p);
                }
            }
        }
    }
    let e: Vec<u16> = b.empties().to_vec();
    for _ in 0..e.len() * 2 {
        let p = e[rng.below(e.len())];
        if !b.is_eye(p, c) && b.legal(p, c).is_ok() {
            return g.move_at(p);
        }
    }
    Move::Pass
}

#[test]
fn it_beats_a_beginner_on_nine_by_nine() {
    let mut wins = 0;
    for game in 0..4u64 {
        let mut g = Game::new(9, Rules::default());
        let mut e = Engine::new(100 + game);
        e.level = 0;
        let mut rng = Rng::new(7 + game);
        let engine_is = if game % 2 == 0 {
            Color::Black
        } else {
            Color::White
        };
        while g.phase() == crate::game::Phase::Playing && g.moves.len() < 300 {
            let m = if g.to_play() == engine_is {
                think_all(&mut e, &g)
            } else {
                beginner(&g, &mut rng)
            };
            g.play(m).expect("only legal moves");
        }
        let mut c = Census::new(&g.board, 5);
        while !c.run(SLICE) {}
        let count = crate::game::score::count(&g.board, &c.dead(), crate::game::KOMI);
        if count.winner() == Some(engine_is) {
            wins += 1;
        } else {
            eprintln!(
                "{:?}{} {:?} {:?} {}",
                g.board,
                g.line(),
                count.territory,
                count.prisoners,
                count.margin()
            );
        }
    }
    assert!(wins >= 4, "the weakest engine won {wins} of 4");
}

#[test]
fn the_census_sees_a_dead_stone() {
    let g = game_from(
        &[
            "..X.O....",
            "..X.O....",
            "..X.O....",
            "..X.O....",
            "..X.O.X..",
            "..X.O....",
            "..X.O....",
            "..X.O....",
            "..X.O....",
        ],
        Color::Black,
    );
    let mut c = Census::new(&g.board, 11);
    while !c.run(SLICE) {}
    let dead = c.dead();
    assert!(
        dead[g.board.at(6, 4) as usize],
        "the lone black stone in White's area"
    );
    assert!(!dead[g.board.at(2, 4) as usize], "Black's wall lives");
    assert!(!dead[g.board.at(4, 4) as usize], "White's wall lives");
}

#[test]
fn thinking_comes_in_slices() {
    let g = Game::new(9, Rules::default());
    let mut e = Engine::new(1);
    e.level = 2;
    let mut slices = 0;
    while e.think(&g, true, SLICE).is_none() {
        slices += 1;
        assert!(e.spent <= (slices as u64 + 1) * (SLICE as u64 + 400));
    }
    assert!(slices > 10, "a strong thought takes many slices: {slices}");
}

#[test]
fn it_passes_rather_than_fill_its_own_territory() {
    // two sides' walls touching, each holding small spaces of two points: every empty point is someone's
    // territory, and by the Japanese count a stone in any costs its player a point
    let rows: [&str; 9] =
        std::array::from_fn(|r| if r % 2 == 0 { "X..XO..OO" } else { "XXXXOOOOO" });
    for next in [Color::Black, Color::White] {
        let g = game_from(&rows, next);
        let mut e = Engine::new(3);
        e.level = 1;
        assert_eq!(think_all(&mut e, &g), Move::Pass, "{next:?}");
    }
}

#[test]
fn it_fills_the_dame_before_it_passes() {
    // a game of its own that once stopped with a border open on the left (A4 between White's A5 and
    // Black's B4): the whole corner behind it counted for no one. Played on to two passes now, the count
    // leaves no empty point neutral.
    let line =
        "E5 C4 G6 C6 F3 D7 D4 C3 E6 B2 C5 E7 B5 F7 F6 D5 D6 C7 H8 B8 G7 E2 D3 D2 F8 H2 F2 F1 G1 \
                E1 G2 E3 F4 G8 G9 E8 E9 D9 D1 F9 C2 C1 E9 A5 B4 B6 F9 B3";
    let mut g = Game::from_moves_line(9, Rules::default(), &[], line).expect("a game");
    let mut e = Engine::new(7);
    while g.phase() == crate::game::Phase::Playing && g.moves.len() < 120 {
        let m = think_all(&mut e, &g);
        g.play(m).expect("legal");
    }
    let mut c = Census::new(&g.board, 3);
    while !c.run(SLICE) {}
    let count = crate::game::score::count(&g.board, &c.dead(), 0.0);
    let open = g
        .board
        .empties()
        .iter()
        .filter(|&&p| count.owner[p as usize] == crate::game::score::Owner::None)
        .count();
    assert!(open <= 1, "{open} neutral points left:\n{:?}", g.board);
}
