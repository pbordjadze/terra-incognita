//! The roost's own tests: a call spreads, the night comes round, dawn empties the river.

use super::*;

#[test]
fn a_call_runs_through_the_roost() {
    let mut r = Roost::new(3);
    r.t = 50.0;
    for _ in 0..60 {
        r.step(1.0 / 60.0);
    }
    r.events.clear();
    let me = r.me_index();
    r.act(me, Move::Call);
    let mut calls = 0;
    for _ in 0..240 {
        r.step(1.0 / 60.0);
        calls += r
            .events
            .iter()
            .filter(|e| matches!(e, Ev::Call { .. }))
            .count();
        r.events.clear();
    }
    assert!(calls >= 3, "only {calls} calls followed");
}

#[test]
fn the_night_comes_round() {
    let mut r = Roost::new(5);
    for _ in 0..(100 * 30) {
        r.step(1.0 / 30.0);
        r.events.clear();
    }
    assert!(r.t < 50.0, "{}", r.t);
    assert!(r.night == 2);
    assert!(r.fliers.len() < 600);
}

#[test]
fn all_but_the_late_few_are_gone_by_the_iris() {
    let mut r = Roost::new(11);
    while r.t < OUT_AT + 0.5 {
        r.step(1.0 / 24.0);
        r.events.clear();
    }
    let left: Vec<_> = r
        .cranes
        .iter()
        .filter(|c| c.here() && !(c.who == crate::roost::Who::Wild && crate::dawn::late(c.seed)))
        .map(|c| (c.who, c.air))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    let late = r.cranes.iter().filter(|c| c.here()).count();
    assert!(
        late > 0 && late * 4 < r.cranes.len(),
        "{late} of {}",
        r.cranes.len()
    );
}

#[test]
fn the_near_roost_is_full() {
    let r = Roost::new(11);
    let n = r.cranes.len();
    let mid = r.cranes.iter().filter(|c| c.z > 10.0 && c.z < 22.0).count();
    let front = r.cranes.iter().filter(|c| c.z < BAR[0]).count();
    eprintln!(
        "near {n}, front {front}, mid {mid}, slots {}",
        r.slots.len()
    );
    assert!(n > 80, "{n}");
}
