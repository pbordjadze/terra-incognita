//! The flock's tests: a dog alone pens it, two dogs left to themselves decide rounds, and nothing a
//! storm of fingers does sends a sheep off the field or to NaN.
use super::*;

fn field() -> Field {
    Field { hw: 8.0, hl: 17.35 }
}

#[test]
fn a_dog_alone_pens_the_flock() {
    let mut f = Flock::new(field(), 3);
    let mut t = 0.0;
    while t < 60.0 && f.penned(0) < MAJORITY {
        f.step(1.0 / 60.0, [None, None], [false, true], true);
        // the other dog lies at its post: only seat 0's plays
        f.dogs[1].p = f.field.post(1);
        f.dogs[1].v = [0.0, 0.0];
        t += 1.0 / 60.0;
    }
    eprintln!("one dog penned {} in {t:.1} s", f.penned(0));
    assert!(f.penned(0) >= MAJORITY, "penned {} in 60 s", f.penned(0));
}

#[test]
#[ignore = "a trace to read: cargo test -p sheepdogs --lib trace -- --ignored --nocapture"]
fn trace() {
    let mut f = Flock::new(field(), 3);
    for i in 0..1800 {
        f.step(1.0 / 60.0, [None, None], [false, true], true);
        f.dogs[1].p = f.field.post(1);
        if i % 60 == 0 {
            let (m, r) = f.middle().unwrap_or(([0.0, 0.0], 0.0));
            eprintln!(
                "t {} mid {:.1},{:.1} r {:.1} dog {:.1},{:.1} goal {:.1},{:.1} penned {}",
                i / 60,
                m[0],
                m[1],
                r,
                f.dogs[0].p[0],
                f.dogs[0].p[1],
                f.dogs[0].goal[0],
                f.dogs[0].goal[1],
                f.penned(0)
            );
        }
    }
}

#[test]
#[ignore = "a trace to read"]
fn trace2() {
    let mut f = Flock::new(field(), 1);
    for i in 0..2700 {
        f.step(1.0 / 60.0, [None, None], [false, false], true);
        if i % 60 == 0 {
            let (m, r) = f.middle().unwrap_or(([0.0, 0.0], 0.0));
            let d = &f.dogs;
            eprintln!("u {} mid {:.1},{:.1} r {:.1} a {:.1},{:.1}>{:.1},{:.1} b {:.1},{:.1}>{:.1},{:.1} pens {} {}", i / 60, m[0], m[1], r, d[0].p[0], d[0].p[1], d[0].goal[0], d[0].goal[1], d[1].p[0], d[1].p[1], d[1].goal[0], d[1].goal[1], f.penned(0), f.penned(1));
        }
    }
}

#[test]
fn two_dogs_left_to_themselves_finish_rounds() {
    let mut done = 0;
    let mut times = Vec::new();
    for seed in 1..9 {
        let mut f = Flock::new(field(), seed);
        let mut t = 0.0;
        while t < WHISTLE && f.penned(0) < MAJORITY && f.penned(1) < MAJORITY {
            f.step(1.0 / 60.0, [None, None], [false, false], true);
            t += 1.0 / 60.0;
        }
        // finished, or decided when the whistle went
        if t < WHISTLE || f.penned(0) != f.penned(1) {
            done += 1;
        }
        times.push((t, f.penned(0), f.penned(1)));
    }
    eprintln!("{times:?}");
    assert!(done >= 6, "{times:?}");
}

#[test]
fn nothing_escapes_or_goes_nan() {
    let mut f = Flock::new(field(), 9);
    let mut r = Rng::new(5);
    for i in 0..6000 {
        let fing = [
            Some([r.signed() * 40.0, r.signed() * 60.0]),
            (i % 3 == 0).then_some([f64::NAN, 1e300]),
        ];
        f.step(1.0 / 60.0, fing, [true, i % 2 == 0], i % 500 > 30);
        if i % 997 == 0 {
            f.refield(Field {
                hw: 5.0 + r.unit() * 20.0,
                hl: 10.0 + r.unit() * 30.0,
            });
        }
    }
    for s in &f.sheep {
        assert!(s.p[0].is_finite() && s.p[1].is_finite());
        assert!(s.p[0].abs() <= f.field.hw && s.p[1].abs() <= f.field.hl);
    }
}

#[test]
fn a_player_who_works_like_a_trial_dog_beats_the_dog_left_to_itself() {
    // the player's finger goes where the paper's shepherd would (drive or collect), at a finger's speed
    let mut wins = [0, 0];
    for seed in 1..9 {
        let mut f = Flock::new(field(), seed);
        let mut t = 0.0;
        let mut aim = f.field.post(0);
        let mut i = 0;
        while t < WHISTLE && f.penned(0) < MAJORITY && f.penned(1) < MAJORITY {
            if i % 18 == 0 {
                aim = f.plan(0);
            }
            f.step(1.0 / 60.0, [Some(aim), None], [true, false], true);
            t += 1.0 / 60.0;
            i += 1;
        }
        let p = [f.penned(0), f.penned(1)];
        if p[0] > p[1] {
            wins[0] += 1;
        } else if p[1] > p[0] {
            wins[1] += 1;
        }
        eprintln!("seed {seed}: {t:.1} s, pens {p:?}");
    }
    assert!(wins[0] > wins[1], "{wins:?}");
}

/// One round on `field` from `seed`: `player` plays seat 0 as the paper's shepherd at a finger's speed (else
/// both dogs are their own). When the first sheep was penned, when the round ended, and the pens.
fn a_round(field: Field, seed: u64, player: bool, whistle: f64) -> (f64, f64, [usize; 2]) {
    let mut f = Flock::new(field, seed);
    let (mut t, mut first, mut i) = (0.0, f64::NAN, 0);
    let mut aim = f.field.post(0);
    while t < whistle && f.penned(0) < MAJORITY && f.penned(1) < MAJORITY {
        if i % 18 == 0 {
            aim = f.plan(0);
        }
        let fing = [player.then_some(aim), None];
        f.step(1.0 / 60.0, fing, [player, false], true);
        if first.is_nan() && f.penned(0) + f.penned(1) > 0 {
            first = t;
        }
        t += 1.0 / 60.0;
        i += 1;
    }
    (first, t, [f.penned(0), f.penned(1)])
}

#[test]
#[ignore = "the rounds' pace to read: cargo test -p sheepdogs --lib pace -- --ignored --nocapture"]
fn pace() {
    for (name, field) in [
        ("phone", Field { hw: 8.0, hl: 17.35 }),
        ("ipad", Field { hw: 12.7, hl: 17.0 }),
        ("ipad side", Field { hw: 10.3, hl: 17.0 }),
    ] {
        for player in [false, true] {
            let rs: Vec<_> = (1..=96)
                .map(|s| a_round(field, s, player, WHISTLE))
                .collect();
            let mut firsts: Vec<f64> = rs
                .iter()
                .map(|r| if r.0.is_nan() { 99.0 } else { r.0 })
                .collect();
            firsts.sort_by(f64::total_cmp);
            let decided = rs.iter().filter(|r| r.2[0] != r.2[1]).count();
            let early = rs.iter().filter(|r| r.1 < WHISTLE).count();
            let wins0 = rs.iter().filter(|r| r.2[0] > r.2[1]).count();
            let none = rs.iter().filter(|r| r.2 == [0, 0]).count();
            eprintln!(
                "{name:9} player {player:5}: first pen median {:.1} s (q3 {:.1}), majority before whistle {early}/96, decided {decided}/96, seat0 wins {wins0}, empty {none}",
                firsts[48], firsts[72]
            );
        }
    }
}

#[test]
#[ignore = "the toy's own game left alone, as the card shows it"]
fn game_alone() {
    let mut g = crate::game::Game::new([393.0, 852.0]);
    eprintln!("field {:?}", g.place.field());
    let mut t = 0.0;
    for i in 0..(60 * 40) {
        t += 1.0 / 60.0;
        g.update(t, 1.0 / 60.0);
        if i % 120 == 0 {
            let (m, r) = g.flock.middle().unwrap_or(([0.0, 0.0], 0.0));
            eprintln!(
                "t {:.0} mid {:.1},{:.1} r {:.1} pens {} {} dogs {:.1},{:.1} {:.1},{:.1}",
                t,
                m[0],
                m[1],
                r,
                g.flock.penned(0),
                g.flock.penned(1),
                g.flock.dogs[0].p[0],
                g.flock.dogs[0].p[1],
                g.flock.dogs[1].p[0],
                g.flock.dogs[1].p[1]
            );
        }
    }
}

#[test]
#[ignore = "a whole match, one player against the dog left to itself: cargo test -p sheepdogs --lib a_match -- --ignored --nocapture"]
fn a_match() {
    use toy_kit::{Phase, PointerEvent};
    let mut g = crate::game::Game::new([393.0, 852.0]);
    let (mut t, dt) = (0.0, 1.0 / 24.0);
    let ev = |phase, p: [f64; 2], t| PointerEvent {
        id: 1,
        phase,
        x: p[0],
        y: p[1],
        t,
    };
    let mut last = String::new();
    for i in 0..(24 * 120) {
        t += dt;
        if i == 12 {
            g.pointer(&ev(Phase::Down, [196.0, 760.0], t));
            g.pointer(&ev(Phase::Up, [196.0, 760.0], t));
        }
        if i == 80 {
            g.pointer(&ev(Phase::Down, [196.0, 760.0], t));
        }
        if i > 80 && i % 7 == 0 {
            let a = g.flock.plan(0);
            g.pointer(&ev(Phase::Move, g.place.pt(a), t));
        }
        g.update(t, dt);
        let now = format!(
            "{:?} {:?}",
            g.m.scores(),
            std::mem::discriminant(&g.m.stage())
        );
        if now != last {
            eprintln!(
                "{t:.1} s: {now} pens {} {}",
                g.flock.penned(0),
                g.flock.penned(1)
            );
            last = now;
        }
    }
}

#[test]
fn two_dogs_left_to_themselves_are_even_and_pen_early() {
    let rs: Vec<_> = (1..=48)
        .map(|s| a_round(field(), s, false, WHISTLE))
        .collect();
    let wins0 = rs.iter().filter(|r| r.2[0] > r.2[1]).count();
    let wins1 = rs.iter().filter(|r| r.2[1] > r.2[0]).count();
    let mut firsts: Vec<f64> = rs
        .iter()
        .map(|r| if r.0.is_nan() { 99.0 } else { r.0 })
        .collect();
    firsts.sort_by(f64::total_cmp);
    assert!(wins0.abs_diff(wins1) <= 12, "{wins0} to {wins1}");
    assert!(
        firsts[24] < 15.0,
        "the first sheep penned at {:.1} s",
        firsts[24]
    );
}
