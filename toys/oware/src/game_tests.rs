use super::*;

/// A board from its twelve houses (south's 0..6 from their left, then north's from theirs), south to move.
fn board(houses: [u8; 12], stores: [u8; 2]) -> Board {
    Board {
        houses,
        stores,
        to_move: 0,
    }
}

/// Seeds every house and store hold, all told.
fn all(b: &Board) -> u32 {
    b.houses.iter().map(|&h| h as u32).sum::<u32>()
        + b.stores.iter().map(|&s| s as u32).sum::<u32>()
}

#[test]
fn the_opening_is_four_in_each_and_every_house_may_be_played() {
    let b = Board::start(0);
    assert_eq!(b.houses, [4; 12]);
    assert_eq!(b.legal(&Rules::ABAPA).len(), 6);
    assert!(b.whole());
    assert_eq!(b.status(&Rules::ABAPA), Status::Playing);
}

#[test]
fn sowing_drops_one_seed_a_house_counter_clockwise_and_leaves_the_house_empty() {
    let b = Board::start(0);
    let (a, s) = b.sow(Move(3), &Rules::ABAPA);
    assert_eq!(s.drops, vec![4, 5, 6, 7]);
    assert_eq!(a.houses[3], 0);
    assert_eq!(a.houses[4..8], [5, 5, 5, 5]);
    assert_eq!(a.to_move, 1);
    // north sows up the indices too, round from 11 to 0
    let (_, s) = a.sow(Move(4), &Rules::ABAPA);
    assert_eq!(s.from, 10);
    assert_eq!(s.drops, vec![11, 0, 1, 2]);
}

#[test]
fn a_last_seed_making_two_or_three_on_the_opponents_side_captures() {
    // south's last seed (from house 5, one seed) falls in north's house 6, which held 1: now 2, taken
    let b = board([0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4], [10, 15]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert_eq!(s.captured, vec![(6, 2)]);
    assert_eq!(a.stores[0], 12);
    assert_eq!(a.houses[6], 0);
    // making three captures too
    let b = board([0, 0, 0, 0, 0, 1, 2, 4, 4, 4, 4, 4], [10, 14]);
    let (a, _) = b.sow(Move(5), &Rules::ABAPA);
    assert_eq!(a.stores[0], 13);
    // making four does not
    let b = board([0, 0, 0, 0, 0, 1, 3, 4, 4, 4, 4, 4], [10, 13]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert!(s.captured.is_empty());
    assert_eq!(a.stores[0], 10);
}

#[test]
fn only_the_last_seed_captures_and_never_on_your_own_side() {
    // three seeds from house 3: they fall in 4, 5 and 6; 4 and 5 become 2 (south's own: never taken), 6 becomes 5
    let b = board([0, 0, 0, 3, 1, 1, 4, 4, 4, 4, 4, 4], [10, 11]);
    let (a, s) = b.sow(Move(3), &Rules::ABAPA);
    assert!(s.captured.is_empty());
    assert_eq!(a.stores, [10, 11]);
}

#[test]
fn the_capture_runs_back_while_houses_hold_two_or_three_and_stops_at_a_break() {
    // four seeds from house 5 fall in 6, 7, 8, 9: 6 (1→2), 7 (2→3), 8 (5→6) breaks, 9 (1→2)
    let b = board([4, 0, 0, 0, 0, 4, 1, 2, 5, 1, 4, 4], [10, 12]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert_eq!(s.captured, vec![(9, 2)]);
    assert_eq!(a.stores[0], 12);
    // without the break the run goes all the way back to north's first house
    let b = board([4, 0, 0, 0, 0, 4, 1, 2, 1, 1, 4, 4], [10, 14]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert_eq!(s.captured, vec![(9, 2), (8, 2), (7, 3), (6, 2)]);
    assert_eq!(a.stores[0], 19);
}

#[test]
fn without_the_chain_rule_only_the_last_house_is_taken() {
    let rules = Rules {
        chain: false,
        ..Rules::ABAPA
    };
    let b = board([4, 0, 0, 0, 0, 4, 1, 2, 1, 1, 4, 4], [10, 14]);
    let (a, s) = b.sow(Move(5), &rules);
    assert_eq!(s.captured, vec![(9, 2)]);
    assert_eq!(a.stores[0], 12);
}

#[test]
fn a_lap_of_twelve_or_more_passes_over_the_house_it_came_from() {
    let mut h = [2u8; 12];
    h[0] = 12;
    let b = board(h, [0, 14]);
    let (a, s) = b.sow(Move(0), &Rules::ABAPA);
    assert_eq!(s.drops.len(), 12);
    assert!(!s.drops.contains(&0));
    assert_eq!(s.drops[11], 1);
    assert_eq!(a.houses[0], 0);
    assert_eq!(a.houses[1], 4);
    // with the rule off, the twelfth seed goes back into its own house
    let off = Rules {
        skip_origin: false,
        ..Rules::ABAPA
    };
    let (a, s) = b.sow(Move(0), &off);
    assert_eq!(s.drops[11], 0);
    assert_eq!(a.houses[0], 1);
    assert_eq!(a.houses[1], 3);
}

#[test]
fn a_long_sowing_captures_where_its_last_seed_falls_after_the_laps() {
    // 17 seeds from house 0: eleven round (origin skipped), then six more: 1..6, the last in north's 6 (0→1→2)
    let mut h = [0u8; 12];
    h[0] = 17;
    h[11] = 31;
    let b = board(h, [0, 0]);
    let (a, s) = b.sow(Move(0), &Rules::ABAPA);
    assert_eq!(*s.drops.last().unwrap(), 6);
    assert_eq!(s.captured, vec![(6, 2)]);
    assert_eq!(a, b.play(Move(0), &Rules::ABAPA));
}

#[test]
fn a_grand_slam_takes_nothing_in_abapa_and_everything_without_the_rule() {
    // north holds 1 and 2 in its first two houses only: two seeds from house 5 make them 2 and 3
    let b = board([0, 0, 0, 0, 0, 2, 1, 2, 0, 0, 0, 0], [20, 23]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert!(s.forfeited);
    assert!(s.captured.is_empty());
    assert_eq!(a.houses[6..8], [2, 3]);
    assert_eq!(a.stores[0], 20);
    // the move is still legal: only its capture is lost
    assert!(b.legal(&Rules::ABAPA).contains(&Move(5)));
    let off = Rules {
        grand_slam_forfeit: false,
        ..Rules::ABAPA
    };
    let (a, s) = b.sow(Move(5), &off);
    assert!(!s.forfeited);
    assert_eq!(a.stores[0], 25);
    assert_eq!(a.on_side(1), 0);
    // and the fast path agrees with both
    assert_eq!(
        b.play(Move(5), &Rules::ABAPA),
        b.sow(Move(5), &Rules::ABAPA).0
    );
    assert_eq!(b.play(Move(5), &off), b.sow(Move(5), &off).0);
}

#[test]
fn a_capture_that_leaves_the_opponent_a_seed_is_no_grand_slam() {
    let b = board([0, 0, 0, 0, 0, 2, 1, 2, 0, 0, 0, 1], [20, 22]);
    let (a, s) = b.sow(Move(5), &Rules::ABAPA);
    assert!(!s.forfeited);
    assert_eq!(a.stores[0], 25);
}

#[test]
fn you_must_feed_an_opponent_with_no_seeds_if_you_can() {
    // north is empty; south's house 5 (one seed) reaches them, house 0 (two seeds) doesn't
    let b = board([2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], [22, 23]);
    let legal = b.legal(&Rules::ABAPA);
    assert_eq!(legal.iter().copied().collect::<Vec<_>>(), vec![Move(5)]);
    assert!(Move::from_line("1", &b, &Rules::ABAPA).is_none());
    // without the rule either will do
    let off = Rules {
        feeding: false,
        ..Rules::ABAPA
    };
    assert_eq!(b.legal(&off).len(), 2);
}

#[test]
fn a_player_who_cannot_feed_takes_their_own_seeds_and_the_game_ends() {
    let b = board([2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [22, 23]);
    assert!(b.legal(&Rules::ABAPA).is_empty());
    assert_eq!(
        b.status(&Rules::ABAPA),
        Status::Over {
            seeds: [25, 23],
            why: End::CantFeed
        }
    );
}

#[test]
fn a_player_left_with_no_seeds_ends_it_and_the_other_keeps_their_own() {
    let b = board([0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0], [24, 21]);
    assert_eq!(
        b.status(&Rules::ABAPA),
        Status::Over {
            seeds: [24, 24],
            why: End::Empty
        }
    );
}

#[test]
fn twenty_five_wins_and_twenty_four_each_is_a_draw() {
    let b = board([0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0], [25, 21]);
    assert!(matches!(
        b.status(&Rules::ABAPA),
        Status::Over {
            why: End::Count,
            ..
        }
    ));
    let b = board([0; 12], [24, 24]);
    assert_eq!(
        b.status(&Rules::ABAPA),
        Status::Over {
            seeds: [24, 24],
            why: End::Count
        }
    );
    let mut g = Game::new(0, Rules::ABAPA);
    g.board = Some(board([0; 12], [24, 24]));
    assert_eq!(g.winner(), None);
}

#[test]
fn going_round_in_circles_ends_it_and_each_keeps_their_own_side() {
    let mut g = Game::new(0, Rules::ABAPA);
    // one seed each, chasing round the board, never capturing
    g.board = Some(board([0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1], [23, 23]));
    let mut plies = 0;
    while g.status() == Status::Playing && plies < 500 {
        let m = *g.board().legal(&g.rules).iter().next().unwrap();
        g.play(m).unwrap();
        plies += 1;
    }
    assert!(plies < 500);
    assert!(matches!(g.status(), Status::Over { .. }));
}

#[test]
fn a_move_line_is_its_house_from_the_movers_left_and_junk_is_refused() {
    let b = Board::start(0);
    let r = Rules::ABAPA;
    assert_eq!(Move(2).to_line(), "3");
    assert_eq!(Move::from_line("3", &b, &r), Some(Move(2)));
    assert_eq!(Move::from_line(" 6 ", &b, &r), Some(Move(5)));
    for junk in ["", "0", "7", "-1", "a", "3.0", "99999999999", "1 2"] {
        assert_eq!(Move::from_line(junk, &b, &r), None, "{junk:?}");
    }
    // an empty house is no move
    let (a, _) = b.sow(Move(2), &r);
    let a = Board { to_move: 0, ..a };
    assert_eq!(Move::from_line("3", &a, &r), None);
}

#[test]
fn a_game_restores_from_its_move_list_and_refuses_an_illegal_one() {
    let mut g = Game::new(1, Rules::ABAPA);
    let mut rng = 12345u64;
    for _ in 0..40 {
        if g.status() != Status::Playing {
            break;
        }
        let legal = g.board().legal(&g.rules);
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let m = legal.get((rng >> 33) as usize % legal.len()).unwrap();
        g.play(m).unwrap();
    }
    let lines = g.to_lines();
    let back = Game::replay(1, Rules::ABAPA, &lines).unwrap();
    assert_eq!(back.board(), g.board());
    assert_eq!(back.moves, g.moves);
    // the first move played twice is an empty house the second time
    assert!(Game::replay(0, Rules::ABAPA, "3 3").is_some());
    assert!(Game::replay(0, Rules::ABAPA, "3 3 3").is_none());
    assert!(Game::replay(0, Rules::ABAPA, "3 x").is_none());
}

#[test]
fn every_seed_is_kept_and_the_fast_sowing_is_the_same_as_the_full_one() {
    for rules in [
        Rules::ABAPA,
        Rules {
            skip_origin: false,
            chain: false,
            grand_slam_forfeit: false,
            feeding: false,
        },
    ] {
        let mut rng = 99u64;
        for game in 0..200 {
            let mut b = Board::start((game % 2) as u8);
            for _ in 0..300 {
                if b.status(&rules) != Status::Playing {
                    break;
                }
                let legal = b.legal(&rules);
                rng = rng
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let m = legal.get((rng >> 33) as usize % legal.len()).unwrap();
                let (full, s) = b.sow(m, &rules);
                assert_eq!(full, b.play(m, &rules), "{b:?} {m:?}");
                assert_eq!(s.drops.len(), b.houses[m.house(b.to_move)] as usize);
                assert_eq!(all(&full), 48);
                b = full;
            }
        }
    }
}

#[test]
fn a_played_move_that_isnt_legal_does_nothing() {
    let mut g = Game::new(0, Rules::ABAPA);
    g.board = Some(board([2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0], [22, 23]));
    assert!(g.play(Move(0)).is_none());
    assert!(g.play(Move(5)).is_some());
}

#[test]
fn a_game_from_a_position_restores_from_it_and_a_false_one_is_refused() {
    let b = board([3, 0, 4, 0, 1, 0, 0, 0, 0, 0, 0, 0], [20, 20]);
    let mut g = Game::from(b, Rules::ABAPA);
    g.play(Move(2)).unwrap();
    let back = Game::replay_from(b, Rules::ABAPA, &g.to_lines()).unwrap();
    assert_eq!(back.board(), g.board());
    let bad = board([3, 0, 4, 0, 1, 0, 0, 0, 0, 0, 0, 0], [20, 21]);
    assert!(Game::replay_from(bad, Rules::ABAPA, "").is_none());
}
