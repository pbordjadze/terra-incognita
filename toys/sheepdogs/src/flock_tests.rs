//! The flock's tests: a dog alone pens it, two dogs left to themselves decide rounds, and nothing a
//! storm of fingers does sends a sheep off the field or to NaN.
use super::*;

fn field() -> Field {
    Field { hw: 9.0, hl: 19.5 }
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
