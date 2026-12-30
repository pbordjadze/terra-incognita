use super::*;

fn mv(throw: u8, from: u8) -> Move {
    Move {
        throw,
        from: Some(from),
    }
}

/// A position with player 0's pieces on `a`, player 1's on `b`, the rest waiting, player `turn` to throw.
fn at(a: &[u8], b: &[u8], turn: u8) -> Pos {
    let mut p = Pos::start();
    for (side, sqs) in [a, b].iter().enumerate() {
        for &s in sqs.iter() {
            p.on[side] |= 1 << s;
            p.waiting[side] -= 1;
        }
    }
    p.turn = turn;
    p
}

#[test]
fn throws_are_four_two_sided_dice() {
    // 1, 4, 6, 4, 1 in sixteen: the binomial of four fair dice
    let mut n = [0u32; 5];
    for bits in 0..16u32 {
        n[bits.count_ones() as usize] += 1;
    }
    assert_eq!(n, CHANCES);
    assert_eq!(CHANCES.iter().sum::<u32>(), 16);
}

#[test]
fn seven_pieces_wait_to_enter() {
    let p = Pos::start();
    assert_eq!(p.waiting, [7, 7]);
    assert!(p.whole());
    // any throw but 0 can enter a piece, and that is the only move
    for t in 1..=4 {
        assert_eq!(p.moves(&Rules::default(), t).as_slice(), &[0]);
    }
}

#[test]
fn a_zero_moves_nothing_and_passes() {
    let p = Pos::start();
    assert!(p.moves(&Rules::default(), 0).is_empty());
    let mut g = Game::new(Rules::default());
    assert!(g.play(mv(0, 0)).is_none());
    let d = g
        .play(Move {
            throw: 0,
            from: None,
        })
        .unwrap();
    assert_eq!(d, Done::default());
    assert_eq!(g.pos.turn, 1);
}

#[test]
fn a_pass_is_refused_when_a_piece_could_move() {
    let mut g = Game::new(Rules::default());
    assert!(g
        .play(Move {
            throw: 2,
            from: None
        })
        .is_none());
    assert_eq!(g.pos.turn, 0);
}

#[test]
fn the_route_runs_own_row_middle_row_own_row() {
    // player 0: its row (0) from the bridge end to the corner, the middle row its whole length, back
    let route: Vec<(u8, u8)> = (1..=14).map(|s| cell(0, s)).collect();
    assert_eq!(
        route,
        vec![
            (3, 0),
            (2, 0),
            (1, 0),
            (0, 0),
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 1),
            (5, 1),
            (6, 1),
            (7, 1),
            (7, 0),
            (6, 0)
        ]
    );
    // the mirror image for player 1, sharing only the middle row
    for s in 1..=14 {
        let (c0, r0) = cell(0, s);
        let (c1, r1) = cell(1, s);
        assert_eq!(c0, c1);
        assert_eq!(r1, 2 - r0);
        assert_eq!(shared(s), r0 == 1);
        assert!(is_square(c0, r0));
        assert_eq!(square_at(0, c0, r0), Some(s));
    }
    // the board's twenty squares: fourteen a side, eight of them shared
    let n = (0..8)
        .flat_map(|c| (0..3).map(move |r| (c, r)))
        .filter(|&(c, r)| is_square(c, r))
        .count();
    assert_eq!(n, 20);
    // its five rosettes are the routes' rosettes
    for s in ROSETTES {
        let (c, r) = cell(0, s);
        assert!(is_rosette(c, r));
        let (c, r) = cell(1, s);
        assert!(is_rosette(c, r));
    }
}

#[test]
fn a_piece_moves_by_the_throw() {
    let mut p = at(&[2], &[], 0);
    let d = p.play(&Rules::default(), mv(3, 2));
    assert_eq!(d.to, 5);
    assert!(p.has(0, 5) && !p.has(0, 2));
    assert_eq!(p.turn, 1);
}

#[test]
fn two_of_ones_own_never_share_a_square() {
    let p = at(&[2, 5], &[], 0);
    assert!(!p.moves(&Rules::default(), 3).contains(2));
    assert!(p.moves(&Rules::default(), 3).contains(5));
}

#[test]
fn landing_on_a_rosette_throws_again() {
    let r = Rules::default();
    for (from, throw) in [(0u8, 4u8), (5, 3), (12, 2)] {
        let mut p = if from == 0 {
            Pos::start()
        } else {
            at(&[from], &[], 0)
        };
        let d = p.play(&r, mv(throw, from));
        assert!(d.again, "from {from} by {throw}");
        assert_eq!(p.turn, 0);
    }
    // not on an ordinary square
    let mut p = at(&[5], &[], 0);
    assert!(!p.play(&r, mv(2, 5)).again);
    assert_eq!(p.turn, 1);
}

#[test]
fn switched_off_a_rosette_gives_no_throw() {
    let r = Rules {
        again: false,
        ..Rules::default()
    };
    let mut p = Pos::start();
    let d = p.play(&r, mv(4, 0));
    assert!(!d.again);
    assert_eq!(p.turn, 1);
}

#[test]
fn landing_on_an_opponent_in_the_middle_knocks_it_off() {
    let mut p = at(&[3], &[6], 0);
    let d = p.play(&Rules::default(), mv(3, 3));
    assert!(d.captured);
    assert!(p.has(0, 6) && !p.has(1, 6));
    assert_eq!(p.waiting[1], 7);
    assert!(p.whole());
}

#[test]
fn own_rows_never_meet() {
    // both on their route square 2: different cells, so no capture
    let mut p = at(&[1], &[2], 0);
    let d = p.play(&Rules::default(), mv(1, 1));
    assert!(!d.captured);
    assert!(p.has(1, 2));
}

#[test]
fn the_central_rosette_is_safe() {
    let p = at(&[6], &[8], 0);
    assert!(!p.moves(&Rules::default(), 2).contains(6));
    // switched off, the piece there can be knocked off
    let r = Rules {
        safe: false,
        ..Rules::default()
    };
    let mut q = p;
    assert!(q.moves(&r, 2).contains(6));
    let d = q.play(&r, mv(2, 6));
    assert!(d.captured && d.again);
}

#[test]
fn bearing_off_takes_the_exact_throw() {
    let r = Rules::default();
    let p = at(&[13], &[], 0);
    // two squares to go: 2 bears it off, 3 and 4 can't, 1 moves it to the last rosette
    assert!(p.moves(&r, 2).contains(13));
    assert!(!p.moves(&r, 3).contains(13));
    assert!(!p.moves(&r, 4).contains(13));
    let mut q = p;
    let d = q.play(&r, mv(2, 13));
    assert_eq!(d.to, HOME);
    assert_eq!(q.home[0], 1);
    // from the last rosette only a 1
    let p = at(&[14], &[], 0);
    assert_eq!(
        (1..=4)
            .filter(|&t| p.moves(&r, t).contains(14))
            .collect::<Vec<_>>(),
        vec![1]
    );
}

#[test]
fn switched_off_any_throw_past_the_end_bears_off() {
    let r = Rules {
        exact: false,
        ..Rules::default()
    };
    let mut p = at(&[13], &[], 0);
    assert!(p.moves(&r, 4).contains(13));
    assert_eq!(p.play(&r, mv(4, 13)).to, HOME);
}

#[test]
fn bearing_off_never_throws_again() {
    let r = Rules::default();
    let mut p = at(&[14], &[], 0);
    let d = p.play(&r, mv(1, 14));
    assert!(!d.again);
    assert_eq!(p.turn, 1);
}

#[test]
fn seven_borne_off_wins() {
    let mut p = at(&[14], &[], 0);
    p.waiting[0] = 0;
    p.home[0] = 6;
    let d = p.play(&Rules::default(), mv(1, 14));
    assert!(d.won);
    assert_eq!(p.winner(), Some(0));
    assert!(p.moves(&Rules::default(), 2).is_empty());
}

#[test]
fn a_throw_nothing_can_use_passes() {
    // a lone piece on the last rosette, a throw of 3: nothing can move it
    let mut p = at(&[14], &[], 0);
    p.waiting[0] = 0;
    p.home[0] = 6;
    assert!(p.moves(&Rules::default(), 3).is_empty());
    let mut g = Game {
        rules: Rules::default(),
        pos: p,
        record: vec![],
        first: Rules::default(),
    };
    assert!(g
        .play(Move {
            throw: 3,
            from: None
        })
        .is_some());
    assert_eq!(g.pos.turn, 1);
}

#[test]
fn an_illegal_move_changes_nothing() {
    let mut g = Game::new(Rules::default());
    let before = g.pos;
    assert!(g.play(mv(2, 5)).is_none());
    assert!(g.play(mv(7, 0)).is_none());
    assert_eq!(g.pos, before);
    assert!(g.record.is_empty());
}

#[test]
fn lines_round_trip_and_junk_is_refused() {
    let p = at(&[3], &[6], 0);
    let r = Rules::default();
    let m = mv(3, 3);
    assert_eq!(m.to_line(), "3:3");
    assert_eq!(Move::from_line("3:3", &p, &r), Some(m));
    for junk in [
        "", "3", "3:", ":3", "x:3", "5:0", "3:4", "3:-", "-1:3", "3:99", "3:3:3",
    ] {
        assert_eq!(Move::from_line(junk, &p, &r), None, "{junk:?}");
    }
    assert_eq!(
        Move::from_line("0:-", &p, &r),
        Some(Move {
            throw: 0,
            from: None
        })
    );
}

/// A whole game played by a simple rule (the furthest piece that can move), with throws from a fixed
/// generator: every move legal, the positions whole, and it ends.
fn played(seed: u64, rules: Rules) -> Game {
    let mut g = Game::new(rules);
    let mut s = seed;
    let mut flip_at = 37usize;
    while !g.over() && g.record.len() < 2000 {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let throw = ((s >> 33) as u32 & 15).count_ones() as u8;
        let moves = g.pos.moves(&g.rules, throw);
        let from = moves.as_slice().last().copied();
        g.play(Move { throw, from }).unwrap();
        assert!(g.pos.whole());
        if g.record.len() == flip_at {
            g.set_rules(Rules {
                safe: !g.rules.safe,
                ..g.rules
            });
            flip_at += 60;
        }
    }
    g
}

#[test]
fn whole_games_end_and_replay() {
    for seed in 1..40 {
        let g = played(seed, Rules::default());
        assert!(g.over(), "seed {seed}");
        let again = Game::replay(g.first, &g.record).unwrap();
        assert_eq!(again.pos, g.pos);
        let text = g.to_lines();
        let back = Game::from_lines(&text).unwrap();
        assert_eq!(back.pos, g.pos);
        assert_eq!(back.record, g.record);
    }
}

#[test]
fn a_record_with_an_illegal_move_is_refused() {
    let g = played(3, Rules::default());
    let mut text = g.to_lines();
    text.push_str("4:13\n");
    assert!(Game::from_lines(&text).is_none());
    assert!(Game::from_lines("rules 111\n2:5\n").is_none());
    assert!(Game::from_lines("junk").is_none());
    assert!(Game::from_lines("rules 1x1\n").is_none());
}

#[test]
fn whole_refuses_impossible_positions() {
    let mut p = at(&[6], &[6], 0);
    assert!(!p.whole());
    p = Pos::start();
    p.waiting[0] = 6;
    assert!(!p.whole());
    p = Pos::start();
    p.on[0] = 1; // bit 0 is no square
    p.waiting[0] = 6;
    assert!(!p.whole());
}
