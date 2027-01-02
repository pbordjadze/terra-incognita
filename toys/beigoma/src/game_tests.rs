use super::*;
use crate::physics::{Physics, State};

fn throw(seat: usize, wind: f64, aim: f64, strength: f64) -> Throw {
    Throw {
        seat,
        kind: Kind::Chudaka,
        wind,
        aim,
        strength,
        at: 0.0,
    }
}

#[test]
fn a_throw_is_a_line_and_back() {
    let t = Throw {
        seat: 1,
        kind: Kind::Pecha,
        wind: -3.25,
        aim: 0.125,
        strength: 0.5,
        at: 0.3125,
    };
    let line = t.to_line();
    assert_eq!(
        line,
        "seat 1 pecha wind -3.25 aim +0.125 strength 0.500 at 0.3125"
    );
    assert_eq!(Throw::from_line(&line, 2), Some(t));
}

#[test]
fn junk_and_impossible_throws_are_refused() {
    let ok = "seat 0 takao wind +2.00 aim +0.000 strength 0.450 at 0.0000";
    assert!(Throw::from_line(ok, 2).is_some());
    for bad in [
        "",
        "seat",
        "seat 0 takao wind +2.00 aim +0.000 strength 0.450",
        "seat 2 takao wind +2.00 aim +0.000 strength 0.450 at 0.0000",
        "seat 0 marble wind +2.00 aim +0.000 strength 0.450 at 0.0000",
        "seat 0 takao wind +0.50 aim +0.000 strength 0.450 at 0.0000",
        "seat 0 takao wind +7.00 aim +0.000 strength 0.450 at 0.0000",
        "seat 0 takao wind +2.00 aim +1.500 strength 0.450 at 0.0000",
        "seat 0 takao wind +2.00 aim +0.000 strength 1.450 at 0.0000",
        "seat 0 takao wind +2.00 aim +0.000 strength 0.450 at -1.0",
        "seat 0 takao wind NaN aim +0.000 strength 0.450 at 0.0000",
        "seat 0 takao spin +2.00 aim +0.000 strength 0.450 at 0.0000",
        "seat -1 takao wind +2.00 aim +0.000 strength 0.450 at 0.0000",
    ] {
        assert_eq!(Throw::from_line(bad, 2), None, "{bad}");
    }
}

#[test]
fn the_seats_face_the_middle_as_the_kit_lays_them() {
    use toy_kit::seats::Seats;
    for n in 1..=MOST {
        let seats = Seats::facing(n, [390.0, 844.0]);
        for s in 0..n {
            let up = seats.seat(s).edge.up();
            let (mine, _) = facing(s, n);
            assert!(
                (up[0] - mine[0]).abs() < 1e-9 && (up[1] - mine[1]).abs() < 1e-9,
                "{n} seats, seat {s}"
            );
        }
    }
}

#[test]
fn a_middling_throw_lands_in_the_middle() {
    let (_, at, ..) = launch(&throw(0, 3.0, 0.0, 0.45), 2, 1);
    assert!((at[0] * at[0] + at[1] * at[1]).sqrt() < 0.1 * physics::R);
    let (_, far, ..) = launch(&throw(1, 3.0, 0.0, 1.0), 2, 1);
    assert!((far[0] * far[0] + far[1] * far[1]).sqrt() > physics::R);
}

#[test]
fn more_cord_more_spin_and_the_winding_sets_the_way() {
    let (.., s2, _, _) = launch(&throw(0, 2.0, 0.0, 0.45), 2, 1);
    let (.., s5, _, _) = launch(&throw(0, 5.0, 0.0, 0.45), 2, 1);
    let (.., back, _, _) = launch(&throw(0, -5.0, 0.0, 0.45), 2, 1);
    assert!(s5 > s2 && s2 > 0.0);
    assert!((back + s5).abs() < 1e-9);
}

#[test]
fn a_seat_throws_once_and_never_into_the_past() {
    let mut r = Round::new(2, 3, Physics::default());
    assert!(r.throw(throw(0, 3.0, 0.0, 0.45)));
    assert!(!r.throw(throw(0, 3.0, 0.0, 0.45)));
    r.run(0.5);
    assert!(!r.throw(throw(1, 3.0, 0.0, 0.45)), "at 0 is past");
    let late = Throw {
        at: r.t(),
        ..throw(1, 3.0, 0.0, 0.45)
    };
    assert!(r.throw(late));
}

#[test]
fn thrown_off_the_canvas_loses() {
    let mut r = Round::new(2, 3, Physics::default());
    r.throw(throw(0, 3.0, 0.0, 0.45));
    r.throw(throw(1, 3.0, 0.0, 1.0));
    r.run(2.0);
    assert_eq!(r.outcome, Some(Outcome::Won(0)));
}

fn both_in(seed: u64) -> Round {
    let mut r = Round::new(2, seed, Physics::default());
    r.throw(throw(0, 4.0, -0.9, 0.3));
    r.throw(throw(1, 4.0, -0.9, 0.3));
    r.run(0.6);
    assert!(r.alive(0) && r.alive(1));
    r
}

#[test]
fn knocked_over_the_rim_loses() {
    let mut r = both_in(4);
    let i = r.top[1].unwrap();
    r.canvas.tops[i].pos = [physics::R * 0.97, 0.0];
    r.canvas.tops[i].vel = [1.0, 0.0];
    r.run(0.2);
    assert_eq!(r.outcome, Some(Outcome::Won(0)));
}

#[test]
fn the_first_to_stop_loses() {
    let mut r = both_in(5);
    let i = r.top[0].unwrap();
    r.canvas.tops[i].spin = 1.0;
    r.run(0.2);
    assert_eq!(r.canvas.tops[i].state, State::Fallen);
    assert_eq!(r.outcome, Some(Outcome::Won(1)));
}

#[test]
fn the_last_spinning_wins_and_together_is_a_draw() {
    // three round the bucket: the round goes on until only one spins
    let mut r = Round::new(3, 6, Physics::default());
    for s in 0..3 {
        r.throw(throw(s, 4.0, -0.9, 0.3));
    }
    r.run(0.6);
    let i0 = r.top[0].unwrap();
    r.canvas.tops[i0].spin = 1.0;
    r.run(0.1);
    assert_eq!(r.outcome, None, "two still spin");
    let i2 = r.top[2].unwrap();
    r.canvas.tops[i2].spin = 1.0;
    r.run(0.1);
    assert_eq!(r.outcome, Some(Outcome::Won(1)));
    // two stopping in the same moment
    let mut d = both_in(7);
    for s in 0..2 {
        let i = d.top[s].unwrap();
        d.canvas.tops[i].spin = 1.0;
    }
    d.run(0.1);
    assert_eq!(d.outcome, Some(Outcome::Drawn));
}

#[test]
fn not_throwing_loses() {
    let mut r = Round::new(2, 8, Physics::default());
    r.throw(throw(0, 3.0, 0.0, 0.45));
    r.give_up(1);
    r.run(1.0);
    assert_eq!(r.outcome, Some(Outcome::Won(0)));
}

#[test]
fn played_for_keeps_the_winner_takes_the_tops() {
    let mut r = Round::new(2, 3, Physics::default());
    r.throw(throw(0, 3.0, 0.0, 0.45));
    r.throw(Throw {
        kind: Kind::Pecha,
        ..throw(1, 3.0, 0.0, 1.0)
    });
    r.run(2.0);
    let mut keeps = Game::new(2, Physics::default(), true);
    keeps.finish(&r);
    assert_eq!(keeps.taken[0], vec![(1, Kind::Pecha)]);
    assert_eq!(keeps.wins(), vec![1, 0]);
    let mut friendly = Game::new(2, Physics::default(), false);
    friendly.finish(&r);
    assert!(friendly.taken[0].is_empty());
    assert_eq!(friendly.wins(), vec![1, 0]);
}

#[test]
fn a_match_comes_back_from_its_throws() {
    let rules = Physics::default();
    let mut g = Game::new(2, rules, true);
    for k in 0..4u64 {
        let mut r = Round::new(2, 100 + k, rules);
        r.throw(throw(0, 2.0 + k as f64, 0.1 * k as f64, 0.4));
        r.run(0.25);
        let t = r.t();
        r.throw(Throw {
            at: t,
            ..throw(1, -3.0, -0.2, 0.5)
        });
        r.run(LONGEST + 5.0);
        assert!(r.outcome.is_some());
        g.finish(&r);
    }
    // as lines and back
    let lines: Vec<Vec<String>> = g
        .rounds
        .iter()
        .map(|r| r.throws.iter().map(|t| t.to_line()).collect())
        .collect();
    let rounds: Vec<Record> = g
        .rounds
        .iter()
        .zip(&lines)
        .map(|(r, ls)| {
            Record::of(
                r.seed,
                ls.iter().map(|l| Throw::from_line(l, 2).unwrap()).collect(),
                r.outcome,
            )
        })
        .collect();
    let again = Game::replay(2, rules, true, &rounds).expect("replays");
    assert_eq!(again, g);
    // a record whose outcome the throws don't give is refused
    let mut wrong = rounds.clone();
    wrong[0].outcome = Some(Outcome::Drawn);
    if rounds[0].outcome != Some(Outcome::Drawn) {
        assert!(Game::replay(2, rules, true, &wrong).is_none());
    }
}

#[test]
fn a_round_given_up_or_switched_midway_comes_back() {
    let rules = Physics::default();
    let mut g = Game::new(2, rules, true);
    // seat 0 gives up before throwing; seat 1 throws and wins
    let mut r = Round::new(2, 7, rules);
    r.give_up(0);
    r.throw(throw(1, 3.0, 0.0, 0.4));
    r.run(LONGEST + 5.0);
    assert_eq!(r.outcome, Some(Outcome::Won(1)));
    g.finish(&r);
    // both throw, then the canvas's sag and friction are switched off part way, and keeps off
    let mut r = Round::new(2, 8, rules);
    r.throw(throw(0, 4.0, 0.1, 0.5));
    r.throw(throw(1, -3.0, -0.1, 0.45));
    r.run(0.7);
    r.set_rules(Physics {
        sag: false,
        friction: true,
    });
    r.run(0.4);
    r.set_rules(Physics {
        sag: false,
        friction: false,
    });
    r.run(LONGEST + 5.0);
    assert!(r.outcome.is_some());
    assert_eq!(r.changes.len(), 2);
    g.keeps = false;
    g.finish(&r);
    let after = Physics {
        sag: false,
        friction: false,
    };
    let again = Game::replay(2, after, false, &g.rounds).expect("replays");
    assert_eq!(again.rounds, g.rounds);
    assert_eq!(again.taken, g.taken);
    // without the give-up the first round never ends as it did
    let mut lost = g.rounds.clone();
    lost[0].gave_up.clear();
    assert!(Game::replay(2, after, false, &lost).is_none());
}
