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
