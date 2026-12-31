//! The swell the toy opens on (seed 1), for writing plans: each wave's arrival and lift, and for each
//! ledge the moment to push off to meet it, with the depth it gives.
//!
//!     cd toys && cargo run --release -p quebrada --example schedule [-- <seconds>]
use quebrada::sea::Sea;
use quebrada::show::{fall_time, LEDGES};

fn main() {
    let until: f64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(60.0);
    let mut sea = Sea::new(1);
    let mut t = 0.0;
    let mut seen = 0.0;
    while t < until {
        sea.run(t);
        let from = seen;
        for w in sea.waves.iter().filter(|w| w.at > from) {
            print!("wave at {:6.2}s lift {:.2}:", w.at, w.lift);
            for h in [12.0, 24.0, 35.0] {
                let go = w.at + 0.15 - fall_time(h);
                print!("  {h:>2} m go {go:6.2} ({:.1} m)", sea.depth(w.at + 0.15));
            }
            println!();
            seen = w.at;
        }
        t += 1.0;
    }
    let _ = LEDGES;
}
