use super::*;

/// Plays a whole round alone with a policy (hold?, call at?), returning (seconds, words changed, by day).
fn play(policy: impl Fn(&Relay) -> bool, call_at: Option<f32>) -> (f32, usize, bool) {
    let mut r = Relay::new(0, 12345);
    r.roster(0, &[0]);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    loop {
        if let Some(c) = call_at {
            if r.phase == Phase::Run && !r.called && LEN - r.giver.x < c {
                r.conch(Some(0), r.giver.x);
            }
        }
        let hold = policy(&r);
        let h = r.step(dt, hold, true);
        t += dt;
        if h.arrive {
            let (whole, day) = r.result().unwrap();
            let lost = r.changed.iter().filter(|c| **c).count();
            assert_eq!(whole, lost == 0);
            return (t, lost, day);
        }
        assert!(t < 600.0, "never arrived");
    }
}

#[test]
fn a_careful_runner_brings_it_in_whole_by_day() {
    // hard while there's breath, easy to keep some for the words, the call in time
    let (t, lost, day) = play(|r| r.giver.breath > 0.45, Some(HEAR * 0.8));
    assert_eq!(lost, 0, "{t}");
    assert!(day, "took {t} s");
}

#[test]
fn running_flat_out_changes_words() {
    let (_, lost, _) = play(|_| true, Some(HEAR * 0.8));
    assert!(lost > 0);
}

#[test]
fn jogging_alone_arrives_after_dark() {
    let (t, lost, day) = play(|_| false, None);
    assert_eq!(lost, 0);
    assert!(!day, "jogging took only {t} s");
}

#[test]
fn the_round_goes_back_the_other_way() {
    let mut r = Relay::new(0, 9);
    r.roster(0, &[0]);
    for _ in 0..(400 * 60) {
        r.step(1.0 / 60.0, true, true);
        if r.round == 1 {
            break;
        }
    }
    assert_eq!(r.round, 1);
    assert!(!r.north);
    assert_eq!(r.tally.len(), 1);
    assert_eq!(r.giver.seat, Some(0));
}

#[test]
fn friends_take_turns_and_a_friend_gone_is_the_roads() {
    let mut r = Relay::new(0, 3);
    let (came, _) = r.roster(0, &[0, 1]);
    assert!(came);
    assert_eq!(r.giver.seat, Some(0));
    assert_eq!(r.receiver.seat, Some(1));
    r.pass_on();
    assert_eq!(r.giver.seat, Some(1));
    assert_eq!(r.receiver.seat, Some(0));
    let (_, went) = r.roster(0, &[0]);
    assert!(went);
    // the friend gone, the road's own runner brings you the words; every stage after is yours
    assert_eq!(r.giver.seat, None);
    assert_eq!(r.receiver.seat, Some(0));
    r.pass_on();
    assert_eq!(r.giver.seat, Some(0));
    assert_eq!(r.receiver.seat, None);
    r.pass_on();
    assert_eq!(r.giver.seat, Some(0));
}

#[test]
fn three_friends_wait_in_turn() {
    let mut r = Relay::new(0, 3);
    r.roster(0, &[0, 1, 2]);
    assert_eq!(r.waiting(), vec![2]);
    r.pass_on();
    assert_eq!(r.giver.seat, Some(1));
    assert_eq!(r.receiver.seat, Some(2));
    assert_eq!(r.waiting(), vec![0]);
}

#[test]
fn breath_decides_the_words() {
    assert_eq!(words_lost(1.0), 0);
    assert_eq!(words_lost(0.2), 1);
    assert_eq!(words_lost(0.0), 3);
    let mut r = Relay::new(0, 3);
    assert_eq!(r.change(9), CORDS as u8);
    assert_eq!(r.change(1), 0);
}

/// The times of a few ways of running (`cargo test -p chasqui print_times -- --ignored --nocapture`), to tune by.
#[test]
#[ignore]
fn print_times() {
    for (name, b) in [
        ("careful", 0.45f32),
        ("hard", 0.25),
        ("flat", -1.0),
        ("jog", 2.0),
    ] {
        let (t, lost, day) = play(move |r| r.giver.breath > b, Some(HEAR * 0.8));
        eprintln!("{name}: {t:.1} s, {lost} lost, by day {day}");
    }
}

#[test]
fn two_frame_rates_run_the_same_round() {
    // one phone at 60 frames a second, one at 23, the same finger: the same runner at the same time
    let run = |fps: f32| {
        let mut r = Relay::new(0, 77);
        r.roster(0, &[0]);
        let mut owed = 0.0;
        let mut t = 0.0;
        let mut called = None;
        while t < 30.0 {
            let hold = (t % 4.0) < 2.5;
            let h = r.advance(&mut owed, 1.0 / fps, hold, true);
            if h.pass && called.is_none() {
                called = Some(t);
            }
            t += 1.0 / fps;
        }
        (r.stage_i, r.giver.x, r.day, called)
    };
    let (a, b) = (run(60.0), run(23.0));
    assert_eq!(a.0, b.0);
    assert!((a.1 - b.1).abs() < 0.3, "{a:?} {b:?}");
    assert!((a.2 - b.2).abs() < 0.1, "{a:?} {b:?}");
    let (pa, pb) = (a.3.unwrap(), b.3.unwrap());
    assert!((pa - pb).abs() < 0.15, "{pa} {pb}");
}
#[test]
fn out_of_breath_on_the_road_a_cord_tangles_there_and_then() {
    let mut r = Relay::new(0, 12345);
    r.roster(0, &[0]);
    r.giver.breath = 0.3;
    let mut knotted = 0;
    for _ in 0..(12 * 60) {
        let h = r.step(1.0 / 60.0, true, true);
        knotted += h.knotted;
        if knotted > 0 {
            assert!(r.giver.spent && r.phase == Phase::Run);
            break;
        }
    }
    assert_eq!(knotted, 1);
    assert_eq!(r.changed.iter().filter(|c| **c).count(), 1);
    // with the words' rule off, no word goes, however breathless
    let mut r = Relay::new(0, 12345);
    r.roster(0, &[0]);
    r.on[WORDS] = false;
    r.giver.breath = 0.3;
    for _ in 0..(12 * 60) {
        assert_eq!(r.step(1.0 / 60.0, true, true).knotted, 0);
    }
}
