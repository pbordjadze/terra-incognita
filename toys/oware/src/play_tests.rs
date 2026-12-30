use super::*;
use crate::layout::Spot;

/// Runs the table `secs` seconds at 60 frames a second.
fn run(tb: &mut Table, from: f64, secs: f64) -> f64 {
    let mut t = from;
    while t < from + secs {
        t += 1.0 / 60.0;
        tb.update(t, crate::SLICE);
    }
    t
}

#[test]
fn left_alone_it_plays_itself_from_the_first_second() {
    let mut tb = Table::new(Rules::ABAPA);
    run(&mut tb, 0.0, 2.5);
    assert!(tb.alone());
    assert!(!tb.game.moves.is_empty());
    assert!(tb.events.iter().any(|e| matches!(e, Ev::Drop { .. })));
}

#[test]
fn left_alone_it_plays_whole_games_and_begins_again() {
    let mut tb = Table::new(Rules::ABAPA);
    let mut t = 0.0;
    let mut games = 0;
    for _ in 0..40 {
        t = run(&mut tb, t, 30.0);
        games += tb
            .events
            .iter()
            .filter(|e| matches!(e, Ev::Over { .. }))
            .count();
        tb.events.clear();
        if games >= 2 {
            break;
        }
    }
    assert!(games >= 2, "{games} games in {t} s");
}

#[test]
fn a_touch_takes_a_side_and_a_house_held_and_let_go_is_sown() {
    let mut tb = Table::new(Rules::ABAPA);
    let t = run(&mut tb, 0.0, 3.0);
    tb.down(0, Spot::House(2), 1, t);
    assert!(!tb.alone());
    assert!(tb.human[0] && !tb.human[1]);
    assert_eq!(tb.game.moves.len(), 0);
    assert_eq!(tb.lift.map(|l| l.house), Some(2));
    assert_eq!(tb.preview().unwrap().drops, vec![3, 4, 5, 6]);
    tb.up(1, Spot::House(2), false, t + 0.2);
    assert_eq!(tb.game.moves, vec![Move(2)]);
    // the toy answers for north
    run(&mut tb, t + 0.2, 6.0);
    assert_eq!(tb.game.moves.len(), 2);
    assert_eq!(tb.game.board().to_move, 0);
}

#[test]
fn a_finger_that_slides_off_its_house_puts_the_seeds_back() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.down(0, Spot::House(4), 1, 0.5);
    tb.moved(1, Spot::House(5));
    tb.up(1, Spot::House(5), false, 0.7);
    assert!(tb.game.moves.is_empty());
}

#[test]
fn the_other_side_taken_on_its_turn_plays_two_people() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.down(0, Spot::House(0), 1, 0.5);
    tb.up(1, Spot::House(0), false, 0.6);
    // north touches its own house before the toy has moved
    tb.down(1, Spot::House(7), 2, 0.7);
    assert!(tb.human[1]);
    run(&mut tb, 0.7, 3.0);
    // the toy didn't move for north; north can now sow
    assert_eq!(tb.game.moves.len(), 1);
    tb.down(1, Spot::House(7), 3, 3.8);
    tb.up(3, Spot::House(7), false, 3.9);
    assert_eq!(tb.game.moves.len(), 2);
}

#[test]
fn the_toys_square_turns_its_strength() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.down(0, Spot::House(0), 1, 0.5);
    tb.up(1, Spot::House(0), false, 0.6);
    let w = tb.wise[1];
    tb.down(1, Spot::Strength(1), 2, 0.7);
    assert_eq!(tb.wise[1], (w + 1) % 3);
    // a person's own square does nothing
    tb.down(0, Spot::Strength(0), 3, 0.8);
    assert_eq!(tb.wise[0], 1);
}

#[test]
fn a_save_comes_back_under_the_rules_it_was_played_by_even_switched_mid_game() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.down(0, Spot::House(1), 1, 0.5);
    tb.up(1, Spot::House(1), false, 0.6);
    let t = run(&mut tb, 0.6, 8.0);
    let mut off = Rules::ABAPA;
    off.feeding = false;
    off.chain = false;
    tb.set_rules(off);
    tb.down(0, Spot::House(2), 2, t + 0.1);
    tb.up(2, Spot::House(2), false, t + 0.2);
    run(&mut tb, t + 0.2, 16.0);
    // the moves since the switch, made under it, are the game's list now
    assert_eq!(tb.game.moves.len(), 2, "{}", tb.game.to_lines());
    let saved = tb.save();
    let mut back = Table::new(Rules::ABAPA);
    back.restore(&saved);
    assert_eq!(back.rules, off);
    assert_eq!(back.game.rules, off);
    assert_eq!(back.game.board(), tb.game.board());
}

#[test]
fn a_save_gives_the_same_game_back_and_junk_changes_nothing() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.down(0, Spot::House(1), 1, 0.5);
    tb.up(1, Spot::House(1), false, 0.6);
    run(&mut tb, 0.6, 8.0);
    let saved = tb.save();
    let mut back = Table::new(Rules::ABAPA);
    back.restore(&saved);
    assert_eq!(back.game.board(), tb.game.board());
    assert_eq!(back.human, tb.human);
    assert!(!back.alone());
    for junk in [
        "",
        "{}",
        "null",
        "{\"first\":0}",
        &saved.replace("\"lines\":\"", "\"lines\":\"9 "),
    ] {
        let mut j = Table::new(Rules::ABAPA);
        j.restore(junk);
        assert!(j.alone(), "{junk}");
        assert!(j.game.moves.is_empty());
    }
}

#[test]
fn the_shown_board_is_the_game_once_a_sowing_settles() {
    let mut tb = Table::new(Rules::ABAPA);
    let mut t = 0.0;
    for _ in 0..30 {
        t = run(&mut tb, t, 1.0);
        if !tb.busy() && tb.status() == Status::Playing {
            assert_eq!(tb.shown.houses, tb.game.board().houses);
            assert_eq!(tb.shown.stores, tb.game.board().stores);
        }
        let all: u32 = tb.shown.houses.iter().map(|&h| h as u32).sum::<u32>()
            + tb.shown.stores.iter().map(|&h| h as u32).sum::<u32>()
            + tb.shown.hand as u32
            + tb.shown.flights.iter().map(|f| f.seeds as u32).sum::<u32>();
        assert_eq!(all, 48);
    }
}

#[test]
fn each_lesson_is_a_whole_position_that_shows_its_rule() {
    for (i, &(houses, stores, with, without)) in LESSONS.iter().enumerate() {
        let b = Board {
            houses,
            stores,
            to_move: 0,
        };
        assert!(b.whole(), "lesson {i}");
        let on = Rules::ABAPA;
        let mut off = Rules::ABAPA;
        match i {
            0 => off.skip_origin = false,
            1 => off.chain = false,
            2 => off.grand_slam_forfeit = false,
            _ => off.feeding = false,
        }
        assert!(b.legal(&on).contains(&with));
        assert!(b.legal(&off).contains(&without));
        let a = b.sow(with, &on).0;
        let z = b.sow(without, &off).0;
        assert_ne!(a, z, "lesson {i} shows nothing");
    }
    // the feeding lesson's move is the only one allowed with the rule on
    let (h, s, m, _) = LESSONS[3];
    let b = Board {
        houses: h,
        stores: s,
        to_move: 0,
    };
    assert_eq!(
        b.legal(&Rules::ABAPA).iter().copied().collect::<Vec<_>>(),
        vec![m]
    );
}

#[test]
fn a_switched_rule_sets_out_its_lesson_and_plays_it() {
    let mut tb = Table::new(Rules::ABAPA);
    let t = run(&mut tb, 0.0, 2.0);
    let mut r = Rules::ABAPA;
    r.chain = false;
    tb.set_rules(r);
    tb.lesson(1, false);
    run(&mut tb, t, 4.0);
    assert_eq!(tb.game.moves.first(), Some(&Move(5)));
    assert_eq!(tb.game.board().stores[0], 13);
}

#[test]
fn captured_seeds_fly_and_land_in_the_store_before_the_turn_passes() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.lesson(1, true);
    let before = tb.shown.stores[0];
    let (mut t, mut flew, mut landed) = (0.0, false, false);
    while t < 8.0 {
        t += 1.0 / 60.0;
        tb.update(t, crate::SLICE);
        if !tb.shown.flights.is_empty() {
            flew = true;
            // a store holds only the seeds that have come down
            assert!(tb.shown.stores[0] < before + 7);
        }
        landed |= tb
            .events
            .iter()
            .any(|e| matches!(e, Ev::Land { side: 0, .. }));
        if flew && !tb.busy() {
            break;
        }
    }
    assert!(flew && landed);
    assert_eq!(tb.shown.stores[0], before + 7);
    assert_eq!(tb.shown.mover, 1);
}

#[test]
fn the_mover_shown_is_the_side_to_move_once_a_sowing_settles() {
    let mut tb = Table::new(Rules::ABAPA);
    let mut t = 0.0;
    for _ in 0..20 {
        t = run(&mut tb, t, 0.7);
        if !tb.busy() && tb.status() == Status::Playing {
            assert_eq!(tb.shown.mover, tb.game.board().to_move);
        }
    }
}

#[test]
fn the_hand_reaches_each_house_before_its_seed_falls() {
    let mut tb = Table::new(Rules::ABAPA);
    let t = run(&mut tb, 0.0, 0.1);
    tb.down(0, Spot::House(2), 1, t);
    tb.up(1, Spot::House(2), false, t + 0.1);
    let mut t = t + 0.1;
    while t < 4.0 {
        t += 1.0 / 120.0;
        tb.update(t, crate::SLICE);
        for e in std::mem::take(&mut tb.events) {
            if let Ev::Drop { house, .. } = e {
                assert_eq!(tb.shown.over, house);
            }
        }
    }
}

#[test]
fn a_capture_s_seeds_rise_together_and_are_held_a_beat_before_they_fly() {
    let mut tb = Table::new(Rules::ABAPA);
    tb.lesson(1, true);
    let (mut t, mut rose_at, mut first_take) = (0.0, None, None);
    while t < 8.0 && first_take.is_none() {
        t += 1.0 / 60.0;
        tb.update(t, crate::SLICE);
        for e in tb.events.drain(..) {
            match e {
                Ev::Rise { houses, seeds } => {
                    assert_eq!((houses, seeds), (3, 7));
                    rose_at = Some(t);
                }
                Ev::Take { .. } if first_take.is_none() => first_take = Some(t),
                _ => {}
            }
        }
    }
    let (Some(r), Some(f)) = (rose_at, first_take) else {
        panic!("no rise or take: {rose_at:?} {first_take:?}");
    };
    assert!(f - r >= RISE - 0.02, "held {} s", f - r);
    // all three houses lifted at once, still full until each is taken
    let lifted = tb.shown.rising.iter().filter(|&&at| at == r).count();
    assert_eq!(lifted, 3);
}
