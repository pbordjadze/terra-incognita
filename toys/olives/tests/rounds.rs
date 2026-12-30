//! The harvest's rounds without pictures: a player's shake brings olives down, a tip rolls them into the
//! crate, the crate becomes their mark and the next tree comes; left alone, the picker does it all.
//! `cargo test -p olives --release -- --nocapture` prints each second.
use olives::harvest::{Harvest, Phase};
use olives::tree::At;

fn run(h: &mut Harvest, secs: f32, level: f32, slope: f32, print: bool) {
    let steps = (secs * 120.0) as usize;
    for k in 0..steps {
        h.step(1.0 / 120.0, level, slope);
        if print && k % 120 == 0 {
            println!(
                "t {:5.1} {:?} playing {} tree {:?} net {:?} crate {:?} marks {}",
                h.t,
                h.phase,
                h.playing,
                h.count(At::Tree),
                h.count(At::Net),
                h.crate_held,
                h.marks.len()
            );
        }
    }
}

#[test]
fn a_players_round_leaves_a_mark() {
    let mut h = Harvest::new(1);
    run(&mut h, 2.2, 0.0, 0.0, false);
    run(&mut h, 1.0, 0.0, 0.0, true);
    run(&mut h, 4.0, 1.2, 0.0, true);
    run(&mut h, 5.0, 2.6, 0.0, true);
    run(&mut h, 2.0, 0.0, 0.0, true);
    run(&mut h, 6.5, 0.0, 0.45, true);
    run(&mut h, 14.0, 0.0, 0.0, true);
    assert_eq!(h.marks.len(), 1);
    assert!(h.marks[0].kg() > 10.0, "{:?}", h.marks[0]);
    // the next tree waits for the next player, or the picker has come to it
    assert!(!h.players_round(), "{:?}", h.phase);
    assert!(
        matches!(h.phase, Phase::Ready | Phase::Picking { .. }),
        "{:?}",
        h.phase
    );
    run(&mut h, 4.0, 1.0, 0.0, true);
    assert!(h.count(At::Net).iter().sum::<usize>() > 10);
}

#[test]
fn left_alone_it_plays_itself() {
    let mut h = Harvest::new(3);
    run(&mut h, 60.0, 0.0, 0.0, false);
    assert!(h.marks.is_empty());
    assert!(h.trees > 3);
}

#[test]
fn with_no_net_the_round_still_ends_soon() {
    let mut h = Harvest::new(2);
    h.on[1] = false;
    run(&mut h, 3.0, 0.0, 0.0, false);
    run(&mut h, 4.0, 2.0, 0.0, false);
    assert!(h.playing);
    // the olives lie in the earth: the crate goes off empty well before the round's longest
    run(&mut h, 12.0, 0.0, 0.0, false);
    assert_eq!(h.marks.len(), 1, "{:?}", h.phase);
    assert_eq!(h.marks[0].tally(), 0);
}

#[test]
fn a_lean_alone_keeps_the_round_the_players() {
    let mut h = Harvest::new(1);
    run(&mut h, 1.0, 0.0, 0.0, false);
    run(&mut h, 3.0, 1.2, 0.0, false);
    // tipped by a lean that only just starts the olives rolling, for longer than the crew waits
    for _ in 0..(16.0 * 120.0) as usize {
        h.lean();
        h.step(1.0 / 120.0, 0.0, 0.1);
    }
    assert!(h.playing);
    assert!(!matches!(h.phase, Phase::Tipping { .. }), "{:?}", h.phase);
}

#[test]
fn a_crate_is_tallied_then_the_cart_rolls_on() {
    let mut h = Harvest::new(1);
    run(&mut h, 1.0, 0.0, 0.0, false);
    run(&mut h, 5.0, 2.6, 0.0, false);
    run(&mut h, 2.0, 0.0, 0.0, false);
    let mut chalk = 0;
    let mut best = false;
    for k in 0..(20.0 * 120.0) as usize {
        let slope = if k < 6 * 120 { 0.45 } else { 0.0 };
        h.step(1.0 / 120.0, 0.0, slope);
        chalk += h.heard.chalk;
        best |= h.heard.best;
    }
    assert_eq!(h.marks.len(), 1);
    assert_eq!(chalk, h.marks[0].tally());
    assert!(best);
    // the next tree waits for the next player, or the picker has come to it
    assert!(!h.players_round(), "{:?}", h.phase);
    assert!(
        matches!(h.phase, Phase::Ready | Phase::Picking { .. }),
        "{:?}",
        h.phase
    );
}

#[test]
fn a_full_cart_goes_to_the_mill_as_a_fifth_crate_comes() {
    let mut h = Harvest::new(1);
    let mut left = 0;
    let mut most = 0;
    for _ in 0..5 {
        // a player shakes the tree, tips the net, and leaves the crew to carry and walk on
        run(&mut h, 1.0, 0.0, 0.0, false);
        run(&mut h, 5.0, 2.6, 0.0, false);
        run(&mut h, 2.0, 0.0, 0.0, false);
        for k in 0..(20.0 * 120.0) as usize {
            let slope = if k < 6 * 120 { 0.45 } else { 0.0 };
            h.step(1.0 / 120.0, 0.0, slope);
            left += h.heard.leaving as usize;
            most = most.max(h.marks.len());
        }
    }
    assert_eq!(most, 4);
    assert_eq!(left, 1);
    // the fifth crate is the first on the empty cart, in the first player's colour again
    assert_eq!(h.marks.len(), 1);
    assert_eq!(h.marks[0].colour, 0);
    assert!(h.marks[0].kg() > 10.0);
}
