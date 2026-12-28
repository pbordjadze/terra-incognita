//! The herd's go without pictures: `cargo test --release -p reindeer --test sim -- --nocapture`.

use reindeer::herd::At;
use reindeer::sim::{End, Phase, Sim};

fn status(s: &Sim) -> String {
    let edge = s
        .herd
        .iter()
        .filter(|d| d.at == At::Land && d.balked > 0.0)
        .count();
    format!(
        "t {:5.1} land {:2} edge {:2} water {:2} ashore {:2} home {:2} boat ({:6.1},{:6.1}) lead ({:6.1},{:6.1}) turned {}",
        s.t,
        s.count(At::Land),
        edge,
        s.count(At::Water),
        s.count(At::Ashore),
        s.count(At::Home),
        s.boat.p[0],
        s.boat.p[1],
        s.herd[0].p[0],
        s.herd[0].p[1],
        s.turned
    )
}

/// Plays goes untouched until `goes` have ended; returns their endings.
fn untouched(seed: u64, goes: usize, say: bool) -> Vec<End> {
    let mut s = Sim::new(seed);
    let mut ends = Vec::new();
    let mut last = Phase::Play;
    let mut k = 0;
    while ends.len() < goes && k < 60 * 60 * 30 {
        s.run(1.0 / 60.0);
        k += 1;
        if say && k % 300 == 0 && s.playing() {
            println!("{}", status(&s));
        }
        if let Phase::Over(e, _) = s.phase {
            if !matches!(last, Phase::Over(..)) {
                if say {
                    println!("go {} ended {:?} at {:.1}s", s.go, e, s.t);
                }
                ends.push(e);
            }
        }
        last = s.phase;
    }
    ends
}

#[test]
fn a_go_left_alone_ends_and_the_next_begins() {
    let ends = untouched(0x5EED_2026, 4, true);
    assert_eq!(ends.len(), 4, "every go ends by itself");
}

#[test]
fn a_newcomer_left_alone_mostly_brings_the_first_herd_over() {
    let mut wins = 0;
    for seed in 1..=12 {
        let e = untouched(seed, 1, false);
        if e.first() == Some(&End::Across) {
            wins += 1;
        }
    }
    println!("first goes across untouched: {wins} of 12");
    assert!(wins >= 7, "the first go is gentle: {wins} of 12");
}

#[test]
#[ignore] // a look at the toy's own opening, stepped as the frames step it
fn opening_as_the_toy_runs_it() {
    let mut s = Sim::new(0x5EED_2026);
    s.run(0.5);
    for _ in 0..10 {
        s.run(0.3);
    }
    for k in 0..(24 * 40) {
        s.run(1.0 / 24.0);
        if k % 120 == 0 {
            println!("{}", status(&s));
        }
    }
}
