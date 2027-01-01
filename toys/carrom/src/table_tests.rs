use super::*;

/// Runs the table a frame at a time until `done` or `most` seconds.
fn run(t: &mut Table, most: f64, done: impl Fn(&Table) -> bool) {
    let mut s = 0.0;
    while s < most && !done(t) {
        t.update(1.0 / 60.0);
        t.events.clear();
        s += 1.0 / 60.0;
    }
}

#[test]
fn the_toy_plays_itself_stroke_after_stroke() {
    let mut t = Table::new(2, Laws::default(), true, 1);
    run(&mut t, 120.0, |t| t.shots.len() >= 6);
    assert!(
        t.shots.len() >= 6,
        "it kept playing ({} shots)",
        t.shots.len()
    );
    assert!(!t.game.breaking);
}

#[test]
fn a_whole_game_of_doubles_comes_to_an_end() {
    let mut t = Table::new(4, Laws::default(), true, 9);
    t.strength = 2;
    run(&mut t, 4.0 * 3600.0, |t| t.phase == Phase::Over);
    assert_eq!(
        t.phase,
        Phase::Over,
        "after {} shots, {:?}",
        t.shots.len(),
        t.game.points
    );
    let w = t.game.winner.unwrap();
    assert!(t.game.points[w] > t.game.points[1 - w]);
}

#[test]
fn a_game_replayed_from_its_shots_is_the_same_game() {
    let mut t = Table::new(2, Laws::default(), true, 4);
    run(&mut t, 600.0, |t| {
        t.shots.len() >= 25 && t.phase == Phase::Aim
    });
    let again = Table::replay(2, &t.shots, 4).expect("it replays");
    assert_eq!(again.game, t.game);
    for i in 0..board::N {
        assert_eq!(again.board.d[i].on, t.board.d[i].on, "disc {i}");
        if t.board.d[i].on {
            assert_eq!(again.board.d[i].p, t.board.d[i].p, "disc {i}");
        }
    }
}

#[test]
fn junk_and_impossible_shots_are_refused_in_a_replay() {
    assert!(Table::replay(2, &["c 0 0 junk".into()], 0).is_none());
    assert!(Table::replay(2, &["law x 1".into()], 0).is_none());
    assert!(Table::replay(2, &["c 0 0 900".into()], 0).is_some());
}

#[test]
fn a_finger_plays_only_its_own_turn() {
    let mut t = Table::new(2, Laws::default(), true, 2);
    t.sit(0, Who::Hand);
    t.place(0.1);
    assert!((t.u - 0.1).abs() < 1e-9);
    t.draw_back(Some((0.0, 0.9)));
    t.flick();
    assert_eq!(t.phase, Phase::Roll);
    assert_eq!(t.shots.len(), 1);
    // while it rolls, and on the toy's turn, a finger does nothing
    t.draw_back(Some((0.0, 0.9)));
    t.flick();
    assert_eq!(t.shots.len(), 1);
}

#[test]
fn the_striker_never_sits_on_a_carromman() {
    let mut t = Table::new(2, Laws::default(), true, 2);
    t.sit(0, Who::Hand);
    t.board.place(2, [0.0, STRIKER_V]);
    t.place(0.0);
    assert!(t.board.clear_at(t.striker_at(), STRIKER_R, STRIKER));
    t.place(f64::NAN);
    assert!(t.u.is_finite());
}

#[test]
fn a_slack_release_plays_nothing() {
    let mut t = Table::new(2, Laws::default(), true, 2);
    t.sit(0, Who::Hand);
    t.draw_back(Some((0.0, 0.01)));
    t.flick();
    assert_eq!(t.phase, Phase::Aim);
    assert!(t.shots.is_empty());
}

#[test]
fn a_game_begun_with_a_switch_off_plays_again_under_it() {
    let mut t = Table::new(2, Laws::default(), true, 4);
    t.switch(0, false);
    t.switch(2, false);
    run(&mut t, 600.0, |t| {
        t.shots.len() >= 20 && t.phase == Phase::Aim
    });
    let again = Table::replay(2, &t.lines(), 4).expect("it replays");
    assert!(!again.game.laws.cover && !again.board.powder);
    assert_eq!(again.game, t.game);
}

#[test]
fn a_switch_turned_while_a_stroke_rolls_waits_for_it_to_rest() {
    let mut t = Table::new(2, Laws::default(), true, 6);
    run(&mut t, 60.0, |t| t.phase == Phase::Roll);
    assert_eq!(t.phase, Phase::Roll);
    t.switch(2, false);
    assert!(t.board.powder, "not while it rolls");
    // a save made now keeps the switch, after the stroke
    let saved = t.lines();
    assert_eq!(saved.last().map(String::as_str), Some("law 2 0"));
    run(&mut t, 60.0, |t| t.phase != Phase::Roll);
    t.update(1.0 / 60.0);
    assert!(!t.board.powder);
    run(&mut t, 600.0, |t| {
        t.shots.len() >= 12 && t.phase == Phase::Aim
    });
    let again = Table::replay(2, &t.lines(), 6).expect("it replays");
    assert_eq!(again.game, t.game);
    for i in 0..board::N {
        if t.board.d[i].on {
            assert_eq!(again.board.d[i].p, t.board.d[i].p, "disc {i}");
        }
    }
}

#[test]
fn a_due_goes_on_the_far_side_from_the_one_who_owes_it() {
    let mut t = Table::new(2, Laws::default(), true, 2);
    t.game.breaking = false;
    t.game.on_white = 8;
    t.board.lift(board::WHITES.start);
    // seat 0 pockets the striker alone: the turn passes, and the due white goes on seat 2's side
    let v = t.game.stroke(crate::game::Stroke {
        striker: true,
        touched: true,
        ..Default::default()
    });
    assert!(v.due && v.back_white == 1, "{v:?}");
    assert_ne!(t.game.turn, 0);
    t.put_back(&v, 0);
    let p = t.board.d[board::WHITES.start].p;
    let far = turn(t.turns(0), [0.0, 1.0]);
    assert!(p[0] * far[0] + p[1] * far[1] > 0.0, "{p:?} toward {far:?}");
}

#[test]
fn a_game_longer_than_a_game_keeps_is_refused_not_cut_short() {
    let lines = vec!["law 2 1".to_string(); MOST_LINES + 1];
    assert!(Table::replay(2, &lines, 0).is_none());
}

#[test]
fn a_switch_turned_many_times_while_a_stroke_rolls_ends_as_last_turned() {
    let mut t = Table::new(2, Laws::default(), true, 6);
    run(&mut t, 60.0, |t| t.phase == Phase::Roll);
    for k in 0..41 {
        t.switch(0, k % 2 == 1);
    }
    assert_eq!(t.waiting, vec![(0, false)]);
    run(&mut t, 60.0, |t| t.phase != Phase::Roll);
    t.update(1.0 / 60.0);
    assert!(!t.game.laws.cover);
}

#[test]
fn the_toy_thinks_again_when_a_switch_turns_as_he_aims() {
    let mut t = Table::new(2, Laws::default(), true, 3);
    assert!(t.ai.busy(), "he is thinking about the break");
    t.switch(2, false);
    assert!(t.ai.busy(), "and thinks again");
    // he plays on: what he plays is the game's, and plays again from its lines
    run(&mut t, 600.0, |t| {
        t.shots.len() >= 10 && t.phase == Phase::Aim
    });
    let again = Table::replay(2, &t.lines(), 3).expect("it replays");
    assert_eq!(again.game, t.game);
}
