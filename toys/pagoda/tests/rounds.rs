//! The rounds without pictures: how each hand's shake moves the pagoda and what it scores.
//! `cargo test -p pagoda --release -- --nocapture` prints each hand.
use pagoda::building::GAP;
use pagoda::quake::{Phase, Quake};

fn run(q: &mut Quake, secs: f32, level: f32) -> (f32, f32, usize) {
    let steps = (secs * 240.0) as usize;
    let (mut sway, mut alt, mut n) = (0.0f32, 0.0f32, 0usize);
    let mut knocks = 0;
    for _ in 0..steps {
        q.step(1.0 / 240.0, level);
        knocks += q.heard.knocks.len();
        q.heard = Default::default();
        sway = sway.max(q.violence);
        let a = q.b.alternation();
        if a > 0.0 {
            alt += a;
            n += 1;
        }
    }
    (sway, if n > 0 { alt / n as f32 } else { 0.0 }, knocks)
}

#[test]
fn hands() {
    for on in [[true, true], [false, true], [true, false]] {
        for level in [0.6, 1.0, 1.5, 2.0, 2.4, 3.0] {
            let mut q = Quake::new(3);
            q.on = on;
            run(&mut q, 1.0, 0.0);
            let (sway, alt, knocks) = run(&mut q, 15.0, level);
            println!(
                "{on:?} level {level:.1}: M {:.2} violence {sway:.2} (gap {GAP}) alternating {alt:.2} knocks {knocks} damage {:.2} tiles {} {:?}",
                q.m, q.damage, q.tiles.len(), q.phase
            );
        }
    }
}

#[test]
fn a_firm_long_shake_scores_more_than_a_short_one() {
    let mut a = Quake::new(1);
    run(&mut a, 3.0, 1.5);
    run(&mut a, 4.0, 0.0);
    let mut b = Quake::new(1);
    run(&mut b, 25.0, 2.0);
    run(&mut b, 4.0, 0.0);
    assert_eq!(
        a.marks.len() + b.marks.len(),
        0,
        "kept only after the payoff"
    );
    run(&mut a, 5.0, 0.0);
    run(&mut b, 5.0, 0.0);
    assert_eq!(a.marks.len(), 1);
    assert_eq!(b.marks.len(), 1);
    assert!(
        b.marks[0].m > a.marks[0].m + 1.0,
        "{:?} {:?}",
        a.marks,
        b.marks
    );
    assert!(!b.marks[0].felled);
}

#[test]
fn left_alone_it_scores_nothing() {
    let mut q = Quake::new(2);
    run(&mut q, 120.0, 0.0);
    assert!(q.marks.is_empty());
    assert!(matches!(q.phase, Phase::History { .. }));
}

#[test]
fn a_violent_shake_brings_it_down_and_it_is_built_again() {
    let mut q = Quake::new(4);
    // down within a few seconds of a shake harder than any quake
    run(&mut q, 6.0, 3.4);
    assert!(q.down() || q.damage >= 1.0, "{:?} {}", q.phase, q.damage);
    run(&mut q, 12.0, 0.0);
    assert_eq!(q.marks.len(), 1);
    assert!(q.marks[0].felled);
    assert!(!q.down());
}

#[test]
fn a_tap_scores_little() {
    let mut q = Quake::new(5);
    q.tap();
    run(&mut q, 10.0, 0.0);
    assert_eq!(q.marks.len(), 1);
    assert!(q.marks[0].m < 5.0, "{:?}", q.marks);
}

#[test]
fn japans_own_quakes_never_strain_the_joints_red() {
    let mut q = Quake::new(6);
    let mut worst = 0.0f32;
    let mut shapes = Vec::new();
    for _ in 0..(200.0 * 240.0) as usize {
        q.step(1.0 / 240.0, 0.0);
        q.heard = Default::default();
        worst = worst.max(q.danger());
        shapes.push(q.shape.abs());
    }
    shapes.sort_by(|a, b| a.total_cmp(b));
    println!(
        "history: worst strain {worst:.2}; the ground's shape 90% {:.2} 99% {:.2}",
        shapes[shapes.len() * 9 / 10],
        shapes[shapes.len() * 99 / 100]
    );
    assert!(worst < pagoda::quake::WARN, "{worst}");
    assert_eq!(q.damage, 0.0);
}

#[test]
fn the_joints_go_red_before_they_break() {
    let mut q = Quake::new(7);
    let mut warned_at = None;
    for n in 0..(10.0 * 240.0) as usize {
        q.step(1.0 / 240.0, 3.0);
        if q.heard.warned && warned_at.is_none() {
            warned_at = Some(n);
        }
        q.heard = Default::default();
        if q.damage > 0.0 {
            let w = warned_at.expect("warned before any damage");
            println!(
                "warned {:.2} s before the first damage",
                (n - w) as f32 / 240.0
            );
            return;
        }
    }
    panic!("never broke");
}
