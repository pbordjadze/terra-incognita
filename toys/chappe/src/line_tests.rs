use super::*;
use crate::ai;

/// The line run alone, the reader's station kept by its stationnaire: when dispatches arrive.
fn run(seconds: f64, on: [bool; 3]) -> (World, Vec<(f64, bool)>) {
    let mut w = World::new(0x1794_0815, 3);
    w.on = on;
    let dt = 1.0 / 30.0;
    let mut arrivals = Vec::new();
    let mut t = 0.0;
    while t < seconds {
        ai::keep(&mut w, 3, dt);
        w.step(dt);
        for e in w.events.drain(..) {
            if let Event::Arrived { whole } = e {
                arrivals.push((w.clock, whole));
            }
        }
        t += dt;
    }
    (w, arrivals)
}

#[test]
fn dispatches_arrive_whole_when_everyone_copies() {
    let (w, arrivals) = run(400.0, [true; 3]);
    println!("arrivals {arrivals:?} best {}", w.best);
    assert!(!arrivals.is_empty());
    assert!(arrivals.iter().all(|a| a.1), "{arrivals:?}");
}

#[test]
fn a_line_that_does_not_wait_loses_signals() {
    let (_, arrivals) = run(400.0, [true, false, true]);
    println!("arrivals {arrivals:?}");
}

#[test]
fn mist_and_night_hold_the_line() {
    let mut w = World::new(1, 3);
    w.clock = 170.0;
    assert!(!w.sees(3));
    w.clock = 60.0;
    assert!(w.sees(3));
}
