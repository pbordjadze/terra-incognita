//! The dance's rules, played: a careful reader, a late one, a masher, the demo, nobody.

use super::*;

/// Plays a reader who steps exactly `off` seconds off every beat, for `secs`.
fn play(off: f64, secs: f64) -> Dance {
    let mut d = Dance::new();
    d.touch(0.0, Side::Left, false);
    let mut t = 0.0;
    let mut foot = Side::Left;
    let mut last = -1.0;
    while t < secs {
        t += 0.002;
        if let Some((bt, _, _)) = d.next_beat(t - off - 0.05) {
            if d.mode == Mode::Play && t >= bt + off && bt > last {
                last = bt;
                d.touch(t, foot, false);
                foot = foot.other();
            }
        }
        d.run(t);
    }
    d
}

#[test]
fn steps_on_the_beat_hang_flags() {
    let d = play(0.01, 20.0);
    assert_eq!(d.mode, Mode::Play);
    assert!(d.flags.len() >= 6, "{} flags", d.flags.len());
    assert!(d.tempo() > START_BPM);
}

#[test]
fn late_steps_are_caught() {
    let d = play(0.2, 12.0);
    assert!(matches!(d.mode, Mode::Caught | Mode::Rest | Mode::Attract));
    assert!(d.flags.is_empty());
}

#[test]
fn a_tapper_on_the_beat_clears_several_bars() {
    // steps a little either side of the beat, never twice on one: a careful reader
    for off in [-0.04, 0.0, 0.03, 0.06] {
        let d = play(off, 14.0);
        assert_eq!(d.mode, Mode::Play, "off {off}: the round ended");
        assert!(d.flags.len() >= 4, "off {off}: {} flags", d.flags.len());
    }
}

/// Taps every `every` seconds from `t0` (alternating halves) until `secs`: when she was first
/// caught (s), and the flags hung by then.
fn mash(every: f64, t0: f64, secs: f64) -> (Option<f64>, usize) {
    let mut d = Dance::new();
    d.touch(0.0, Side::Left, false);
    let (mut t, mut next, mut foot) = (0.0, t0, Side::Left);
    while t < secs {
        t += 0.002;
        if t >= next {
            next += every;
            d.touch(t, foot, false);
            foot = foot.other();
        }
        d.run(t);
        if d.events.iter().any(|e| matches!(e, Event::Caught { .. })) {
            return (Some(t), d.flags.len());
        }
        d.events.clear();
    }
    (None, d.flags.len())
}

#[test]
fn a_masher_is_caught_within_a_round() {
    // the count-in bar, then the first bar's clap: 0.25 + 6 beats at the opening tempo
    let first_clap = 0.25 + 5.0 * 60.0 / START_BPM + GOOD;
    for every in [0.06, 0.09, 0.13, 0.2, 0.27] {
        for t0 in [0.05, 0.17, 0.31] {
            let (caught, flags) = mash(every, t0, 12.0);
            let at = caught.unwrap_or_else(|| panic!("mashing every {every} s was never caught"));
            assert!(
                at <= first_clap + 0.01,
                "mashing every {every} s was caught only at {at:.2} s"
            );
            assert_eq!(flags, 0, "mashing every {every} s hung a flag");
        }
    }
}

#[test]
fn the_demo_never_sets_the_best() {
    let mut d = Dance::new();
    d.keep_best(2);
    d.touch(0.0, Side::Left, true);
    let mut t = 0.0;
    let mut foot = Side::Left;
    let mut last = -1.0;
    while t < 14.0 {
        t += 0.002;
        if let Some((bt, _, _)) = d.next_beat(t - 0.05) {
            if d.mode == Mode::Play && t >= bt && bt > last {
                last = bt;
                d.touch(t, foot, true);
                foot = foot.other();
            }
        }
        d.run(t);
        assert!(!d.events.iter().any(|e| matches!(e, Event::Best)));
        d.events.clear();
    }
    assert!(d.flags.len() >= 4, "the demo danced {} bars", d.flags.len());
    assert_eq!(d.best, 2, "the demo's round set the best");
    // a reader's touch takes the round over, from no flags, and their bars count
    d.touch(t, foot, false);
    assert!(d.flags.is_empty() && !d.demo);
}

#[test]
fn nobody_dancing_lays_the_poles_down() {
    let mut d = Dance::new();
    d.touch(0.0, Side::Left, false);
    let mut t = 0.0;
    while t < 9.0 {
        t += 0.01;
        d.run(t);
    }
    assert_ne!(d.mode, Mode::Play);
}

#[test]
fn left_alone_she_dances_and_is_sometimes_caught() {
    let mut d = Dance::new();
    let mut t = 0.0;
    let mut caught = 0;
    while t < 240.0 {
        t += 0.01;
        d.run(t);
        caught += d
            .events
            .iter()
            .filter(|e| matches!(e, Event::Caught { .. }))
            .count();
        d.events.clear();
    }
    assert!((2..60).contains(&caught), "caught {caught} times");
}

#[test]
fn a_late_step_is_rough_not_a_stumble() {
    // a step a little late on a beat that doesn't close: the bar is lost, the round goes on
    let mut d = Dance::new();
    d.touch(0.0, Side::Left, false);
    let mut t = 0.0;
    let mut foot = Side::Left;
    let mut last = -1.0;
    let mut n = 0;
    while t < 12.0 {
        t += 0.002;
        if let Some((bt, idx, _)) = d.next_beat(t - 0.3) {
            let off = if n == 4 { 0.16 } else { 0.01 };
            if d.mode == Mode::Play && t >= bt + off && bt > last {
                assert!(n != 4 || idx == 1);
                last = bt;
                n += 1;
                d.touch(t, foot, false);
                foot = foot.other();
            }
        }
        d.run(t);
    }
    assert_eq!(d.mode, Mode::Play, "a late step tripped her");
    assert!(d.flags.len() >= 3, "{} flags", d.flags.len());
}

/// Runs `d` from `t0` to `t1` in frames, counting the strikes and catches.
fn count(d: &mut Dance, t0: f64, t1: f64) -> (usize, usize) {
    let (mut strikes, mut caught) = (0, 0);
    let mut t = t0;
    while t < t1 {
        d.run(t);
        for e in d.events.drain(..) {
            match e {
                Event::Strike { .. } => strikes += 1,
                Event::Caught { .. } => caught += 1,
                _ => {}
            }
        }
        t += 1.0 / 60.0;
    }
    (strikes, caught)
}

#[test]
fn opening_late_on_the_hosts_clock_opens_calmly() {
    // Terra's clock has run a while before the toy opens: its first frame is no catch-up of bars
    let mut d = Dance::new();
    let (strikes, caught) = count(&mut d, 300.0, 300.0 + 0.1);
    assert_eq!(d.mode, Mode::Attract);
    assert_eq!(caught, 0);
    assert!(strikes <= 1, "{strikes} strikes on opening");
}

#[test]
fn back_from_the_background_takes_up_where_it_was() {
    let mut d = Dance::new();
    count(&mut d, 0.0, 2.0);
    assert_eq!(d.mode, Mode::Attract);
    let bar = d.bar_n();
    let (strikes, caught) = count(&mut d, 62.0, 62.0 + 0.1);
    assert_eq!(d.mode, Mode::Attract);
    assert_eq!(caught, 0);
    assert!(strikes <= 1, "{strikes} strikes after the jump");
    assert!(d.bar_n() - bar <= 1, "bars from {bar} to {}", d.bar_n());
}

#[test]
fn only_a_readers_catch_is_felt() {
    // left alone, the dancer's own catch is never felt
    let mut d = Dance::new();
    let mut t = 0.0;
    let mut own = 0;
    while t < 240.0 {
        t += 0.01;
        d.run(t);
        if d.events.iter().any(|e| matches!(e, Event::Caught { .. })) {
            own += 1;
            assert!(!d.felt(), "the dancer's own catch was felt");
        }
        d.events.clear();
    }
    assert!(own > 0);
    // a reader's late steps are caught, and that catch is felt
    let mut d = Dance::new();
    d.touch(0.0, Side::Left, false);
    let mut t = 0.0;
    let mut foot = Side::Left;
    let mut last = -1.0;
    let mut felt = false;
    while t < 12.0 && !felt {
        t += 0.002;
        if let Some((bt, _, _)) = d.next_beat(t - 0.25) {
            if d.mode == Mode::Play && t >= bt + 0.2 && bt > last {
                last = bt;
                d.touch(t, foot, false);
                foot = foot.other();
            }
        }
        d.run(t);
        felt = d.events.iter().any(|e| matches!(e, Event::Caught { .. })) && d.felt();
        d.events.clear();
    }
    assert!(felt, "the reader's catch wasn't felt");
}
