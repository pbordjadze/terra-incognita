use super::*;

fn random_game(v: Variant, seed: u64) -> Game {
    let mut g = Game::new(v, seed);
    let mut r = Rng(seed ^ 77);
    let mut guard = 0;
    while g.won().is_none() {
        while !g.hand.over() {
            let m = g.hand.moves();
            assert!(!m.is_empty(), "a seat with no move");
            let pick = m[r.below(m.len())];
            assert!(g.hand.play(pick));
            guard += 1;
            assert!(guard < 200_000, "a game that never ends");
        }
        g.settle();
        if g.won().is_none() {
            g.next_hand();
        }
    }
    g
}

#[test]
fn sets_and_deals() {
    let v = Variant::default();
    assert_eq!(v.set().len(), 55);
    let six = Variant { top: 6, ..v };
    assert_eq!(six.set().len(), 28);
    let mut r = Rng(3);
    let h = Hand::deal(v, &mut r, None);
    assert!(h.hands.iter().all(|x| x.len() == 10));
    assert_eq!(h.sleeping.len(), 15);
    let h6 = Hand::deal(six, &mut r, Some(2));
    assert!(h6.hands.iter().all(|x| x.len() == 7));
    assert!(h6.sleeping.is_empty());
    assert_eq!(h6.turn, 2);
    // every tile once
    let mut all: Vec<Tile> = h.hands.iter().flatten().copied().collect();
    all.extend(&h.sleeping);
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 55);
}

#[test]
fn the_first_hand_opens_with_the_highest_double() {
    for seed in 0..50 {
        let mut r = Rng(seed);
        let h = Hand::deal(Variant::default(), &mut r, None);
        let top = h
            .hands
            .iter()
            .flatten()
            .filter(|t| t.double())
            .map(|t| t.0)
            .max()
            .unwrap();
        assert_eq!(h.opening, Some(Tile(top, top)));
        assert!(h.hands[h.turn].contains(&Tile(top, top)));
        assert_eq!(h.moves(), vec![Move::Play(Tile(top, top), End::A)]);
        assert!(h
            .hands
            .iter()
            .all(|x| x.iter().filter(|t| t.double()).count() < 5));
    }
}

fn hand_of(hands: [Vec<Tile>; 4], v: Variant) -> Hand {
    Hand {
        variant: v,
        hands,
        sleeping: vec![],
        line: vec![],
        ends: None,
        turn: 0,
        leader: 0,
        passes: 0,
        lacks: [0; 4],
        opening: None,
        result: None,
    }
}

#[test]
fn legal_moves_match_an_end() {
    let v = Variant::default();
    let mut h = hand_of(
        [
            vec![Tile(3, 5), Tile(0, 0)],
            vec![Tile(5, 9), Tile(1, 2)],
            vec![Tile(1, 1), Tile(2, 4)],
            vec![Tile(3, 3), Tile(6, 7)],
        ],
        v,
    );
    assert!(h.play(Move::Play(Tile(3, 5), End::A)));
    assert_eq!(h.ends, Some([3, 5]));
    // seat 1: only 5-9 fits, on B
    assert_eq!(h.moves(), vec![Move::Play(Tile(5, 9), End::B)]);
    assert!(
        !h.play(Move::Play(Tile(1, 2), End::A)),
        "an illegal tile is refused"
    );
    assert!(h.play(Move::Play(Tile(5, 9), End::B)));
    assert_eq!(h.ends, Some([3, 9]));
    // seat 2 can't go: passes, and is known to lack 3 and 9
    assert_eq!(h.moves(), vec![Move::Pass]);
    assert!(h.play(Move::Pass));
    assert_eq!(h.lacks[2], (1 << 3) | (1 << 9));
    // seat 3: the double goes on A
    assert_eq!(h.moves(), vec![Move::Play(Tile(3, 3), End::A)]);
    assert!(h.play(Move::Play(Tile(3, 3), End::A)));
    assert_eq!(h.ends, Some([3, 9]));
    assert_eq!(h.line.last().unwrap().outer, 3);
}

#[test]
fn a_tile_fitting_both_ends_can_go_either_way() {
    let mut h = hand_of(
        [vec![Tile(2, 6), Tile(0, 1)], vec![], vec![], vec![]],
        Variant::default(),
    );
    h.ends = Some([2, 6]);
    assert_eq!(
        h.moves(),
        vec![
            Move::Play(Tile(2, 6), End::A),
            Move::Play(Tile(2, 6), End::B)
        ]
    );
    h.ends = Some([4, 4]);
    h.hands[0] = vec![Tile(4, 5), Tile(0, 1)];
    assert_eq!(h.moves(), vec![Move::Play(Tile(4, 5), End::A)]);
}

#[test]
fn the_last_tile_dominoes_and_scores_the_opponents_pips() {
    let v = Variant::default();
    let mut h = hand_of(
        [
            vec![Tile(4, 4)],
            vec![Tile(9, 9), Tile(0, 1)],
            vec![Tile(5, 6)],
            vec![Tile(2, 3)],
        ],
        v,
    );
    h.ends = Some([4, 0]);
    assert!(h.play(Move::Play(Tile(4, 4), End::A)));
    assert_eq!(h.result, Some(Result::Domino(0)));
    // pairs: seats 1 and 3 are the opponents: 18 + 1 + 5
    assert_eq!(h.score(), Some((0, 24)));
    // each for themselves: every other hand
    h.variant.pairs = false;
    assert_eq!(h.score(), Some((0, 24 + 11)));
}

#[test]
fn a_blocked_game_goes_to_the_fewest_pips() {
    let v = Variant::default();
    let mut h = hand_of(
        [
            vec![Tile(1, 2)],
            vec![Tile(0, 1)],
            vec![Tile(5, 5)],
            vec![Tile(6, 6)],
        ],
        v,
    );
    h.ends = Some([9, 9]);
    for _ in 0..4 {
        assert_eq!(h.moves(), vec![Move::Pass]);
        assert!(h.play(Move::Pass));
    }
    assert_eq!(h.result, Some(Result::Blocked(1)));
    // seat 1's side (1 and 3) scores seats 0 and 2: 3 + 10
    assert_eq!(h.score(), Some((1, 13)));
}

#[test]
fn a_block_tied_between_the_sides_scores_nothing() {
    let mut h = hand_of(
        [
            vec![Tile(1, 2)],
            vec![Tile(0, 3)],
            vec![Tile(5, 5)],
            vec![Tile(6, 6)],
        ],
        Variant::default(),
    );
    h.ends = Some([9, 9]);
    for _ in 0..4 {
        h.play(Move::Pass);
    }
    assert_eq!(h.result, Some(Result::Tied));
    assert_eq!(h.score(), None);
    // tied between partners: their side wins
    let mut h = hand_of(
        [
            vec![Tile(1, 2)],
            vec![Tile(4, 3)],
            vec![Tile(0, 3)],
            vec![Tile(6, 6)],
        ],
        Variant::default(),
    );
    h.ends = Some([9, 9]);
    for _ in 0..4 {
        h.play(Move::Pass);
    }
    assert_eq!(h.result, Some(Result::Blocked(0)));
}

#[test]
fn the_draw_game_draws_until_a_tile_goes() {
    let v = Variant {
        draw: true,
        ..Variant::default()
    };
    let mut h = hand_of([vec![Tile(0, 1)], vec![], vec![], vec![]], v);
    h.ends = Some([7, 8]);
    h.sleeping = vec![Tile(2, 7), Tile(3, 4), Tile(0, 0)];
    assert_eq!(h.moves(), vec![Move::Draw]);
    h.play(Move::Draw); // 0-0: no
    assert_eq!(h.moves(), vec![Move::Draw]);
    h.play(Move::Draw); // 3-4: no
    h.play(Move::Draw); // 7-2: goes
    assert_eq!(h.turn, 0);
    assert_eq!(h.moves(), vec![Move::Play(Tile(2, 7), End::A)]);
    // with nothing left to draw, a pass
    let mut h2 = hand_of([vec![Tile(0, 1)], vec![], vec![], vec![]], v);
    h2.ends = Some([7, 8]);
    assert_eq!(h2.moves(), vec![Move::Pass]);
}

#[test]
fn the_view_shows_no_other_hand() {
    let mut r = Rng(9);
    let h = Hand::deal(Variant::default(), &mut r, None);
    for s in 0..4 {
        let v = h.view(s);
        assert_eq!(v.mine, &h.hands[s][..]);
        assert_eq!(v.held, [10, 10, 10, 10]);
        assert_eq!(v.sleeping, 15);
    }
}

#[test]
fn random_games_always_end() {
    for seed in 0..60 {
        for v in [
            Variant::default(),
            Variant {
                top: 6,
                ..Variant::default()
            },
            Variant {
                pairs: false,
                draw: true,
                ..Variant::default()
            },
            Variant {
                top: 6,
                pairs: false,
                draw: true,
            },
        ] {
            let g = random_game(v, seed);
            let w = g.won().unwrap();
            assert!(g.scores[w] >= TARGET);
            assert_eq!(g.scores.len(), v.sides());
        }
    }
}

#[test]
fn the_winner_leads_the_next_hand() {
    let mut g = Game::new(Variant::default(), 5);
    let mut r = Rng(1);
    while !g.hand.over() {
        let m = g.hand.moves();
        g.hand.play(m[r.below(m.len())]);
    }
    let w = g.hand.result.unwrap().winner();
    let leader = g.hand.leader;
    g.settle();
    g.next_hand();
    assert_eq!(g.hand.turn, w.unwrap_or((leader + 1) % 4));
    assert_eq!(g.hand.opening, None);
}

#[test]
fn a_move_is_a_small_value() {
    let m = Move::Play(Tile(3, 9), End::B);
    let s = serde_json::to_string(&m).unwrap();
    assert_eq!(serde_json::from_str::<Move>(&s).unwrap(), m);
}
