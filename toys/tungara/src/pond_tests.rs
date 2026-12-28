//! The pond's rules, checked without pictures.

use super::*;

#[test]
fn a_hidden_chuck_is_worth_less() {
    let mut p = Pond::new(3);
    p.people = [true; SLOTS];
    p.begin(1, 10.0, Some(2));
    // a rival starts just before the chucks: his loud whine covers them
    p.begin(2, 10.0 + 0.30, Some(0));
    let lead = p.log[0];
    let hidden = p.worth(&lead);
    let mut q = Pond::new(3);
    q.people = [true; SLOTS];
    q.begin(1, 10.0, Some(2));
    let clear = q.worth(&q.log[0]);
    assert!(hidden < clear, "{hidden} {clear}");
}

#[test]
fn alone_the_chorus_goes_on_and_a_female_chooses() {
    let mut p = Pond::new(9);
    p.clock = 3.0;
    let mut t = 0.0;
    let mut calls = 0;
    let mut clasps = 0;
    for _ in 0..(60 * 60) {
        t += 1.0 / 60.0;
        p.step(t, 1.0 / 60.0, true);
        for e in p.events.drain(..) {
            match e {
                Event::Ai { .. } => calls += 1,
                Event::Clasp { .. } => clasps += 1,
                _ => {}
            }
        }
    }
    assert!(calls > 60, "{calls}");
    assert!(clasps >= 1, "{clasps}");
}
