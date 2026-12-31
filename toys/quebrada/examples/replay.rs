//! The show without pictures: the sea and the divers run at 60 Hz with touches at the given times,
//! printing every push, entry (with the depth) and new show, for writing a plan's taps.
//!
//!     cd toys && cargo run --release -p quebrada --example replay -- <seconds> [tap times...]
use quebrada::sea::Sea;
use quebrada::show::{Event, Show};

fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    let until = args.first().copied().unwrap_or(40.0);
    let mut taps: Vec<f64> = args.iter().skip(1).copied().collect();
    taps.reverse();
    let mut sea = Sea::new(1);
    let mut show = Show::new();
    let mut t = 0.0;
    while t < until {
        sea.run(t);
        while taps.last().is_some_and(|&x| x <= t) {
            taps.pop();
            println!("{t:6.2} tap ({:?})", show.phase);
            show.tap(t, &sea);
        }
        show.run(t, &sea);
        for e in show.events.drain(..) {
            match e {
                Event::Entry { grade, streak } => println!(
                    "{t:6.2} entry {grade:?} depth {:.2} streak {streak}",
                    sea.depth(t)
                ),
                other => println!("{t:6.2} {other:?} diver {}", show.diver),
            }
        }
        t += 1.0 / 60.0;
    }
    println!("flags {:?}", show.flags);
}
