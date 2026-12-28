use super::*;
use crate::seats::Seats;

fn run(m: &mut Match, from: f64, to: f64) -> f64 {
    let mut t = from;
    while t < to {
        t += 1.0 / 60.0;
        m.update(t);
    }
    t
}

#[test]
fn one_touch_counts_in_and_plays() {
    let mut m = Match::new(Rules::duel());
    m.update(1.0);
    assert!(m.touch(1.0));
    let t = run(&mut m, 1.0, 3.9);
    assert!(!m.playing());
    assert!(m.touch(t), "a touch during the count-in is no one's play");
    let t = run(&mut m, t, 4.1);
    assert!(m.playing());
    assert!(!m.touch(t));
    let ev = m.take_events();
    assert_eq!(
        ev,
        vec![
            Event::Started(1),
            Event::Beat(3),
            Event::Beat(2),
            Event::Beat(1),
            Event::Go
        ]
    );
}

#[test]
fn first_to_three_wins_and_a_touch_plays_again() {
    let mut m = Match::new(Rules::duel());
    let mut t = 0.0;
    m.update(t);
    m.touch(t);
    for _ in 0..3 {
        t = run(&mut m, t, t + 3.5);
        assert!(m.playing());
        m.point(Outcome::Seat(1));
        m.point(Outcome::Seat(0)); // only the first result of a round counts
        t = run(&mut m, t, t + 2.0);
    }
    assert_eq!(m.scores(), &[0, 3]);
    assert!(matches!(
        m.stage(),
        Stage::Won {
            outcome: Outcome::Seat(1),
            ..
        }
    ));
    assert_eq!(m.leader(), Some(1));
    assert_eq!(m.say(), "0 to 3");
    assert!(m.take_events().contains(&Event::Won(Outcome::Seat(1))));
    m.touch(t);
    assert_eq!(
        m.scores(),
        &[0, 0],
        "past the pause, a touch starts another"
    );
    assert!(matches!(m.stage(), Stage::Countdown { .. }));
}

#[test]
fn a_touch_right_at_the_end_does_not_throw_the_win_away() {
    let mut m = Match::new(Rules {
        first_to: 1,
        countdown: 0.0,
        ..Rules::duel()
    });
    m.touch(0.0);
    m.point(Outcome::Seat(0));
    m.touch(0.3);
    assert!(matches!(m.stage(), Stage::Won { .. }));
}

#[test]
fn together_holds_in_a_row_and_keeps_its_best() {
    let mut m = Match::new(Rules {
        countdown: 0.0,
        point_pause: 0.0,
        ..Rules::together(4, 10)
    });
    m.touch(0.0);
    for k in 0..3 {
        m.update(k as f64);
        m.point(Outcome::Table { held: true });
        m.update(k as f64 + 0.5);
    }
    m.update(4.0);
    m.point(Outcome::Table { held: false });
    assert!(matches!(m.stage(), Stage::Won { .. }));
    assert_eq!(m.held(), (3, 3));
    m.touch(10.0);
    assert_eq!(m.held(), (0, 3));
    assert_eq!(m.say(), "0 held, best 3");
}

#[test]
fn turns_go_round_those_still_in() {
    let mut m = Match::new(Rules {
        players: 3,
        play: Play::Turns,
        countdown: 0.0,
        ..Rules::duel()
    });
    m.touch(0.0);
    assert_eq!(m.turn(), Some(0));
    m.pass();
    assert_eq!(m.turn(), Some(1));
    m.out(2);
    m.pass();
    assert_eq!(m.turn(), Some(0));
    m.out(0);
    assert!(matches!(
        m.stage(),
        Stage::Won {
            outcome: Outcome::Seat(1),
            ..
        }
    ));
}

#[test]
fn a_joiner_starts_from_nothing() {
    let mut m = Match::new(Rules::duel());
    assert_eq!(m.join(), Some(2));
    assert_eq!(m.scores(), &[0, 0, 0]);
    for _ in 0..10 {
        m.join();
    }
    assert_eq!(m.players(), MOST);
}

#[test]
fn a_save_carries_on_after_the_clock_starts_again() {
    let mut m = Match::new(Rules::duel());
    m.update(1000.0);
    m.touch(1000.0);
    run(&mut m, 1000.0, 1001.5);
    let mut back = Match::restored(&m.save()).expect("whole");
    back.update(1.0);
    run(&mut back, 1.0, 2.6);
    assert!(
        back.playing(),
        "the count-in's last 1.5 s ran on the new clock"
    );
    for junk in ["", "{}", "null", r#"{"rules":{"players":0}}"#] {
        assert!(Match::restored(junk).is_none());
    }
    let mut bad: serde_json::Value = serde_json::from_str(&m.save()).unwrap();
    bad["scores"] = serde_json::json!([1]);
    assert!(Match::restored(&bad.to_string()).is_none());
}

#[test]
fn nonsense_times_change_nothing() {
    let mut m = Match::new(Rules {
        countdown: f64::NAN,
        ..Rules::duel()
    });
    m.update(f64::NAN);
    m.touch(f64::INFINITY);
    m.update(0.0);
    assert!(m.rules().countdown == 0.0);
}

#[test]
fn tallies_sit_along_the_players_edge() {
    let s = Seats::facing(2, [400.0, 800.0]);
    let top = tally(s.seat(1), 2, 5, 20.0, 14.0);
    assert_eq!(top.len(), 5);
    assert_eq!(top.iter().filter(|x| x.won).count(), 2);
    assert!(top.iter().all(|x| (x.at[1] - 20.0).abs() < 1e-9));
    // the top player's first mark is on their left: the screen's right of the middle
    assert!(top[0].at[0] > 200.0);
    let bottom = tally(s.seat(0), 0, 3, 20.0, 14.0);
    assert!(bottom
        .iter()
        .all(|x| (x.at[1] - 780.0).abs() < 1e-9 && !x.won));
}

#[test]
fn junk_numbers_in_a_save_are_refused_and_an_out_seat_cannot_score() {
    let mut m = Match::new(Rules {
        players: 3,
        countdown: 0.0,
        ..Rules::duel()
    });
    m.touch(0.0);
    let mut big: serde_json::Value = serde_json::from_str(&m.save()).unwrap();
    big["scores"] = serde_json::json!([4294967295u32, 0, 0]);
    assert!(Match::restored(&big.to_string()).is_none());
    let mut long: serde_json::Value =
        serde_json::from_str(&Match::new(Rules::duel()).save()).unwrap();
    long["stage"] = serde_json::json!({"Countdown": {"left": 1e7}});
    assert!(Match::restored(&long.to_string()).is_none());
    m.out(2);
    m.point(Outcome::Seat(2));
    assert_eq!(m.scores(), &[0, 0, 0]);
    m.update(1e300);
    assert!(m.round_time().is_finite());
}

#[test]
fn together_ends_for_the_table_only_when_everyone_is_out() {
    let mut m = Match::new(Rules {
        countdown: 0.0,
        ..Rules::together(3, 5)
    });
    m.touch(0.0);
    m.out(0);
    m.out(1);
    assert!(m.playing());
    m.out(2);
    assert!(matches!(
        m.stage(),
        Stage::Won {
            outcome: Outcome::Table { held: false },
            ..
        }
    ));
}
