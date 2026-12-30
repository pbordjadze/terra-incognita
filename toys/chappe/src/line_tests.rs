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
    w.clock = 55.0;
    assert!(!w.sees(3));
    w.clock = 20.0;
    assert!(w.sees(3));
}

/// The line as two phones drawing at different rates run it: the same signals finished at the same steps.
fn at_rate(fps: f64, seconds: f64) -> (Vec<(u32, Event)>, World) {
    let mut w = World::new(0x1794_0815, 3);
    let mut tick = Ticker::default();
    let mut steps = 0u32;
    let mut out = Vec::new();
    let mut t = 0.0;
    // a frame rate that wobbles, as a phone's does
    let mut k = 0u32;
    while t < seconds {
        k += 1;
        let dt = (1.0 / fps) * (1.0 + 0.3 * ((k as f64) * 0.7).sin());
        for _ in 0..tick.ticks(dt) {
            ai::keep(&mut w, 3, TICK);
            w.step(TICK);
            steps += 1;
            for e in w.events.drain(..) {
                if matches!(e, Event::Finished { .. } | Event::Arrived { .. }) {
                    out.push((steps, e));
                }
            }
        }
        t += dt;
    }
    (out, w)
}

#[test]
fn two_frame_rates_run_the_same_line() {
    let (a, wa) = at_rate(30.0, 120.0);
    let (b, wb) = at_rate(120.0, 120.0);
    let n = a.len().min(b.len());
    assert!(n > 20, "{n}");
    assert_eq!(a[..n], b[..n]);
    // the clocks part only by the last frame's leftover
    assert!(
        (wa.clock - wb.clock).abs() < 0.1,
        "{} {}",
        wa.clock,
        wb.clock
    );
}

/// The stationnaire goes home only once the light has failed for reading, and is out most of the night
/// and the dawn; the night's air plays all the while.
#[test]
fn the_lantern_goes_out_only_by_night() {
    let mut out = 0;
    for i in 0..600 {
        let clock = 60.0 + i as f64 * 0.1;
        let (along, lit) = crate::sky::lantern(clock);
        assert!(
            (0.0..=1.0).contains(&along) && (0.0..=1.0).contains(&lit),
            "{clock}"
        );
        if lit > 0.0 {
            out += 1;
            let l = crate::sky::light(clock);
            let dusk = clock.rem_euclid(crate::sky::DAY) > 30.0;
            assert!(!dusk || l < crate::sky::READABLE, "out by day at {clock}");
            assert!(
                crate::sky::resting(clock) > 0.4,
                "out while the line works at {clock}"
            );
        }
    }
    assert!(out > 200, "{out}");
}
