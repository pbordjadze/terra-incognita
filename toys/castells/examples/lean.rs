//! How a tower answers a side of its pinya letting go: seven fingers held (three in the middle, two each
//! side) raise a nine; at level `<lift>` the two on the left lift, and come back down `<back>` seconds
//! later (never with 0). Prints, a line every half second, the stage, levels up, the lean as a share of a
//! fall and how long the tower has been in danger, so the warning before a fall can be tuned.
//! `cd toys && cargo run --release -p castells --example lean [-- <seed> <lift> <back>]`
use castells::tower::{Castell, Stage};

fn main() {
    let a: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let seed = a.first().copied().unwrap_or(1.0) as u64;
    let lift = a.get(1).copied().unwrap_or(5.0);
    let back = a.get(2).copied().unwrap_or(1.5);
    let mut c = Castell::new(seed);
    let xs = [-0.5, 0.0, 0.5, -3.5, -3.0, 3.0, 3.5];
    for (i, &x) in xs.iter().enumerate() {
        c.down(i as u64, x, 0);
    }
    c.form();
    let (mut lifted, mut t, mut at) = (false, 0.0, 0.0);
    let mut next = 0.0;
    while t < 80.0 {
        c.run(1.0 / 60.0);
        t += 1.0 / 60.0;
        if !lifted && c.stage == Stage::Climbing && c.built >= lift {
            c.up(3);
            c.up(4);
            lifted = true;
            at = t;
            println!("{t:5.1} lifted the left");
        }
        if lifted && back > 0.0 && at > 0.0 && t - at >= back {
            c.down(13, -3.5, 0);
            c.down(14, -3.0, 0);
            at = -1.0;
            println!("{t:5.1} back down on the left");
        }
        if t >= next {
            next += 0.5;
            println!(
                "{t:5.1} {:?} built {:.1} over {:+.2} warn {:.1}",
                c.stage,
                c.built,
                c.lean / castells::tower::FALL,
                c.warn
            );
        }
        if c.over().is_some() {
            println!("{t:5.1} {:?}", c.over());
            break;
        }
    }
}
