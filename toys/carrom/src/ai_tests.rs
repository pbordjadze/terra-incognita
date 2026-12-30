use super::*;
use crate::game::Laws;

/// A board with one white sitting near the north-east pocket, nothing else.
fn sitter() -> (Board, Game) {
    let mut b = Board::new();
    for i in 1..board::N {
        b.lift(i);
    }
    b.place(board::WHITES.start, [0.22, 0.24]);
    b.place(board::BLACKS.start, [-0.2, 0.1]);
    let mut g = Game::new(2, Laws::default());
    g.breaking = false;
    g.on_white = 1;
    g.on_black = 1;
    g.queen = Queen::Covered(0);
    (b, g)
}

#[test]
fn the_strong_hand_pockets_a_sitter() {
    let (b, g) = sitter();
    let mut ai = Ai::default();
    ai.begin(&b, &g, 0, 2, 7);
    let shot = loop {
        if let Some(s) = ai.think(u64::MAX) {
            break s;
        }
    };
    let (mut b2, mut g2) = (b.clone(), g.clone());
    let score = play_out(&mut b2, &mut g2, shot, 0);
    assert!(
        !b2.d[board::WHITES.start].on,
        "the white fell ({shot:?}, {score})"
    );
    assert_eq!(g2.points[0], 1 + 3);
}

#[test]
fn it_thinks_in_slices_and_never_more_than_a_slice_and_one_stroke_at_a_time() {
    let b = Board::new();
    let mut g = Game::new(2, Laws::default());
    g.breaking = false;
    let mut ai = Ai::default();
    ai.begin(&b, &g, 0, 2, 3);
    let mut frames = 0;
    while ai.think(WORK_PER_FRAME).is_none() {
        frames += 1;
        assert!(frames < 2000, "it ends");
    }
    assert!(
        frames > 1,
        "the strong hand takes more than a frame ({frames})"
    );
}

#[test]
fn its_shots_can_be_played_and_come_from_its_own_side() {
    let (b, g) = sitter();
    for turns in [0, 2] {
        let mut ai = Ai::default();
        let mut g = g.clone();
        g.turn = turns / 2;
        ai.begin(&b, &g, turns, 0, 1);
        let s = loop {
            if let Some(s) = ai.think(u64::MAX) {
                break s;
            }
        };
        assert!(s.playable(&b, turns));
        assert_eq!(Shot::from_line(&s.to_line()), Some(s));
    }
}

#[test]
fn the_break_is_played_at_the_pack() {
    let b = Board::new();
    let g = Game::new(2, Laws::default());
    let mut ai = Ai::default();
    ai.begin(&b, &g, 0, 1, 5);
    let s = loop {
        if let Some(s) = ai.think(u64::MAX) {
            break s;
        }
    };
    let (mut b2, mut g2) = (b.clone(), g.clone());
    play_out(&mut b2, &mut g2, s, 0);
    assert!(b2.touched, "the break touched the pack");
    assert!(!g2.breaking);
}

#[test]
fn a_stroke_foreseen_in_thin_slices_chooses_as_one_foreseen_whole() {
    // the break: the costliest stroke there is, stopped and gone on with many times over
    let b = Board::new();
    let g = Game::new(2, Laws::default());
    let (mut whole, mut thin) = (Ai::default(), Ai::default());
    whole.begin(&b, &g, 0, 1, 5);
    thin.begin(&b, &g, 0, 1, 5);
    let a = whole.think(u64::MAX).expect("one go is enough");
    let mut frames = 0;
    let s = loop {
        if let Some(s) = thin.think(2_000) {
            break s;
        }
        frames += 1;
        assert!(frames < 100_000, "it ends");
    };
    assert_eq!(a, s);
    assert!(
        frames > TRIES[1],
        "a slice stops mid-stroke ({frames} frames)"
    );
}

#[test]
fn the_break_tries_only_as_many_as_its_strength() {
    let b = Board::new();
    let g = Game::new(2, Laws::default());
    for strength in 0..3 {
        let mut ai = Ai::default();
        ai.begin(&b, &g, 0, strength, 1);
        assert!(ai.cands.len() <= TRIES[strength], "strength {strength}");
        assert!(!ai.cands.is_empty());
    }
}

#[test]
fn its_work_is_counted_from_the_board_it_was_given() {
    // a board that has played for a while (its work counter far past a frame's) is thought about in
    // frames' worth of work, not a candidate a frame
    let (mut b, g) = sitter();
    b.work = 10 * WORK_PER_FRAME;
    let mut ai = Ai::default();
    ai.begin(&b, &g, 0, 2, 7);
    ai.think(WORK_PER_FRAME);
    assert!(ai.next > 1, "more than one candidate a frame ({})", ai.next);
}
