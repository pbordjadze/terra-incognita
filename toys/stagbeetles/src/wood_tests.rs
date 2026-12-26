//! The evening's rules, held over minutes of it.

use super::*;

#[test]
fn the_evening_keeps_going_and_stays_finite() {
    let mut w = Wood::new();
    let mut throws = 0;
    for _ in 0..(60 * 180) {
        w.run(1.0 / 60.0);
        throws += w.events.iter().filter(|e| **e == Event::Throw).count();
        w.events.clear();
        for b in &w.beetles {
            assert!(b.p.iter().all(|v| v.is_finite()));
            assert!(b.x.abs() < 40.0);
        }
    }
    assert!(throws >= 4, "only {throws} throws in three minutes");
}

#[test]
fn without_claws_fights_end_in_a_push() {
    let mut w = Wood::new();
    w.on[GRIP] = false;
    let mut lifts = 0;
    for _ in 0..(60 * 60) {
        w.run(1.0 / 60.0);
        lifts += w
            .beetles
            .iter()
            .filter(|b| matches!(b.act, Act::Lift { .. }))
            .count();
    }
    assert_eq!(lifts, 0);
}

#[test]
fn beetles_on_the_bark_keep_their_room() {
    let mut w = Wood::new();
    let rivals = |a: &Beetle| match a.act {
        Act::Square { rival, .. } | Act::Grapple { rival, .. } | Act::Lift { rival, .. } => {
            Some(rival)
        }
        _ => None,
    };
    let mut worst = f64::INFINITY;
    for _ in 0..(180 * 60) {
        w.run(1.0 / 60.0);
        for i in 0..w.beetles.len() {
            for j in i + 1..w.beetles.len() {
                let (a, b) = (&w.beetles[i], &w.beetles[j]);
                if !a.on_bark() || !b.on_bark() || rivals(a) == Some(j) {
                    continue;
                }
                let r = (a.x - b.x).abs() / (reach(a, b.x) + reach(b, a.x));
                if r < 1.0 {
                    println!(
                        "TOO CLOSE {r:.2} {i} {:?} @{:.1} / {j} {:?} @{:.1}",
                        a.act, a.x, b.act, b.x
                    );
                }
                worst = worst.min(r);
            }
        }
    }
    // their pictures never overlap: antlers to back, or back to back, with room between
    assert!(
        worst >= 1.0,
        "two beetles came to {worst:.2} of their reach"
    );
}
