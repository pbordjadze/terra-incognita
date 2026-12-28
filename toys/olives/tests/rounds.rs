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
    assert!(matches!(h.phase, Phase::Ready), "{:?}", h.phase);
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
