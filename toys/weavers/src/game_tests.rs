//! The game's tests: a day alone, and phones at different frame rates agreeing.
use super::*;
use crate::nest::Cell;

#[test]
fn a_day_alone_builds_and_ends_in_a_count() {
    let mut g = Game::new();
    let mut line = Line::default();
    let mut t = 0.0;
    let mut counted = None;
    let p = nest::door(nest::ORDER[5]);
    while t < day::ROUND {
        if (t * 2.0).fract() < 1.0 / 60.0 * 2.0 && g.building() {
            g.tap([p[0], p[1] + 0.03], &mut line);
        }
        g.run(t, 1.0 / 60.0, &mut line);
        for e in g.events.drain(..) {
            if let Event::Night { warm, of } = e {
                counted = Some((warm, of));
            }
        }
        t += 1.0 / 60.0;
    }
    let (warm, of) = counted.expect("the night was counted");
    assert!(warm <= of && of == nest::FIRST_OPEN as u32 * nest::PER_CHAMBER);
}

/// The world a phone sees, played at `fps` for `secs`: the shared events in order, and the genet
/// and the nest sampled every sixth of a second.
fn played(fps: u32, secs: f64) -> (Vec<Event>, Vec<(u8, u64)>, Vec<Cell>) {
    let mut g = Game::new();
    let mut line = Line::default();
    let mut events = Vec::new();
    let mut samples = Vec::new();
    let frames = (secs * fps as f64) as u32;
    for i in 0..=frames {
        let t = i as f64 / fps as f64;
        g.run(t, 1.0 / fps as f64, &mut line);
        for e in g.events.drain(..) {
            let shared = match e {
                Event::Straw { owner, .. } | Event::Peck { owner, .. } => owner == 0,
                Event::Genet(_) | Event::Judged { .. } | Event::Night { .. } | Event::Dawn => true,
                _ => false,
            };
            if shared {
                events.push(e);
            }
        }
        if (i * 6) % fps == 0 {
            samples.push((g.genet.phase as u8, (g.genet.s * 1e9).round() as u64));
        }
    }
    (events, samples, g.nest.cells.to_vec())
}

#[test]
fn phones_at_different_frame_rates_see_the_same_day() {
    let secs = day::ROUND * 1.6;
    let (e30, s30, n30) = played(30, secs);
    let (e120, s120, n120) = played(120, secs);
    let (e144, s144, n144) = played(144, secs);
    assert!(e30.iter().any(|e| matches!(e, Event::Night { .. })));
    assert!(e30.iter().any(|e| matches!(e, Event::Genet(_))));
    assert_eq!(e30, e120);
    assert_eq!(e30, e144);
    assert_eq!(s30, s120);
    assert_eq!(s30, s144);
    assert_eq!(n30, n120);
    assert_eq!(n30, n144);
}
