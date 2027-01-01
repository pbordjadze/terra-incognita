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

#[test]
fn a_night_with_every_bird_warm_opens_a_chamber_at_dawn() {
    let mut g = Game::new();
    let mut line = Line::default();
    for c in &mut g.nest.cells {
        c.n = nest::SLOTS as u8;
    }
    // no raider this day
    g.genet.came = true;
    let mut opened = None;
    let mut t = 0.0;
    while t < day::ROUND - day::OPENING - 1.0 {
        g.run(t, 1.0 / 60.0, &mut line);
        for e in g.events.drain(..) {
            if let Event::Opened(k) = e {
                opened = Some(k);
            }
        }
        t += 1.0 / 60.0;
    }
    assert_eq!(opened, Some(nest::ORDER[nest::FIRST_OPEN as usize]));
    assert_eq!(g.nest.open, nest::FIRST_OPEN + 1);
    assert!(g.nest.built(opened.unwrap()));
}

#[test]
fn a_driven_off_genet_runs_down_the_trunk_and_away() {
    let n = nest::Nest::new();
    let mut s = day::Genet::default();
    let mut d = 0.0;
    while s.phase != Phase::Climbing {
        s.run(d, 0.1, 0, &n, true);
        d += 0.1;
    }
    for _ in 0..40 {
        s.run(d, 0.1, 0, &n, true);
        d += 0.1;
    }
    let up = s.head().unwrap();
    for _ in 0..day::HITS {
        s.peck();
    }
    assert_eq!(s.phase, Phase::Falling);
    let mut low = up[1];
    let mut steps = 0;
    while s.phase == Phase::Falling && steps < 200 {
        s.run(d, 0.1, 0, &n, true);
        if let Some(h) = s.head() {
            low = low.min(h[1]);
        }
        d += 0.1;
        steps += 1;
    }
    assert!(low < 0.05, "it came down the trunk: {low}");
    assert_eq!(s.phase, Phase::Away);
}

#[test]
fn the_colonys_mob_ends_with_the_genet_driven_down_and_off() {
    let n = nest::Nest::new();
    let mut s = day::Genet::default();
    let mut d = 0.0;
    let (mut mob_from, mut fell_at, mut gone_at) = (None, None, None);
    while d < day::ROUND && gone_at.is_none() {
        let was = s.phase;
        let news = s.run(d, STEP, 0, &n, true);
        if mob_from.is_none() && s.s >= day::MOB_FROM {
            mob_from = Some(d);
        }
        assert!(
            !matches!(news, Some(day::RaidNews::Raided(_))),
            "it got in past the mob"
        );
        if s.phase == Phase::Falling && was != Phase::Falling {
            fell_at = Some(d);
        }
        if was == Phase::Falling && s.phase == Phase::Away {
            gone_at = Some(d);
        }
        d += STEP;
    }
    let (m, f, g) = (mob_from.unwrap(), fell_at.unwrap(), gone_at.unwrap());
    assert!(f - m < 9.0, "the mob went on {:.1} s", f - m);
    assert!(g - f < 4.0, "it took {:.1} s to slink off", g - f);
}
