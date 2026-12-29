use super::*;

fn feel() -> Feel {
    Feel {
        half_width: 10.0,
        cross: 0.5,
        start: 8.0,
        top: 20.0,
        ramp: 60.0,
        chain: 3.0,
        settle: 0.4,
        idle: 5.0,
    }
}

#[test]
fn a_touch_takes_over_and_steers() {
    let mut r = Run::new(feel());
    assert_eq!(r.pilot, Pilot::Own);
    assert!(r.thumb(5.0, true));
    assert_eq!(r.pilot, Pilot::Thumb);
    for _ in 0..60 {
        r.step(1.0 / 60.0);
    }
    assert!((r.x - 5.0).abs() < 0.3, "{}", r.x);
    // it can't cross faster than its cap
    r.thumb(-10.0, false);
    r.step(1.0 / 60.0);
    assert!(r.vx.abs() <= 2.0 * 10.0 / 0.5 + 1e-9);
}

#[test]
fn chains_and_hits_and_again() {
    let mut r = Run::new(feel());
    r.thumb(0.0, true);
    r.take_events();
    r.near(0.5);
    r.step(1.0);
    r.near(0.2);
    assert_eq!(r.chain, 2);
    r.step(4.0 / 0.1 * 0.1);
    for _ in 0..40 {
        r.step(0.1);
    }
    r.near(0.9);
    assert_eq!(r.chain, 1);
    assert_eq!(r.best_chain, 2);
    r.hit();
    assert!(!r.going());
    let ev = r.take_events();
    assert!(matches!(ev.last(), Some(Event::Hit { best: true })));
    // the touch right after the hit doesn't restart; one after the settle does
    assert!(!r.thumb(0.0, true));
    for _ in 0..5 {
        r.step(0.1);
    }
    assert!(r.thumb(0.0, true));
    assert_eq!(r.runs, 2);
    assert_eq!(r.nears, 0);
}

#[test]
fn left_alone_the_pilot_flies_again() {
    let mut r = Run::new(feel());
    r.thumb(0.0, true);
    r.hit();
    for _ in 0..60 {
        r.step(0.1);
    }
    assert_eq!(r.pilot, Pilot::Own);
    assert!(r.going());
}

#[test]
fn junk_is_harmless() {
    let mut r = Run::new(feel());
    r.thumb(f64::NAN, true);
    r.step(f64::INFINITY);
    r.restore("nan 1 2");
    r.restore("garbage");
    r.restore("1e300 5 7");
    assert!(r.x.is_finite() && r.best <= 1e7);
    let s = r.save();
    let mut q = Run::new(feel());
    q.restore(&s);
    assert_eq!(q.runs, r.runs);
}

#[test]
fn a_junk_save_changes_nothing() {
    let mut r = Run::new(feel());
    r.restore("120 4 7");
    r.restore("x 5 3 2");
    r.restore("NaN 1 2");
    assert_eq!((r.best, r.best_nears, r.runs), (120.0, 4, 7));
}
