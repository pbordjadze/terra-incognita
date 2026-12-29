//! The herd's rules, checked without a picture: `cargo test --release -p hustai --lib`.

use crate::herd::{dist, Herd, Kind, RING, RING_R};

fn run(h: &mut Herd, secs: f64) {
    for _ in 0..(secs * 60.0) as usize {
        h.run(1.0 / 60.0);
        h.events.clear();
    }
}

#[test]
fn the_mares_ring_the_foals_when_wolves_come() {
    let mut h = Herd::new(7);
    run(&mut h, 8.0);
    assert!(h.alarm > 0.9, "the wolves are out: alarm {}", h.alarm);
    let mares: Vec<f64> = h
        .horses
        .iter()
        .filter(|m| m.kind == Kind::Mare)
        .map(|m| dist(m.p, h.c))
        .collect();
    for d in &mares {
        assert!((d - RING_R).abs() < 1.2, "a mare off the ring: {mares:?}");
    }
    for f in h.horses.iter().filter(|f| f.kind == Kind::Foal && f.here()) {
        assert!(dist(f.p, h.c) < RING_R - 0.8, "a foal outside the ring");
    }
}

#[test]
fn with_the_ring_the_foals_live_and_without_it_one_is_taken() {
    let foals = |h: &Herd| {
        h.horses
            .iter()
            .filter(|f| f.kind == Kind::Foal && f.here())
            .count()
    };
    let mut a = Herd::new(7);
    run(&mut a, 30.0);
    assert_eq!(foals(&a), 3, "the ring held");
    let mut b = Herd::new(7);
    b.on[RING] = false;
    let mut lost = false;
    for _ in 0..60 {
        run(&mut b, 1.0);
        lost |= foals(&b) < 3;
    }
    assert!(lost, "no ring, and the wolves never took a foal");
}

#[test]
fn the_pack_goes_home_and_comes_back() {
    let mut h = Herd::new(3);
    let mut left = false;
    let mut back = false;
    for _ in 0..120 {
        run(&mut h, 1.0);
        let out = h.pack.out();
        if out == 0 {
            left = true;
        } else if left {
            back = true;
        }
    }
    assert!(left && back, "left {left}, back {back}");
}

#[test]
fn nothing_becomes_nan_under_a_finger() {
    let mut h = Herd::new(1);
    for k in 0..2000 {
        let a = k as f64 * 0.37;
        h.pack.finger = if k % 300 < 200 {
            Some([a.cos() * 12.0, a.sin() * 9.0])
        } else {
            None
        };
        h.run(1.0 / 60.0);
        h.events.clear();
    }
    for x in &h.horses {
        assert!(x.p[0].is_finite() && x.p[1].is_finite());
    }
    for w in &h.pack.wolves {
        assert!(w.p[0].is_finite() && w.p[1].is_finite());
    }
}
