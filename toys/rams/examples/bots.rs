//! The bots' table: each thumb against the ram's own mind and against each other, over many seeds, both
//! seats (`rams::bots`).
//!
//!     cd toys && cargo run --release -p rams --example bots -- [seeds]
use rams::bots::{match_of, matches, Tally, Thumb};

fn line(name: &str, t: &Tally) {
    println!(
        "{name:<22} rounds {:4} won {:4}-{:<4} draws {:3} matches {:3}-{:<3} share {:5.2} median {:5.1}s longest {:5.1}s",
        t.rounds(),
        t.won[0],
        t.won[1],
        t.draws,
        t.matches[0],
        t.matches[1],
        t.share(0),
        t.median(),
        t.longest()
    );
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(20);
    use Thumb::*;
    // ONE=<thumb>[,<thumb>] TRACE=1: one match (seed n) of the bottom thumb against the top one (none: the
    // ram's own mind), every clash printed
    if let Ok(one) = std::env::var("ONE") {
        let find = |name: &str| {
            [Idle, Mash, Tapper, Holder, Swiper, Flail, Sensible]
                .into_iter()
                .find(|t| format!("{t:?}") == name)
        };
        let mut names = one.split(',');
        let a = names.next().and_then(find);
        let b = names.next().and_then(find);
        line(&one, &match_of([a, b], n));
        return;
    }
    for t in [Idle, Mash, Tapper, Holder, Swiper, Flail, Sensible] {
        line(&format!("{t:?} v toy"), &matches([Some(t), None], n));
    }
    for (a, b) in [
        (Sensible, Mash),
        (Sensible, Idle),
        (Sensible, Flail),
        (Sensible, Swiper),
        (Flail, Idle),
        (Flail, Mash),
    ] {
        line(&format!("{a:?} v {b:?}"), &matches([Some(a), Some(b)], n));
    }
    // the same thumb in both seats: bottom first
    for t in [Mash, Tapper, Flail, Sensible] {
        let mut all = Tally::default();
        for seed in 1..=2 * n {
            all.add(&match_of([Some(t), Some(t)], seed));
        }
        line(&format!("{t:?} v {t:?}"), &all);
    }
    let mut all = Tally::default();
    for seed in 1..=2 * n {
        all.add(&match_of([None, None], seed));
    }
    line("toy v toy", &all);
}
