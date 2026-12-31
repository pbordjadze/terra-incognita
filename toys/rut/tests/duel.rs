//! The contest's rules, played by hand: `cargo test -p rut --release --test duel`.

use rut::duel::{Duel, Phase};

fn play(d: &mut Duel, secs: f64) {
    for _ in 0..(secs / 0.01) as usize {
        d.run(0.01);
    }
}

#[test]
fn the_faster_roarer_wins_the_bluff() {
    let mut d = Duel::new(3);
    d.own = [false, false];
    d.begin();
    for k in 0..700 {
        // a roar a breath after the last, against one every two seconds
        if k % 100 == 0 {
            d.tap(0);
        }
        if k % 200 == 0 {
            d.tap(1);
        }
        d.run(0.01);
        if d.result().is_some() {
            break;
        }
    }
    assert_eq!(d.result(), Some(Some(0)));
}

#[test]
fn a_hammered_roar_chokes() {
    let mut d = Duel::new(4);
    d.own = [false, false];
    d.begin();
    for k in 0..300 {
        if k % 12 == 0 {
            d.tap(0);
        }
        d.run(0.01);
    }
    assert!(d.stags[0].heard < 0.05, "{}", d.stags[0].heard);
}

#[test]
fn even_roarers_walk_then_lock_and_the_steadier_heaver_wins() {
    let mut d = Duel::new(5);
    d.own = [false, false];
    d.begin();
    for k in 0..3000 {
        if d.phase == Phase::Lock {
            if k % 60 == 0 {
                d.tap(0);
            }
            // the other hammers, and slips
            if k % 10 == 0 {
                d.tap(1);
            }
        } else if k % 100 == 0 {
            d.tap(0);
            d.tap(1);
        }
        d.run(0.01);
        if d.result().is_some() {
            break;
        }
    }
    assert_eq!(d.result(), Some(Some(0)));
}

#[test]
fn two_stags_left_alone_finish_a_contest() {
    let mut d = Duel::new(9);
    d.begin();
    play(&mut d, 40.0);
    assert!(d.result().is_some());
    for s in &d.stags {
        assert!(s.at[0].is_finite() && s.at[1].is_finite());
    }
}
