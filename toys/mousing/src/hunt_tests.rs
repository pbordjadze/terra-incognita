//! The hunt's tests: the leap's hold, what the attract mode catches, whose round a catch counts in,
//! and the holes filling in.

use super::*;

#[test]
fn leap_and_hold_invert() {
    for k in 0..20 {
        let len = LMIN + (LMAX - LMIN) * k as f64 / 19.0;
        assert!((leap_len(hold_for(len)) - len).abs() < 1e-6);
    }
}

/// Hold a finger (or the demo's ghost) on the vole until the crouch gives the leap that reaches it, let go, and play on.
fn finger_leap(h: &mut Hunt, demo: bool) {
    h.vole.moving = false;
    h.vole.twitch = 1.0;
    let len = dist(h.fox.p, h.vole.p) - 0.2;
    let at = h.vole.p;
    h.down(at, demo);
    let mut held = 0.0;
    while held < hold_for(len) {
        h.run(0.01);
        held += 0.01;
    }
    h.up(at);
    for _ in 0..300 {
        h.run(0.01);
    }
}

#[test]
fn the_fox_by_itself_sets_no_best() {
    let mut h = Hunt::new(3);
    let mut caught = 0;
    for _ in 0..(90.0 / 0.02) as usize {
        h.run(0.02);
        caught += h
            .events
            .iter()
            .filter(|e| matches!(e, Event::Catch { .. }))
            .count();
        h.events.clear();
    }
    assert!(caught >= 3 && h.knots > 0, "caught {caught}");
    assert!(!h.counts);
    assert_eq!(h.best, 0);
}

#[test]
fn a_fingers_catch_sets_the_best() {
    let mut h = Hunt::new(5);
    h.fox.p = [0.0, -1.0];
    h.fox.pose = Pose::Idle;
    h.vole.p = [0.3, 0.4];
    finger_leap(&mut h, false);
    assert!(h.counts);
    assert_eq!((h.knots, h.best), (1, 1));
}

#[test]
fn the_foxs_own_leap_landing_in_a_fingers_round_does_not_score() {
    let mut h = Hunt::new(7);
    h.fox.p = [0.0, -1.0];
    h.fox.heading = 0.0;
    h.vole.p = [0.0, 0.2];
    h.vole.moving = false;
    h.vole.taken = false;
    // the fox leaps by itself, straight onto the vole, and a finger comes down while it is in the air
    h.leap(hold_for(1.0));
    h.down([1.5, -1.5], false);
    assert!(!h.attract && h.counts);
    for _ in 0..200 {
        h.run(0.01);
    }
    assert!(h.events.iter().any(|e| matches!(e, Event::Catch { .. })));
    assert_eq!((h.knots, h.misses, h.best), (0, 0, 0));
}

#[test]
fn old_holes_fill_in() {
    let mut h = Hunt::new(9);
    h.fox.p = [0.0, -1.0];
    h.fox.heading = 0.0;
    h.vole.p = [2.0, 3.0];
    h.leap(hold_for(1.0));
    for _ in 0..150 {
        h.run(0.01);
    }
    assert_eq!(h.holes.len(), 1);
    for _ in 0..(HOLE_LIFE / 0.01) as usize {
        h.run(0.01);
    }
    assert!(h.holes.is_empty());
}

#[test]
fn the_attract_mode_catches_some() {
    let mut h = Hunt::new(3);
    let mut caught = 0;
    for _ in 0..(60.0 / 0.02) as usize {
        h.run(0.02);
        caught += h
            .events
            .iter()
            .filter(|e| matches!(e, Event::Catch { .. }))
            .count();
        h.events.clear();
    }
    assert!(caught >= 3, "caught {caught}");
}

#[test]
fn the_demos_catch_sets_no_best() {
    let mut h = Hunt::new(5);
    h.fox.p = [0.0, -1.0];
    h.fox.pose = Pose::Idle;
    h.vole.p = [0.3, 0.4];
    finger_leap(&mut h, true);
    assert!(h.events.iter().any(|e| matches!(e, Event::Catch { .. })));
    assert!(!h.events.iter().any(|e| matches!(e, Event::Best { .. })));
    assert_eq!((h.knots, h.best), (1, 0));
    // a finger after the demo takes the round over, its yarn clean, and its catch is the best
    h.events.clear();
    h.fox.p = [0.0, -1.0];
    h.fox.pose = Pose::Idle;
    h.vole.p = [0.3, 0.4];
    h.vole.taken = false;
    finger_leap(&mut h, false);
    assert!(h.counts && !h.demo);
    assert_eq!((h.knots, h.best), (1, 1));
}

#[test]
fn a_taken_finger_stands_the_fox_up_unleapt() {
    let mut h = Hunt::new(5);
    h.fox.p = [0.0, -1.0];
    h.fox.pose = Pose::Idle;
    h.down(h.vole.p, false);
    for _ in 0..80 {
        h.run(0.01);
    }
    assert!(matches!(h.fox.pose, Pose::Crouch { .. }));
    h.events.clear();
    h.cancel();
    assert!(matches!(h.fox.pose, Pose::Idle) && h.finger.is_none());
    for _ in 0..200 {
        h.run(0.01);
    }
    assert!(!h.events.iter().any(|e| matches!(e, Event::Leap { .. })));
}
